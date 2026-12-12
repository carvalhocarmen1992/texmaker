//! Windows registry read helpers for Texmaker.

pub const APP_KEY: &str = "Software\\Texmaker\\Texmaker";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Texmaker";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Texmaker") },
        RegValue { name: "Version",     value: String::from("v2.4.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Texmaker") },
        RegValue { name: "Publisher",       value: String::from("Texmaker") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Texmaker\\uninstall.exe\"") },
    ]
}
