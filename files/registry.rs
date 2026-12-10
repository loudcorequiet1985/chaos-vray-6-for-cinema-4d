//! Windows registry read helpers for Chaos Vray 6 For Cinema 4D.

pub const APP_KEY: &str = "Software\\Chaos\\Chaos Vray 6 For Cinema 4D";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chaos Vray 6 For Cinema 4D";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chaos Vray 6 For Cinema 4D") },
        RegValue { name: "Version",     value: String::from("v3.6.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chaos Vray 6 For Cinema 4D") },
        RegValue { name: "Publisher",       value: String::from("Chaos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chaos Vray 6 For Cinema 4D\\uninstall.exe\"") },
    ]
}
