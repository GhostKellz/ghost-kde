/// Available theme components
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    Aurorae,
    Plasma,
    Kvantum,
    ColorScheme,
    LookAndFeel,
    Sddm,
    Icons,
    Gtk,
    Konsole,
    Ghostty,
    Vivid,
    Fonts,
    Wallpapers,
    Browsers,
    Plymouth,
    Grub,
    Cursors,
    Shell,
    Yakuake,
    Tiling,
}

impl Component {
    pub fn all() -> &'static [Component] {
        &[
            Component::Aurorae,
            Component::Plasma,
            Component::Kvantum,
            Component::ColorScheme,
            Component::LookAndFeel,
            Component::Sddm,
            Component::Icons,
            Component::Gtk,
            Component::Konsole,
            Component::Ghostty,
            Component::Vivid,
            Component::Fonts,
            Component::Wallpapers,
            Component::Browsers,
            Component::Plymouth,
            Component::Grub,
            Component::Cursors,
            Component::Shell,
            Component::Yakuake,
            Component::Tiling,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            Component::Aurorae => "aurorae",
            Component::Plasma => "plasma",
            Component::Kvantum => "kvantum",
            Component::ColorScheme => "color-schemes",
            Component::LookAndFeel => "look-and-feel",
            Component::Sddm => "sddm",
            Component::Icons => "icons",
            Component::Gtk => "gtk",
            Component::Konsole => "konsole",
            Component::Ghostty => "ghostty",
            Component::Vivid => "vivid",
            Component::Fonts => "fonts",
            Component::Wallpapers => "wallpapers",
            Component::Browsers => "browsers",
            Component::Plymouth => "plymouth",
            Component::Grub => "grub",
            Component::Cursors => "cursors",
            Component::Shell => "shell",
            Component::Yakuake => "yakuake",
            Component::Tiling => "tiling",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Component::Aurorae => "Window Decorations (Aurorae)",
            Component::Plasma => "Plasma Desktop Theme",
            Component::Kvantum => "Kvantum Qt Style",
            Component::ColorScheme => "KDE Color Scheme",
            Component::LookAndFeel => "Look & Feel Package",
            Component::Sddm => "SDDM Login Theme",
            Component::Icons => "Icon Theme",
            Component::Gtk => "GTK Theme",
            Component::Konsole => "Konsole Colors",
            Component::Ghostty => "Ghostty Terminal Theme",
            Component::Vivid => "Vivid LS Colors",
            Component::Fonts => "Nerd Fonts",
            Component::Wallpapers => "Wallpapers",
            Component::Browsers => "Browser Themes",
            Component::Plymouth => "Plymouth Boot Splash",
            Component::Grub => "GRUB Bootloader Theme",
            Component::Cursors => "Cursor Theme",
            Component::Shell => "Shell Integration (Zsh/P10k)",
            Component::Yakuake => "Yakuake Skins (4 themes)",
            Component::Tiling => "KWin Tiling (Krohnkite/Polonium/KZones)",
        }
    }

    pub fn requires_root(&self) -> bool {
        matches!(
            self,
            Component::Sddm | Component::Fonts | Component::Plymouth | Component::Grub
        )
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_lowercase().as_str() {
            "aurorae" | "window" | "decorations" => Some(Component::Aurorae),
            "plasma" | "desktop" => Some(Component::Plasma),
            "kvantum" | "qt" => Some(Component::Kvantum),
            "color-schemes" | "colors" | "colorscheme" => Some(Component::ColorScheme),
            "look-and-feel" | "lookandfeel" | "laf" => Some(Component::LookAndFeel),
            "sddm" | "login" => Some(Component::Sddm),
            "icons" | "icon" => Some(Component::Icons),
            "gtk" | "gtk3" | "gtk4" => Some(Component::Gtk),
            "konsole" => Some(Component::Konsole),
            "ghostty" | "terminal" => Some(Component::Ghostty),
            "vivid" | "lscolors" | "ls-colors" => Some(Component::Vivid),
            "fonts" | "nerdfonts" => Some(Component::Fonts),
            "wallpapers" | "wallpaper" | "walls" => Some(Component::Wallpapers),
            "browsers" | "browser" | "firefox" | "chrome" => Some(Component::Browsers),
            "plymouth" | "boot" | "splash" => Some(Component::Plymouth),
            "grub" | "bootloader" => Some(Component::Grub),
            "cursors" | "cursor" | "mouse" => Some(Component::Cursors),
            "shell" | "zsh" | "p10k" | "powerlevel10k" | "starship" => Some(Component::Shell),
            "yakuake" | "dropdown" => Some(Component::Yakuake),
            "tiling" | "kwin" | "krohnkite" | "polonium" | "kzones" => Some(Component::Tiling),
            _ => None,
        }
    }
}

/// Print available components and variants
pub fn list_components() {
    println!("\n  Ghost-KDE Theme Components");
    println!("  ══════════════════════════════════════\n");

    println!("  Variants:");
    println!("    • night  - Tokyo Night (classic dark)");
    println!("    • storm  - Tokyo Night Storm (deeper dark)");
    println!("    • moon   - Tokyo Night Moon (softer dark)\n");

    println!("  Components:");
    for component in Component::all() {
        let root_marker = if component.requires_root() {
            " [root]"
        } else {
            ""
        };
        println!(
            "    • {:15} - {}{}",
            component.name(),
            component.display_name(),
            root_marker
        );
    }

    println!("\n  Panel Layouts:");
    println!("    • windows-centered - Centered taskbar with Arch start button");
    println!("    • gnome-macos      - Top bar with dock\n");
}
