// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use serde_json::{json, Value};
use tauri::{WebviewUrl, WebviewWindowBuilder};

const BASE: &str = "https://music.youtube.com";
const UA: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/133.0.0.0 Safari/537.36";

#[derive(Clone, Copy)]
struct ClientSpec {
    name: &'static str,
    version: &'static str,
}

const SEARCH_CLIENT: ClientSpec = ClientSpec {
    name: "WEB_REMIX",
    version: "1.20261208.11.00",
};
// Client order matters: the first one that returns an audio stream wins.
const PLAY_CLIENTS: [ClientSpec; 5] = [
    ClientSpec {
        name: "IOS",
        version: "20.10.4",
    },
    ClientSpec {
        name: "TVHTML5",
        version: "7.20250205.16.00",
    },
    ClientSpec {
        name: "ANDROID_VR",
        version: "1.62.27",
    },
    ClientSpec {
        name: "WEB_EMBEDDED",
        version: "1.0.0",
    },
    ClientSpec {
        name: "MWEB",
        version: "2.20329.10",
    },
];

#[derive(Serialize)]
struct Video {
    id: String,
}

#[derive(Serialize)]
struct PlayResult {
    url: String,
    video_id: String,
    title: String,
    artist: String,
}

// ---- InnerTube protocol ----

async fn innertube_post(endpoint: &str, client: ClientSpec, extra: Value) -> Result<Value, String> {
    let mut body = json!({
        "context": {
            "client": {
                "clientName": client.name,
                "clientVersion": client.version,
                "hl": "tr",
                "gl": "TR"
            }
        }
    });
    if let (Some(obj), Some(map)) = (body.as_object_mut(), extra.as_object()) {
        for (k, v) in map {
            obj.insert(k.clone(), v.clone());
        }
    }
    let url = format!("{BASE}/youtubei/v1/{endpoint}?prettyPrint=false");
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = http
        .post(&url)
        .header("Content-Type", "application/json")
        .header("User-Agent", UA)
        .header("Origin", BASE)
        .header("X-Origin", BASE)
        .header("X-YouTube-Client-Name", client.name)
        .header("X-YouTube-Client-Version", client.version)
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json::<Value>()
        .await
        .map_err(|e| e.to_string())?;
    Ok(resp)
}

fn collect_video_ids(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(map) => {
            if let Some(Value::String(id)) = map.get("videoId") {
                if id.len() == 11
                    && id
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                    && !out.contains(id)
                {
                    out.push(id.clone());
                }
            }
            for (_, val) in map {
                collect_video_ids(val, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_video_ids(item, out);
            }
        }
        _ => {}
    }
}

fn find_audio_url(v: &Value) -> Option<String> {
    let streaming = v.pointer("/streamingData")?;
    let formats = streaming.get("adaptiveFormats")?.as_array()?;
    for f in formats {
        let mime = match f.get("mimeType").and_then(|m| m.as_str()) {
            Some(m) => m,
            None => continue,
        };
        if !mime.contains("audio/") {
            continue;
        }
        if let Some(Value::String(url)) = f.get("url") {
            return Some(url.clone());
        }
    }
    None
}

fn video_details(v: &Value) -> (String, String) {
    let vd = v.pointer("/videoDetails").cloned().unwrap_or(Value::Null);
    let title = vd
        .get("title")
        .and_then(|t| t.as_str())
        .unwrap_or("Bilinmeyen")
        .to_string();
    let artist = match vd.get("author") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|a| a.get("simpleText").and_then(|s| s.as_str()))
            .collect::<Vec<_>>()
            .join(", ")
            .trim()
            .to_string(),
        _ => "Bilinmeyen".to_string(),
    };
    (title, artist)
}

// ---- Commands ----

#[tauri::command]
async fn pm_search(query: String) -> Result<Vec<Video>, String> {
    let extra = json!({ "query": query });
    let resp = innertube_post("search", SEARCH_CLIENT, extra)
        .await
        .map_err(|e| format!("Arama hatası: {e}"))?;
    let mut ids: Vec<String> = Vec::new();
    collect_video_ids(&resp, &mut ids);
    Ok(ids.into_iter().map(|id| Video { id }).collect())
}

#[tauri::command]
async fn pm_play(video_id: String) -> Result<PlayResult, String> {
    for client in PLAY_CLIENTS {
        let extra = json!({
            "videoId": video_id,
            "contentCheckOk": true,
            "racyCheckOk": true
        });
        let Ok(resp) = innertube_post("player", client, extra).await else {
            continue;
        };
        if let Some(url) = find_audio_url(&resp) {
            let (title, artist) = video_details(&resp);
            return Ok(PlayResult {
                url,
                video_id: video_id.clone(),
                title,
                artist,
            });
        }
    }
    Err("Bu video için oynatılabilir ses bulunamadı.".to_string())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("PandaMusic")
                .inner_size(1280.0, 800.0)
                .min_inner_size(880.0, 620.0)
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![pm_search, pm_play])
        .run(tauri::generate_context!())
        .expect("error while running PandaMusic");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        let path = format!("{}/tests/fixtures/{}", env!("CARGO_MANIFEST_DIR"), name);
        std::fs::read_to_string(&path).expect("fixture okunamadı")
    }

    #[test]
    fn search_fixture_yields_video_ids() {
        let v: Value = serde_json::from_str(&fixture("search-tarkan.json")).unwrap();
        let mut ids: Vec<String> = Vec::new();
        collect_video_ids(&v, &mut ids);
        assert!(ids.contains(&"953xYlybN_g".to_string()));
        assert!(!ids.is_empty());
    }

    #[test]
    fn player_fixture_yields_audio_url() {
        let v: Value = serde_json::from_str(&fixture("player-ios.json")).unwrap();
        let url = find_audio_url(&v).expect("audio url yok");
        assert!(url.starts_with("https://"));
        assert!(url.contains("itag=140") || url.contains("itag=139"));
    }

    #[test]
    fn video_details_from_fixture() {
        let v: Value = serde_json::from_str(&fixture("player-ios.json")).unwrap();
        let (title, artist) = video_details(&v);
        assert_eq!(title, "Kadehinde Zehir Olsa");
        assert_eq!(artist, "Tarkan - Topic");
    }
}
