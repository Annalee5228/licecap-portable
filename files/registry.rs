//! Windows registry read helpers for Licecap Portable.

pub const APP_KEY: &str = "Software\\Licecap\\Licecap Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Licecap Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Licecap Portable") },
        RegValue { name: "Version",     value: String::from("v3.5.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Licecap Portable") },
        RegValue { name: "Publisher",       value: String::from("Licecap") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Licecap Portable\\uninstall.exe\"") },
    ]
}
