//! Windows registry read helpers for Mackichan Scientific Workplace.

pub const APP_KEY: &str = "Software\\Mackichan\\Mackichan Scientific Workplace";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mackichan Scientific Workplace";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mackichan Scientific Workplace") },
        RegValue { name: "Version",     value: String::from("v3.6.19") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mackichan Scientific Workplace") },
        RegValue { name: "Publisher",       value: String::from("Mackichan") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mackichan Scientific Workplace\\uninstall.exe\"") },
    ]
}
