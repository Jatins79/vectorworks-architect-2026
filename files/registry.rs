//! Windows registry read helpers for Vectorworks Architect 2026.

pub const APP_KEY: &str = "Software\\Vectorworks\\Vectorworks Architect 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vectorworks Architect 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vectorworks Architect 2026") },
        RegValue { name: "Version",     value: String::from("v3.9.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vectorworks Architect 2026") },
        RegValue { name: "Publisher",       value: String::from("Vectorworks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vectorworks Architect 2026\\uninstall.exe\"") },
    ]
}
