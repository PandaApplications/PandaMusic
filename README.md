# PandaMusic

A lightweight, cross-platform YouTube Music desktop client built with **Rust** and **Tauri 2**.
It uses the operating system's own webview instead of bundling a browser, so it needs no
Electron, Node.js, `yt-dlp`, `mpv`, or `ffmpeg`.

> Status: **v0.1.0 scaffold** — opens `music.youtube.com` in a native window and sends
> external links to the system browser. Native desktop integrations and an ad-free
> playback path are on the roadmap.

## Why

The popular YouTube Music desktop clients either ship a whole Chromium (Electron, ~500 MB RAM)
or reimplement playback and depend on external binaries (`yt-dlp`, `libmpv`). PandaMusic aims
for the middle ground: a small Rust binary, the OS webview, and instant playback with no
extra tools to install.

## Requirements

- Rust stable (1.77+)
- Tauri 2 system prerequisites: <https://tauri.app/start/prerequisites/>
  - **Linux:** `webkit2gtk-4.1`, GTK 3, libsoup 3 (plus GStreamer codecs for audio)
  - **Windows:** WebView2 runtime (preinstalled on Windows 10/11)
  - **macOS:** WKWebView (part of the OS)

## Run / build

```bash
cd code
cargo tauri dev
cargo tauri build
```

No `npm install` step: the frontend is a static `ui/index.html`, and the main window
loads YouTube Music directly.

## Layout

```
code/
  src-tauri/            Rust backend (Tauri)
    src/main.rs         window, navigation policy, external links
    tauri.conf.json     app/bundle config
    capabilities/       IPC permissions (least privilege)
  ui/index.html         static fallback page (Tauri asset root)
  LICENSE               AGPL-3.0
  README.md
memory-bank/            research, architecture, decisions, progress
```

## Notes and risks

- Unofficial client. Not affiliated with Google/YouTube. Playback is subject to YouTube's
  terms of service and to the codecs available in the OS webview.
- Google sign-in can reject embedded webviews on some platforms. Windows (WebView2) is the
  safest; Linux (WebKitGTK) must be tested before relying on account features.
- Audio on Linux needs GStreamer codec plugins (`opus`, `vorbis`, `aac`).

## License

AGPL-3.0-only. See [LICENSE](LICENSE).
