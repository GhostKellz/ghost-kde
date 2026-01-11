# Ghost-KDE Installation Guide

## Requirements

- KDE Plasma 6
- Arch Linux or Arch-based distro (for package manager integration)
- Git, Rust toolchain (for building from source)

## Quick Install

### From AUR (Recommended)

```bash
yay -S ghost-kde
# or
paru -S ghost-kde
```

### From Source

```bash
git clone https://github.com/ghostkellz/ghost-kde.git
cd ghost-kde
cargo build --release
sudo cp target/release/ghost-kde /usr/local/bin/
```

## Usage

### Interactive TUI

```bash
ghost-kde
```

The TUI lets you:
- Select theme variant (Night, Storm, Moon)
- Choose which components to install
- Select panel layout
- Install and apply with keyboard shortcuts

**Keyboard shortcuts:**
- `Tab` / `Shift+Tab` - Switch between panels
- `j/k` or `Up/Down` - Navigate lists
- `Space` or `Enter` - Toggle selection
- `1/2/3` - Quick select variant (Night/Storm/Moon)
- `i` - Install selected components
- `a` - Apply theme
- `q` - Quit

### CLI Commands

```bash
# Install all components
ghost-kde install

# Install specific variant
ghost-kde install --variant storm

# Install specific component
ghost-kde install --component kvantum

# Apply installed theme
ghost-kde apply --variant night

# Show installation status
ghost-kde status

# List available components
ghost-kde list

# Backup current theme settings
ghost-kde backup

# Restore from backup
ghost-kde restore --input ghost-kde-backup-20240101.tar.gz

# Uninstall
ghost-kde uninstall
```

## Components

| Component | Description | Requires Root |
|-----------|-------------|---------------|
| aurorae | Window decorations | No |
| plasma | Desktop theme | No |
| kvantum | Qt application style | No |
| color-schemes | KDE color scheme | No |
| look-and-feel | Global theme package | No |
| sddm | Login screen theme | Yes |
| icons | Icon theme (Papirus) | No |
| gtk | GTK3/GTK4 theme | No |
| konsole | Terminal colors | No |
| ghostty | Ghostty terminal theme | No |
| vivid | LS colors | No |
| fonts | Nerd Fonts | Yes |
| wallpapers | Curated wallpapers | No |
| browsers | Firefox userChrome | No |
| plymouth | Boot splash | Yes |
| grub | Bootloader theme | Yes |
| cursors | Cursor theme | No |
| shell | Zsh/P10k/Starship config | No |

## Post-Installation

### Apply Theme

After installation, apply the theme:

```bash
ghost-kde apply
```

Or log out and back in to see all changes.

### Plymouth (Boot Splash)

If you installed Plymouth, rebuild initramfs:

```bash
sudo mkinitcpio -P
```

### GRUB Theme

If you installed GRUB theme, regenerate config:

```bash
sudo grub-mkconfig -o /boot/grub/grub.cfg
```

### Firefox Theme

Enable userChrome.css in Firefox:

1. Go to `about:config`
2. Set `toolkit.legacyUserProfileCustomizations.stylesheets` to `true`
3. Restart Firefox

### Shell Integration

Source the shell config in your `.zshrc`:

```bash
source ~/.config/ghost-kde/shell/ghost-tokyonight.zsh
```

For Powerlevel10k, add to your `.p10k.zsh`:

```bash
source ~/.config/ghost-kde/shell/p10k-tokyonight.zsh
```

For Starship, copy the config:

```bash
cp ~/.config/starship-ghost-tokyonight.toml ~/.config/starship.toml
```

## Troubleshooting

### Theme not applying

Try running:

```bash
qdbus org.kde.KWin /KWin reconfigure
kquitapp5 plasmashell && kstart5 plasmashell
```

### SDDM theme not showing

Ensure the theme is set in `/etc/sddm.conf.d/`:

```ini
[Theme]
Current=ghost-tokyonight
```

### Missing icons

Install an icon theme:

```bash
ghost-kde install --component icons
```
