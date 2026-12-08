use anyhow::{Context, Result, ensure};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub fn app_env(name: &str) -> Option<OsString> {
    std::env::var_os(format!("DEEP_SKY_GLIDE_{name}"))
        .or_else(|| std::env::var_os(format!("ROMAN_GLIDE_{name}")))
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub speed: f64,
    pub photo_seconds: f64,
    pub fade_seconds: f64,
    pub frames_per_second: u32,
    pub photos: Vec<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: 1.0,
            photo_seconds: 90.0,
            fade_seconds: 6.0,
            frames_per_second: 60,
            photos: vec!["Carina.tif".into(), "Orion.tif".into()],
        }
    }
}

impl Settings {
    pub fn path() -> Result<PathBuf> {
        if let Some(path) = app_env("CONFIG") {
            return Ok(path.into());
        }
        // Keep the existing configuration directory after the rename.
        let dirs = ProjectDirs::from("org", "RomanGlide", "RomanGlide")
            .context("No user configuration directory")?;
        Ok(dirs.config_dir().join("settings.toml"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        let config: Self = match fs::read_to_string(&path) {
            Ok(text) => {
                toml::from_str(&text).with_context(|| format!("Cannot parse {}", path.display()))?
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => return Err(e).with_context(|| format!("Cannot read {}", path.display())),
        };
        ensure!(
            (0.25..=2.0).contains(&config.speed),
            "speed must be between 0.25 and 2"
        );
        ensure!(
            (2.0..=3600.0).contains(&config.photo_seconds),
            "photo_seconds must be between 2 and 3600"
        );
        ensure!(
            (0.5..=30.0).contains(&config.fade_seconds),
            "fade_seconds must be between 0.5 and 30"
        );
        ensure!(
            (24..=120).contains(&config.frames_per_second),
            "frames_per_second must be between 24 and 120"
        );
        ensure!(
            (1..=32).contains(&config.photos.len()),
            "Choose between 1 and 32 photos"
        );
        Ok(config)
    }

    pub fn paths(&self, assets: &Path) -> Vec<PathBuf> {
        self.photos.iter().map(|p| assets.join(p)).collect()
    }

    pub fn edit() -> Result<()> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                use std::io::Write;
                writeln!(
                    file,
                    "# Relative photo paths are resolved in the application's Assets directory.\n{}",
                    toml::to_string_pretty(&Self::default())?
                )?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => {
                return Err(error).with_context(|| format!("Cannot create {}", path.display()));
            }
        }
        #[cfg(target_os = "macos")]
        let mut command = {
            let mut app = Command::new("open");
            app.args(["-a", "TextEdit"]);
            app
        };
        #[cfg(target_os = "windows")]
        let mut command = Command::new("notepad.exe");
        #[cfg(target_os = "linux")]
        let mut command = Command::new("xdg-open");
        command
            .arg(&path)
            .spawn()
            .with_context(|| format!("Open {} in a text editor", path.display()))?;
        Ok(())
    }
}
