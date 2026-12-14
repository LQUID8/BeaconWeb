use tauri::WebviewWindow;

use crate::WHATSAPP_URL;

#[cfg(target_os = "linux")]
pub fn configure_webview(window: &WebviewWindow) {
    use webkit2gtk::glib::object::ObjectExt;
    use webkit2gtk::{
        NotificationPermissionRequest, PermissionRequestExt, SettingsExt,
        UserMediaPermissionRequest, WebContextExt, WebViewExt,
    };

    let _ = window.with_webview(|platform_webview| {
        let wv = platform_webview.inner();

        // Enable WebKitGTK spellchecking.
        if let Some(ctx) = wv.context() {
            ctx.set_spell_checking_enabled(true);
        }

        // Ensure media stream (microphone for voice notes) is enabled.
        if let Some(settings) = wv.settings() {
            settings.set_enable_media_stream(true);
        }

        // Automatically approve notifications, microphone (voice notes), and clipboard
        // permission requests originating from web.whatsapp.com.
        wv.connect_permission_request(|webview, request| {
            let is_whatsapp_origin = webview
                .uri()
                .and_then(|uri| url::Url::parse(uri.as_str()).ok())
                .and_then(|parsed| parsed.host_str().map(|h| h.to_ascii_lowercase()))
                .map(|host| host == "web.whatsapp.com" || host.ends_with(".whatsapp.com"))
                .unwrap_or(false);

            if !is_whatsapp_origin {
                return false;
            }

            let type_name = request.type_().name();
            let should_allow = request.is::<NotificationPermissionRequest>()
                || request.is::<UserMediaPermissionRequest>()
                || type_name.contains("Clipboard")
                || type_name.contains("DeviceInfo")
                || type_name.contains("Notification")
                || type_name.contains("UserMedia");

            if should_allow {
                request.allow();
                true
            } else {
                false
            }
        });

        // Automatically recover if the WebKit web renderer process ever crashes.
        wv.connect_web_process_terminated(|webview, _reason| {
            webview.load_uri(WHATSAPP_URL);
        });
    });
}

#[cfg(not(target_os = "linux"))]
pub fn configure_webview(_window: &WebviewWindow) {}
