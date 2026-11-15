//! Windows registry read helpers for Valorant Match Tracker.

pub const APP_KEY: &str = "Software\\Valorant\\Valorant Match Tracker";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Valorant Match Tracker";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Valorant Match Tracker") },
        RegValue { name: "Version",     value: String::from("v1.7.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Valorant Match Tracker") },
        RegValue { name: "Publisher",       value: String::from("Valorant") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Valorant Match Tracker\\uninstall.exe\"") },
    ]
}
