use super::command;
use anyhow::{anyhow, Result};

const SCHEMA: &str = "org.gnome.settings-daemon.plugins.color";
const KEY: &str = "night-light-enabled";

#[derive(Debug, Clone, Default)]
pub struct NightLightState {
    pub available: bool,
    pub enabled: bool,
}

pub fn state() -> NightLightState {
    if !command::exists("gsettings") {
        return NightLightState::default();
    }

    match command::output("gsettings", &["get", SCHEMA, KEY]) {
        Ok(value) => NightLightState {
            available: true,
            enabled: value.trim() == "true",
        },
        Err(_) => NightLightState::default(),
    }
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    if !command::exists("gsettings") {
        return Err(anyhow!("gsettings não está disponível"));
    }
    command::output(
        "gsettings",
        &["set", SCHEMA, KEY, if enabled { "true" } else { "false" }],
    )?;
    Ok(())
}
