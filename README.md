# PandaMusic

A lightweight YouTube Music desktop client built with **Rust** and **Tauri 2**.
It uses the operating system's own webview instead of bundling a browser.

> Status: **v0.1.0** — the YouTube Music web interface is mirrored into `ui/` and loaded
> locally; changes are made on top of that page.

## How it works

- `ui/ytm.html` is the real `music.youtube.com` document, downloaded and rewritten so its
  scripts, styles and images point at local files under `ui/`.
- The Tauri window loads that file with `WebviewUrl::App`; there is no second webview and
  no remote page loaded at start.
- Analytics tags were removed from the copy; its own API calls still target YouTube when
  the page needs data.
- The page is Google's client code, so it needs a signed-in YouTube session for the full
  library and it is not relicensed by this project's AGPL license.

## Requirements

- Rust stable (1.77+)
- Tauri 2 system prerequisites: <https://tauri.app/start/prerequisites/>
  - **Linux:** `webkit2gtk-4.1`, GTK 3, libsoup 3, GStreamer codecs (`opus`, `vorbis`, `aac`)
  - **Windows:** WebView2 runtime (preinstalled on Windows 10/11)
  - **macOS:** WKWebView (part of the OS)

The app has no IPC commands and no extra Tauri plugins: the webview loads a local page and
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
    src/main.rs         creates the window and loads ui/ytm.html
    tauri.conf.json     app/bundle config
    capabilities/       core permissions (nothing else is exposed)
  ui/ytm.html           downloaded YouTube Music document (rewritten to local assets)
  ui/s/, ui/img/        its mirrored scripts, styles and images
  LICENSE               AGPL-3.0
  README.md
```

## Notes and risks

- Unofficial client. Not affiliated with Google/YouTube. Playback is subject to YouTube's
  terms of service and to the codecs available in the OS webview.
- Google sign-in can reject embedded webviews on some platforms. Windows (WebView2) is the
  safest; Linux (WebKitGTK) must be tested before relying on account features.
- `ui/ytm.html`, `ui/s/` and `ui/img/` contain Google's client code copied from the public
  page. Keep the project private or expect a takedown; the AGPL license applies only to
  our own Rust/shell code.

## License

AGPL-3.0-only. See [LICENSE](LICENSE).
