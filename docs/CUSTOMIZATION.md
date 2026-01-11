# Ghost-KDE Customization Guide

## Theme Variants

Ghost-KDE includes three Tokyo Night variants:

| Variant | Background | Description |
|---------|------------|-------------|
| Night | `#1a1b26` | Classic Tokyo Night dark |
| Storm | `#24283b` | Deeper, storm-like dark |
| Moon | `#222436` | Softer, moonlit dark |

## Color Palette

### Tokyo Night (Night)

```
Background:     #1a1b26
Background Dark: #16161e
Foreground:     #c0caf5
Blue:           #7aa2f7
Cyan:           #7dcfff
Magenta:        #bb9af7
Purple:         #9d7cd8
Orange:         #ff9e64
Yellow:         #e0af68
Green:          #9ece6a
Red:            #f7768e
Teal:           #73daca
```

## Customizing Components

### Kvantum

Edit the SVG files in `~/.local/share/Kvantum/GhostTokyoNight/` to customize widget appearances.

### Aurorae (Window Decorations)

Modify `~/.local/share/aurorae/themes/GhostTokyoNight/` for window decoration changes.

### Color Scheme

Edit `~/.local/share/color-schemes/GhostTokyoNight.colors` to adjust system colors.

### Konsole

Customize terminal colors in `~/.local/share/konsole/GhostTokyoNight.colorscheme`.

## Creating Custom Variants

1. Copy an existing variant:

```bash
cp -r ~/.local/share/color-schemes/GhostTokyoNight.colors \
      ~/.local/share/color-schemes/GhostCustom.colors
```

2. Edit the colors in the new file

3. Apply with:

```bash
plasma-apply-colorscheme GhostCustom
```

## Icon Themes

Ghost-KDE supports multiple icon themes:

- **Papirus** (default) - Flat, material-like icons
- **Tela** - Rounded, colorful icons
- **WhiteSur** - macOS-style icons
- **Dracula** - Dark vampire-themed icons
- **Colloid** - Modern, minimalist icons

Change icon theme:

```bash
plasma-apply-desktoptheme Papirus-Dark
```

## Cursor Themes

Supported cursor themes:

- **Bibata-Modern-Classic** (default)
- **Capitaine** - macOS-style cursors
- **Vimix** - Flat design cursors
- **Catppuccin-Mocha-Dark** - Catppuccin themed

## Shell Customization

### FZF Colors

Modify in `~/.config/ghost-kde/shell/ghost-tokyonight.zsh`:

```bash
export FZF_DEFAULT_OPTS='
  --color=fg:#c0caf5,bg:#1a1b26,hl:#bb9af7
  ...'
```

### Powerlevel10k

Override colors in `~/.config/ghost-kde/shell/p10k-tokyonight.zsh`:

```bash
typeset -g POWERLEVEL9K_DIR_FOREGROUND=111  # Blue
```

### Starship

Edit `~/.config/starship.toml` to customize prompt segments and colors.

## Panel Layouts

### Windows-Centered

- Bottom panel with centered taskbar
- Arch/start button on left
- System tray on right

### GNOME/macOS

- Top bar with app menu
- Dock at bottom (requires Latte Dock)

## Firefox Theming

### Custom Colors

Edit `~/.mozilla/firefox/*/chrome/userChrome.css`:

```css
:root {
    --tn-bg: #1a1b26;
    --tn-blue: #7aa2f7;
    /* ... */
}
```

### Disable Specific Styles

Comment out sections you don't want:

```css
/* Disable tab styling
#TabsToolbar {
    ...
}
*/
```

## Wallpapers

Wallpapers are installed to `~/.local/share/wallpapers/ghost-kde/`.

Set wallpaper via:

```bash
plasma-apply-wallpaperimage ~/.local/share/wallpapers/ghost-kde/night/wallpaper.png
```

## GTK Applications

GTK apps use the Tokyonight-Dark theme. Customize in:

- GTK3: `~/.config/gtk-3.0/gtk.css`
- GTK4: `~/.config/gtk-4.0/gtk.css`
