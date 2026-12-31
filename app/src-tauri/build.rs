use std::fs;
use std::path::Path;

fn main() {
    ensure_frontend_dist();
    #[cfg(target_os = "macos")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=native/private_input.m");
        println!("cargo:rerun-if-changed=native/movie_writer.m");
        println!("cargo:rerun-if-changed=native/targets.m");
        cc::Build::new()
            .file("native/private_input.m")
            .file("native/movie_writer.m")
            .file("native/targets.m")
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .compile("skyphone_native");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=AVFoundation");
        println!("cargo:rustc-link-lib=framework=CoreMedia");
        println!("cargo:rustc-link-lib=framework=CoreVideo");
        println!("cargo:rustc-link-lib=framework=CoreGraphics");
        println!("cargo:rustc-link-lib=framework=Vision");
        println!("cargo:rustc-link-lib=framework=LocalAuthentication");
        println!("cargo:rustc-link-lib=framework=IOKit");
    }
    tauri_build::build()
}

/// `tauri::generate_context!()` embeds `frontendDist` (`../ui/dist`) at compile time.
/// Release builds and `SKYPHONE_REQUIRE_UI_BUILD=1` require the real Vite bundle
/// (`cd app && npm ci && npm run build`). Debug `cargo test` / `cargo clippy` runs
/// without Node by materializing a minimal placeholder when `dist` is absent.
fn ensure_frontend_dist() {
    let dist = Path::new("../ui/dist");
    let index = dist.join("index.html");
    let assets = dist.join("assets");
    let require_build = std::env::var("PROFILE").as_deref() == Ok("release")
        || std::env::var("SKYPHONE_REQUIRE_UI_BUILD").as_deref() == Ok("1");

    println!("cargo:rerun-if-env-changed=SKYPHONE_REQUIRE_UI_BUILD");
    println!("cargo:rerun-if-changed=../ui/dist/index.html");
    println!("cargo:rerun-if-changed=../ui/dist/assets");
    println!("cargo:rerun-if-changed=../ui/src");

    if index.exists() && assets.is_dir() {
        return;
    }
    if require_build {
        panic!(
            "Desktop UI bundle missing at app/ui/dist. Run `cd app && npm ci && npm run build` \
             before building the Tauri app."
        );
    }
    if !index.exists() {
        let _ = fs::create_dir_all(dist);
        let _ = fs::write(
            &index,
            "<!doctype html><html><head><meta charset=\"utf-8\"><title>skyphone</title></head>\
             <body style=\"font-family:system-ui;padding:32px;background:#FFFFFF;color:#09090B\">\
             <h1>skyphone</h1><p>Frontend bundle not built yet. Run <code>cd app &amp;&amp; npm ci &amp;&amp; npm run build</code> \
             or <code>cd app &amp;&amp; npm run dev</code>.</p></body></html>",
        );
    }
}
