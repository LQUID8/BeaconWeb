mod autostart;
mod linux_webkit;
mod tray;

use std::fs;
use std::path::{Path, PathBuf};

use tauri::webview::{DownloadEvent, NewWindowResponse};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_opener::OpenerExt;
use url::Url;

pub const WHATSAPP_URL: &str = "https://web.whatsapp.com";

const CHROME_LINUX_UA: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36";

/// Returns true if the URL should stay inside the BeaconWeb webview.
pub fn is_allowed_whatsapp_url(url: &Url) -> bool {
    match url.scheme() {
        "blob" | "data" | "about" => true,
        "http" | "https" => url
            .host_str()
            .map(|host| {
                let h = host.to_ascii_lowercase();
                h == "whatsapp.com"
                    || h.ends_with(".whatsapp.com")
                    || h == "whatsapp.net"
                    || h.ends_with(".whatsapp.net")
            })
            .unwrap_or(false),
        _ => false,
    }
}

/// Resolves a non-colliding destination path inside the user's Downloads directory.
pub fn resolve_download_path(downloads_dir: &Path, suggested: &Path) -> PathBuf {
    let raw_name = suggested
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or("download");

    let candidate = downloads_dir.join(raw_name);
    if !candidate.exists() {
        return candidate;
    }

    let stem = Path::new(raw_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let ext = Path::new(raw_name).extension().and_then(|e| e.to_str());

    for index in 1..10_000u32 {
        let filename = match ext {
            Some(e) => format!("{stem} ({index}).{e}"),
            None => format!("{stem} ({index})"),
        };
        let next = downloads_dir.join(filename);
        if !next.exists() {
            return next;
        }
    }

    candidate
}

#[tauri::command]
fn update_unread_count(app: AppHandle, count: u32) {
    tray::update_tray_unread(&app, count);
}

#[tauri::command]
fn get_app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
fn open_external_url(app: AppHandle, url: String) -> Result<(), String> {
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|e| format!("Failed to open external URL: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main_window(app);
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            update_unread_count,
            get_app_version,
            open_external_url
        ])
        .setup(|app| {
            // Ensure persistent local data directory exists so WebKitGTK retains
            // cookies, LocalStorage, and IndexedDB across restarts and reboots.
            let data_dir = app.path().app_local_data_dir()?;
            fs::create_dir_all(&data_dir)?;

            let nav_app = app.handle().clone();
            let new_win_app = app.handle().clone();
            let dl_app = app.handle().clone();

            let main_window = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(WHATSAPP_URL.parse()?),
            )
            .title("BeaconWeb")
            .inner_size(1150.0, 780.0)
            .min_inner_size(800.0, 600.0)
            .data_directory(data_dir)
            .user_agent(CHROME_LINUX_UA)
            .initialization_script(include_str!("init_script.js"))
            .on_navigation(move |url| {
                if is_allowed_whatsapp_url(url) {
                    true
                } else {
                    if matches!(url.scheme(), "http" | "https" | "mailto") {
                        let _ = nav_app.opener().open_url(url.as_str(), None::<&str>);
                    }
                    false
                }
            })
            .on_new_window(move |url, _features| {
                if is_allowed_whatsapp_url(&url) {
                    NewWindowResponse::Allow
                } else {
                    if matches!(url.scheme(), "http" | "https" | "mailto") {
                        let _ = new_win_app.opener().open_url(url.as_str(), None::<&str>);
                    }
                    NewWindowResponse::Deny
                }
            })
            .on_download(move |_webview, event| {
                if let DownloadEvent::Requested { destination, .. } = event {
                    let downloads_dir = dl_app
                        .path()
                        .download_dir()
                        .ok()
                        .or_else(dirs::download_dir)
                        .or_else(|| dirs::home_dir().map(|h| h.join("Downloads")));

                    if let Some(dir) = downloads_dir {
                        let _ = fs::create_dir_all(&dir);
                        *destination = resolve_download_path(&dir, destination);
                    }
                }
                true
            })
            .build()?;

            // Configure Linux WebKitGTK permissions, spellcheck, and crash recovery.
            linux_webkit::configure_webview(&main_window);

            // Set up Linux system tray icon and menu.
            tray::setup_tray(app.handle())?;

            Ok(())
        })
        .on_window_event(|window, event| {
            // Hide the main window to the system tray on close instead of exiting;
            // allow the About dialog to close normally.
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running BeaconWeb");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_whatsapp_domains_and_blocks_external() {
        assert!(is_allowed_whatsapp_url(&Url::parse("https://web.whatsapp.com").unwrap()));
        assert!(is_allowed_whatsapp_url(&Url::parse("https://whatsapp.com/download").unwrap()));
        assert!(is_allowed_whatsapp_url(&Url::parse("https://mmg.whatsapp.net/file").unwrap()));
        assert!(is_allowed_whatsapp_url(&Url::parse("blob:https://web.whatsapp.com/123").unwrap()));
        assert!(!is_allowed_whatsapp_url(&Url::parse("https://github.com/LQUID8").unwrap()));
        assert!(!is_allowed_whatsapp_url(&Url::parse("https://notwhatsapp.com").unwrap()));
    }

    #[test]
    fn resolves_download_path_in_downloads_dir() {
        let dir = PathBuf::from("/tmp/beaconweb-test-downloads-nonexistent");
        let resolved = resolve_download_path(&dir, Path::new("report.pdf"));
        assert_eq!(resolved, dir.join("report.pdf"));
    }
}
