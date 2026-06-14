# Command Reference

## TUI Mode

Launch the interactive interface with no arguments:

```bash
ghost-kde
```

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `Tab` / `Shift+Tab` | Switch between panels |
| `j` / `k` or arrows | Navigate lists |
| `Space` / `Enter` | Toggle selection |
| `1` / `2` / `3` | Quick-select Night / Storm / Moon |
| `i` | Install selected components |
| `a` | Apply the theme |
| `q` / `Esc` | Quit |

## CLI Mode

### `install`

Install theme components.

```bash
ghost-kde install [--variant <night|storm|moon>] [--component <name>] [--apply]
```

| Flag | Description |
|------|-------------|
| `-v, --variant` | Theme variant to install (default: `night`) |
| `-c, --component` | Install a single component (installs all if omitted) |
| `-a, --apply` | Apply the theme immediately after installing |

### `apply`

Apply an installed theme to the current session.

```bash
ghost-kde apply [--variant <night|storm|moon>]
```

### `uninstall`

Remove theme components.

```bash
ghost-kde uninstall [--component <name>]
```

### `list`

List available components and variants.

```bash
ghost-kde list
```

### `status`

Show the current installation status.

```bash
ghost-kde status
```

### `backup`

Back up current theme settings.

```bash
ghost-kde backup [--output <file>]
```

Defaults to `ghost-kde-backup-<date>.tar.gz` when `--output` is omitted.

### `restore`

Restore a theme from a backup archive.

```bash
ghost-kde restore --input <file>
```

### Global Flags

| Flag | Description |
|------|-------------|
| `-v, --verbose` | Enable verbose output |
| `--version` | Print the version |
| `--help` | Print help |
