//! Windows registry read helpers for Arize Phoenix.

pub const APP_KEY: &str = "Software\\Arize\\Arize Phoenix";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Arize Phoenix";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Arize Phoenix") },
        RegValue { name: "Version",     value: String::from("v2.2.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Arize Phoenix") },
        RegValue { name: "Publisher",       value: String::from("Arize") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Arize Phoenix\\uninstall.exe\"") },
    ]
}
