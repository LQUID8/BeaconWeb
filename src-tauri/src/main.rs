// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Prevent Wayland/GPU white-screen rendering issues on Linux WebKitGTK.
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");

    beaconweb_lib::run();
}
