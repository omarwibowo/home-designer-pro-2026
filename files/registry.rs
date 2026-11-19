//! Windows registry read helpers for Home Designer Pro 2026.

pub const APP_KEY: &str = "Software\\Home\\Home Designer Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Home Designer Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Home Designer Pro 2026") },
        RegValue { name: "Version",     value: String::from("v3.1.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Home Designer Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Home") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Home Designer Pro 2026\\uninstall.exe\"") },
    ]
}
