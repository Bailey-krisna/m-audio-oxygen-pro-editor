//! Windows registry read helpers for M Audio Oxygen Pro Editor.

pub const APP_KEY: &str = "Software\\M\\M Audio Oxygen Pro Editor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\M Audio Oxygen Pro Editor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\M Audio Oxygen Pro Editor") },
        RegValue { name: "Version",     value: String::from("v2.5.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("M Audio Oxygen Pro Editor") },
        RegValue { name: "Publisher",       value: String::from("M") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\M Audio Oxygen Pro Editor\\uninstall.exe\"") },
    ]
}
