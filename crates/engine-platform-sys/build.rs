use std::env;
use std::path::PathBuf;

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS")
        .expect("Cargo must provide CARGO_CFG_TARGET_OS");
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH")
        .expect("Cargo must provide CARGO_CFG_TARGET_ARCH");

    if target_os != "windows" || target_arch != "x86_64" {
        panic!(
            "engine-platform-sys currently supports Windows x86_64 only; got {target_os}/{target_arch}"
        );
    }

    let manifest_dir = PathBuf::from(
        env::var("CARGO_MANIFEST_DIR").expect("Cargo must provide CARGO_MANIFEST_DIR"),
    );
    let native_dir = manifest_dir.join("../../native/platform/win32");
    let source = native_dir.join("platform_win32.c");
    let header = native_dir.join("platform_win32.h");

    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed={}", header.display());
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=CFLAGS");
    println!("cargo:rerun-if-env-changed=CC_x86_64_pc_windows_gnu");
    println!("cargo:rerun-if-env-changed=CFLAGS_x86_64_pc_windows_gnu");

    println!("cargo:rustc-link-lib=user32");

    cc::Build::new()
        .file(source)
        .include(native_dir)
        .warnings(true)
        .flag_if_supported("-std=c11")
        .compile("gramoria_platform_win32");
}
