//! Windows registry read helpers for Gurobi Optimizer.

pub const APP_KEY: &str = "Software\\Gurobi\\Gurobi Optimizer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gurobi Optimizer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gurobi Optimizer") },
        RegValue { name: "Version",     value: String::from("v3.5.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gurobi Optimizer") },
        RegValue { name: "Publisher",       value: String::from("Gurobi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gurobi Optimizer\\uninstall.exe\"") },
    ]
}
