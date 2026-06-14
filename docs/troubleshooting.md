# Troubleshooting

## Theme not applying

Reload KWin and restart Plasma Shell (Plasma 6 uses versioned binaries):

```bash
qdbus6 org.kde.KWin /KWin reconfigure
kquitapp6 plasmashell && kstart6 plasmashell
```

If `qdbus6` is not on your `PATH`, it ships with the `qt6-tools` package on Arch.

## SDDM theme not showing

Ensure the theme is selected in `/etc/sddm.conf.d/`:

```ini
[Theme]
Current=ghost-tokyonight
```

Then restart SDDM (this will end your session):

```bash
sudo systemctl restart sddm
```

## Window decorations not changing

Confirm the decoration was written to `kwinrc` and reload KWin:

```bash
kreadconfig6 --file kwinrc --group org.kde.kdecoration2 --key theme
qdbus6 org.kde.KWin /KWin reconfigure
```

## Missing icons

Install an icon theme:

```bash
ghost-kde install --component icons
```

## Kvantum style not applied

Make sure Qt is set to use Kvantum, then select the theme:

```bash
kvantummanager --set GhostTokyoNight
```

In **System Settings → Colors & Themes → Application Style**, set the style to
`kvantum` so Qt apps pick up the Kvantum theme.

## Plymouth splash not updating

Rebuild the initramfs after installing Plymouth:

```bash
sudo mkinitcpio -P
```

## GRUB theme not showing

Regenerate the GRUB config:

```bash
sudo grub-mkconfig -o /boot/grub/grub.cfg
```

## Firefox styling not applied

1. Open `about:config`
2. Set `toolkit.legacyUserProfileCustomizations.stylesheets` to `true`
3. Restart Firefox

## Glass effect has no blur

The translucent "glass" effect needs the compositor's blur. Enable it in
**System Settings → Desktop Effects → Blur**, or:

```bash
kwriteconfig6 --file kwinrc --group Plugins --key blurEnabled true
qdbus6 org.kde.KWin /KWin reconfigure
```

Without blur, surfaces are translucent but not frosted. If windows are fully
opaque, confirm the effect is on (`ghost-kde apply --translucent`) and that
Kvantum is the active application style.

## Ghostty not translucent

The installer writes `~/.config/ghostty/ghost-glass.conf` but does not edit your
main config. Add this line to `~/.config/ghostty/config` and reload:

```
config-file = ghost-glass.conf
```

## Brave / Chrome not translucent

This is expected — Chromium browsers cannot render translucent chrome. Load the
staged color theme from `~/.local/share/ghost-kde/chrome-themes/<variant>/` via
`chrome://extensions` → **Load unpacked** for the Tokyo Night colors.

## Reverting changes

Restore a previous backup created with `ghost-kde backup`:

```bash
ghost-kde restore --input ghost-kde-backup-<date>.tar.gz
```
