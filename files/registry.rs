//! Windows registry read helpers for Ashampoo Burning Studio 27.

pub const APP_KEY: &str = "Software\\Ashampoo\\Ashampoo Burning Studio 27";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ashampoo Burning Studio 27";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ashampoo Burning Studio 27") },
        RegValue { name: "Version",     value: String::from("v2.4.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ashampoo Burning Studio 27") },
        RegValue { name: "Publisher",       value: String::from("Ashampoo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ashampoo Burning Studio 27\\uninstall.exe\"") },
    ]
}
