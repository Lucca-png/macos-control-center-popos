use super::command;
use anyhow::{anyhow, Result};

#[derive(Debug, Clone, Default)]
pub struct BluetoothState {
    pub available: bool,
    pub enabled: bool,
    pub connected_devices: Vec<String>,
}

pub fn state() -> BluetoothState {
    if !command::exists("bluetoothctl") {
        return BluetoothState::default();
    }

    let show = command::output("bluetoothctl", &["show"]).unwrap_or_default();
    let enabled = show.lines().any(|line| line.trim() == "Powered: yes");
    let connected_devices = command::output("bluetoothctl", &["devices", "Connected"])
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, ' ');
            (parts.next()? == "Device").then_some(())?;
            parts.next()?;
            Some(parts.next().unwrap_or("Dispositivo").to_string())
        })
        .collect();

    BluetoothState {
        available: true,
        enabled,
        connected_devices,
    }
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    if !command::exists("bluetoothctl") {
        return Err(anyhow!("bluetoothctl não está disponível"));
    }
    command::output(
        "bluetoothctl",
        &["power", if enabled { "on" } else { "off" }],
    )?;
    Ok(())
}

pub fn open_settings() -> Result<()> {
    if command::exists("gnome-control-center") {
        return command::spawn("gnome-control-center", &["bluetooth"]);
    }
    if command::exists("cosmic-settings") {
        return command::spawn("cosmic-settings", &["bluetooth"]);
    }
    if command::exists("blueman-manager") {
        return command::spawn("blueman-manager", &[]);
    }
    Err(anyhow!("nenhuma interface de Bluetooth foi encontrada"))
}
