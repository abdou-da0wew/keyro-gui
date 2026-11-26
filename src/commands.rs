//! Shell-free Keyro CLI integration with bounded execution and PolicyKit elevation.

use anyhow::{anyhow, bail, Context, Result};
use std::ffi::OsString;
use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(45);

fn binary() -> OsString {
    if let Some(path) = std::env::var_os("KEYRO_BIN") {
        return path;
    }

    if let Some(path) = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|directory| directory.join("keyro"))
        .find(|candidate| candidate.is_file())
    {
        return path.into_os_string();
    }

    OsString::from("keyro")
}

fn execute(mut command: Command, args: &[&str]) -> Result<Output> {
    command
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = command
        .spawn()
        .context("Could not start the Keyro command")?;
    let stdout = child
        .stdout
        .take()
        .context("Keyro stdout was not captured")?;
    let stderr = child
        .stderr
        .take()
        .context("Keyro stderr was not captured")?;

    // Drain both pipes concurrently so a verbose command cannot block on a full pipe.
    let stdout_reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = std::io::BufReader::new(stdout).read_to_end(&mut bytes);
        bytes
    });
    let stderr_reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = std::io::BufReader::new(stderr).read_to_end(&mut bytes);
        bytes
    });

    let started = Instant::now();
    let status = loop {
        if let Some(status) = child
            .try_wait()
            .context("Could not inspect Keyro process")?
        {
            break status;
        }

        if started.elapsed() >= COMMAND_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            bail!(
                "Keyro command timed out after {} seconds",
                COMMAND_TIMEOUT.as_secs()
            );
        }

        thread::sleep(Duration::from_millis(30));
    };

    let stdout = stdout_reader
        .join()
        .map_err(|_| anyhow!("Keyro stdout reader panicked"))?;
    let stderr = stderr_reader
        .join()
        .map_err(|_| anyhow!("Keyro stderr reader panicked"))?;

    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

fn run(args: &[&str]) -> Result<Output> {
    execute(Command::new(binary()), args)
}

fn run_privileged(args: &[&str]) -> Result<Output> {
    // The GUI itself must stay unprivileged. PolicyKit elevates only the operation
    // that writes system-owned models or the Howdy-compatible configuration.
    if unsafe { libc::geteuid() } == 0 {
        return run(args);
    }

    let mut command = Command::new("pkexec");
    command.arg(binary());
    execute(command, args).context(
        "Could not run the privileged Keyro action. Ensure PolicyKit and a desktop authentication agent are installed.",
    )
}

fn checked_output(output: Output, args: &[&str]) -> Result<Output> {
    if output.status.success() {
        return Ok(output);
    }

    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let detail = if !stderr.is_empty() { stderr } else { stdout };

    if detail.is_empty() {
        bail!(
            "Keyro command {:?} failed with status {}",
            args,
            output.status
        );
    }

    bail!("Keyro command {:?} failed: {}", args, detail);
}

pub fn keyro_version() -> Result<String> {
    let output = checked_output(run(&["version"])?, &["version"])?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn list_users() -> Result<Vec<String>> {
    let output = checked_output(run(&["list"])?, &["list"])?;
    Ok(parse_user_list(&String::from_utf8_lossy(&output.stdout)))
}

fn parse_user_list(stdout: &str) -> Vec<String> {
    let mut users = Vec::new();

    for line in stdout.lines() {
        let line = line.trim();
        if let Some(user) = line.strip_prefix("- ") {
            let user = user.trim();
            if !user.is_empty() {
                users.push(user.to_string());
            }
        }
    }

    users.sort();
    users.dedup();
    users
}

pub fn remove_user(user: &str) -> Result<()> {
    if user.is_empty() || user.starts_with('-') || user.contains('/') || user.contains('\\') {
        bail!("Invalid Keyro username");
    }

    checked_output(
        run_privileged(&["remove", "--user", user])?,
        &["remove", "--user", user],
    )?;
    Ok(())
}

pub fn get_config() -> Result<serde_json::Value> {
    let output = checked_output(run(&["config"])?, &["config"])?;
    serde_json::from_slice(&output.stdout)
        .map_err(|error| anyhow!("Keyro returned invalid configuration JSON: {error}"))
}

pub fn test_camera() -> Result<()> {
    checked_output(run(&["test"])?, &["test"])?;
    Ok(())
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    let args: &[&str] = if enabled {
        &["disable", "--enable"]
    } else {
        &["disable"]
    };
    checked_output(run_privileged(args)?, args)?;
    Ok(())
}

pub fn capture_frame(output: &str) -> Result<()> {
    checked_output(
        run(&["capture-frame", "--output", output])?,
        &["capture-frame", "--output", output],
    )?;

    let metadata = std::fs::metadata(output)
        .with_context(|| format!("Keyro reported success but did not create {output}"))?;
    if metadata.len() == 0 {
        bail!("Keyro created an empty face capture");
    }
    Ok(())
}

pub fn enroll_dir(user: &str, directory: &str) -> Result<()> {
    if user.is_empty() || user.starts_with('-') || user.contains('/') || user.contains('\\') {
        bail!("Invalid Keyro username");
    }

    checked_output(
        run_privileged(&["enroll-dir", "--user", user, "--dir", directory])?,
        &["enroll-dir", "--user", user, "--dir", directory],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::parse_user_list;

    #[test]
    fn parses_registered_users() {
        let users = parse_user_list("Registered users:\n  - abdou\n  - root\n");
        assert_eq!(users, vec!["abdou", "root"]);
    }

    #[test]
    fn empty_model_list_is_empty() {
        assert!(parse_user_list("No users with face models registered.\n").is_empty());
    }

    #[test]
    fn duplicate_users_are_removed() {
        let users = parse_user_list("  - abdou\n  - abdou\n");
        assert_eq!(users, vec!["abdou"]);
    }
}
