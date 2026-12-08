use crate::settings::Settings;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    path::PathBuf,
    process::{Child, Command, Stdio},
};

const CATALOG: &str = include_str!("../scripts/roman_photos.json");

#[derive(Deserialize, Serialize)]
pub struct Photo {
    pub id: String,
    pub title: String,
    pub object: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
}

pub fn catalog() -> Result<Vec<Photo>> {
    serde_json::from_str(CATALOG).context("Could not read the NASA photo catalog")
}

pub fn download_size(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.2} GB", bytes as f64 / 1_000_000_000.0)
    } else if bytes >= 1_000_000 {
        format!("{:.1} MB", bytes as f64 / 1_000_000.0)
    } else {
        format!("{:.0} KB", bytes as f64 / 1_000.0)
    }
}

pub enum Progress {
    Running(String),
    Ready(PathBuf),
    Stopped,
}

pub struct Download {
    child: Child,
    folder: PathBuf,
    output: std::fs::File,
    messages: Vec<u8>,
    _log: tempfile::NamedTempFile,
}

impl Download {
    pub fn start(folder: Option<PathBuf>, quality: u8, photos: &[String]) -> Result<Self> {
        ensure!(!photos.is_empty(), "Choose at least one NASA photo.");
        let folder = folder
            .filter(|path| !path.as_os_str().is_empty())
            .or_else(Settings::library)
            .context("Choose a folder for NASA photos.")?;
        let folder = std::path::absolute(folder)?;
        let log = tempfile::NamedTempFile::new()?;
        let output = log.reopen()?;

        #[cfg(target_os = "windows")]
        let interpreters: &[&[&str]] = &[&["py", "-3"], &["python"]];
        #[cfg(not(target_os = "windows"))]
        let interpreters: &[&[&str]] = &[&["python3"]];
        for (program, args) in interpreters.iter().filter_map(|entry| entry.split_first()) {
            // Ignore Python startup customizations and run only the helper embedded in this build.
            let mut command = Command::new(program);
            command
                .args(args)
                .args(["-I", "-X", "utf8", "-u", "-c"])
                .arg(include_str!("../scripts/prepare_roman.py"))
                .arg("all")
                .arg(&folder)
                .args(["--quality", &quality.to_string(), "--app"])
                .args(["--catalog", CATALOG])
                .args(photos.iter().flat_map(|photo| ["--select", photo.as_str()]))
                .current_dir(std::env::temp_dir())
                .stdin(Stdio::piped())
                .stdout(log.as_file().try_clone()?)
                .stderr(log.as_file().try_clone()?);
            #[cfg(target_os = "macos")]
            command.env(
                "PATH",
                std::env::join_paths(
                    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                        .filter(|path| path.is_absolute())
                        .chain([
                            PathBuf::from("/opt/homebrew/bin"),
                            PathBuf::from("/usr/local/bin"),
                            PathBuf::from("/opt/local/bin"),
                        ]),
                )?,
            );
            #[cfg(target_os = "windows")]
            std::os::windows::process::CommandExt::creation_flags(&mut command, 0x08000000);
            match command.spawn() {
                Ok(child) => {
                    return Ok(Self {
                        child,
                        folder,
                        output,
                        messages: Vec::new(),
                        _log: log,
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error).context("Could not start the NASA downloader"),
            }
        }
        bail!("Install Python 3 and make it available on PATH to download NASA photos.")
    }

    pub fn stop(&mut self) {
        // EOF tells the helper to stop its current command and discard incomplete files.
        self.child.stdin.take();
    }

    pub fn poll(&mut self) -> Result<Progress> {
        let status = self.child.try_wait()?;
        self.output.read_to_end(&mut self.messages)?;
        let output = String::from_utf8_lossy(&self.messages);
        match status {
            None if self.child.stdin.is_none() => {
                Ok(Progress::Running("Stopping download…".into()))
            }
            None => Ok(Progress::Running(
                output
                    .lines()
                    .rev()
                    .find_map(|line| line.strip_prefix("STATUS "))
                    .unwrap_or("Starting NASA download…")
                    .into(),
            )),
            Some(status) if status.success() => Ok(Progress::Ready(self.folder.clone())),
            Some(_) if self.child.stdin.is_none() => Ok(Progress::Stopped),
            Some(_) => bail!(
                "{}",
                output
                    .lines()
                    .rev()
                    .find(|line| !line.trim().is_empty())
                    .unwrap_or("The NASA download failed.")
            ),
        }
    }
}
