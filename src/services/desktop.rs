use super::command;
use anyhow::{anyhow, Result};
use std::{env, fs};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DesktopEnvironment {
    Cosmic,
    Gnome,
    Other(String),
}

impl DesktopEnvironment {
    pub fn detect() -> Self {
        let raw = env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| env::var("DESKTOP_SESSION"))
            .unwrap_or_else(|_| "Unknown".to_string());
        Self::from_name(raw)
    }

    fn from_name(raw: String) -> Self {
        let normalized = raw.to_ascii_lowercase();
        if normalized.contains("cosmic") {
            Self::Cosmic
        } else if normalized.contains("gnome") || normalized.contains("pop") {
            Self::Gnome
        } else {
            Self::Other(raw)
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Cosmic => "COSMIC",
            Self::Gnome => "GNOME",
            Self::Other(name) => name,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub os: String,
    pub kernel: String,
    pub desktop: DesktopEnvironment,
}

pub fn system_info() -> SystemInfo {
    let os = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|content| {
            content.lines().find_map(|line| {
                line.strip_prefix("PRETTY_NAME=")
                    .map(|value| value.trim_matches('"').to_string())
            })
        })
        .unwrap_or_else(|| "Linux".to_string());

    let kernel = command::output("uname", &["-r"]).unwrap_or_else(|_| "Desconhecido".to_string());

    SystemInfo {
        os,
        kernel,
        desktop: DesktopEnvironment::detect(),
    }
}

pub fn open_settings() -> Result<()> {
    let candidates: &[(&str, &[&str])] = &[
        ("cosmic-settings", &[]),
        ("gnome-control-center", &[]),
        ("systemsettings", &[]),
    ];

    for (program, args) in candidates {
        if command::exists(program) {
            return command::spawn(program, args);
        }
    }

    Err(anyhow!(
        "nenhum aplicativo de configurações compatível foi encontrado"
    ))
}

#[cfg(test)]
mod tests {
    use super::DesktopEnvironment;

    #[test]
    fn classifies_supported_desktops() {
        assert_eq!(
            DesktopEnvironment::from_name("pop:GNOME".to_string()),
            DesktopEnvironment::Gnome
        );
        assert_eq!(
            DesktopEnvironment::from_name("COSMIC".to_string()),
            DesktopEnvironment::Cosmic
        );
    }

    #[test]
    fn preserves_unknown_desktop_name() {
        assert_eq!(
            DesktopEnvironment::from_name("KDE".to_string()),
            DesktopEnvironment::Other("KDE".to_string())
        );
    }
}
