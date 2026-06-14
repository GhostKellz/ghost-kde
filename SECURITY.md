# Security Policy

## Reporting Vulnerabilities

If you discover a security vulnerability in Ghost KDE, please report it responsibly:

1. **Do not** open a public GitHub issue for security vulnerabilities.
2. Email the maintainer at `ckelley@ghostkellz.sh` with details.
3. Include clear steps to reproduce the issue.
4. Allow reasonable time for a fix before public disclosure.

## Supported Versions

| Version | Supported |
|---------|-----------|
| 0.2.x   | Yes       |
| < 0.2   | No        |

## Security Considerations

Ghost KDE installs theming assets and writes desktop configuration. A few
operations require elevated privileges.

### Privilege Requirements

| Operation | Privilege | Reason |
|-----------|-----------|--------|
| Install user themes (aurorae, plasma, kvantum, icons, etc.) | User | Writes to `~/.local/share` and `~/.config` |
| Apply theme (`plasma-apply-*`, `kwriteconfig6`) | User | Updates the current session config |
| SDDM login theme | Root | Writes to `/usr/share/sddm/themes` |
| Nerd Fonts | Root | Installs system-wide fonts |
| Plymouth boot splash | Root | Writes to `/usr/share/plymouth` and rebuilds initramfs |
| GRUB theme | Root | Writes to `/boot/grub` and regenerates `grub.cfg` |

Run user-level components without `sudo`. Only the root-required components above
should be installed with elevated privileges.

### External Commands

Ghost KDE shells out to system tools when installing and applying themes,
including: `kwriteconfig6`, `qdbus6`, `plasma-apply-lookandfeel`,
`plasma-apply-colorscheme`, `plasma-apply-desktoptheme`, `kvantummanager`,
`mkinitcpio`, `grub-mkconfig`, package managers (`pacman`, `yay`, `paru`),
`git`, `curl`, and `tar`. These are invoked with fixed argument lists, not
shell strings, so they are not subject to shell injection.

### Network

Some optional components fetch assets from upstream sources (for example, AUR
packages, font archives, or git repositories for tiling scripts). Core theming
performs no network access. Review what you install before running root steps.

### Data Storage

| Location | Contents |
|----------|----------|
| `~/.config/ghost-kde/config.toml` | Selected variant, layout, installed components |
| `~/.local/share/`, `~/.config/` | Installed theme assets |

## Dependency Auditing

We use [`cargo audit`](https://github.com/rustsec/rustsec) to check dependencies
for known advisories.

```bash
cargo install cargo-audit
cargo audit
```

### Advisory Status

As of v0.2.0, `cargo audit` reports **0 known vulnerabilities and 0 warnings**.
The unmaintained `paste` and unsound `lru` advisories that previously surfaced
through `ratatui 0.28` were cleared by updating to `ratatui 0.30`.

## Changelog

Security-relevant changes are documented in [CHANGELOG.md](CHANGELOG.md).
