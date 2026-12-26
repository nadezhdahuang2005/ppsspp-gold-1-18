//! Windows registry read helpers for Ppsspp Gold 1 18.

pub const APP_KEY: &str = "Software\\Ppsspp\\Ppsspp Gold 1 18";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ppsspp Gold 1 18";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ppsspp Gold 1 18") },
        RegValue { name: "Version",     value: String::from("v1.9.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ppsspp Gold 1 18") },
        RegValue { name: "Publisher",       value: String::from("Ppsspp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ppsspp Gold 1 18\\uninstall.exe\"") },
    ]
}
