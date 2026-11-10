//! Windows registry read helpers for Fliki Ai Pro.

pub const APP_KEY: &str = "Software\\Fliki\\Fliki Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fliki Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fliki Ai Pro") },
        RegValue { name: "Version",     value: String::from("v3.8.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fliki Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Fliki") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fliki Ai Pro\\uninstall.exe\"") },
    ]
}
