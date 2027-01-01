# Tauri application icons for NotepadLX

The generated PNG/ICNS/ICO files in this directory are produced from the existing project icon
(`packaging/deb/notepadlx.svg`) and are not committed:

```bash
npx tauri icon packaging/deb/notepadlx.svg --fit contain
```

`npm run build:macos` and `.github/workflows/release-macos.yml` run this command before
`tauri build`, writing `32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.icns`, `icon.ico`
and the other standard Tauri icon sizes referenced in `tauri.conf.json`.
