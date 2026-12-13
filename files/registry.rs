//! Windows registry read helpers for Livestream Studio.

pub const APP_KEY: &str = "Software\\Livestream\\Livestream Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Livestream Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Livestream Studio") },
        RegValue { name: "Version",     value: String::from("v1.0.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Livestream Studio") },
        RegValue { name: "Publisher",       value: String::from("Livestream") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Livestream Studio\\uninstall.exe\"") },
    ]
}
