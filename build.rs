use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon.png");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon_path = manifest_dir.join("assets").join("icon.ico");
    if !icon_path.exists() {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("app_icon.rc");
    let res_path = out_dir.join("app_icon.res");

    // Escape backslashes for Windows RC syntax.
    let escaped_icon = icon_path.to_string_lossy().replace('\\', "\\\\");
    let rc_content = format!("1 ICON \"{escaped_icon}\"\n");
    fs::write(&rc_path, rc_content).expect("write app_icon.rc");

    // Try llvm-windres (LLVM-MinGW) first, then standard windres.
    let windres_candidates = ["llvm-windres", "windres", "x86_64-w64-mingw32-windres"];
    for tool in windres_candidates {
        let status = Command::new(tool)
            .arg(&rc_path)
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&res_path)
            .status();

        if let Ok(s) = status {
            if s.success() {
                println!("cargo:rustc-link-arg={}", res_path.display());
                return;
            }
        }
    }

    println!("cargo:warning=Could not find windres/llvm-windres; Windows .exe icon not embedded");
}
