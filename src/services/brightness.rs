use super::command;
use anyhow::{anyhow, Result};

#[derive(Debug, Clone, Default)]
pub struct BrightnessState {
    pub available: bool,
    pub percent: u32,
}

pub fn state() -> BrightnessState {
    if !command::exists("brightnessctl") {
        return BrightnessState::default();
    }

    let current = command::output("brightnessctl", &["get"])
        .ok()
        .and_then(|value| value.parse::<f64>().ok());
    let maximum = command::output("brightnessctl", &["max"])
        .ok()
        .and_then(|value| value.parse::<f64>().ok());
    let percent = current
        .zip(maximum)
        .filter(|(_, max)| *max > 0.0)
        .map_or(0, |(value, max)| bounded_u32((value / max) * 100.0, 100));

    BrightnessState {
        available: true,
        percent,
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn bounded_u32(value: f64, maximum: u32) -> u32 {
    value.round().clamp(0.0, f64::from(maximum)) as u32
}

pub fn set_percent(percent: u32) -> Result<()> {
    if !command::exists("brightnessctl") {
        return Err(anyhow!("brightnessctl não está disponível"));
    }
    let value = format!("{}%", percent.clamp(1, 100));
    command::output("brightnessctl", &["set", &value])?;
    Ok(())
}
