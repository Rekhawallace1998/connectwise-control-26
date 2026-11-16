//! Windows registry read helpers for Connectwise Control 26.

pub const APP_KEY: &str = "Software\\Connectwise\\Connectwise Control 26";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Connectwise Control 26";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Connectwise Control 26") },
        RegValue { name: "Version",     value: String::from("v1.5.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Connectwise Control 26") },
        RegValue { name: "Publisher",       value: String::from("Connectwise") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Connectwise Control 26\\uninstall.exe\"") },
    ]
}
