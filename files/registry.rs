//! Windows registry read helpers for Nikon Nx Studio 2026.

pub const APP_KEY: &str = "Software\\Nikon\\Nikon Nx Studio 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nikon Nx Studio 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nikon Nx Studio 2026") },
        RegValue { name: "Version",     value: String::from("v4.7.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nikon Nx Studio 2026") },
        RegValue { name: "Publisher",       value: String::from("Nikon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nikon Nx Studio 2026\\uninstall.exe\"") },
    ]
}
