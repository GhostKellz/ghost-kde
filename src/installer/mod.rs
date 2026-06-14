mod copy;

use crate::cli::ThemeVariant;
use crate::config::{Config, InstallPaths};
use crate::theme::Component;
use color_eyre::{Result, eyre::eyre};
use std::path::Path;
use std::process::Command;

pub use copy::copy_dir_recursive;

/// Available icon themes that can be installed
#[derive(Debug, Clone)]
pub struct IconTheme {
    pub name: &'static str,
    pub package: &'static str, // pacman/yay package name
    pub git_url: &'static str,
}

impl IconTheme {
    pub const AVAILABLE: &'static [IconTheme] = &[
        IconTheme {
            name: "Papirus",
            package: "papirus-icon-theme",
            git_url: "https://github.com/PapirusDevelopmentTeam/papirus-icon-theme",
        },
        IconTheme {
            name: "Tela",
            package: "tela-icon-theme",
            git_url: "https://github.com/vinceliuice/Tela-icon-theme",
        },
        IconTheme {
            name: "WhiteSur",
            package: "whitesur-icon-theme-git",
            git_url: "https://github.com/vinceliuice/WhiteSur-icon-theme",
        },
        IconTheme {
            name: "Dracula",
            package: "dracula-icons-git",
            git_url: "https://github.com/m4thewz/dracula-icons",
        },
        IconTheme {
            name: "Colloid",
            package: "colloid-icon-theme-git",
            git_url: "https://github.com/vinceliuice/Colloid-icon-theme",
        },
    ];
}

/// Available cursor themes that can be installed
#[derive(Debug, Clone)]
pub struct CursorTheme {
    pub name: &'static str,
    pub package: &'static str,
}

impl CursorTheme {
    pub const AVAILABLE: &'static [CursorTheme] = &[
        CursorTheme {
            name: "Bibata-Modern-Classic",
            package: "bibata-cursor-theme",
        },
        CursorTheme {
            name: "Capitaine",
            package: "capitaine-cursors",
        },
        CursorTheme {
            name: "Vimix",
            package: "vimix-cursors",
        },
        CursorTheme {
            name: "Catppuccin-Mocha-Dark",
            package: "catppuccin-cursors-mocha",
        },
    ];

    /// Get default cursor theme for Tokyo Night
    pub fn default() -> &'static str {
        "Bibata-Modern-Classic"
    }
}

/// Available Yakuake skins that can be installed
#[derive(Debug, Clone)]
pub struct YakuakeSkin {
    pub name: &'static str,
    pub git_url: &'static str,
    pub is_bundled: bool,
}

impl YakuakeSkin {
    pub const AVAILABLE: &'static [YakuakeSkin] = &[
        YakuakeSkin {
            name: "GhostTokyoNight",
            git_url: "",
            is_bundled: true,
        },
        YakuakeSkin {
            name: "Slot-Dark",
            git_url: "https://github.com/diegons490/Yakuake-Slot-Dark",
            is_bundled: false,
        },
        YakuakeSkin {
            name: "Qogir-Materia-Dark",
            git_url: "https://github.com/diegons490/Yakuake-Qogir-Materia-Dark",
            is_bundled: false,
        },
        YakuakeSkin {
            name: "Sweet",
            git_url: "https://github.com/VitoFe/yakuake-sweet-skin",
            is_bundled: false,
        },
    ];
}

/// Available KWin tiling scripts that can be installed
#[derive(Debug, Clone)]
pub struct TilingScript {
    pub name: &'static str,
    pub git_url: &'static str,
    pub aur_package: &'static str,
}

impl TilingScript {
    pub const AVAILABLE: &'static [TilingScript] = &[
        TilingScript {
            name: "krohnkite",
            git_url: "https://github.com/anametologin/krohnkite",
            aur_package: "kwin-scripts-krohnkite",
        },
        TilingScript {
            name: "polonium",
            git_url: "https://github.com/zeroxoneafour/polonium",
            aur_package: "kwin-scripts-polonium",
        },
        TilingScript {
            name: "kzones",
            git_url: "https://github.com/gerritdevriese/kzones",
            aur_package: "kwin-scripts-kzones",
        },
    ];
}

/// Get the theme name for a variant (e.g., "night" -> "GhostTokyoNight")
fn theme_name(variant: &ThemeVariant) -> String {
    match variant {
        ThemeVariant::Night => "GhostTokyoNight".to_string(),
        ThemeVariant::Storm => "GhostTokyoStorm".to_string(),
        ThemeVariant::Moon => "GhostTokyoMoon".to_string(),
    }
}

/// Get the look-and-feel package name
fn laf_name(variant: &ThemeVariant) -> String {
    match variant {
        ThemeVariant::Night => "org.kde.ghosttokyonight".to_string(),
        ThemeVariant::Storm => "org.kde.ghosttokyostorm".to_string(),
        ThemeVariant::Moon => "org.kde.ghosttokyomoon".to_string(),
    }
}

/// Get the SDDM theme name
fn sddm_theme_name(variant: &ThemeVariant) -> String {
    match variant {
        ThemeVariant::Night => "ghost-tokyonight".to_string(),
        ThemeVariant::Storm => "ghost-tokyostorm".to_string(),
        ThemeVariant::Moon => "ghost-tokyomoon".to_string(),
    }
}

/// Install theme components
pub fn install(
    variant: &ThemeVariant,
    component: Option<&str>,
    translucent: bool,
    opacity: u8,
) -> Result<()> {
    let paths = InstallPaths::new();
    let source_dir = find_source_dir()?;

    println!("\n  Installing Ghost-KDE ({})\n", variant);

    let components: Vec<Component> = if let Some(name) = component {
        vec![Component::from_name(name).ok_or_else(|| eyre!("Unknown component: {}", name))?]
    } else {
        Component::all().to_vec()
    };

    for comp in &components {
        if comp.requires_root() && !is_root() {
            println!("  ⚠ Skipping {} (requires root)", comp.display_name());
            continue;
        }

        print!("  • Installing {}...", comp.display_name());
        match install_component(&source_dir, &paths, variant, comp, translucent) {
            Ok(_) => println!(" ✓"),
            Err(e) => println!(" ✗ ({})", e),
        }
    }

    // Apply the translucent "glass" effect to the components we just installed.
    if translucent {
        print!("  • Applying glass effect ({}% opacity)...", opacity);
        match apply_translucency(&paths, variant, opacity, &components) {
            Ok(_) => println!(" ✓"),
            Err(e) => println!(" ✗ ({})", e),
        }
    }

    // Save config
    let mut config = Config::load().unwrap_or_default();
    config.theme_variant = variant.to_string();
    config.installed_components = components.iter().map(|c| c.name().to_string()).collect();
    config.translucent = translucent;
    config.opacity = opacity;
    config.save()?;

    println!("\n  Installation complete!");
    println!("  Run 'ghost-kde apply' to activate the theme.\n");

    Ok(())
}

/// Apply the installed theme to the current session
pub fn apply(variant: &ThemeVariant, translucent: bool, opacity: u8) -> Result<()> {
    println!("\n  Applying Ghost-KDE ({}) theme...\n", variant);

    let name = theme_name(variant);
    let laf = laf_name(variant);

    // Apply Look and Feel (this sets most things at once)
    print!("  • Applying Look & Feel...");
    if run_command("plasma-apply-lookandfeel", &["-a", &laf]) {
        println!(" ✓");
    } else {
        println!(" ✗ (plasma-apply-lookandfeel not found or failed)");
    }

    // Apply Color Scheme
    print!("  • Applying Color Scheme...");
    if run_command("plasma-apply-colorscheme", &[&name]) {
        println!(" ✓");
    } else {
        println!(" ✗");
    }

    // Apply Kvantum theme
    print!("  • Applying Kvantum theme...");
    if run_command("kvantummanager", &["--set", &name]) {
        println!(" ✓");
    } else {
        // Try kwriteconfig6 as fallback
        let kvantum_conf = dirs::config_dir()
            .unwrap_or_default()
            .join("Kvantum/kvantum.kvconfig");
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&kvantum_conf)
        {
            use std::io::Write;
            let _ = writeln!(file, "[General]\ntheme={}", name);
            println!(" ✓ (via config)");
        } else {
            println!(" ✗");
        }
    }

    // Set Aurorae window decoration
    print!("  • Applying Window Decoration...");
    let aurorae_theme = format!("__aurorae__svg__{}", name);
    if run_kwriteconfig("kwinrc", "org.kde.kdecoration2", "theme", &aurorae_theme) {
        // Reload KWin
        reload_kwin();
        println!(" ✓");
    } else {
        println!(" ✗");
    }

    // Set icon theme (default to Papirus-Dark)
    print!("  • Applying Icon Theme...");
    if run_command("plasma-apply-desktoptheme", &["Papirus-Dark"]) {
        println!(" ✓");
    } else if run_kwriteconfig("kdeglobals", "Icons", "Theme", "Papirus-Dark") {
        println!(" ✓ (via config)");
    } else {
        println!(" ✗");
    }

    // Set Konsole profile
    print!("  • Setting Konsole color scheme...");
    let konsole_profile = format!("{}.colorscheme", name);
    if run_kwriteconfig(
        "konsolerc",
        "Desktop Entry",
        "DefaultProfile",
        &konsole_profile,
    ) {
        println!(" ✓");
    } else {
        println!(" ✗");
    }

    // Translucent "glass" effect: enable KWin blur and re-inject opacity into
    // the installed component configs so a bare `apply` reflects the setting.
    if translucent {
        print!("  • Enabling glass effect ({}% opacity)...", opacity);
        let paths = InstallPaths::new();
        let installed: Vec<Component> = Config::load()
            .map(|c| {
                c.installed_components
                    .iter()
                    .filter_map(|n| Component::from_name(n))
                    .collect()
            })
            .unwrap_or_else(|_| Component::all().to_vec());
        let _ = apply_translucency(&paths, variant, opacity, &installed);
        if run_kwriteconfig("kwinrc", "Plugins", "blurEnabled", "true") {
            reload_kwin();
            println!(" ✓");
        } else {
            println!(" ✗ (could not enable KWin blur)");
        }
    }

    println!("\n  Theme applied!");
    println!("  You may need to log out and back in for all changes to take effect.\n");

    Ok(())
}

/// Run a command and return success status
fn run_command(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd)
        .args(args)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Write a KDE config value using kwriteconfig6 (Plasma 6).
fn run_kwriteconfig(file: &str, group: &str, key: &str, value: &str) -> bool {
    Command::new("kwriteconfig6")
        .args(["--file", file, "--group", group, "--key", key, value])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Ask KWin to reload its configuration so new decorations, scripts, or
/// settings take effect (Plasma 6 uses the versioned `qdbus6` binary).
fn reload_kwin() {
    let _ = Command::new("qdbus6")
        .args(["org.kde.KWin", "/KWin", "reconfigure"])
        .output();
}

/// Create the parent directory of `path` if it has one.
fn create_parent_dir(path: impl AsRef<Path>) -> Result<()> {
    if let Some(parent) = path.as_ref().parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

/// Inject the translucent "glass" effect into the installed component configs.
///
/// `opacity` is the desired window opacity as a percentage (0-100); each
/// surface translates it into its own representation. Idempotent: re-running
/// with a different value simply rewrites the same keys.
fn apply_translucency(
    paths: &InstallPaths,
    variant: &ThemeVariant,
    opacity: u8,
    components: &[Component],
) -> Result<()> {
    let opacity = opacity.min(100);
    let name = theme_name(variant);

    for comp in components {
        match comp {
            Component::Kvantum => {
                let cfg = paths.kvantum().join(&name).join(format!("{name}.kvconfig"));
                if cfg.exists() {
                    set_kvantum_opacity(&cfg, opacity)?;
                }
            }
            Component::Konsole => {
                let scheme = paths.konsole().join(format!("{name}.colorscheme"));
                if scheme.exists() {
                    set_konsole_opacity(&scheme, opacity)?;
                }
            }
            Component::Aurorae => {
                let svg = paths.aurorae().join(&name).join("decoration.svg");
                if svg.exists() {
                    set_aurorae_opacity(&svg, opacity)?;
                }
            }
            Component::Ghostty => {
                write_ghostty_glass(&paths.config.join("ghostty"), opacity)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Set Kvantum's `reduce_window_opacity` (a *reduction* percentage, so the
/// stored value is `100 - opacity`).
fn set_kvantum_opacity(path: &Path, opacity: u8) -> Result<()> {
    let reduce = 100u8.saturating_sub(opacity);
    let content = std::fs::read_to_string(path)?;
    let trailing_newline = content.ends_with('\n');
    let mut joined = content
        .lines()
        .map(|line| {
            if line.trim_start().starts_with("reduce_window_opacity") {
                format!("reduce_window_opacity={reduce}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    if trailing_newline {
        joined.push('\n');
    }
    std::fs::write(path, joined)?;
    Ok(())
}

/// Set a Konsole colorscheme's `[General]` `Opacity` (0.0-1.0) and enable `Blur`.
fn set_konsole_opacity(path: &Path, opacity: u8) -> Result<()> {
    let frac = format!("{:.2}", f32::from(opacity) / 100.0);
    let content = std::fs::read_to_string(path)?;
    let trailing_newline = content.ends_with('\n');
    let mut joined = content
        .lines()
        .map(|line| {
            let trimmed = line.trim_start();
            if trimmed.starts_with("Opacity=") {
                format!("Opacity={frac}")
            } else if trimmed.starts_with("Blur=") {
                "Blur=true".to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    if trailing_newline {
        joined.push('\n');
    }
    std::fs::write(path, joined)?;
    Ok(())
}

/// Add `fill-opacity` to the Aurorae titlebar rects so KWin's blur shows
/// through. Targets only the titlebar elements, leaving buttons opaque.
fn set_aurorae_opacity(path: &Path, opacity: u8) -> Result<()> {
    let frac = format!("{:.2}", f32::from(opacity) / 100.0);
    let content = std::fs::read_to_string(path)?;
    let trailing_newline = content.ends_with('\n');
    let mut joined = content
        .lines()
        .map(|line| {
            if line.contains("id=\"decoration-top-active\"")
                || line.contains("id=\"decoration-top-inactive\"")
            {
                set_svg_fill_opacity(line, &frac)
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    if trailing_newline {
        joined.push('\n');
    }
    std::fs::write(path, joined)?;
    Ok(())
}

/// Insert or replace a `fill-opacity="..."` attribute on a single SVG element
/// line. Idempotent.
fn set_svg_fill_opacity(line: &str, frac: &str) -> String {
    let attr = format!("fill-opacity=\"{frac}\"");
    if let Some(start) = line.find("fill-opacity=\"") {
        // Replace the existing value.
        let after = &line[start + "fill-opacity=\"".len()..];
        if let Some(end) = after.find('"') {
            let tail = &after[end + 1..];
            return format!("{}{attr}{tail}", &line[..start]);
        }
        line.to_string()
    } else if let Some(pos) = line.find("/>") {
        // Insert before the self-closing bracket.
        format!("{} {attr}{}", &line[..pos].trim_end(), &line[pos..])
    } else {
        line.to_string()
    }
}

/// Write the opt-in Ghostty glass fragment. The user includes it from their
/// own config with `config-file = ghost-glass.conf`; we never edit their
/// main config.
fn write_ghostty_glass(ghostty_dir: &Path, opacity: u8) -> Result<()> {
    let frac = format!("{:.2}", f32::from(opacity) / 100.0);
    std::fs::create_dir_all(ghostty_dir)?;
    let body = format!(
        "# Ghost KDE glass effect.\n\
         # Opt in by adding this line to your Ghostty config:\n\
         #   config-file = ghost-glass.conf\n\
         background-opacity = {frac}\n\
         background-blur = true\n"
    );
    std::fs::write(ghostty_dir.join("ghost-glass.conf"), body)?;
    Ok(())
}

/// Uninstall theme components
pub fn uninstall(component: Option<&str>) -> Result<()> {
    let paths = InstallPaths::new();
    let config = Config::load()?;

    println!("\n  Uninstalling Ghost-KDE\n");

    let components: Vec<Component> = if let Some(name) = component {
        vec![Component::from_name(name).ok_or_else(|| eyre!("Unknown component: {}", name))?]
    } else {
        config
            .installed_components
            .iter()
            .filter_map(|n| Component::from_name(n))
            .collect()
    };

    for comp in &components {
        print!("  • Removing {}...", comp.display_name());
        match uninstall_component(&paths, comp, &config.theme_variant) {
            Ok(_) => println!(" ✓"),
            Err(e) => println!(" ✗ ({})", e),
        }
    }

    println!("\n  Uninstallation complete!\n");
    Ok(())
}

/// Show installation status
pub fn status() -> Result<()> {
    let config = Config::load()?;
    let paths = InstallPaths::new();

    println!("\n  Ghost-KDE Status");
    println!("  ══════════════════════════════════════\n");

    println!("  Variant: {}", config.theme_variant);
    println!("  Panel Layout: {:?}", config.panel_layout);
    println!("  Icon Theme: {}\n", config.icon_theme);

    println!("  Components:");
    for component in Component::all() {
        let installed = check_component_installed(&paths, component, &config.theme_variant);
        let status = if installed { "✓" } else { "✗" };
        println!("    {} {}", status, component.display_name());
    }

    println!();
    Ok(())
}

fn install_component(
    source: &Path,
    paths: &InstallPaths,
    variant: &ThemeVariant,
    component: &Component,
    translucent: bool,
) -> Result<()> {
    let name = theme_name(variant);

    match component {
        Component::Aurorae => {
            let src = source.join("aurorae").join(&name);
            let dst = paths.aurorae().join(&name);
            create_parent_dir(&dst)?;
            copy_dir_recursive(&src, &dst)?;
        }
        Component::Plasma => {
            // Plasma desktop theme - currently we use defaults, but copy if exists
            let src = source.join("plasma/desktoptheme").join(&name);
            if src.exists() {
                let dst = paths.plasma_desktoptheme().join(&name);
                create_parent_dir(&dst)?;
                copy_dir_recursive(&src, &dst)?;
            }
        }
        Component::Kvantum => {
            let src = source.join("kvantum").join(&name);
            let dst = paths.kvantum().join(&name);
            create_parent_dir(&dst)?;
            copy_dir_recursive(&src, &dst)?;
        }
        Component::LookAndFeel => {
            let laf = laf_name(variant);
            let src = source.join("look-and-feel").join(&laf);
            let dst = paths.look_and_feel().join(&laf);
            create_parent_dir(&dst)?;
            copy_dir_recursive(&src, &dst)?;
        }
        Component::ColorScheme => {
            let src = source.join("color-schemes");
            if src.exists() {
                let dst = paths.color_schemes();
                std::fs::create_dir_all(&dst)?;
                // Copy all .colors files
                for entry in std::fs::read_dir(&src)? {
                    let entry = entry?;
                    let path = entry.path();
                    if path.extension().is_some_and(|e| e == "colors")
                        && let Some(name) = path.file_name()
                    {
                        std::fs::copy(&path, dst.join(name))?;
                    }
                }
            }
        }
        Component::Icons => {
            // Try package manager first, then fallback to manual install
            install_icon_theme("Papirus")?;
        }
        Component::Sddm => {
            let sddm_name = sddm_theme_name(variant);
            let src = source.join("sddm").join(&sddm_name);
            if src.exists() && is_root() {
                let dst = paths.sddm().join(&sddm_name);
                copy_dir_recursive(&src, &dst)?;
            } else if src.exists() {
                // Copy to local share for user to manually install with sudo
                let dst = paths.local_share.join("sddm/themes").join(&sddm_name);
                create_parent_dir(&dst)?;
                copy_dir_recursive(&src, &dst)?;
            }
        }
        Component::Gtk => {
            // Install Tokyonight GTK theme
            install_gtk_theme(variant)?;
        }
        Component::Konsole => {
            let src = source.join("konsole");
            if src.exists() {
                let dst = paths.konsole();
                std::fs::create_dir_all(&dst)?;
                // Copy all .colorscheme and .profile files
                for entry in std::fs::read_dir(&src)? {
                    let entry = entry?;
                    let path = entry.path();
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                    if ext == "colorscheme" || ext == "profile" {
                        let dest_file = dst.join(path.file_name().unwrap());
                        std::fs::copy(&path, &dest_file)?;
                    }
                }
            }
        }
        Component::Ghostty => {
            let src = source.join("ghostty");
            if src.exists() {
                let dst = paths.config.join("ghostty/themes");
                std::fs::create_dir_all(&dst)?;
                // Copy all theme files
                for entry in std::fs::read_dir(&src)? {
                    let entry = entry?;
                    let path = entry.path();
                    if path.is_file() {
                        let dest_file = dst.join(path.file_name().unwrap());
                        std::fs::copy(&path, &dest_file)?;
                    }
                }
            }
        }
        Component::Vivid => {
            let src = source.join("vivid");
            if src.exists() {
                let dst = paths.config.join("vivid/themes");
                std::fs::create_dir_all(&dst)?;
                // Copy all .yml theme files
                for entry in std::fs::read_dir(&src)? {
                    let entry = entry?;
                    let path = entry.path();
                    if path.extension().is_some_and(|e| e == "yml")
                        && let Some(name) = path.file_name()
                    {
                        std::fs::copy(&path, dst.join(name))?;
                    }
                }
            }
        }
        Component::Fonts => {
            // Install JetBrains Mono Nerd Font via package manager
            install_fonts()?;
        }
        Component::Wallpapers => {
            let src = source.join("wallpapers");
            if src.exists() {
                let dst = paths.local_share.join("wallpapers/ghost-kde");
                std::fs::create_dir_all(&dst)?;
                copy_dir_recursive(&src, &dst)?;
            }
        }
        Component::Browsers => {
            // Install Firefox userChrome/userContent CSS
            let src = source.join("firefox");
            if src.exists() {
                // Try to find Firefox profile directory
                // When the glass effect is on, prefer the translucent
                // stylesheet but still install it as `userChrome.css`.
                let chrome_src = if translucent && src.join("userChrome-glass.css").exists() {
                    "userChrome-glass.css"
                } else {
                    "userChrome.css"
                };
                if let Some(firefox_profiles) = find_firefox_profiles() {
                    for profile_path in firefox_profiles {
                        let chrome_dir = profile_path.join("chrome");
                        std::fs::create_dir_all(&chrome_dir)?;

                        let src_chrome = src.join(chrome_src);
                        if src_chrome.exists() {
                            std::fs::copy(&src_chrome, chrome_dir.join("userChrome.css"))?;
                        }
                        let src_content = src.join("userContent.css");
                        if src_content.exists() {
                            std::fs::copy(&src_content, chrome_dir.join("userContent.css"))?;
                        }
                    }
                } else {
                    // Copy to local share for manual installation
                    let dst = paths.local_share.join("ghost-kde/firefox");
                    std::fs::create_dir_all(&dst)?;
                    copy_dir_recursive(&src, &dst)?;
                }
            }

            // Stage the Chromium/Brave color theme for manual loading
            // (Chromium themes must be loaded by the browser, not copied into
            // place). Color only - Chromium has no translucent-chrome support.
            let chrome_theme = sddm_theme_name(variant);
            let chrome_src = source.join("browsers/chrome").join(&chrome_theme);
            if chrome_src.exists() {
                let dst = paths
                    .local_share
                    .join("ghost-kde/chrome-themes")
                    .join(&chrome_theme);
                create_parent_dir(&dst)?;
                copy_dir_recursive(&chrome_src, &dst)?;
            }
        }
        Component::Plymouth => {
            // Plymouth boot splash theme (requires root)
            let src = source.join("plymouth/ghost-tokyonight");
            if src.exists() && is_root() {
                let dst = std::path::Path::new("/usr/share/plymouth/themes/ghost-tokyonight");
                std::fs::create_dir_all(dst)?;
                copy_dir_recursive(&src, dst)?;

                // Update plymouth default theme
                let _ = Command::new("plymouth-set-default-theme")
                    .args(["ghost-tokyonight"])
                    .output();

                // Rebuild initramfs (Arch Linux)
                let _ = Command::new("mkinitcpio").args(["-P"]).output();
            } else if src.exists() {
                // Copy to local share for user to manually install
                let dst = paths.local_share.join("plymouth/themes/ghost-tokyonight");
                create_parent_dir(&dst)?;
                copy_dir_recursive(&src, &dst)?;
            }
        }
        Component::Grub => {
            // GRUB bootloader theme (requires root)
            let src = source.join("grub/ghost-tokyonight");
            if src.exists() && is_root() {
                let dst = std::path::Path::new("/boot/grub/themes/ghost-tokyonight");
                std::fs::create_dir_all(dst)?;
                copy_dir_recursive(&src, dst)?;

                // Update GRUB config to use the theme
                let grub_theme_line = "GRUB_THEME=\"/boot/grub/themes/ghost-tokyonight/theme.txt\"";
                let grub_default = std::path::Path::new("/etc/default/grub");

                if grub_default.exists()
                    && let Ok(content) = std::fs::read_to_string(grub_default)
                    && !content.contains("ghost-tokyonight")
                {
                    // Append theme line (user should run update-grub after)
                    let _ = std::fs::OpenOptions::new()
                        .append(true)
                        .open(grub_default)
                        .and_then(|mut f| {
                            use std::io::Write;
                            writeln!(f, "\n# Ghost KDE Theme")?;
                            writeln!(f, "{}", grub_theme_line)
                        });
                }

                // Regenerate GRUB config
                let _ = Command::new("grub-mkconfig")
                    .args(["-o", "/boot/grub/grub.cfg"])
                    .output();
            } else if src.exists() {
                // Copy to local share for user to manually install
                let dst = paths.local_share.join("grub/themes/ghost-tokyonight");
                create_parent_dir(&dst)?;
                copy_dir_recursive(&src, &dst)?;
            }
        }
        Component::Cursors => {
            // Install cursor theme via package manager
            install_cursor_theme(CursorTheme::default())?;
        }
        Component::Shell => {
            // Install shell configuration snippets
            let src = source.join("shell");
            if src.exists() {
                let dst = paths.config.join("ghost-kde/shell");
                std::fs::create_dir_all(&dst)?;
                copy_dir_recursive(&src, &dst)?;

                // Also copy starship config if starship is installed
                if Command::new("starship")
                    .arg("--version")
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false)
                {
                    let starship_src = src.join("starship-tokyonight.toml");
                    if starship_src.exists() {
                        let starship_dst = paths.config.join("starship-ghost-tokyonight.toml");
                        let _ = std::fs::copy(&starship_src, &starship_dst);
                    }
                }
            }
        }
        Component::Yakuake => {
            // Install all Yakuake skins
            let skins_dir = paths.local_share.join("yakuake/kns_skins");
            std::fs::create_dir_all(&skins_dir)?;

            for skin in YakuakeSkin::AVAILABLE {
                if skin.is_bundled {
                    // Copy bundled skin
                    let src = source.join(format!("yakuake/{}", skin.name));
                    if src.exists() {
                        let dst = skins_dir.join(skin.name);
                        copy_dir_recursive(&src, &dst)?;
                    }
                } else {
                    // Clone from git
                    let dst = skins_dir.join(skin.name);
                    if !dst.exists() {
                        let _ = Command::new("git")
                            .args(["clone", "--depth=1", skin.git_url, dst.to_str().unwrap()])
                            .output();
                    }
                }
            }
        }
        Component::Tiling => {
            // Install KWin tiling scripts (Krohnkite, Polonium, KZones)
            install_tiling_scripts(paths)?;

            // Copy our tiling configuration if bundled
            let src = source.join("tiling");
            if src.exists() {
                let dst = paths.config.join("ghost-kde/tiling");
                std::fs::create_dir_all(&dst)?;
                copy_dir_recursive(&src, &dst)?;
            }
        }
    }

    Ok(())
}

/// Install icon theme using package manager or git
pub fn install_icon_theme(name: &str) -> Result<()> {
    let theme = IconTheme::AVAILABLE
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| eyre!("Unknown icon theme: {}", name))?;

    // Try pacman first
    if Command::new("pacman")
        .args(["-Qi", theme.package])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return Ok(()); // Already installed
    }

    // Try to install with yay (AUR helper)
    if Command::new("yay")
        .args(["-S", "--noconfirm", theme.package])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        return Ok(());
    }

    // Try paru
    if Command::new("paru")
        .args(["-S", "--noconfirm", theme.package])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        return Ok(());
    }

    // Fallback: clone and run install script
    let temp_dir = std::env::temp_dir().join("ghost-kde-icons");
    let _ = std::fs::remove_dir_all(&temp_dir);

    Command::new("git")
        .args([
            "clone",
            "--depth=1",
            theme.git_url,
            temp_dir.to_str().unwrap(),
        ])
        .status()?;

    // Run install script if exists
    let install_script = temp_dir.join("install.sh");
    if install_script.exists() {
        Command::new("bash")
            .args([install_script.to_str().unwrap()])
            .current_dir(&temp_dir)
            .status()?;
    }

    let _ = std::fs::remove_dir_all(&temp_dir);
    Ok(())
}

/// Install cursor theme using package manager
fn install_cursor_theme(name: &str) -> Result<()> {
    let theme = CursorTheme::AVAILABLE
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| eyre!("Unknown cursor theme: {}", name))?;

    // Check if already installed
    let icons_dir = dirs::data_dir().unwrap_or_default().join("icons");
    if icons_dir.join(theme.name).exists() {
        return Ok(()); // Already installed
    }

    // Try pacman first
    if Command::new("pacman")
        .args(["-Qi", theme.package])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return Ok(()); // Already installed via package
    }

    // Try to install with yay (AUR helper)
    if Command::new("yay")
        .args(["-S", "--noconfirm", theme.package])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        return Ok(());
    }

    // Try paru
    if Command::new("paru")
        .args(["-S", "--noconfirm", theme.package])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        return Ok(());
    }

    // Fallback: try to install Bibata from releases
    if name.contains("Bibata") {
        let temp_dir = std::env::temp_dir().join("ghost-kde-cursors");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir)?;

        // Download latest Bibata release
        let tarball = temp_dir.join("bibata.tar.xz");
        let url = "https://github.com/ful1e5/Bibata_Cursor/releases/latest/download/Bibata-Modern-Classic.tar.xz";

        if Command::new("curl")
            .args(["-L", "-o", tarball.to_str().unwrap(), url])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            // Extract to icons directory
            std::fs::create_dir_all(&icons_dir)?;
            let _ = Command::new("tar")
                .args([
                    "-xf",
                    tarball.to_str().unwrap(),
                    "-C",
                    icons_dir.to_str().unwrap(),
                ])
                .status();
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    Ok(())
}

/// Install GTK theme (Tokyonight)
fn install_gtk_theme(variant: &ThemeVariant) -> Result<()> {
    let temp_dir = std::env::temp_dir().join("ghost-kde-gtk");
    let _ = std::fs::remove_dir_all(&temp_dir);

    // Clone the Tokyonight GTK theme
    let clone_result = Command::new("git")
        .args([
            "clone",
            "--depth=1",
            "https://github.com/Fausto-Korpsvart/Tokyonight-GTK-Theme.git",
            temp_dir.to_str().unwrap(),
        ])
        .output();

    if clone_result.is_err() || !clone_result.as_ref().unwrap().status.success() {
        let _ = std::fs::remove_dir_all(&temp_dir);
        return Err(eyre!("Failed to clone GTK theme repository"));
    }

    // Run the install script with Dark variant
    let color = match variant {
        ThemeVariant::Night | ThemeVariant::Storm | ThemeVariant::Moon => "-Dark",
    };

    let install_script = temp_dir.join("themes/install.sh");
    if install_script.exists() {
        let result = Command::new("bash")
            .args([
                install_script.to_str().unwrap(),
                "-c",
                color,
                "-t",
                "default",
            ])
            .current_dir(temp_dir.join("themes"))
            .output();

        if result.is_err() || !result.as_ref().unwrap().status.success() {
            // Try with just the color option
            let _ = Command::new("bash")
                .args([install_script.to_str().unwrap(), color])
                .current_dir(temp_dir.join("themes"))
                .output();
        }
    }

    let _ = std::fs::remove_dir_all(&temp_dir);
    Ok(())
}

/// Install KWin tiling scripts
fn install_tiling_scripts(paths: &InstallPaths) -> Result<()> {
    let kwin_scripts_dir = paths.local_share.join("kwin/scripts");
    std::fs::create_dir_all(&kwin_scripts_dir)?;

    for script in TilingScript::AVAILABLE {
        let script_dir = kwin_scripts_dir.join(script.name);

        // Skip if already installed
        if script_dir.exists() {
            continue;
        }

        // Try package manager first (AUR)
        let mut installed = false;

        // Check if already installed via package
        if Command::new("pacman")
            .args(["-Qi", script.aur_package])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            installed = true;
        }

        // Try yay
        if !installed
            && Command::new("yay")
                .args(["-S", "--noconfirm", script.aur_package])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        {
            installed = true;
        }

        // Try paru
        if !installed
            && Command::new("paru")
                .args(["-S", "--noconfirm", script.aur_package])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        {
            installed = true;
        }

        // Fallback: clone from git and install manually
        if !installed {
            let temp_dir = std::env::temp_dir().join(format!("ghost-kde-{}", script.name));
            let _ = std::fs::remove_dir_all(&temp_dir);

            if Command::new("git")
                .args([
                    "clone",
                    "--depth=1",
                    script.git_url,
                    temp_dir.to_str().unwrap(),
                ])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
            {
                // Check for Makefile (Krohnkite style)
                let makefile = temp_dir.join("Makefile");
                if makefile.exists() {
                    let _ = Command::new("make").current_dir(&temp_dir).status();
                    let _ = Command::new("make")
                        .args(["install"])
                        .current_dir(&temp_dir)
                        .env("HOME", dirs::home_dir().unwrap_or_default())
                        .status();
                } else {
                    // Direct copy for simpler packages
                    let contents_dir = temp_dir.join("contents");
                    if contents_dir.exists() {
                        std::fs::create_dir_all(&script_dir)?;
                        copy_dir_recursive(&temp_dir, &script_dir)?;
                    } else {
                        // Try to find the package structure
                        let pkg_dir = temp_dir.join("package");
                        if pkg_dir.exists() {
                            copy_dir_recursive(&pkg_dir, &script_dir)?;
                        } else {
                            copy_dir_recursive(&temp_dir, &script_dir)?;
                        }
                    }
                }
            }

            let _ = std::fs::remove_dir_all(&temp_dir);
        }
    }

    // Enable Krohnkite by default (the main tiling engine)
    if kwin_scripts_dir.join("krohnkite").exists() {
        // Enable Krohnkite in kwinrc
        let _ = run_kwriteconfig("kwinrc", "Plugins", "krohnkiteEnabled", "true");
    }

    // Reload KWin to pick up new scripts
    reload_kwin();

    Ok(())
}

/// Install fonts
fn install_fonts() -> Result<()> {
    // Try to install JetBrains Mono Nerd Font
    let packages = ["ttf-jetbrains-mono-nerd", "ttf-jetbrains-mono"];

    for pkg in packages {
        if Command::new("pacman")
            .args(["-Qi", pkg])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Ok(()); // Already installed
        }
    }

    // Try to install
    for pkg in packages {
        if Command::new("sudo")
            .args(["pacman", "-S", "--noconfirm", pkg])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            return Ok(());
        }
    }

    Ok(())
}

fn uninstall_component(paths: &InstallPaths, component: &Component, variant: &str) -> Result<()> {
    let remove_if_exists = |path: &Path| -> Result<()> {
        if path.exists() {
            if path.is_dir() {
                std::fs::remove_dir_all(path)?;
            } else {
                std::fs::remove_file(path)?;
            }
        }
        Ok(())
    };

    // Convert variant string to theme name
    let name = match variant.to_lowercase().as_str() {
        "night" => "GhostTokyoNight",
        "storm" => "GhostTokyoStorm",
        "moon" => "GhostTokyoMoon",
        _ => variant,
    };

    let laf = match variant.to_lowercase().as_str() {
        "night" => "org.kde.ghosttokyonight",
        "storm" => "org.kde.ghosttokyostorm",
        "moon" => "org.kde.ghosttokyomoon",
        _ => variant,
    };

    match component {
        Component::Aurorae => remove_if_exists(&paths.aurorae().join(name))?,
        Component::Plasma => remove_if_exists(&paths.plasma_desktoptheme().join(name))?,
        Component::Kvantum => remove_if_exists(&paths.kvantum().join(name))?,
        Component::LookAndFeel => remove_if_exists(&paths.look_and_feel().join(laf))?,
        Component::ColorScheme => {
            for variant_name in ["GhostTokyoNight", "GhostTokyoStorm", "GhostTokyoMoon"] {
                let file = paths
                    .color_schemes()
                    .join(format!("{}.colors", variant_name));
                let _ = std::fs::remove_file(file);
            }
        }
        Component::Konsole => {
            for variant_name in ["GhostTokyoNight", "GhostTokyoStorm", "GhostTokyoMoon"] {
                let file = paths
                    .konsole()
                    .join(format!("{}.colorscheme", variant_name));
                let _ = std::fs::remove_file(file);
            }
        }
        Component::Ghostty => {
            // Remove the opt-in glass fragment we may have written.
            let _ = std::fs::remove_file(paths.config.join("ghostty/ghost-glass.conf"));
        }
        Component::Plymouth => {
            if is_root() {
                remove_if_exists(std::path::Path::new(
                    "/usr/share/plymouth/themes/ghost-tokyonight",
                ))?;
            }
            remove_if_exists(&paths.local_share.join("plymouth/themes/ghost-tokyonight"))?;
        }
        Component::Grub => {
            if is_root() {
                remove_if_exists(std::path::Path::new("/boot/grub/themes/ghost-tokyonight"))?;
            }
            remove_if_exists(&paths.local_share.join("grub/themes/ghost-tokyonight"))?;
        }
        _ => {}
    }

    Ok(())
}

fn check_component_installed(paths: &InstallPaths, component: &Component, variant: &str) -> bool {
    // Convert variant string to theme name
    let name = match variant.to_lowercase().as_str() {
        "night" => "GhostTokyoNight",
        "storm" => "GhostTokyoStorm",
        "moon" => "GhostTokyoMoon",
        _ => return false,
    };

    let laf = match variant.to_lowercase().as_str() {
        "night" => "org.kde.ghosttokyonight",
        "storm" => "org.kde.ghosttokyostorm",
        "moon" => "org.kde.ghosttokyomoon",
        _ => return false,
    };

    match component {
        Component::Aurorae => paths.aurorae().join(name).exists(),
        Component::Plasma => paths.plasma_desktoptheme().join(name).exists(),
        Component::Kvantum => paths.kvantum().join(name).exists(),
        Component::LookAndFeel => paths.look_and_feel().join(laf).exists(),
        Component::ColorScheme => paths
            .color_schemes()
            .join(format!("{}.colors", name))
            .exists(),
        Component::Konsole => paths
            .konsole()
            .join(format!("{}.colorscheme", name))
            .exists(),
        Component::Sddm => {
            let sddm_dir = std::path::Path::new("/usr/share/sddm/themes");
            sddm_dir.join("ghost-tokyonight").exists()
                || sddm_dir.join("ghost-tokyostorm").exists()
                || sddm_dir.join("ghost-tokyomoon").exists()
                || paths
                    .local_share
                    .join("sddm/themes/ghost-tokyonight")
                    .exists()
        }
        Component::Icons => {
            // Check for any of the supported icon themes
            paths.icons().join("Papirus").exists()
                || paths.icons().join("Papirus-Dark").exists()
                || paths.icons().join("Tela").exists()
        }
        Component::Gtk => {
            // Check if Tokyonight GTK theme is installed
            let themes_dir = dirs::data_dir().unwrap_or_default().join("themes");
            themes_dir.join("Tokyonight-Dark").exists()
                || std::path::Path::new("/usr/share/themes/Tokyonight-Dark").exists()
        }
        Component::Fonts => {
            // Check if JetBrains Mono Nerd Font is installed
            std::process::Command::new("fc-list")
                .args([":", "family"])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).contains("JetBrains"))
                .unwrap_or(false)
        }
        Component::Wallpapers => paths.local_share.join("wallpapers/ghost-kde").exists(),
        Component::Ghostty => {
            let themes_dir = paths.config.join("ghostty/themes");
            themes_dir.join("ghost-tokyonight").exists()
                || themes_dir.join("ghost-tokyomoon").exists()
        }
        Component::Vivid => {
            let themes_dir = paths.config.join("vivid/themes");
            themes_dir.join("ghost-tokyonight.yml").exists()
                || themes_dir.join("ghost-tokyomoon.yml").exists()
        }
        Component::Plymouth => {
            std::path::Path::new("/usr/share/plymouth/themes/ghost-tokyonight").exists()
                || paths
                    .local_share
                    .join("plymouth/themes/ghost-tokyonight")
                    .exists()
        }
        Component::Grub => {
            std::path::Path::new("/boot/grub/themes/ghost-tokyonight").exists()
                || paths
                    .local_share
                    .join("grub/themes/ghost-tokyonight")
                    .exists()
        }
        Component::Browsers => {
            // Check if any Firefox profile has our userChrome.css
            if let Some(profiles) = find_firefox_profiles() {
                profiles
                    .iter()
                    .any(|p| p.join("chrome/userChrome.css").exists())
            } else {
                paths
                    .local_share
                    .join("ghost-kde/firefox/userChrome.css")
                    .exists()
            }
        }
        Component::Cursors => {
            let cursor_name = CursorTheme::default();
            paths.icons().join(cursor_name).exists()
                || std::path::Path::new("/usr/share/icons")
                    .join(cursor_name)
                    .exists()
        }
        Component::Shell => paths
            .config
            .join("ghost-kde/shell/ghost-tokyonight.zsh")
            .exists(),
        Component::Yakuake => {
            // Check if any of our skins are installed
            let skins_dir = paths.local_share.join("yakuake/kns_skins");
            YakuakeSkin::AVAILABLE
                .iter()
                .any(|skin| skins_dir.join(skin.name).exists())
        }
        Component::Tiling => {
            // Check if any tiling scripts are installed
            let kwin_scripts_dir = paths.local_share.join("kwin/scripts");
            TilingScript::AVAILABLE
                .iter()
                .any(|script| kwin_scripts_dir.join(script.name).exists())
        }
    }
}

fn find_source_dir() -> Result<std::path::PathBuf> {
    // Check common locations
    let candidates = [
        std::env::current_dir()?,
        dirs::data_dir().unwrap_or_default().join("ghost-kde"),
        std::path::PathBuf::from("/usr/share/ghost-kde"),
    ];

    for path in candidates {
        if path.join("aurorae").exists() || path.join("plasma").exists() {
            return Ok(path);
        }
    }

    Err(eyre!(
        "Could not find ghost-kde theme files. Run from the ghost-kde directory or install to /usr/share/ghost-kde"
    ))
}

fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

/// Backup current KDE theme settings
pub fn backup(output: Option<&str>) -> Result<()> {
    use chrono::Local;
    use std::io::Write;

    let paths = InstallPaths::new();
    let date = Local::now().format("%Y%m%d-%H%M%S");
    let backup_name = output
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("ghost-kde-backup-{}.tar.gz", date));

    println!("\n  Creating backup: {}\n", backup_name);

    // Files to backup
    let config_files = [
        "kdeglobals",
        "kwinrc",
        "plasmarc",
        "kcminputrc",
        "konsolerc",
        "Kvantum/kvantum.kvconfig",
    ];

    let backup_dir = std::env::temp_dir().join("ghost-kde-backup");
    let _ = std::fs::remove_dir_all(&backup_dir);
    std::fs::create_dir_all(&backup_dir)?;

    // Backup config files
    for file in config_files {
        let src = paths.config.join(file);
        if src.exists() {
            let dst = backup_dir.join(file);
            create_parent_dir(&dst)?;
            std::fs::copy(&src, &dst)?;
            println!("  • Backed up {}", file);
        }
    }

    // Save current theme info
    let mut info_file = std::fs::File::create(backup_dir.join("backup-info.txt"))?;
    writeln!(info_file, "Ghost KDE Backup")?;
    writeln!(info_file, "Date: {}", Local::now())?;

    // Create tarball
    let status = Command::new("tar")
        .args([
            "-czf",
            &backup_name,
            "-C",
            backup_dir.to_str().unwrap(),
            ".",
        ])
        .status()?;

    let _ = std::fs::remove_dir_all(&backup_dir);

    if status.success() {
        println!("\n  Backup created: {}\n", backup_name);
    } else {
        return Err(eyre!("Failed to create backup archive"));
    }

    Ok(())
}

/// Restore KDE theme settings from backup
pub fn restore(input: &str) -> Result<()> {
    let paths = InstallPaths::new();

    if !std::path::Path::new(input).exists() {
        return Err(eyre!("Backup file not found: {}", input));
    }

    println!("\n  Restoring from: {}\n", input);

    let restore_dir = std::env::temp_dir().join("ghost-kde-restore");
    let _ = std::fs::remove_dir_all(&restore_dir);
    std::fs::create_dir_all(&restore_dir)?;

    // Extract backup
    let status = Command::new("tar")
        .args(["-xzf", input, "-C", restore_dir.to_str().unwrap()])
        .status()?;

    if !status.success() {
        let _ = std::fs::remove_dir_all(&restore_dir);
        return Err(eyre!("Failed to extract backup"));
    }

    // Restore config files
    for entry in walkdir::WalkDir::new(&restore_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let relative = entry.path().strip_prefix(&restore_dir)?;
        if relative.to_str() == Some("backup-info.txt") {
            continue;
        }

        let dst = paths.config.join(relative);
        create_parent_dir(&dst)?;
        std::fs::copy(entry.path(), &dst)?;
        println!("  • Restored {}", relative.display());
    }

    let _ = std::fs::remove_dir_all(&restore_dir);

    println!("\n  Restore complete!");
    println!("  You may need to log out and back in for changes to take effect.\n");

    Ok(())
}

/// Find Firefox profile directories
fn find_firefox_profiles() -> Option<Vec<std::path::PathBuf>> {
    let home = dirs::home_dir()?;
    let mozilla_dir = home.join(".mozilla/firefox");

    if !mozilla_dir.exists() {
        return None;
    }

    // Read profiles.ini to find profile directories
    let profiles_ini = mozilla_dir.join("profiles.ini");
    let mut profiles = Vec::new();

    if profiles_ini.exists()
        && let Ok(content) = std::fs::read_to_string(&profiles_ini)
    {
        let mut current_path: Option<String> = None;
        let mut is_relative = true;

        for line in content.lines() {
            let line = line.trim();
            if line.starts_with("[Profile") {
                // Save previous profile if we have one
                if let Some(path) = current_path.take() {
                    let profile_path = if is_relative {
                        mozilla_dir.join(&path)
                    } else {
                        std::path::PathBuf::from(&path)
                    };
                    if profile_path.exists() {
                        profiles.push(profile_path);
                    }
                }
                is_relative = true;
            } else if let Some(path) = line.strip_prefix("Path=") {
                current_path = Some(path.to_string());
            } else if line.starts_with("IsRelative=0") {
                is_relative = false;
            }
        }

        // Don't forget the last profile
        if let Some(path) = current_path {
            let profile_path = if is_relative {
                mozilla_dir.join(&path)
            } else {
                std::path::PathBuf::from(&path)
            };
            if profile_path.exists() {
                profiles.push(profile_path);
            }
        }
    }

    // Fallback: look for directories matching *.default* pattern
    if profiles.is_empty()
        && let Ok(entries) = std::fs::read_dir(&mozilla_dir)
    {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                if name.contains("default") || name.contains(".default") {
                    profiles.push(path);
                }
            }
        }
    }

    if profiles.is_empty() {
        None
    } else {
        Some(profiles)
    }
}
