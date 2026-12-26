//! Windows registry read helpers for Pipedrive Desktop Win.

pub const APP_KEY: &str = "Software\\Pipedrive\\Pipedrive Desktop Win";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pipedrive Desktop Win";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pipedrive Desktop Win") },
        RegValue { name: "Version",     value: String::from("v3.1.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pipedrive Desktop Win") },
        RegValue { name: "Publisher",       value: String::from("Pipedrive") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pipedrive Desktop Win\\uninstall.exe\"") },
    ]
}
