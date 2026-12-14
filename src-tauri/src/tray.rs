use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::autostart;

pub const TRAY_ID: &str = "beaconweb-tray";

const MENU_OPEN: &str = "open";
const MENU_RELOAD: &str = "reload";
const MENU_AUTOSTART: &str = "autostart";
const MENU_ABOUT: &str = "about";
const MENU_QUIT: &str = "quit";

/// Shows, unminimizes, and focuses the main BeaconWeb window.
pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Reloads the main WhatsApp Web view.
pub fn reload_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.eval("window.location.reload()");
    }
}

/// Opens or focuses the local About BeaconWeb dialog.
pub fn open_about_window(app: &AppHandle) {
    if let Some(existing) = app.get_webview_window("about") {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return;
    }

    let _ = WebviewWindowBuilder::new(app, "about", WebviewUrl::App("about.html".into()))
        .title("About BeaconWeb")
        .inner_size(440.0, 490.0)
        .min_inner_size(400.0, 440.0)
        .resizable(false)
        .center()
        .build();
}

/// Updates the system tray tooltip and main window title with the unread message count.
pub fn update_tray_unread(app: &AppHandle, count: u32) {
    let tooltip = match count {
        0 => "BeaconWeb".to_string(),
        1 => "BeaconWeb — 1 unread message".to_string(),
        n => format!("BeaconWeb — {n} unread messages"),
    };

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(tooltip));
    }

    if let Some(window) = app.get_webview_window("main") {
        let title = if count > 0 {
            format!("({count}) BeaconWeb")
        } else {
            "BeaconWeb".to_string()
        };
        let _ = window.set_title(&title);
    }
}

/// Initializes the Linux system tray icon and context menu.
pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, MENU_OPEN, "Open BeaconWeb", true, None::<&str>)?;
    let reload_item = MenuItem::with_id(app, MENU_RELOAD, "Reload", true, None::<&str>)?;
    let autostart_item = CheckMenuItem::with_id(
        app,
        MENU_AUTOSTART,
        "Start on Login",
        true,
        autostart::is_autostart_enabled(),
        None::<&str>,
    )?;
    let about_item = MenuItem::with_id(app, MENU_ABOUT, "About BeaconWeb", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, MENU_QUIT, "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &open_item,
            &reload_item,
            &autostart_item,
            &about_item,
            &separator,
            &quit_item,
        ],
    )?;

    let icon = Image::from_bytes(include_bytes!("../icons/icon.png"))?;
    let autostart_handle = autostart_item.clone();

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("BeaconWeb")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            MENU_OPEN => show_main_window(app),
            MENU_RELOAD => reload_main_window(app),
            MENU_AUTOSTART => {
                let target_state = !autostart::is_autostart_enabled();
                match autostart::set_autostart(target_state) {
                    Ok(actual) => {
                        let _ = autostart_handle.set_checked(actual);
                    }
                    Err(err) => {
                        eprintln!("BeaconWeb: autostart toggle failed: {err}");
                        let _ = autostart_handle.set_checked(autostart::is_autostart_enabled());
                    }
                }
            }
            MENU_ABOUT => open_about_window(app),
            MENU_QUIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}
