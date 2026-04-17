use std::process::Command;

use crate::config::COMPILER_CMD;

pub fn compile_cpp(cpp_filename: &str) -> Result<(), String> {
    let bash_cmd = format!("{} {}", COMPILER_CMD, cpp_filename);

    let status = Command::new("bash")
        .arg("-ic")
        .arg(&bash_cmd)
        .status()
        .map_err(|e| format!("Failed to execute compiler command: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err("Compilation failed!".to_string())
    }
}
