//! Windows registry read helpers for Daum Potplayer Korean.

pub const APP_KEY: &str = "Software\\Daum\\Daum Potplayer Korean";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Daum Potplayer Korean";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Daum Potplayer Korean") },
        RegValue { name: "Version",     value: String::from("v3.2.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Daum Potplayer Korean") },
        RegValue { name: "Publisher",       value: String::from("Daum") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Daum Potplayer Korean\\uninstall.exe\"") },
    ]
}
