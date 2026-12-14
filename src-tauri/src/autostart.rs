use std::fs;
use std::path::PathBuf;

pub const AUTOSTART_FILENAME: &str = "io.github.lquid8.beaconweb.desktop";

/// Returns `~/.config/autostart/io.github.lquid8.beaconweb.desktop` (respecting `XDG_CONFIG_HOME`).
pub fn autostart_file_path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("autostart").join(AUTOSTART_FILENAME))
}

/// Checks whether the Linux XDG autostart desktop entry currently exists.
pub fn is_autostart_enabled() -> bool {
    autostart_file_path().map(|p| p.exists()).unwrap_or(false)
}

/// Builds the `.desktop` file content for XDG autostart.
pub fn desktop_entry_contents(exec_cmd: &str) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=BeaconWeb\n\
         Comment=Lightweight Linux desktop wrapper for WhatsApp Web by LQUID8\n\
         Exec={exec_cmd}\n\
         Icon=io.github.lquid8.beaconweb\n\
         Terminal=false\n\
         Categories=Network;InstantMessaging;Chat;\n\
         StartupWMClass=beaconweb\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}

/// Creates or removes `~/.config/autostart/io.github.lquid8.beaconweb.desktop`.
pub fn set_autostart(enabled: bool) -> Result<bool, String> {
    let path = autostart_file_path()
        .ok_or_else(|| "Could not determine XDG config directory".to_string())?;

    if enabled {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create autostart directory: {e}"))?;
        }
        let exec_cmd = std::env::current_exe()
            .ok()
            .and_then(|p| p.to_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "beaconweb".to_string());

        let contents = desktop_entry_contents(&exec_cmd);
        fs::write(&path, contents)
            .map_err(|e| format!("Failed to write autostart desktop entry: {e}"))?;
        Ok(true)
    } else {
        match fs::remove_file(&path) {
            Ok(()) => Ok(false),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("Failed to remove autostart desktop entry: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_contains_required_fields() {
        let content = desktop_entry_contents("/usr/bin/beaconweb");
        assert!(content.contains("Name=BeaconWeb"));
        assert!(content.contains("Exec=/usr/bin/beaconweb"));
        assert!(content.contains("StartupWMClass=beaconweb"));
        assert!(content.contains("X-GNOME-Autostart-enabled=true"));
    }
}
