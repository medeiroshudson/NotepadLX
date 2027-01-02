//! Native FTP, FTPS and SFTP operations executed in Rust.
//!
//! These Tauri commands keep the desktop app self-contained. Hosts, paths and
//! transfer sizes are validated with the same rules used by the legacy server,
//! and all network I/O is bounded by connect and operation timeouts.

use std::future::Future;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use russh::client::{Handle, Handler};
use russh::keys::{decode_secret_key, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::FileType as SftpFileType;
use serde::{Deserialize, Serialize};
use suppaftp::list::ListParser;
use suppaftp::tokio::{AsyncRustlsConnector, AsyncRustlsFtpStream};
use suppaftp::types::FileType as FtpFileType;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const MAX_FILE_BYTES: usize = 5 * 1024 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(12);
const OPERATION_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_ERROR_CHARS: usize = 220;
const HOST_MAX_LEN: usize = 253;
const PATH_MAX_LEN: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Protocol {
    Ftp,
    Ftps,
    Sftp,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionParams {
    #[serde(default)]
    protocol: String,
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: Option<serde_json::Value>,
    #[serde(default)]
    username: String,
    #[serde(default)]
    password: String,
    #[serde(default)]
    private_key: Option<String>,
}

struct Connection {
    protocol: Protocol,
    host: String,
    port: u16,
    username: String,
    password: String,
    private_key: Option<String>,
}

impl Connection {
    fn parse(params: ConnectionParams) -> Result<Self, String> {
        let protocol_raw = params.protocol.trim().to_ascii_lowercase();
        let protocol = match protocol_raw.as_str() {
            "ftp" => Protocol::Ftp,
            "ftps" => Protocol::Ftps,
            "sftp" => Protocol::Sftp,
            _ => return Err("Invalid protocol. Use sftp, ftps or ftp.".to_string()),
        };

        let host = params.host.trim();
        if host.is_empty() {
            return Err("Enter the server address.".to_string());
        }

        let default_port = if protocol == Protocol::Sftp { 22 } else { 21 };
        let port = parse_port(params.port.as_ref(), default_port)?;

        let username = params.username.trim();
        if username.is_empty() {
            return Err("Enter the username.".to_string());
        }

        let private_key = params.private_key.filter(|key| !key.trim().is_empty());

        Ok(Self {
            protocol,
            host: host.to_string(),
            port,
            username: username.to_string(),
            password: params.password,
            private_key,
        })
    }
}

fn parse_port(raw: Option<&serde_json::Value>, default_port: u16) -> Result<u16, String> {
    let invalid = || "Invalid port (use a value between 1 and 65535).".to_string();
    match raw {
        None | Some(serde_json::Value::Null) => Ok(default_port),
        Some(serde_json::Value::Number(number)) => number
            .as_u64()
            .and_then(|value| u16::try_from(value).ok())
            .filter(|value| *value >= 1)
            .ok_or_else(invalid),
        Some(serde_json::Value::String(text)) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return Ok(default_port);
            }
            trimmed
                .parse::<u16>()
                .ok()
                .filter(|value| *value >= 1)
                .ok_or_else(invalid)
        }
        Some(_) => Err(invalid()),
    }
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    ok: bool,
    protocols: [&'static str; 3],
    mode: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteEntry {
    name: String,
    path: String,
    #[serde(rename = "type")]
    kind: &'static str,
    size: u64,
    modify_time: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct ListResponse {
    path: String,
    entries: Vec<RemoteEntry>,
}

#[derive(Debug, Serialize)]
pub struct ReadResponse {
    path: String,
    content: String,
}

#[derive(Debug, Serialize)]
pub struct WriteResponse {
    ok: bool,
    path: String,
    size: usize,
}

#[derive(Debug, Serialize)]
pub struct OkPathResponse {
    ok: bool,
    path: String,
}

#[derive(Debug, Serialize)]
pub struct OkResponse {
    ok: bool,
}

fn is_blocked_ipv4(ip: Ipv4Addr) -> bool {
    let [a, b, _, _] = ip.octets();
    // Block unspecified, loopback, link-local/metadata and multicast ranges.
    // Private LAN ranges (RFC 1918) remain allowed.
    a == 0 || a == 127 || a >= 224 || (a == 169 && b == 254)
}

fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_ipv4(v4),
        IpAddr::V6(v6) => {
            if v6.is_unspecified()
                || v6.is_loopback()
                || v6.is_multicast()
                || v6.is_unicast_link_local()
            {
                return true;
            }
            match v6.to_ipv4_mapped() {
                Some(mapped) => is_blocked_ipv4(mapped),
                None => false,
            }
        }
    }
}

fn validate_host(host: &str) -> Result<String, String> {
    let cleaned = host.trim();
    if cleaned.is_empty()
        || cleaned.chars().count() > HOST_MAX_LEN
        || cleaned
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '/' | '@' | '\\' | '?' | '#'))
    {
        return Err("Invalid server address.".to_string());
    }
    Ok(cleaned.to_string())
}

async fn resolve_allowed_addresses(host: &str, port: u16) -> Result<Vec<SocketAddr>, String> {
    let cleaned = validate_host(host)?;
    if let Ok(ip) = cleaned.parse::<IpAddr>() {
        if is_blocked_ip(ip) {
            return Err("Reserved or loopback IP addresses are not allowed.".to_string());
        }
        return Ok(vec![SocketAddr::new(ip, port)]);
    }

    let resolved = tokio::net::lookup_host((cleaned.as_str(), port))
        .await
        .map_err(|_| format!("Could not resolve host \"{cleaned}\"."))?;
    let mut addresses = Vec::new();
    for address in resolved {
        if is_blocked_ip(address.ip()) {
            return Err(
                "The domain resolves to a reserved or loopback address, which is not allowed."
                    .to_string(),
            );
        }
        addresses.push(address);
    }
    if addresses.is_empty() {
        return Err(format!("Could not resolve host \"{cleaned}\"."));
    }
    Ok(addresses)
}

fn normalize_posix_path(input: &str) -> String {
    let absolute = input.starts_with('/');
    let trailing_slash = input.ends_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in input.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    if segments.is_empty() {
        return "/".to_string();
    }
    let joined = segments.join("/");
    let mut result = if absolute {
        format!("/{joined}")
    } else {
        joined
    };
    if trailing_slash {
        result.push('/');
    }
    result
}

fn validate_remote_path(raw: Option<&str>, fallback: &str) -> Result<String, String> {
    let input = match raw {
        Some(value) if !value.trim().is_empty() => value.trim(),
        _ => fallback,
    };
    if input.contains('\0') || input.chars().count() > PATH_MAX_LEN {
        return Err("Invalid remote path.".to_string());
    }
    let prefixed = if input.starts_with('/') {
        input.to_string()
    } else {
        format!("/{input}")
    };
    Ok(normalize_posix_path(&prefixed))
}

fn sanitize_message(message: &str) -> String {
    let single_line = message.split_whitespace().collect::<Vec<_>>().join(" ");
    single_line.chars().take(MAX_ERROR_CHARS).collect()
}

fn format_remote_error(message: &str) -> String {
    let lower = message.to_ascii_lowercase();
    if lower.contains("econnrefused") || lower.contains("connection refused") {
        return "Connection refused by the server (check host and port).".to_string();
    }
    if lower.contains("etimedout") || lower.contains("timed out") || lower.contains("timeout") {
        return "Connection timed out while contacting the server.".to_string();
    }
    if lower.contains("authentication")
        || lower.contains("530")
        || lower.contains("login incorrect")
        || lower.contains("permission denied")
        || lower.contains("invalid credentials")
        || lower.contains("auth failed")
    {
        return "Authentication failed: incorrect username, password, or SSH key.".to_string();
    }
    if lower.contains("no such file")
        || lower.contains("enoent")
        || lower.contains("not found")
        || lower.contains("550")
    {
        return "File or folder not found on the remote server.".to_string();
    }
    let cleaned = sanitize_message(message);
    if cleaned.is_empty() {
        "Remote connection failed.".to_string()
    } else {
        cleaned
    }
}

fn join_posix_path(dir: &str, name: &str) -> String {
    let base = dir.trim_end_matches('/');
    let clean_name = name.trim_start_matches('/');
    format!("{base}/{clean_name}")
}

fn sort_entries(entries: &mut [RemoteEntry]) {
    entries.sort_by(|a, b| {
        let a_is_dir = a.kind == "dir";
        let b_is_dir = b.kind == "dir";
        b_is_dir
            .cmp(&a_is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
}

fn ensure_not_root(path: &str) -> Result<(), String> {
    if path == "/" {
        return Err("Deleting the root directory is not allowed.".to_string());
    }
    Ok(())
}

async fn with_timeout<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    match tokio::time::timeout(OPERATION_TIMEOUT, future).await {
        Ok(result) => result,
        Err(_) => Err("Operation timed out while talking to the remote server.".to_string()),
    }
}

async fn connect_tcp_any(
    addresses: &[SocketAddr],
    deadline: tokio::time::Instant,
) -> Result<TcpStream, String> {
    if addresses.is_empty() {
        return Err("Could not resolve host.".to_string());
    }
    let per_attempt = if addresses.len() > 1 {
        Duration::from_secs(4)
    } else {
        CONNECT_TIMEOUT
    };
    let mut last_error: Option<String> = None;
    for address in addresses {
        let now = tokio::time::Instant::now();
        if now >= deadline {
            last_error = Some("Connection timed out while contacting the server.".to_string());
            break;
        }
        let attempt_deadline = deadline.min(now + per_attempt);
        match tokio::time::timeout_at(attempt_deadline, TcpStream::connect(address)).await {
            Ok(Ok(stream)) => return Ok(stream),
            Ok(Err(err)) => last_error = Some(format_remote_error(&err.to_string())),
            Err(_) => {
                last_error = Some("Connection timed out while contacting the server.".to_string());
            }
        }
    }
    Err(last_error
        .unwrap_or_else(|| "Connection timed out while contacting the server.".to_string()))
}

#[allow(deprecated)]
fn build_tls_config() -> rustls::ClientConfig {
    // Rustls 0.23.49 deprecates builder() in favour of an explicit provider; the
    // ring provider keeps the cross-compile free of C/CMake dependencies.
    let root_store =
        rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    rustls::ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth()
}

struct FtpClient {
    stream: AsyncRustlsFtpStream,
}

impl FtpClient {
    async fn connect(conn: &Connection) -> Result<Self, String> {
        let addresses = resolve_allowed_addresses(&conn.host, conn.port).await?;
        let deadline = tokio::time::Instant::now() + CONNECT_TIMEOUT;
        let tcp = connect_tcp_any(&addresses, deadline).await?;
        let tls_config = if conn.protocol == Protocol::Ftps {
            Some(build_tls_config())
        } else {
            None
        };

        let setup = async {
            let mut stream = AsyncRustlsFtpStream::connect_with_stream(tcp)
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;
            if let Some(config) = tls_config {
                let connector =
                    AsyncRustlsConnector::from(tokio_rustls::TlsConnector::from(Arc::new(config)));
                stream = stream
                    .into_secure(connector, &conn.host)
                    .await
                    .map_err(|err| format_remote_error(&err.to_string()))?;
            }
            stream
                .login(conn.username.as_str(), conn.password.as_str())
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;
            // Binary mode keeps line endings and bytes identical on read/write.
            stream
                .transfer_type(FtpFileType::Binary)
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;
            Ok::<_, String>(Self { stream })
        };

        match tokio::time::timeout_at(deadline, setup).await {
            Ok(result) => result,
            Err(_) => Err("Connection timed out while contacting the server.".to_string()),
        }
    }

    async fn list(&mut self, remote_path: &str) -> Result<Vec<RemoteEntry>, String> {
        let lines = self
            .stream
            .list(Some(remote_path))
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        parse_ftp_entries(remote_path, &lines)
    }

    async fn read(&mut self, remote_path: &str) -> Result<String, String> {
        let mut download = self
            .stream
            .retr_as_stream(remote_path)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        let mut content = Vec::new();
        {
            let mut limited = (&mut download).take((MAX_FILE_BYTES + 1) as u64);
            limited
                .read_to_end(&mut content)
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;
        }
        if content.len() > MAX_FILE_BYTES {
            // Drop the transfer without waiting for the server to send the rest.
            return Err("File exceeds the 5 MB limit for editing.".to_string());
        }
        download
            .finish()
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        Ok(String::from_utf8_lossy(&content).into_owned())
    }

    async fn write(&mut self, remote_path: &str, content: &str) -> Result<usize, String> {
        let bytes = content.as_bytes();
        if bytes.len() > MAX_FILE_BYTES {
            return Err("File exceeds the 5 MB limit.".to_string());
        }
        let mut upload = self
            .stream
            .put_with_stream(remote_path)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        upload
            .write_all(bytes)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        upload
            .finish()
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        Ok(bytes.len())
    }

    async fn mkdir(&mut self, remote_path: &str) -> Result<(), String> {
        let mut current = String::new();
        for segment in remote_path.split('/').filter(|part| !part.is_empty()) {
            current.push('/');
            current.push_str(segment);
            if let Err(mkdir_err) = self.stream.mkdir(&current).await {
                // The directory may already exist; confirm with CWD before failing.
                let previous = self
                    .stream
                    .pwd()
                    .await
                    .map_err(|err| format_remote_error(&err.to_string()))?;
                if self.stream.cwd(&current).await.is_err() {
                    return Err(format_remote_error(&mkdir_err.to_string()));
                }
                self.stream
                    .cwd(&previous)
                    .await
                    .map_err(|err| format_remote_error(&err.to_string()))?;
            }
        }
        Ok(())
    }

    async fn rename(&mut self, from_path: &str, to_path: &str) -> Result<(), String> {
        self.stream
            .rename(from_path, to_path)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))
    }

    async fn delete(&mut self, remote_path: &str, is_dir: bool) -> Result<(), String> {
        if !is_dir {
            return self
                .stream
                .rm(remote_path)
                .await
                .map_err(|err| format_remote_error(&err.to_string()));
        }

        // Iterative post-order traversal so every child is removed before its directory.
        let mut stack: Vec<(String, bool)> = vec![(remote_path.to_string(), false)];
        while let Some((current, visited)) = stack.pop() {
            if visited {
                self.stream
                    .rmdir(&current)
                    .await
                    .map_err(|err| format_remote_error(&err.to_string()))?;
                continue;
            }
            let lines = self
                .stream
                .list(Some(&current))
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;
            let entries = parse_ftp_entries(&current, &lines)?;
            stack.push((current, true));
            for entry in entries {
                if entry.kind == "dir" {
                    stack.push((entry.path, false));
                } else {
                    self.stream
                        .rm(&entry.path)
                        .await
                        .map_err(|err| format_remote_error(&err.to_string()))?;
                }
            }
        }
        Ok(())
    }
}

fn parse_ftp_entries(base_path: &str, lines: &[String]) -> Result<Vec<RemoteEntry>, String> {
    let mut entries = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let file = ListParser::parse_posix(line)
            .or_else(|_| ListParser::parse_dos(line))
            .or_else(|_| ListParser::parse_mlsd(line))
            .map_err(|_| "Failed to parse the remote directory listing.".to_string())?;
        let name = file.name().to_string();
        if name.is_empty() || name == "." || name == ".." {
            continue;
        }
        let kind = if file.is_directory() {
            "dir"
        } else if file.is_symlink() {
            "link"
        } else {
            "file"
        };
        let modify_time = file
            .modified()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|duration| duration.as_millis() as i64)
            .filter(|millis| *millis > 0);
        entries.push(RemoteEntry {
            path: join_posix_path(base_path, &name),
            name,
            kind,
            size: file.size() as u64,
            modify_time,
        });
    }
    Ok(entries)
}

struct AcceptServerKey;

impl Handler for AcceptServerKey {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        // Parity with the previous SFTP backend: host keys are not pinned.
        Ok(true)
    }
}

struct SftpClient {
    handle: Handle<AcceptServerKey>,
    session: SftpSession,
}

impl SftpClient {
    async fn connect(conn: &Connection) -> Result<Self, String> {
        let addresses = resolve_allowed_addresses(&conn.host, conn.port).await?;
        let deadline = tokio::time::Instant::now() + CONNECT_TIMEOUT;
        let tcp = connect_tcp_any(&addresses, deadline).await?;

        let setup = async {
            let mut ssh_config = russh::client::Config::default();
            ssh_config.inactivity_timeout = Some(Duration::from_secs(30));
            let config = Arc::new(ssh_config);
            let mut handle = russh::client::connect_stream(config, tcp, AcceptServerKey)
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;

            let auth_result = if let Some(private_key) = &conn.private_key {
                let key = decode_secret_key(private_key, None).map_err(|_| {
                    "Invalid or encrypted private key (passphrase-protected keys are not supported)."
                        .to_string()
                })?;
                let rsa_hash = handle.best_supported_rsa_hash().await.ok().flatten().flatten();
                let key_with_hash = PrivateKeyWithHashAlg::new(Arc::new(key), rsa_hash);
                handle
                    .authenticate_publickey(conn.username.as_str(), key_with_hash)
                    .await
            } else {
                handle
                    .authenticate_password(conn.username.as_str(), conn.password.as_str())
                    .await
            }
            .map_err(|err| format_remote_error(&err.to_string()))?;

            if !auth_result.success() {
                return Err(
                    "Authentication failed: incorrect username, password, or SSH key.".to_string(),
                );
            }

            let channel = handle
                .channel_open_session()
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;
            channel
                .request_subsystem(true, "sftp")
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;
            let session = SftpSession::new(channel.into_stream())
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;

            Ok::<_, String>(Self { handle, session })
        };

        match tokio::time::timeout_at(deadline, setup).await {
            Ok(result) => result,
            Err(_) => Err("Connection timed out while contacting the server.".to_string()),
        }
    }

    async fn close(self) {
        let _ = self.session.close().await;
        let _ = self
            .handle
            .disconnect(russh::Disconnect::ByApplication, "", "en")
            .await;
    }

    async fn list(&self, remote_path: &str) -> Result<Vec<RemoteEntry>, String> {
        let entries = self
            .session
            .read_dir(remote_path)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        let mut result = Vec::new();
        for entry in entries {
            let name = entry.file_name().to_string();
            if name.is_empty() || name == "." || name == ".." {
                continue;
            }
            let metadata = entry.metadata();
            let kind = match entry.file_type() {
                SftpFileType::Dir => "dir",
                SftpFileType::Symlink => "link",
                _ => "file",
            };
            result.push(RemoteEntry {
                path: join_posix_path(remote_path, &name),
                name,
                kind,
                size: metadata.size.unwrap_or(0),
                modify_time: metadata.mtime.map(|seconds| i64::from(seconds) * 1000),
            });
        }
        Ok(result)
    }

    async fn read(&self, remote_path: &str) -> Result<String, String> {
        let metadata = self
            .session
            .metadata(remote_path)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        if metadata.len() > MAX_FILE_BYTES as u64 {
            return Err("File exceeds the 5 MB limit for editing.".to_string());
        }
        let file = self
            .session
            .open(remote_path)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        let mut limited = file.take((MAX_FILE_BYTES + 1) as u64);
        let mut content = Vec::new();
        limited
            .read_to_end(&mut content)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        if content.len() > MAX_FILE_BYTES {
            return Err("File exceeds the 5 MB limit for editing.".to_string());
        }
        Ok(String::from_utf8_lossy(&content).into_owned())
    }

    async fn write(&self, remote_path: &str, content: &str) -> Result<usize, String> {
        let bytes = content.as_bytes();
        if bytes.len() > MAX_FILE_BYTES {
            return Err("File exceeds the 5 MB limit.".to_string());
        }
        self.session
            .write(remote_path, bytes)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))?;
        Ok(bytes.len())
    }

    async fn mkdir(&self, remote_path: &str) -> Result<(), String> {
        let mut current = String::new();
        for segment in remote_path.split('/').filter(|part| !part.is_empty()) {
            current.push('/');
            current.push_str(segment);
            if let Err(mkdir_err) = self.session.create_dir(current.as_str()).await {
                // The directory may already exist; only ignore when it is a directory.
                match self.session.metadata(current.as_str()).await {
                    Ok(metadata) if metadata.is_dir() => {}
                    _ => return Err(format_remote_error(&mkdir_err.to_string())),
                }
            }
        }
        Ok(())
    }

    async fn rename(&self, from_path: &str, to_path: &str) -> Result<(), String> {
        self.session
            .rename(from_path, to_path)
            .await
            .map_err(|err| format_remote_error(&err.to_string()))
    }

    async fn delete(&self, remote_path: &str, is_dir: bool) -> Result<(), String> {
        if !is_dir {
            return self
                .session
                .remove_file(remote_path)
                .await
                .map_err(|err| format_remote_error(&err.to_string()));
        }

        // Iterative post-order traversal so every child is removed before its directory.
        let mut stack: Vec<(String, bool)> = vec![(remote_path.to_string(), false)];
        while let Some((current, visited)) = stack.pop() {
            if visited {
                self.session
                    .remove_dir(current.as_str())
                    .await
                    .map_err(|err| format_remote_error(&err.to_string()))?;
                continue;
            }
            let entries = self
                .session
                .read_dir(current.as_str())
                .await
                .map_err(|err| format_remote_error(&err.to_string()))?;
            stack.push((current.clone(), true));
            for entry in entries {
                let name = entry.file_name().to_string();
                if name.is_empty() || name == "." || name == ".." {
                    continue;
                }
                let child = join_posix_path(&current, &name);
                if entry.file_type() == SftpFileType::Dir {
                    stack.push((child, false));
                } else {
                    self.session
                        .remove_file(child.as_str())
                        .await
                        .map_err(|err| format_remote_error(&err.to_string()))?;
                }
            }
        }
        Ok(())
    }
}

#[tauri::command]
pub fn ftp_health() -> HealthResponse {
    HealthResponse {
        ok: true,
        protocols: ["sftp", "ftps", "ftp"],
        mode: "desktop",
    }
}

#[tauri::command]
pub async fn ftp_list(
    connection: ConnectionParams,
    path: Option<String>,
) -> Result<ListResponse, String> {
    let conn = Connection::parse(connection)?;
    let remote_path = validate_remote_path(path.as_deref(), "/")?;
    let mut entries = match conn.protocol {
        Protocol::Sftp => {
            let client = SftpClient::connect(&conn).await?;
            let result = with_timeout(client.list(&remote_path)).await;
            client.close().await;
            result?
        }
        _ => {
            let mut client = FtpClient::connect(&conn).await?;
            with_timeout(client.list(&remote_path)).await?
        }
    };
    sort_entries(&mut entries);
    Ok(ListResponse {
        path: remote_path,
        entries,
    })
}

#[tauri::command]
pub async fn ftp_read(
    connection: ConnectionParams,
    path: Option<String>,
) -> Result<ReadResponse, String> {
    let conn = Connection::parse(connection)?;
    let remote_path = validate_remote_path(path.as_deref(), "/")?;
    let content = match conn.protocol {
        Protocol::Sftp => {
            let client = SftpClient::connect(&conn).await?;
            let result = with_timeout(client.read(&remote_path)).await;
            client.close().await;
            result?
        }
        _ => {
            let mut client = FtpClient::connect(&conn).await?;
            with_timeout(client.read(&remote_path)).await?
        }
    };
    Ok(ReadResponse {
        path: remote_path,
        content,
    })
}

#[tauri::command]
pub async fn ftp_write(
    connection: ConnectionParams,
    path: Option<String>,
    content: Option<String>,
) -> Result<WriteResponse, String> {
    let conn = Connection::parse(connection)?;
    let remote_path = validate_remote_path(path.as_deref(), "/")?;
    let content = content.unwrap_or_default();
    if content.len() > MAX_FILE_BYTES {
        return Err("File exceeds the 5 MB limit.".to_string());
    }
    let size = match conn.protocol {
        Protocol::Sftp => {
            let client = SftpClient::connect(&conn).await?;
            let result = with_timeout(client.write(&remote_path, &content)).await;
            client.close().await;
            result?
        }
        _ => {
            let mut client = FtpClient::connect(&conn).await?;
            with_timeout(client.write(&remote_path, &content)).await?
        }
    };
    Ok(WriteResponse {
        ok: true,
        path: remote_path,
        size,
    })
}

#[tauri::command]
pub async fn ftp_mkdir(
    connection: ConnectionParams,
    path: Option<String>,
) -> Result<OkPathResponse, String> {
    let conn = Connection::parse(connection)?;
    let remote_path = validate_remote_path(path.as_deref(), "/")?;
    match conn.protocol {
        Protocol::Sftp => {
            let client = SftpClient::connect(&conn).await?;
            let result = with_timeout(client.mkdir(&remote_path)).await;
            client.close().await;
            result?;
        }
        _ => {
            let mut client = FtpClient::connect(&conn).await?;
            with_timeout(client.mkdir(&remote_path)).await?;
        }
    }
    Ok(OkPathResponse {
        ok: true,
        path: remote_path,
    })
}

#[tauri::command]
pub async fn ftp_rename(
    connection: ConnectionParams,
    from_path: Option<String>,
    to_path: Option<String>,
) -> Result<OkPathResponse, String> {
    let conn = Connection::parse(connection)?;
    let from_path = validate_remote_path(from_path.as_deref(), "/")?;
    let to_path = validate_remote_path(to_path.as_deref(), "/")?;
    match conn.protocol {
        Protocol::Sftp => {
            let client = SftpClient::connect(&conn).await?;
            let result = with_timeout(client.rename(&from_path, &to_path)).await;
            client.close().await;
            result?;
        }
        _ => {
            let mut client = FtpClient::connect(&conn).await?;
            with_timeout(client.rename(&from_path, &to_path)).await?;
        }
    }
    Ok(OkPathResponse {
        ok: true,
        path: to_path,
    })
}

#[tauri::command]
pub async fn ftp_delete(
    connection: ConnectionParams,
    path: Option<String>,
    is_dir: Option<bool>,
) -> Result<OkResponse, String> {
    let conn = Connection::parse(connection)?;
    let remote_path = validate_remote_path(path.as_deref(), "/")?;
    ensure_not_root(&remote_path)?;
    let is_dir = is_dir.unwrap_or(false);
    match conn.protocol {
        Protocol::Sftp => {
            let client = SftpClient::connect(&conn).await?;
            let result = with_timeout(client.delete(&remote_path, is_dir)).await;
            client.close().await;
            result?;
        }
        _ => {
            let mut client = FtpClient::connect(&conn).await?;
            with_timeout(client.delete(&remote_path, is_dir)).await?;
        }
    }
    Ok(OkResponse { ok: true })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_remote_paths_like_posix() {
        assert_eq!(normalize_posix_path("/a/"), "/a/");
        assert_eq!(normalize_posix_path("/a/."), "/a");
        assert_eq!(normalize_posix_path("/a/.."), "/");
        assert_eq!(normalize_posix_path("/a/b/.."), "/a");
        assert_eq!(normalize_posix_path("/a/../"), "/");
        assert_eq!(normalize_posix_path("/../x"), "/x");
        assert_eq!(normalize_posix_path("/a//b/"), "/a/b/");
    }

    #[test]
    fn rejects_blocked_addresses() {
        assert!(is_blocked_ip("127.0.0.1".parse().unwrap()));
        assert!(is_blocked_ip("169.254.169.254".parse().unwrap()));
        assert!(is_blocked_ip("224.0.0.1".parse().unwrap()));
        assert!(is_blocked_ip("::1".parse().unwrap()));
        assert!(is_blocked_ip("::ffff:127.0.0.1".parse().unwrap()));
        assert!(is_blocked_ip("fe80::1".parse().unwrap()));
        assert!(!is_blocked_ip("192.168.1.10".parse().unwrap()));
        assert!(!is_blocked_ip("10.0.0.5".parse().unwrap()));
        assert!(!is_blocked_ip("203.0.113.5".parse().unwrap()));
    }

    #[test]
    fn validates_remote_path_limits() {
        assert!(validate_remote_path(Some("/ok"), "/").is_ok());
        assert!(validate_remote_path(Some("/bad\0path"), "/").is_err());
        assert!(
            validate_remote_path(Some(&format!("/{}", "a".repeat(PATH_MAX_LEN))), "/").is_err()
        );
        assert_eq!(validate_remote_path(None, "/").unwrap(), "/");
    }
}
