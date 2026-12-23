use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=resources/icons.gresource.xml");
    println!("cargo:rerun-if-changed=resources/icons/scalable/actions");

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
}
