fn main() {
    // DisplayServices is a private framework, so it needs the extra search path.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-search=framework=/System/Library/PrivateFrameworks");
        println!("cargo:rustc-link-lib=framework=DisplayServices");
    }
    tauri_build::build();
}
