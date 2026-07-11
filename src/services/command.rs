use anyhow::{anyhow, Context, Result};
use std::env;
use std::path::Path;
use std::process::{Command, Stdio};

pub fn output(program: &str, args: &[&str]) -> Result<String> {
    let result = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("não foi possível executar {program}"))?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr).trim().to_string();
        return Err(anyhow!("{program} falhou: {stderr}"));
    }

    Ok(String::from_utf8_lossy(&result.stdout).trim().to_string())
}

pub fn spawn(program: &str, args: &[&str]) -> Result<()> {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("não foi possível iniciar {program}"))?;
    Ok(())
}

pub fn exists(program: &str) -> bool {
    if program.contains('/') {
        return Path::new(program).is_file();
    }

    env::var_os("PATH").is_some_and(|paths| {
        env::split_paths(&paths).any(|directory| directory.join(program).is_file())
    })
}
