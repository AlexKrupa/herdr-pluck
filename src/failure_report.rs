//! Pluck runs in panes and tabs that close when it exits, so its stderr is lost. A failure goes to a
//! Herdr toast and to a log file.

use crate::herdr::client::SocketHerdrClient;
use crate::herdr::context::HerdrContext;
use anyhow::{Context, Result};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const TOAST_TITLE: &str = "Herdr Pluck failed";

pub fn report(error: &anyhow::Error) {
    let message = format!("{error:#}");
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match log_path() {
        Some(path) => {
            let entry = log_entry(SystemTime::now(), &arguments.join(" "), &message);
            if let Err(log_error) = append(&path, &entry) {
                eprintln!("Herdr Pluck: {log_error:#}");
            }
        }
        None => eprintln!("Herdr Pluck: no log file: HOME and XDG_STATE_HOME are not set"),
    }
    let toast = SocketHerdrClient::from_context(&HerdrContext::from_env())
        .and_then(|client| client.show_notification(TOAST_TITLE, &message));
    if let Err(toast_error) = toast {
        eprintln!("Herdr Pluck: failed to show a toast: {toast_error:#}");
    }
}

/// `$XDG_STATE_HOME/herdr-pluck/pluck.log`, with `~/.local/state` as the default state directory.
fn log_path() -> Option<PathBuf> {
    let state_home = std::env::var_os("XDG_STATE_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| Path::new(&home).join(".local/state")))?;
    Some(state_home.join("herdr-pluck").join("pluck.log"))
}

fn log_entry(time: SystemTime, arguments: &str, message: &str) -> String {
    format!(
        "{} herdr-pluck {arguments}\n{message}\n\n",
        humantime::format_rfc3339_seconds(time)
    )
}

fn append(path: &Path, entry: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(entry.as_bytes()))
        .with_context(|| format!("failed to write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn log_entry_has_the_time_the_arguments_and_the_message() {
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);

        let entry = log_entry(time, "pick --snapshot s.json", "The file x does not exist.");

        assert_eq!(
            entry,
            "2027-01-15T08:00:00Z herdr-pluck pick --snapshot s.json\nThe file x does not exist.\n\n"
        );
    }

    #[test]
    fn append_creates_the_directory_and_keeps_earlier_entries() {
        let dir = std::env::temp_dir().join(format!("herdr-pluck-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("state").join("pluck.log");

        append(&path, "first\n").unwrap();
        append(&path, "second\n").unwrap();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "first\nsecond\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
