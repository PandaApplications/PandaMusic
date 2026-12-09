# PandaMusic

A lightweight, cross-platform YouTube Music desktop client built with **Rust** and **Tauri 2**.
It uses the operating system's own webview instead of bundling a browser, so it needs no
Electron, Node.js, `yt-dlp`, `mpv`, or `ffmpeg`.

> Status: **v0.1.0** — local sidebar shell with an embedded, live YouTube Music page.

## How it works

```
┌───────────────┬──────────────────────────────────────────────┐
│  ▶ YouTube    │                                              │
│    Music      │       music.youtube.com (child webview)      │
│               │                                              │
│  PandaMusic   │                                              │
└───────────────┴──────────────────────────────────────────────┘
```

- The native window loads a local shell (`ui/index.html`): a 220 px sidebar with the
  YouTube Music tab.
- A Tauri child webview loads `https://music.youtube.com` in the content area.
- The sidebar tab calls a small Rust command that returns the embedded page to its home.
- External links open in the system browser through `tauri-plugin-opener`.

The website is **not copied into this repository**. A static mirror cannot play: YouTube
Music needs its authenticated API/player, sends `X-Frame-Options: SAMEORIGIN`, and its
JS/CSS is Google's copyrighted work. The child webview gives the same instant playback
with no extra tools and no bundled copy.

## Requirements

- Rust stable (1.77+)
- Tauri 2 system prerequisites: <https://tauri.app/start/prerequisites/>
  - **Linux:** `webkit2gtk-4.1`, GTK 3, libsoup 3, GStreamer codecs (`opus`, `vorbis`, `aac`)
  - **Windows:** WebView2 runtime (preinstalled on Windows 10/11)
  - **macOS:** WKWebView (part of the OS)

`tauri` is built with the `unstable` feature because `Window::add_child` (multiple webviews
in one window) is still gated in Tauri 2.

## Run / build

```bash
cd code
cargo tauri dev
cargo tauri build
```

No `npm install` step: the shell is static HTML and the site is loaded live.

## Layout

```
code/
  src-tauri/            Rust backend (Tauri)
    src/main.rs         sidebar window, child webview, navigation policy, ytm_home
    tauri.conf.json     app/bundle config (withGlobalTauri)
    capabilities/       IPC permissions (least privilege)
  ui/index.html         local shell: sidebar + YouTube Music tab
  LICENSE               AGPL-3.0
  README.md
memory-bank/            research, architecture, decisions, progress
```

## Notes and risks

- Unofficial client. Not affiliated with Google/YouTube. Playback is subject to YouTube's
  terms of service and to the codecs available in the OS webview.
- Google sign-in can reject embedded webviews on some platforms. Windows (WebView2) is the
  safest; Linux (WebKitGTK) must be tested before relying on account features.
- Multiple webviews per window are an unstable Tauri API; Linux/Wayland layout should be
  smoke-tested after Tauri upgrades.

## License

AGPL-3.0-only. See [LICENSE](LICENSE).
