use std::process::Command;

use super::arm64::gen::ArmPlatform;

pub fn assemble(arch: &ArmPlatform, input: &str, output: &str) {
    match arch {
        ArmPlatform::Apple => {
            let assemble_result = Command::new("as")
                .args(&["-arch", "arm64", "-o", &output, &input])
                .stdin(std::process::Stdio::inherit())
                .stdout(std::process::Stdio::inherit())
                .stderr(std::process::Stdio::inherit())
                .output()
                .expect("failed to compile asm");

            // If compilation failed, print error
            if !assemble_result.status.success() {
                panic!("Assembler failed, exiting...");
            }
        }
        ArmPlatform::Linux => {
            let assemble_result = Command::new("as")
                .args(&["-o", &output, &input])
                .stdin(std::process::Stdio::inherit())
                .stdout(std::process::Stdio::inherit())
                .stderr(std::process::Stdio::inherit())
                .output()
                .expect("failed to compile asm");

            // If compilation failed, print error
            if !assemble_result.status.success() {
                panic!("Assembler failed, exiting...");
            }
        }
    }
}

pub fn link(arch: &ArmPlatform, input: &str, output: &str) {
    match arch {
        ArmPlatform::Apple => {
            // Run xcrun -sdk macosx --show-sdk-path
            let lib_path = String::from_utf8(
                Command::new("xcrun")
                    .args(&["-sdk", "macosx", "--show-sdk-path"])
                    .output()
                    .expect("failed to get syslibroot")
                    .stdout,
            )
            .unwrap()
            .strip_suffix("\n")
            .unwrap()
            .to_string();

            let link_result = Command::new("ld")
                .args(&[
                    "-o",
                    &output,
                    &input,
                    "-lSystem",
                    "-syslibroot",
                    &lib_path,
                    "-e",
                    "bb1",
                    "-arch",
                    "arm64",
                ])
                .stdin(std::process::Stdio::inherit())
                .stdout(std::process::Stdio::inherit())
                .stderr(std::process::Stdio::inherit())
                .output()
                .expect("failed to link");

            if !link_result.status.success() {
                panic!("Linker failed, exiting...");
            }
        }
        ArmPlatform::Linux => {
            let link_result = Command::new("gcc")
                .args(&["-nostartfiles", "-o", &output, &input, "-Wl,-e,bb1"])
                .stdin(std::process::Stdio::inherit())
                .stdout(std::process::Stdio::inherit())
                .stderr(std::process::Stdio::inherit())
                .output()
                .expect("failed to link");

            if !link_result.status.success() {
                panic!("Linker failed, exiting...");
            }
        }
    }
}
