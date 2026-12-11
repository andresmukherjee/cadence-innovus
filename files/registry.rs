//! Windows registry read helpers for Cadence Innovus.

pub const APP_KEY: &str = "Software\\Cadence\\Cadence Innovus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cadence Innovus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cadence Innovus") },
        RegValue { name: "Version",     value: String::from("v3.8.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cadence Innovus") },
        RegValue { name: "Publisher",       value: String::from("Cadence") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cadence Innovus\\uninstall.exe\"") },
    ]
}
