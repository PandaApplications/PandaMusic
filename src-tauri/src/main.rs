// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    webview::WebviewBuilder, LogicalPosition, LogicalSize, Manager, WebviewUrl,
    WebviewWindowBuilder, Window, WindowEvent,
};
use tauri_plugin_opener::OpenerExt;

const SIDEBAR_WIDTH: f64 = 220.0;
const YTM_URL: &str = "https://music.youtube.com";

/// Keep YouTube/Google pages inside the app; send every other link to the system browser.
fn stays_in_app(url: &tauri::Url) -> bool {
    match url.scheme() {
        "about" => true,
        "https" => url.host_str().is_some_and(|host| {
            host == "music.youtube.com"
                || host.ends_with(".youtube.com")
                || host.ends_with(".google.com")
                || host.ends_with(".googleusercontent.com")
        }),
        _ => false,
    }
}

/// Keep the YouTube Music webview inside the content area next to the local sidebar.
fn layout_content(window: &Window, content: &tauri::Webview) -> tauri::Result<()> {
    let scale = window.scale_factor()?;
    let size = window.inner_size()?.to_logical::<f64>(scale);
    content.set_position(LogicalPosition::new(SIDEBAR_WIDTH, 0.0))?;
    content.set_size(LogicalSize::new(
        (size.width - SIDEBAR_WIDTH).max(0.0),
        size.height,
    ))?;
    Ok(())
}

/// Sidebar tab: return the embedded site to its home page.
#[tauri::command]
fn ytm_home(app: tauri::AppHandle) -> Result<(), String> {
    let webview = app
        .get_webview("ytmusic")
        .ok_or("ytmusic webview not found")?;
    let url = YTM_URL.parse().map_err(|e| format!("{e}"))?;
    webview.navigate(url).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![ytm_home])
        .setup(|app| {
            // Local app shell: sidebar lives here, the live site is a child webview on the right.
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("PandaMusic")
                .inner_size(1280.0, 800.0)
                .min_inner_size(900.0, 600.0)
                .build()?;

            let window = app.get_window("main").expect("main window exists");
            let handle = app.handle().clone();
            let ytmusic = window.add_child(
                WebviewBuilder::new("ytmusic", WebviewUrl::External(YTM_URL.parse()?))
                    .on_navigation(move |url| {
                        if stays_in_app(url) {
                            return true;
                        }
                        let _ = handle.opener().open_url(url.as_str(), None::<&str>);
                        false
                    }),
                LogicalPosition::new(SIDEBAR_WIDTH, 0.0),
                LogicalSize::new(1060.0, 800.0),
            )?;

            layout_content(&window, &ytmusic)?;
            ytmusic.set_focus()?;

            let resize_window = window.clone();
            let resize_content = ytmusic.clone();
            window.on_window_event(move |event| {
                if matches!(
                    event,
                    WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }
                ) {
                    let _ = layout_content(&resize_window, &resize_content);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running PandaMusic");
}

#[cfg(test)]
mod tests {
    use super::stays_in_app;

    fn allowed(url: &str) -> bool {
        stays_in_app(&url.parse().expect("valid test url"))
    }

    #[test]
    fn youtube_and_google_stay_in_app() {
        assert!(allowed("https://music.youtube.com/watch?v=abc"));
        assert!(allowed("https://accounts.google.com/signin"));
        assert!(allowed("about:blank"));
    }

    #[test]
    fn lookalikes_and_other_schemes_leave_the_app() {
        assert!(!allowed("https://evil-youtube.com/"));
        assert!(!allowed("http://music.youtube.com/"));
        assert!(!allowed("mailto:test@example.com"));
    }
}
