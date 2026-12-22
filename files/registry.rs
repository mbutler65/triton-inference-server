//! Windows registry read helpers for Triton Inference Server.

pub const APP_KEY: &str = "Software\\Triton\\Triton Inference Server";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Triton Inference Server";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Triton Inference Server") },
        RegValue { name: "Version",     value: String::from("v2.0.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Triton Inference Server") },
        RegValue { name: "Publisher",       value: String::from("Triton") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Triton Inference Server\\uninstall.exe\"") },
    ]
}
