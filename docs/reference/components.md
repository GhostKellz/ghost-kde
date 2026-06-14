# Components

Ghost KDE installs 20 modular components. Install everything with `ghost-kde install`
or pick one with `ghost-kde install --component <name>`.

| Name | Description | Requires Root |
|------|-------------|---------------|
| `aurorae` | Window decorations (Aurorae) | No |
| `plasma` | Plasma desktop theme for panels and widgets | No |
| `kvantum` | Kvantum Qt application style | No |
| `color-schemes` | KDE system color scheme | No |
| `look-and-feel` | Global Look & Feel package with splash screen | No |
| `sddm` | SDDM login screen theme | Yes |
| `icons` | Icon theme (Papirus, Tela, WhiteSur, etc.) | No |
| `gtk` | GTK3/GTK4 Tokyo Night theme | No |
| `konsole` | Konsole terminal color schemes | No |
| `ghostty` | Ghostty terminal theme | No |
| `vivid` | `LS_COLORS` for directory listings | No |
| `fonts` | JetBrains Mono Nerd Font | Yes |
| `wallpapers` | Curated Tokyo Night wallpapers | No |
| `browsers` | Firefox `userChrome.css` styling | No |
| `plymouth` | Plymouth boot splash | Yes |
| `grub` | GRUB bootloader theme | Yes |
| `cursors` | Bibata cursor theme | No |
| `shell` | Zsh, Powerlevel10k, and Starship configs | No |
| `yakuake` | Yakuake dropdown terminal skins (4 themes) | No |
| `tiling` | KWin tiling (Krohnkite, Polonium, KZones) | No |

## Root-Required Components

`sddm`, `fonts`, `plymouth`, and `grub` write to system paths and need elevated
privileges. Run those steps with `sudo`, or install them separately after the
user-level components.

## Theme Variants

| Variant | Background | Accent |
|---------|------------|--------|
| `night` | `#1a1b26` | `#7aa2f7` |
| `storm` | `#24283b` | `#7aa2f7` |
| `moon`  | `#222436` | `#82aaff` |

## Panel Layouts

| Layout | Description |
|--------|-------------|
| `windows-centered` | Centered taskbar with an Arch start button |
| `gnome-macos` | Top bar with a bottom dock |
