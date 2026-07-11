use super::command;
use anyhow::{anyhow, Result};

#[derive(Debug, Clone, Copy)]
pub enum PowerAction {
    Lock,
    Suspend,
    Reboot,
    PowerOff,
}

pub fn execute(action: PowerAction) -> Result<()> {
    match action {
        PowerAction::Lock => {
            if command::exists("loginctl") {
                command::output("loginctl", &["lock-session"])?;
                Ok(())
            } else if command::exists("gnome-screensaver-command") {
                command::output("gnome-screensaver-command", &["--lock"])?;
                Ok(())
            } else {
                Err(anyhow!(
                    "nenhum bloqueador de sessão compatível foi encontrado"
                ))
            }
        }
        PowerAction::Suspend => {
            command::output("systemctl", &["suspend"])?;
            Ok(())
        }
        PowerAction::Reboot => {
            command::output("systemctl", &["reboot"])?;
            Ok(())
        }
        PowerAction::PowerOff => {
            command::output("systemctl", &["poweroff"])?;
            Ok(())
        }
    }
}
