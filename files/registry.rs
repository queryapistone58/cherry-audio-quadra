//! Windows registry read helpers for Cherry Audio Quadra.

pub const APP_KEY: &str = "Software\\Cherry\\Cherry Audio Quadra";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cherry Audio Quadra";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cherry Audio Quadra") },
        RegValue { name: "Version",     value: String::from("v1.4.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cherry Audio Quadra") },
        RegValue { name: "Publisher",       value: String::from("Cherry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cherry Audio Quadra\\uninstall.exe\"") },
    ]
}
