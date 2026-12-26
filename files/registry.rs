//! Windows registry read helpers for Manycam Studio Desktop.

pub const APP_KEY: &str = "Software\\Manycam\\Manycam Studio Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Manycam Studio Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Manycam Studio Desktop") },
        RegValue { name: "Version",     value: String::from("v2.6.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Manycam Studio Desktop") },
        RegValue { name: "Publisher",       value: String::from("Manycam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Manycam Studio Desktop\\uninstall.exe\"") },
    ]
}
