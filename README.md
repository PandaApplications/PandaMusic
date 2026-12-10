# PandaMusic

A lightweight YouTube Music desktop client built with **Rust** and **Tauri 2**.
It uses the operating system's own webview instead of bundling a browser.

> Status: **v0.1.0** — interface under rebuild. The mirrored Google page was removed; the
> new UI/playback design is being chosen from research notes in `memory-bank/`.

## How it works

- Rust creates a single Tauri window and loads the local frontend from `ui/`.
- No Electron, no bundled browser, no `yt-dlp`, `mpv` or `ffmpeg`.
- Playback is plain HTML5 `<audio>` in the OS webview (ADR-005).

## Requirements

- Rust stable (1.77+)
- Tauri 2 system prerequisites: <https://tauri.app/start/prerequisites/>
  - **Linux:** `webkit2gtk-4.1`, GTK 3, libsoup 3, GStreamer codecs (`opus`, `vorbis`, `aac`)
  - **Windows:** WebView2 runtime (preinstalled on Windows 10/11)
  - **macOS:** WKWebView (part of the OS)

The frontend calls two Rust commands (`pm_search`, `pm_play`) over the Tauri IPC bridge;
the page owns the UI.

## Run / build

```bash
cd code
cargo tauri dev
cargo tauri build
```

No `npm install` and no frontend build step: `ui/` is served as-is.

## Layout

```
code/
  src-tauri/            Rust backend (Tauri window)
    src/main.rs         creates the window
    tauri.conf.json     app/bundle config
    capabilities/       core permissions (nothing else is exposed)
  ui/                   frontend (under rebuild)
  LICENSE               AGPL-3.0
  README.md
```

## Notes and risks

- Unofficial client. Not affiliated with Google/YouTube. Playback is subject to YouTube's
  terms of service and to the codecs available in the OS webview.
- Google sign-in can reject embedded webviews on some platforms. Windows (WebView2) is the
  safest; Linux (WebKitGTK) must be tested before relying on account features.
- The interface and playback layer are being rebuilt; see `memory-bank/research/ytm-alternatives/`.

## License

AGPL-3.0-only. See [LICENSE](LICENSE).
