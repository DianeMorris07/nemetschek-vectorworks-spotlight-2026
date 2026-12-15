//! Windows registry read helpers for Nemetschek Vectorworks Spotlight 2026.

pub const APP_KEY: &str = "Software\\Nemetschek\\Nemetschek Vectorworks Spotlight 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nemetschek Vectorworks Spotlight 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nemetschek Vectorworks Spotlight 2026") },
        RegValue { name: "Version",     value: String::from("v3.2.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nemetschek Vectorworks Spotlight 2026") },
        RegValue { name: "Publisher",       value: String::from("Nemetschek") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nemetschek Vectorworks Spotlight 2026\\uninstall.exe\"") },
    ]
}
