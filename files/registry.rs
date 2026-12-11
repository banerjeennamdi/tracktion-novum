//! Windows registry read helpers for Tracktion Novum.

pub const APP_KEY: &str = "Software\\Tracktion\\Tracktion Novum";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tracktion Novum";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tracktion Novum") },
        RegValue { name: "Version",     value: String::from("v1.5.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tracktion Novum") },
        RegValue { name: "Publisher",       value: String::from("Tracktion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tracktion Novum\\uninstall.exe\"") },
    ]
}
