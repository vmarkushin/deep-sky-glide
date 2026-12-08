use anyhow::{Context, Result, ensure};
use directories::{ProjectDirs, UserDirs};
use serde::{Deserialize, Serialize};
#[cfg(target_os = "macos")]
use std::process::Command;
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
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
    pub photo_folder: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: 0.75,
            photo_seconds: 90.0,
            fade_seconds: 6.0,
            frames_per_second: 60,
            photos: vec!["Carina.tif".into(), "Orion.tif".into()],
            photo_folder: None,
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
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self {
                photo_folder: Self::library().filter(|folder| {
                    photos_in_folder(folder).is_ok_and(|photos| !photos.is_empty())
                }),
                ..Self::default()
            },
            Err(e) => return Err(e).with_context(|| format!("Cannot read {}", path.display())),
        };
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            (0.25..=2.0).contains(&self.speed),
            "speed must be between 0.25 and 2"
        );
        ensure!(
            (2.0..=3600.0).contains(&self.photo_seconds),
            "photo_seconds must be between 2 and 3600"
        );
        ensure!(
            (0.5..=30.0).contains(&self.fade_seconds),
            "fade_seconds must be between 0.5 and 30"
        );
        ensure!(
            self.frames_per_second > 0,
            "Frame rate must be a positive whole number"
        );
        ensure!(
            self.photo_folder.is_some() || (1..=32).contains(&self.photos.len()),
            "Choose between 1 and 32 photos"
        );
        Ok(())
    }

    pub fn save(&self, assets: &Path) -> Result<()> {
        use std::io::Write;

        self.validate()?;
        for photo in self.paths(assets)? {
            crate::tiles::Photo::open(photo.clone())
                .with_context(|| format!("Cannot use {}", photo.display()))?;
        }
        let path = Self::path()?;
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        file.write_all(toml::to_string_pretty(self)?.as_bytes())?;
        file.persist(&path)
            .with_context(|| format!("Cannot save {}", path.display()))?;
        Ok(())
    }

    pub fn library() -> Option<PathBuf> {
        Some(UserDirs::new()?.home_dir().join("Pictures/Deep Sky Glide"))
    }

    pub fn paths(&self, assets: &Path) -> Result<Vec<PathBuf>> {
        match &self.photo_folder {
            Some(folder) => {
                let photos = photos_in_folder(folder)?;
                ensure!(!photos.is_empty(), "No TIFF photos in {}", folder.display());
                Ok(photos)
            }
            None => Ok(self.photos.iter().map(|p| assets.join(p)).collect()),
        }
    }

    #[cfg(target_os = "macos")]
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
        let mut command = {
            let mut app = Command::new("open");
            app.args(["-a", "TextEdit"]);
            app
        };
        command
            .arg(&path)
            .spawn()
            .with_context(|| format!("Open {} in a text editor", path.display()))?;
        Ok(())
    }
}

fn photos_in_folder(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut photos = Vec::new();
    for item in folder
        .read_dir()
        .with_context(|| format!("Cannot open {}", folder.display()))?
    {
        let path = item?.path();
        if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("tif") || ext.eq_ignore_ascii_case("tiff"))
            && path.is_file()
        {
            photos.push(path);
        }
    }
    photos.sort_unstable();
    Ok(photos)
}
