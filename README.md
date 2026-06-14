<p align="center">
  <img src="assets/logo/ghost-logo.png" alt="Ghost KDE Logo" width="200">
</p>

<h1 align="center">Ghost KDE</h1>

<p align="center">
  <b>The Ultimate Tokyo Night Theme Suite for KDE Plasma 6</b>
</p>

<p align="center">
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Built%20with-Rust-dea584?style=for-the-badge&logo=rust&logoColor=white" alt="Built with Rust"></a>
  <a href="https://kde.org/plasma-desktop/"><img src="https://img.shields.io/badge/KDE%20Plasma-6-1d99f3?style=for-the-badge&logo=kde&logoColor=white" alt="KDE Plasma 6"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-green?style=for-the-badge" alt="MIT License"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Aurorae-Window%20Decorations-7aa2f7?style=flat-square" alt="Aurorae">
  <img src="https://img.shields.io/badge/Kvantum-Qt%20Styling-7dcfff?style=flat-square" alt="Kvantum">
  <img src="https://img.shields.io/badge/SDDM-Login%20Screen-f7768e?style=flat-square" alt="SDDM">
  <img src="https://img.shields.io/badge/Plymouth-Boot%20Splash-bb9af7?style=flat-square" alt="Plymouth">
  <img src="https://img.shields.io/badge/GRUB-Bootloader-9ece6a?style=flat-square" alt="GRUB">
</p>

---

## Overview

Ghost KDE is a complete theming solution for KDE Plasma 6, featuring the beautiful [Tokyo Night](https://github.com/folke/tokyonight.nvim) color palette. One CLI/TUI tool to install everything - from boot splash to browser, terminal to desktop.

**20 theme components** with one-click installation.

### Theme Variants

| Variant | Background | Foreground | Accent |
|---------|------------|------------|--------|
| **Night** | `#1a1b26` | `#c0caf5` | `#7aa2f7` |
| **Storm** | `#24283b` | `#c0caf5` | `#7aa2f7` |
| **Moon** | `#222436` | `#c8d3f5` | `#82aaff` |

## Features

- **Complete Theme Suite** - Desktop, login, boot, browser, terminal, shell
- **Interactive TUI** - Beautiful interface for component selection
- **Modular Installation** - Install only what you need
- **Glass Effect** - Opt-in translucent/blurred surfaces via one opacity knob (`--translucent`)
- **Backup & Restore** - Save your current theme before switching
- **One-Click Apply** - Instantly activate all theme components
- **Multi-App Support** - Ghostty, Firefox, Konsole, Starship, P10k

## Quick Start

```bash
# Clone and build
git clone https://github.com/ghostkellz/ghost-kde.git
cd ghost-kde
cargo build --release
sudo cp target/release/ghost-kde /usr/local/bin/

# Launch TUI
ghost-kde

# Or install everything
ghost-kde install && ghost-kde apply
```

### Arch Linux (AUR)

```bash
yay -S ghost-kde
```

## Components

| Component | Description | Root |
|-----------|-------------|------|
| **aurorae** | Window decorations with Tokyo Night styling | |
| **plasma** | Desktop theme for panels and widgets | |
| **kvantum** | Qt application styling | |
| **color-schemes** | KDE system color scheme | |
| **look-and-feel** | Global theme with splash screen | |
| **sddm** | Login screen with wallpaper & logo | Yes |
| **icons** | Icon themes (Papirus, Tela, WhiteSur, etc.) | |
| **gtk** | GTK3/GTK4 Tokyonight theme | |
| **konsole** | Terminal color schemes | |
| **ghostty** | Ghostty terminal themes | |
| **vivid** | LS_COLORS for beautiful directory listings | |
| **fonts** | JetBrains Mono Nerd Font | Yes |
| **wallpapers** | Curated Tokyo Night wallpapers | |
| **browsers** | Firefox userChrome.css styling | |
| **plymouth** | Boot splash animation | Yes |
| **grub** | GRUB bootloader theme | Yes |
| **cursors** | Bibata cursor theme | |
| **shell** | Zsh, P10k, and Starship configs | |
| **yakuake** | Dropdown terminal skins (4 themes) | |
| **tiling** | KWin tiling (Krohnkite, Polonium, KZones) | |

## Usage

### TUI Mode

```bash
ghost-kde
```

**Keyboard shortcuts:**
| Key | Action |
|-----|--------|
| `Tab` | Switch panels |
| `j/k` or arrows | Navigate |
| `Space/Enter` | Toggle selection |
| `1/2/3` | Select Night/Storm/Moon |
| `i` | Install selected |
| `a` | Apply theme |
| `q` | Quit |

### CLI Mode

```bash
# Install all components
ghost-kde install

# Install specific variant
ghost-kde install --variant storm

# Install specific component
ghost-kde install --component kvantum

# Apply theme
ghost-kde apply --variant night

# Install with the translucent glass effect (88% opacity by default)
ghost-kde install --translucent
ghost-kde install --opacity 85   # explicit opacity, implies --translucent

# Backup current settings
ghost-kde backup

# Restore from backup
ghost-kde restore --input backup.tar.gz

# Check status
ghost-kde status

# List components
ghost-kde list
```

## Post-Installation

### Apply Theme

```bash
ghost-kde apply
```

Or log out and back in for all changes.

### Plymouth (Boot Splash)

```bash
sudo mkinitcpio -P
```

### GRUB Theme

```bash
sudo grub-mkconfig -o /boot/grub/grub.cfg
```

### Firefox

1. Go to `about:config`
2. Set `toolkit.legacyUserProfileCustomizations.stylesheets` to `true`
3. Restart Firefox

### Shell Integration

Add to your `.zshrc`:

```bash
source ~/.config/ghost-kde/shell/ghost-tokyonight.zsh
```

For Powerlevel10k:

```bash
source ~/.config/ghost-kde/shell/p10k-tokyonight.zsh
```

## Documentation

- [Documentation Index](docs/README.md)
- [Installation Guide](docs/getting-started/installation.md)
- [Customization Guide](docs/getting-started/customization.md)
- [Command Reference](docs/reference/commands.md)
- [Components](docs/reference/components.md)
- [Troubleshooting](docs/troubleshooting.md)

## Project Structure

```
ghost-kde/
├── src/                    # Rust CLI/TUI
├── aurorae/                # Window decorations
├── plasma/                 # Desktop theme
├── kvantum/                # Qt styling
├── color-schemes/          # KDE colors
├── look-and-feel/          # Global theme + splash
├── sddm/                   # Login screens
├── konsole/                # Terminal colors
├── ghostty/                # Ghostty themes
├── vivid/                  # LS colors
├── firefox/                # Browser CSS
├── plymouth/               # Boot splash
├── grub/                   # Bootloader theme
├── shell/                  # Zsh/P10k/Starship
├── wallpapers/             # Backgrounds
├── presets/                # Panel layouts
├── tiling/                 # KWin tiling configs
└── docs/                   # Documentation
```

## Requirements

- KDE Plasma 6 (tested against Plasma 6.6)
- Rust 1.90+ with the 2024 edition (for building)
- Kvantum (for Qt theming)
- Optional: Ghostty, Starship, Powerlevel10k

## Contributing

Contributions welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) to get started, and
[SECURITY.md](SECURITY.md) for reporting security issues.

## Credits

- [Tokyo Night](https://github.com/folke/tokyonight.nvim) - Original color scheme by @folke
- [Tokyonight GTK](https://github.com/Fausto-Korpsvart/Tokyonight-GTK-Theme) - GTK theme
- [Bibata Cursor](https://github.com/ful1e5/Bibata_Cursor) - Cursor theme

## License

MIT License - see [LICENSE](LICENSE) for details.

---

<p align="center">
  Made with <img src="https://img.shields.io/badge/love-f7768e?style=flat-square"> by <a href="https://github.com/ghostkellz">GhostKellz</a>
</p>
