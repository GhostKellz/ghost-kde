use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub theme_variant: String,
    pub installed_components: Vec<String>,
    pub panel_layout: PanelLayout,
    pub icon_theme: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
pub enum PanelLayout {
    /// Windows-style: centered taskbar with start button
    WindowsCentered,
    /// GNOME/macOS style: top bar with dock
    GnomeMacOS,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme_variant: "night".to_string(),
            installed_components: Vec::new(),
            panel_layout: PanelLayout::WindowsCentered,
            icon_theme: "TokyoNight-SE".to_string(),
        }
    }
}

impl Config {
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("ghost-kde")
            .join("config.toml")
    }

    pub fn load() -> color_eyre::Result<Self> {
        let path = Self::config_path();
        if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            Ok(toml::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> color_eyre::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}

/// Installation paths for KDE components
pub struct InstallPaths {
    pub local_share: PathBuf,
    pub config: PathBuf,
}

impl InstallPaths {
    pub fn new() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("~"));
        Self {
            local_share: home.join(".local/share"),
            config: home.join(".config"),
        }
    }

    pub fn aurorae(&self) -> PathBuf {
        self.local_share.join("aurorae/themes")
    }

    pub fn plasma_desktoptheme(&self) -> PathBuf {
        self.local_share.join("plasma/desktoptheme")
    }

    pub fn color_schemes(&self) -> PathBuf {
        self.local_share.join("color-schemes")
    }

    pub fn kvantum(&self) -> PathBuf {
        self.config.join("Kvantum")
    }

    pub fn icons(&self) -> PathBuf {
        self.local_share.join("icons")
    }

    pub fn sddm(&self) -> PathBuf {
        // SDDM themes typically need root, but we'll prepare in local first
        PathBuf::from("/usr/share/sddm/themes")
    }

    pub fn look_and_feel(&self) -> PathBuf {
        self.local_share.join("plasma/look-and-feel")
    }

    pub fn konsole(&self) -> PathBuf {
        self.local_share.join("konsole")
    }

    pub fn gtk3(&self) -> PathBuf {
        self.local_share.join("themes")
    }

    pub fn gtk4(&self) -> PathBuf {
        self.config.join("gtk-4.0")
    }
}

impl Default for InstallPaths {
    fn default() -> Self {
        Self::new()
    }
}
