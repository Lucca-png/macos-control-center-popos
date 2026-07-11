use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Default)]
pub struct BatteryState {
    pub available: bool,
    pub percent: u32,
    pub status: String,
}

pub fn state() -> BatteryState {
    let Some(path) = battery_path() else {
        return BatteryState::default();
    };

    let percent = fs::read_to_string(path.join("capacity"))
        .ok()
        .and_then(|value| value.trim().parse::<u32>().ok())
        .unwrap_or(0);
    let status = fs::read_to_string(path.join("status")).map_or_else(
        |_| "Desconhecido".to_string(),
        |value| localize_status(value.trim()),
    );

    BatteryState {
        available: true,
        percent,
        status,
    }
}

fn battery_path() -> Option<PathBuf> {
    fs::read_dir("/sys/class/power_supply")
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            fs::read_to_string(path.join("type")).is_ok_and(|value| value.trim() == "Battery")
        })
}

fn localize_status(status: &str) -> String {
    match status {
        "Charging" => "Carregando",
        "Discharging" => "Na bateria",
        "Full" => "Carregada",
        "Not charging" => "Conectada",
        other => other,
    }
    .to_string()
}
