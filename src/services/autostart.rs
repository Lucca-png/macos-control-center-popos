use anyhow::{Context, Result};
use std::{env, fs, path::PathBuf};

const APP_ID: &str = "io.github.macoscontrolcenter.PopOS";

pub fn is_enabled() -> bool {
    desktop_path().is_file()
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    let path = desktop_path();
    if enabled {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .context("não foi possível criar a pasta de inicialização")?;
        }
        let executable = env::current_exe()
            .ok()
            .and_then(|path| path.to_str().map(ToOwned::to_owned))
            .unwrap_or_else(|| "macos-control-center-popos".to_string());
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=macOS Control Center for Pop!_OS\nExec={executable} --startup\nIcon={APP_ID}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
        );
        fs::write(path, entry).context("não foi possível ativar a inicialização automática")?;
    } else if path.exists() {
        fs::remove_file(path).context("não foi possível desativar a inicialização automática")?;
    }
    Ok(())
}

fn desktop_path() -> PathBuf {
    let config_home = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    config_home
        .join("autostart")
        .join(format!("{APP_ID}.desktop"))
}
