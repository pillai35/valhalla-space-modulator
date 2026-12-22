//! Windows registry read helpers for Valhalla Space Modulator.

pub const APP_KEY: &str = "Software\\Valhalla\\Valhalla Space Modulator";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Valhalla Space Modulator";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Valhalla Space Modulator") },
        RegValue { name: "Version",     value: String::from("v2.7.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Valhalla Space Modulator") },
        RegValue { name: "Publisher",       value: String::from("Valhalla") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Valhalla Space Modulator\\uninstall.exe\"") },
    ]
}
