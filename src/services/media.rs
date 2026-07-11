use super::command;
use anyhow::{anyhow, Result};

#[derive(Debug, Clone, Default)]
pub struct MediaState {
    pub available: bool,
    pub title: String,
    pub artist: String,
    pub playing: bool,
}

pub fn state() -> MediaState {
    if !command::exists("playerctl") {
        return MediaState::default();
    }

    let title = command::output("playerctl", &["metadata", "--format", "{{title}}"])
        .unwrap_or_else(|_| "Nada tocando".to_string());
    let artist = command::output("playerctl", &["metadata", "--format", "{{artist}}"])
        .unwrap_or_else(|_| "Abra um player compatível com MPRIS".to_string());
    let status = command::output("playerctl", &["status"]).unwrap_or_default();

    MediaState {
        available: true,
        title,
        artist,
        playing: status.eq_ignore_ascii_case("playing"),
    }
}

pub fn play_pause() -> Result<()> {
    run(&["play-pause"])
}

pub fn next() -> Result<()> {
    run(&["next"])
}

pub fn previous() -> Result<()> {
    run(&["previous"])
}

fn run(args: &[&str]) -> Result<()> {
    if !command::exists("playerctl") {
        return Err(anyhow!("playerctl não está disponível"));
    }
    command::output("playerctl", args)?;
    Ok(())
}
