use super::command;
use anyhow::{anyhow, Result};

#[derive(Debug, Clone, Default)]
pub struct AudioState {
    pub available: bool,
    pub volume: u32,
    pub muted: bool,
}

pub fn state() -> AudioState {
    if command::exists("wpctl") {
        let raw =
            command::output("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]).unwrap_or_default();
        let volume = raw
            .split_whitespace()
            .find_map(|token| token.parse::<f32>().ok())
            .map_or(0, |value| bounded_u32(f64::from(value) * 100.0, 150));
        return AudioState {
            available: true,
            volume,
            muted: raw.contains("MUTED"),
        };
    }

    if command::exists("pactl") {
        let raw =
            command::output("pactl", &["get-sink-volume", "@DEFAULT_SINK@"]).unwrap_or_default();
        let volume = raw
            .split_whitespace()
            .find_map(|token| token.strip_suffix('%')?.parse::<u32>().ok())
            .unwrap_or(0);
        let muted = command::output("pactl", &["get-sink-mute", "@DEFAULT_SINK@"])
            .is_ok_and(|value| value.ends_with("yes"));
        return AudioState {
            available: true,
            volume,
            muted,
        };
    }

    AudioState::default()
}

pub fn set_volume(percent: u32) -> Result<()> {
    let percent = percent.min(150);
    let value = format!("{percent}%");
    if command::exists("wpctl") {
        command::output("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", &value])?;
        return Ok(());
    }
    if command::exists("pactl") {
        command::output("pactl", &["set-sink-volume", "@DEFAULT_SINK@", &value])?;
        return Ok(());
    }
    Err(anyhow!("wpctl ou pactl não está disponível"))
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn bounded_u32(value: f64, maximum: u32) -> u32 {
    value.round().clamp(0.0, f64::from(maximum)) as u32
}

pub fn toggle_mute() -> Result<()> {
    if command::exists("wpctl") {
        command::output("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])?;
        return Ok(());
    }
    if command::exists("pactl") {
        command::output("pactl", &["set-sink-mute", "@DEFAULT_SINK@", "toggle"])?;
        return Ok(());
    }
    Err(anyhow!("wpctl ou pactl não está disponível"))
}
