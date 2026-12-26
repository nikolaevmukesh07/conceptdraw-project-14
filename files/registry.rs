//! Windows registry read helpers for Conceptdraw Project 14.

pub const APP_KEY: &str = "Software\\Conceptdraw\\Conceptdraw Project 14";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Conceptdraw Project 14";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Conceptdraw Project 14") },
        RegValue { name: "Version",     value: String::from("v1.6.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Conceptdraw Project 14") },
        RegValue { name: "Publisher",       value: String::from("Conceptdraw") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Conceptdraw Project 14\\uninstall.exe\"") },
    ]
}
