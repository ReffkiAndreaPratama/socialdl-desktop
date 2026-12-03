# socialdl-desktop

**Desktop app** (Tauri) wrapping [`socialdl`](https://github.com/ReffkiAndreaPratama/socialdl). Drag/paste URL → download video/photo/mp3. **Does not reimplement** `yt-dlp`.

- Instagram, YouTube, X, Facebook, TikTok.
- **Only content you own / have permission for; respect ToS & copyright.**
- Login platforms need **your** cookies file; pick it in settings. Don't share cookies.
- This is a **skeleton**: structure + wiring; run `cargo tauri dev` after installing Tauri + `socialdl`.

## Prerequisites

```bash
# Rust + cargo (https://rustup.rs)
cargo install tauri-cli@^2       # `cargo tauri`
# socialdl on PATH:
pipx install git+https://github.com/ReffkiAndreaPratama/socialdl  &&  pipx inject socialdl yt-dlp gallery-dl
pip install yt-dlp gallery-dl
# ffmpeg REQUIRED: apt install ffmpeg | brew install ffmpeg | winget install Gyan.FFmpeg
socialdl --doctor
```

## Install (from source)

```bash
cd socialdl-desktop
npm install            # or pnpm/yarn; installs @tauri-apps/cli + api
cargo tauri dev        # development
cargo tauri build      # produce installer
```

Need `package.json` + `@tauri-apps/cli` + `@tauri-apps/api`. See `src-tauri/tauri.conf.json`. `src-tauri/Cargo.toml`.

## How it works

- Frontend `src/` calls `window.__TAURI__.core.invoke('download', {...})`. 
- `src-tauri/src/main.rs` `#[tauri::command] download` spawns `socialdl URL -o OUT ...` (audio/photo/cookies) and returns result JSON. 
- `socialdl` must be on `PATH` (or configure absolute path).

## Commands exposed

- `download(url, output_dir, audio_only, photos_only, cookies, cookies_from_browser, no_playlist)`
- `doctor()` → `socialdl --doctor`
- `info(url)` → `socialdl --info URL`

## Notes

- `socialdl` shells to `yt-dlp`; keep `yt-dlp` current. 
- Photos best-effort (`gallery-dl`). 

## License

MIT.
