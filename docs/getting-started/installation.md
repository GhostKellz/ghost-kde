# Installation

## Requirements

- KDE Plasma 6 (developed and tested against Plasma 6.6)
- Arch Linux or an Arch-based distro (for package-manager integration)
- Rust 1.90+ and the 2024 edition toolchain (for building from source)
- Kvantum (for Qt application theming)
- Optional: Ghostty, Starship, Powerlevel10k

## Quick Install

### From AUR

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

- Select a theme variant (Night, Storm, Moon)
- Choose which components to install
- Select a panel layout
- Install and apply with keyboard shortcuts

See the [Commands reference](../reference/commands.md) for keyboard shortcuts and CLI flags.

### CLI

```bash
# Install all components
ghost-kde install

# Install a specific variant
ghost-kde install --variant storm

# Install a single component
ghost-kde install --component kvantum

# Install and apply in one step
ghost-kde install --apply

# Apply an installed theme
ghost-kde apply --variant night
```

## Post-Installation

### Apply the Theme

```bash
ghost-kde apply
```

Or log out and back in to pick up every change.

### Plymouth (Boot Splash)

If you installed Plymouth, rebuild the initramfs:

```bash
sudo mkinitcpio -P
```

### GRUB Theme

If you installed the GRUB theme, regenerate the config:

```bash
sudo grub-mkconfig -o /boot/grub/grub.cfg
```

### Firefox Theme

Enable `userChrome.css` in Firefox:

1. Go to `about:config`
2. Set `toolkit.legacyUserProfileCustomizations.stylesheets` to `true`
3. Restart Firefox

### Shell Integration

Source the shell config from your `.zshrc`:

```bash
source ~/.config/ghost-kde/shell/ghost-tokyonight.zsh
```

For Powerlevel10k:

```bash
source ~/.config/ghost-kde/shell/p10k-tokyonight.zsh
```

For Starship:

```bash
cp ~/.config/starship-ghost-tokyonight.toml ~/.config/starship.toml
```

For troubleshooting, see the [Troubleshooting guide](../troubleshooting.md).
