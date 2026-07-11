use super::command;
use anyhow::{anyhow, Result};

#[derive(Debug, Clone, Default)]
pub struct WifiState {
    pub available: bool,
    pub enabled: bool,
    pub network: String,
}

pub fn state() -> WifiState {
    if !command::exists("nmcli") {
        return WifiState::default();
    }

    let enabled = command::output("nmcli", &["-t", "-f", "WIFI", "general"])
        .is_ok_and(|value| value.eq_ignore_ascii_case("enabled"));

    let network = command::output(
        "nmcli",
        &["-t", "-f", "TYPE,NAME", "connection", "show", "--active"],
    )
    .ok()
    .and_then(|connections| {
        connections.lines().find_map(|line| {
            let (kind, name) = line.split_once(':')?;
            (kind == "802-11-wireless" || kind == "wifi").then(|| name.replace("\\:", ":"))
        })
    })
    .unwrap_or_else(|| "Não conectado".to_string());

    WifiState {
        available: true,
        enabled,
        network,
    }
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    if !command::exists("nmcli") {
        return Err(anyhow!("NetworkManager (nmcli) não está disponível"));
    }
    command::output(
        "nmcli",
        &["radio", "wifi", if enabled { "on" } else { "off" }],
    )?;
    Ok(())
}

pub fn open_networks() -> Result<()> {
    if command::exists("gnome-control-center") {
        return command::spawn("gnome-control-center", &["wifi"]);
    }
    if command::exists("cosmic-settings") {
        return command::spawn("cosmic-settings", &["network"]);
    }
    if command::exists("nm-connection-editor") {
        return command::spawn("nm-connection-editor", &[]);
    }
    Err(anyhow!(
        "nenhuma interface de configuração de redes foi encontrada"
    ))
}
