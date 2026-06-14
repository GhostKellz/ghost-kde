# Customization

## Theme Variants

Ghost KDE includes three Tokyo Night variants:

| Variant | Background | Description |
|---------|------------|-------------|
| Night   | `#1a1b26`  | Classic Tokyo Night dark |
| Storm   | `#24283b`  | Deeper, storm-like dark |
| Moon    | `#222436`  | Softer, moonlit dark |

## Color Palette

### Tokyo Night (Night)

```
Background:      #1a1b26
Background Dark: #16161e
Foreground:      #c0caf5
Blue:            #7aa2f7
Cyan:            #7dcfff
Magenta:         #bb9af7
Purple:          #9d7cd8
Orange:          #ff9e64
Yellow:          #e0af68
Green:           #9ece6a
Red:             #f7768e
Teal:            #73daca
```

## Glass / Translucency

Ghost KDE ships an opt-in "glass" effect that makes window surfaces translucent
with a blurred background, similar to the macOS look. It is **off by default**;
enable it with a single opacity knob.

```bash
# Subtle glass (88% opacity) across all installed components
ghost-kde install --translucent

# Pick an explicit window opacity (0-100); implies --translucent
ghost-kde install --opacity 85

# Re-apply the stored setting to the running session (no reinstall)
ghost-kde apply
```

In the TUI, press `t` to toggle the effect before installing or applying.

The opacity value is stored in `~/.config/ghost-kde/config.toml`
(`translucent` + `opacity`) and reused by later `apply` runs.

### What the knob touches

| Surface | Effect |
|---------|--------|
| Kvantum | `reduce_window_opacity = 100 − opacity` in the theme's `.kvconfig` |
| Konsole | `Opacity` + `Blur=true` in the active `.colorscheme` |
| Aurorae | `fill-opacity` on the titlebar so KWin's blur shows through |
| KWin    | enables the **Blur** desktop effect on `apply` |
| Ghostty | writes a separate, opt-in `~/.config/ghostty/ghost-glass.conf` (see below) |
| Firefox | installs the translucent `userChrome-glass.css` instead of the opaque one |

A compositor with **Desktop Effects → Blur** enabled is required for the blur to
render. Without it, surfaces are simply translucent without the frosted look.

### Ghostty

Ghostty's per-window opacity is a main-config option, not a theme option, so the
installer never edits your main config. Instead it writes a fragment to
`~/.config/ghostty/ghost-glass.conf`. Opt in by adding one line to your Ghostty
config:

```
config-file = ghost-glass.conf
```

### WezTerm

WezTerm already exposes `window_background_opacity` in `wezterm.lua`; set it
there directly (for example `window_background_opacity = 0.9`). Ghost KDE does
not modify your `wezterm.lua`.

### Browsers

- **Firefox** — the glass `userChrome.css` makes the toolbar, tabs, and menus
  translucent (chrome only; web page content stays opaque). Requires the
  `about:config` setup steps under *Firefox Theming* below.
- **Brave / Chrome** — Chromium has no `userChrome.css` equivalent, so it cannot
  do translucent chrome. Ghost KDE stages a Tokyo Night **color theme** instead
  (color only, no glass). See *Browser Color Theme (Chromium)* below.

## Customizing Components

### Kvantum

Edit the SVG files in `~/.config/Kvantum/GhostTokyoNight/` to customize widget appearances.

### Aurorae (Window Decorations)

Modify `~/.local/share/aurorae/themes/GhostTokyoNight/` for window-decoration changes.

### Plasma Desktop Theme

The blur and contrast behavior lives in `~/.local/share/plasma/desktoptheme/GhostTokyoNight/plasmarc`:

```ini
[ContrastEffect]
enabled=true
contrast=0.2
intensity=0.4
saturation=1.7

[BlurBehindEffect]
enabled=true
```

Log out and back in after changing these values.

### Color Scheme

Edit `~/.local/share/color-schemes/GhostTokyoNight.colors` to adjust system colors.

### Konsole

Customize terminal colors in `~/.local/share/konsole/GhostTokyoNight.colorscheme`.

## Creating Custom Variants

1. Copy an existing variant:

   ```bash
   cp ~/.local/share/color-schemes/GhostTokyoNight.colors \
      ~/.local/share/color-schemes/GhostCustom.colors
   ```

2. Edit the colors in the new file.

3. Apply it:

   ```bash
   plasma-apply-colorscheme GhostCustom
   ```

## Icon Themes

Ghost KDE supports multiple icon themes:

- **Papirus** (default) - Flat, material-like icons
- **Tela** - Rounded, colorful icons
- **WhiteSur** - macOS-style icons
- **Dracula** - Dark vampire-themed icons
- **Colloid** - Modern, minimalist icons

## Cursor Themes

- **Bibata-Modern-Classic** (default)
- **Capitaine** - macOS-style cursors
- **Vimix** - Flat-design cursors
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
- Arch/start button on the left
- System tray on the right

### GNOME/macOS

- Top bar with app menu
- Dock at the bottom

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

## Browser Color Theme (Chromium)

Brave, Chrome, and other Chromium browsers can't take a `userChrome.css`, so
Ghost KDE provides a load-unpacked color theme instead (no translucency).

When the `browsers` component is installed, the theme for the chosen variant is
staged at `~/.local/share/ghost-kde/chrome-themes/<variant>/`. To load it:

1. Open `chrome://extensions` (or `brave://extensions`).
2. Enable **Developer mode**.
3. Click **Load unpacked** and select the staged theme directory, e.g.
   `~/.local/share/ghost-kde/chrome-themes/ghost-tokyonight`.

To remove it, open `chrome://settings/appearance` and click **Reset to default**.

## Wallpapers

Wallpapers are installed to `~/.local/share/wallpapers/ghost-kde/`.

Set a wallpaper via:

```bash
plasma-apply-wallpaperimage ~/.local/share/wallpapers/ghost-kde/night/wallpaper.png
```
