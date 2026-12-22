//! Windows registry read helpers for Tabby Ml.

pub const APP_KEY: &str = "Software\\Tabby\\Tabby Ml";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tabby Ml";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tabby Ml") },
        RegValue { name: "Version",     value: String::from("v4.5.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tabby Ml") },
        RegValue { name: "Publisher",       value: String::from("Tabby") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tabby Ml\\uninstall.exe\"") },
    ]
}
