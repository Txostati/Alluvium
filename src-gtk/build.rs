use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=resources/icons.gresource.xml");
    println!("cargo:rerun-if-changed=resources/icons/scalable/actions");
    println!("cargo:rerun-if-changed=resources/app-icons/icon.ico");

    if let Ok(entries) = std::fs::read_dir("resources/icons/scalable/actions") {
        for entry in entries.flatten() {
            println!("cargo:rerun-if-changed={}", entry.path().display());
        }
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let target = out_dir.join("icons.gresource");

    let output = Command::new("glib-compile-resources")
        .arg("--sourcedir=resources/icons")
        .arg(format!("--target={}", target.display()))
        .arg("resources/icons.gresource.xml")
        .output()
        .expect("Failed to execute glib-compile-resources");

    if !output.status.success() {
        panic!(
            "glib-compile-resources failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    // Embed Windows application icon (.ico) when building on MinGW/MSYS2
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        let ico_path = manifest_dir.join("resources/app-icons/icon.ico");
        if ico_path.exists() {
            let rc_path = out_dir.join("alluvium_icon.rc");
            let obj_path = out_dir.join("alluvium_icon.o");
            let ico_escaped = ico_path.to_string_lossy().replace('\\', "/");
            let _ = std::fs::write(&rc_path, format!("1 ICON \"{}\"\n", ico_escaped));
            if let Ok(status) = Command::new("windres")
                .args([
                    rc_path.to_string_lossy().as_ref(),
                    "-O",
                    "coff",
                    "-o",
                    obj_path.to_string_lossy().as_ref(),
                ])
                .status()
            {
                if status.success() {
                    println!("cargo:rustc-link-arg-bin=alluvium-gtk={}", obj_path.display());
                }
            }
        }
    }
}
