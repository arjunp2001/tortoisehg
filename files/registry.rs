//! Windows registry read helpers for Tortoisehg.

pub const APP_KEY: &str = "Software\\Tortoisehg\\Tortoisehg";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tortoisehg";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tortoisehg") },
        RegValue { name: "Version",     value: String::from("v3.3.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tortoisehg") },
        RegValue { name: "Publisher",       value: String::from("Tortoisehg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tortoisehg\\uninstall.exe\"") },
    ]
}
