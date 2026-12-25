fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(all(target_os = "macos", feature = "ios"))]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/ios/native");
        let mut build = cc::Build::new();
        build
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .files(["src/ios/native/capture.m", "src/ios/native/encoder.m"])
            .compile("skyphone_usb");
        // Rust links with -nodefaultlibs. Clang's macOS runtime implements
        // @available checks when targeting older systems such as macOS 11.
        let runtime = build
            .get_compiler()
            .to_command()
            .arg("--print-file-name=libclang_rt.osx.a")
            .output()
            .expect("locating the macOS Clang runtime");
        assert!(runtime.status.success(), "Clang runtime lookup failed");
        let path = std::path::PathBuf::from(std::str::from_utf8(&runtime.stdout).unwrap().trim());
        assert!(path.is_file(), "missing Clang runtime: {}", path.display());
        println!(
            "cargo:rustc-link-search=native={}",
            path.parent().unwrap().display()
        );
        println!("cargo:rustc-link-lib=static:-bundle=clang_rt.osx");
        for framework in [
            "Foundation",
            "AVFoundation",
            "CoreMediaIO",
            "CoreMedia",
            "CoreVideo",
            "VideoToolbox",
            "IOKit",
            "CoreFoundation",
        ] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
        // Tauri merges this file into its bundle. Standalone tools need the
        // same privacy strings in their own Mach-O __info_plist section.
        let plist = concat!(env!("CARGO_MANIFEST_DIR"), "/app/src-tauri/Info.plist");
        println!("cargo:rerun-if-changed={plist}");
        println!("cargo:rustc-link-arg-bin=skyphone=-Wl,-sectcreate,__TEXT,__info_plist,{plist}");
    }
}
