//! Windows registry read helpers for Quixel Bridge.

pub const APP_KEY: &str = "Software\\Quixel\\Quixel Bridge";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quixel Bridge";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quixel Bridge") },
        RegValue { name: "Version",     value: String::from("v1.2.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quixel Bridge") },
        RegValue { name: "Publisher",       value: String::from("Quixel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quixel Bridge\\uninstall.exe\"") },
    ]
}
