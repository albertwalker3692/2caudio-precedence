//! Windows registry read helpers for 2Caudio Precedence.

pub const APP_KEY: &str = "Software\\2Caudio\\2Caudio Precedence";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\2Caudio Precedence";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\2Caudio Precedence") },
        RegValue { name: "Version",     value: String::from("v2.9.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("2Caudio Precedence") },
        RegValue { name: "Publisher",       value: String::from("2Caudio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\2Caudio Precedence\\uninstall.exe\"") },
    ]
}
