#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "macos")]
    skyphone::ios::usb::dispatch_capture_worker();
    skyphone_app_lib::run();
}
