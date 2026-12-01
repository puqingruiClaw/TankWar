use serde_json::Value;
use std::{env, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=Cargo.toml");
    let output = Command::new(env::var_os("CARGO").expect("Cargo executable"))
        .args(["metadata", "--format-version=1", "--no-deps"])
        .output()
        .expect("read package metadata with Cargo");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value = serde_json::from_slice(&output.stdout).expect("Cargo metadata JSON");
    let name = env::var("CARGO_PKG_NAME").expect("Cargo package name");
    let package = metadata["packages"]
        .as_array()
        .expect("workspace packages")
        .iter()
        .find(|package| package["name"].as_str() == Some(name.as_str()))
        .expect("current package");
    let display_name = package["metadata"]["macos"]["display-name"]
        .as_str()
        .filter(|name| !name.trim().is_empty() && !name.contains(char::is_control))
        .expect("package.metadata.macos.display-name must contain a single line of text");
    println!("cargo::rustc-env=APP_DISPLAY_NAME={display_name}");
}
