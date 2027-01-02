import { FtpCredentials, FtpEntry, FtpProfile } from '../types/editor';
import { isTauriRuntime } from './tauriRuntime';

const PROFILES_KEY = 'notepadlx_ftp_profiles_v1';

/**
 * Salva apenas os metadados dos perfis (host, porta, usuário, pasta inicial).
 * Senhas e chaves privadas SSH NUNCA são gravadas no localStorage.
 */
export function loadFtpProfiles(): FtpProfile[] {
  try {
    const raw = localStorage.getItem(PROFILES_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

export function saveFtpProfiles(profiles: FtpProfile[]) {
  try {
    const sanitized = profiles.map(({ id, name, protocol, host, port, username, initialPath }) => ({
      id,
      name,
      protocol,
      host,
      port,
      username,
      initialPath,
    }));
    localStorage.setItem(PROFILES_KEY, JSON.stringify(sanitized));
  } catch {
    // Ignore storage quota errors
  }
}

function buildPayload(profile: FtpProfile, creds: FtpCredentials, extra: Record<string, unknown>) {
  return {
    protocol: profile.protocol,
    host: profile.host,
    port: profile.port,
    username: profile.username,
    password: creds.password,
    privateKey: creds.privateKey || undefined,
    ...extra,
  };
}

async function invokeNative<T>(command: string, args: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core');
  try {
    return await invoke<T>(command, args);
  } catch (err) {
    if (err instanceof Error) throw err;
    throw new Error(typeof err === 'string' ? err : String(err));
  }
}

async function postJson<T>(url: string, body: Record<string, unknown>): Promise<T> {
  const res = await fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    credentials: 'same-origin',
    body: JSON.stringify(body),
  });
  const text = await res.text();
  let data: Record<string, unknown> = {};
  try {
    data = text ? JSON.parse(text) : {};
  } catch {
    throw new Error(
      'Backend FTP/SFTP indisponível neste ambiente estático. Execute o NotepadLX com "npm run dev" ou "npm start".'
    );
  }
  if (!res.ok) {
    throw new Error(typeof data.error === 'string' ? data.error : `Erro HTTP ${res.status}`);
  }
  return data as T;
}

export interface FtpBackendCheck {
  ok: boolean;
  error?: string;
}

export async function checkFtpBackend(): Promise<FtpBackendCheck> {
  try {
    if (isTauriRuntime()) {
      const data = await invokeNative<{ ok?: boolean }>('ftp_health', {});
      if (!data?.ok) {
        return { ok: false, error: 'Native FTP/SFTP backend returned ok=false.' };
      }
      return { ok: true };
    }
    const res = await fetch('/api/ftp/health', { cache: 'no-store', credentials: 'same-origin' });
    if (!res.ok) {
      const snippet = (await res.text()).trim().slice(0, 200);
      return {
        ok: false,
        error: `HTTP ${res.status}${snippet ? `: ${snippet}` : ''}`,
      };
    }
    let data: { ok?: boolean } | null = null;
    try {
      data = JSON.parse(await res.text());
    } catch {
      return { ok: false, error: 'Resposta inválida do backend FTP/SFTP.' };
    }
    if (!data?.ok) {
      return { ok: false, error: 'Health check do backend FTP/SFTP retornou ok=false.' };
    }
    return { ok: true };
  } catch (err) {
    return { ok: false, error: err instanceof Error ? err.message : String(err) };
  }
}

export async function ftpList(
  profile: FtpProfile,
  creds: FtpCredentials,
  remotePath: string
): Promise<{ path: string; entries: FtpEntry[] }> {
  if (isTauriRuntime()) {
    return invokeNative('ftp_list', {
      connection: buildPayload(profile, creds, {}),
      path: remotePath,
    });
  }
  return postJson('/api/ftp/list', buildPayload(profile, creds, { path: remotePath }));
}

export async function ftpRead(
  profile: FtpProfile,
  creds: FtpCredentials,
  remotePath: string
): Promise<{ path: string; content: string }> {
  if (isTauriRuntime()) {
    return invokeNative('ftp_read', {
      connection: buildPayload(profile, creds, {}),
      path: remotePath,
    });
  }
  return postJson('/api/ftp/read', buildPayload(profile, creds, { path: remotePath }));
}

export async function ftpWrite(
  profile: FtpProfile,
  creds: FtpCredentials,
  remotePath: string,
  content: string
): Promise<{ ok: boolean; path: string; size: number }> {
  if (isTauriRuntime()) {
    return invokeNative('ftp_write', {
      connection: buildPayload(profile, creds, {}),
      path: remotePath,
      content,
    });
  }
  return postJson('/api/ftp/write', buildPayload(profile, creds, { path: remotePath, content }));
}

export async function ftpMkdir(
  profile: FtpProfile,
  creds: FtpCredentials,
  remotePath: string
): Promise<{ ok: boolean; path: string }> {
  if (isTauriRuntime()) {
    return invokeNative('ftp_mkdir', {
      connection: buildPayload(profile, creds, {}),
      path: remotePath,
    });
  }
  return postJson('/api/ftp/mkdir', buildPayload(profile, creds, { path: remotePath }));
}

export async function ftpRename(
  profile: FtpProfile,
  creds: FtpCredentials,
  fromPath: string,
  toPath: string
): Promise<{ ok: boolean; path: string }> {
  if (isTauriRuntime()) {
    return invokeNative('ftp_rename', {
      connection: buildPayload(profile, creds, {}),
      fromPath,
      toPath,
    });
  }
  return postJson('/api/ftp/rename', buildPayload(profile, creds, { fromPath, toPath }));
}

export async function ftpDelete(
  profile: FtpProfile,
  creds: FtpCredentials,
  remotePath: string,
  isDir: boolean
): Promise<{ ok: boolean }> {
  if (isTauriRuntime()) {
    return invokeNative('ftp_delete', {
      connection: buildPayload(profile, creds, {}),
      path: remotePath,
      isDir,
    });
  }
  return postJson('/api/ftp/delete', buildPayload(profile, creds, { path: remotePath, isDir }));
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function parentPosixPath(p: string): string {
  if (!p || p === '/') return '/';
  const cleaned = p.endsWith('/') ? p.slice(0, -1) : p;
  const idx = cleaned.lastIndexOf('/');
  return idx <= 0 ? '/' : cleaned.slice(0, idx);
}

export function joinPosixPath(dir: string, name: string): string {
  const base = dir === '/' ? '' : dir.replace(/\/+$/, '');
  return `${base}/${name.replace(/^\/+/, '')}`;
}
