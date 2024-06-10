use std::process::Command;

use super::arm64::gen::ArmPlatform;

// Call uname through process
fn uname() -> String {
    let output = Command::new("uname")
        .output()
        .expect("Failed to execute uname");
    String::from_utf8(output.stdout)
        .unwrap()
        .strip_suffix("\n")
        .unwrap()
        .to_string()
}

fn uname_m() -> String {
    let output = Command::new("uname")
        .arg("-m")
        .output()
        .expect("Failed to execute uname -m");
    String::from_utf8(output.stdout)
        .unwrap()
        .strip_suffix("\n")
        .unwrap()
        .to_string()
}

/// Function that returns an ArmPlatform
/// If uname is "Darwin" and uname -m is "arm64", then Apple
/// Otherwise if uname is "Linux" and uname -m is "aarch64", then Linux
/// Otherwise, panic
pub fn detect_platform() -> Option<ArmPlatform> {
    match uname().as_str() {
        "Darwin" => {
            if uname_m().as_str() == "arm64" {
                Some(ArmPlatform::Apple)
            } else {
                None
            }
        }
        "Linux" => {
            if uname_m().as_str() == "aarch64" {
                Some(ArmPlatform::Linux)
            } else {
                None
            }
        }
        _ => {
            println!(
                "Failed to auto-detect platform, uname: {} and uname -m: {}",
                uname(),
                uname_m()
            );
            None
        }
    }
}
