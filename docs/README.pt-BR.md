# NotepadLX

**Versão `1.3.0`** · [English](../README.md) · [Changelog](./CHANGELOG.md)

Editor de código e texto leve inspirado no **Notepad++**, desenvolvido para **Linux** (com pacote `.deb` pronto para Debian, Ubuntu, Linux Mint, Pop!_OS e derivadas) e uso direto no navegador.

<p align="center">
  <img src="./notepadLX.png" alt="Captura de tela do NotepadLX" width="900">
</p>

---

## Recursos

- **Múltiplas abas persistentes e vista dividida (`Ctrl+\`)** — trabalhe em vários arquivos ao mesmo tempo ou lado a lado, com suporte a arrastar e soltar.
- **Destaque de sintaxe para 18 linguagens** — Texto simples, Bash/Shell, JavaScript, TypeScript, Python, C/C++, Rust, Go, PHP, HTML, CSS, JSON, YAML, XML/SVG, SQL, Markdown, INI/Conf/.env e Dockerfile (com detecção automática por extensão, nome do arquivo ou cabeçalho/shebang).
- **Interface multilíngue (i18n — 7 idiomas)** — alterne facilmente entre **Português (BR)**, **English**, **Español**, **Italiano**, **Deutsch**, **Français** e **Русский** pelo ícone de globo no canto superior direito ou em **Visualizar → Idioma da interface**.
- **Autocompletar inteligente (`Ctrl+Espaço`)** — combina sugestões nativas (CSS, HTML, JS/TS, SQL, etc.) com snippets personalizados, podendo ser ativado/desativado em **Visualizar → Autocompletar**.
- **Cliente FTP / FTPS / SFTP integrado (estilo NppFTP)** — navegue, crie, renomeie, exclua, abra e salve arquivos remotos direto com `Ctrl+S` (senhas e chaves SSH ficam **apenas em memória**, nunca salvas em disco ou `localStorage`).
- **Localizar e substituir avançado** — suporte a expressões regulares (`.*`), diferenciar maiúsculas/minúsculas, palavra inteira, marcação de linhas e busca em todas as abas abertas (`Ctrl+Shift+F`).
- **Comparação lado a lado (Diff)** — compare duas abas rapidamente, inverta os painéis e navegue entre diferenças.
- **Ferramentas de produtividade** — Lista de Funções, Marcadores (`Ctrl+F2` / `F2`), Mapa do Documento, Macros, conversão de fim de linha (`LF` / `CRLF` / `CR`), transformações de texto, formatar/minificar JSON, Base64, URL encode/decode, gerador SHA-256/UUID v4 e exportação para HTML.
- **5 temas inclusos** — Adwaita Escuro (Linux), Clássico Claro (N++), Obsidian / Monokai, Nord e Solarized Claro.
- **Barra lateral compacta** — ícones sempre visíveis à esquerda; clique para abrir ou recolher apenas o painel de conteúdo.

## Instalação

### Linux (`.deb`)

Baixe a versão mais recente na aba **[Releases](https://github.com/Bananabyte/NotepadLX/releases)** do repositório (ou pelo menu **Ajuda → Baixar pacote .deb (Linux)** no app) e instale com:

```bash
sudo apt install ./notepadlx_1.3.0_all.deb
```

Se estiver instalando ou atualizando como `root`, informe o caminho completo do arquivo:

```bash
apt install /home/SEU_USUARIO/Downloads/notepadlx_1.3.0_all.deb
```

**Requisitos do pacote:** `nodejs (>= 18)`, `python3 (>= 3.8)` e `xdg-utils` (instalados automaticamente pelo `apt`).

Para abrir um arquivo direto pelo terminal:

```bash
notepadlx caminho/do/arquivo.txt
```

### macOS (`.dmg`)

Baixe o `.dmg` mais recente do macOS (`NotepadLX_<versão>_aarch64.dmg`) na aba **[Releases](https://github.com/Bananabyte/NotepadLX/releases)**, abra o arquivo e arraste `NotepadLX.app` para `Applications`. O app desktop é construído com **Tauri v2** (barra de menus nativa do macOS, integração com janela e Dock) e roda em macOS 12 ou mais recente. Não é necessário Node.js nem Python externos: FTP/FTPS/SFTP é implementado nativamente em Rust dentro do app.

**Compilar localmente no macOS** (requer Node.js 22, Rust stable e Xcode Command Line Tools):

```bash
npm install --legacy-peer-deps
npm run build:macos
```

O comando gera os ícones do Tauri a partir de `packaging/deb/notepadlx.svg` e executa `tauri build --bundles dmg`. FTP/FTPS/SFTP é implementado nativamente em Rust dentro do app, sem binário auxiliar externo. O disco `.dmg` é gerado em `src-tauri/target/release/bundle/dmg/` (o build de release mira Apple Silicon arm64 e produz `NotepadLX_<versão>_aarch64.dmg`, por exemplo `NotepadLX_1.3.0_aarch64.dmg`).

Os builds são assinados ad-hoc (sem notarização da Apple), então o Gatekeeper pode bloquear a primeira execução; limpe o atributo de quarentena:

```bash
xattr -cr /Applications/NotepadLX.app
```

## Atualização

### Linux

O NotepadLX é distribuído como pacote `.deb` autônomo (não há repositório APT oficial). Para atualizar, baixe o `.deb` mais novo e rode `apt install` diretamente sobre a instalação existente, sem precisar desinstalar antes:

```bash
sudo apt install ~/Downloads/notepadlx_1.3.0_all.deb
```

*(Se estiver rodando como `root`, troque `~` por `/home/SEU_USUARIO`.)* Feche e reabra o NotepadLX depois para carregar a nova versão.

### macOS

1. Feche o NotepadLX com **`Cmd+Q`**.
2. Baixe o `.dmg` mais recente (`NotepadLX_<versão>_aarch64.dmg`) na aba **[Releases](https://github.com/Bananabyte/NotepadLX/releases)**.
3. Abra o `.dmg` e arraste `NotepadLX.app` para `Applications`; escolha **Replace** (Substituir) quando solicitado. Abas abertas, configurações e recentes locais são preservados.
4. Em builds ad-hoc, limpe o atributo de quarentena novamente:

   ```bash
   xattr -cr /Applications/NotepadLX.app
   ```

5. Reabra o NotepadLX.

## Desenvolvimento local

```bash
# Instalar dependências
npm install --legacy-peer-deps

# Iniciar em modo desenvolvimento (frontend + servidor FTP/SFTP)
npm run dev

# Verificar tipos (TypeScript)
npm run lint

# Compilar a aplicação web (dist/)
npm run build

# Gerar pacote Debian (.deb)
npm run build:deb
```

### Variáveis de ambiente

Veja `.env.example`. Para permitir conexões FTP/FTPS/SFTP com servidores da sua rede local (`192.168.x.x`, `10.x.x.x`, etc.), defina:

```env
ALLOW_PRIVATE_FTP_HOSTS="true"
```

*(No pacote `.deb` instalado localmente, essa opção já vem ativada por padrão.)*

## Publicação automática (GitHub Actions)

O workflow `.github/workflows/release-deb.yml` compila o projeto e publica o `.deb` na aba **Releases**:

1. Acesse a aba **Actions** do repositório.
2. Selecione **Build e Publicar Release (.deb)** no menu lateral esquerdo.
3. Clique em **Run workflow** e confirme a tag (ex.: `v1.3.0`).

Também dispara automaticamente ao enviar uma tag iniciada por `v` (ex.: `v1.3.0`).

O workflow `.github/workflows/release-macos.yml` compila o app Tauri nativamente para Apple Silicon (`arm64`) em `xcode-27`, envia o `.dmg` como artefato e o publica em releases com tag (workflow **Build and Publish macOS Release (.dmg)**; o nome do `.dmg` usa a versão de `src-tauri/tauri.conf.json`). Também pode ser disparado manualmente em **Actions** ou pelo envio de uma tag `v*`.

## Licença

Este projeto é distribuído sob a licença **Apache-2.0**.
