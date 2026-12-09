// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External("https://music.youtube.com".parse()?),
            )
            .title("PandaMusic")
            .inner_size(1280.0, 800.0)
            .min_inner_size(900.0, 600.0)
            .on_navigation(move |url| {
                if stays_in_app(url) {
                    return true;
                }
                let _ = handle.opener().open_url(url.as_str(), None::<&str>);
                false
            })
            .build()?;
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
