# Contributing to Ghost KDE

Thanks for your interest in contributing! This guide covers how to set up,
build, and submit changes.

## Code of Conduct

Be respectful, inclusive, and constructive.

## Getting Started

1. **Fork** the repository on GitHub.
2. **Clone** your fork locally.
3. **Create a feature branch** from `main`.

```bash
git clone https://github.com/YOUR_USERNAME/ghost-kde
cd ghost-kde
git checkout -b feature/your-feature-name
```

## Development Environment

- Rust 1.90+ with the 2024 edition (`rustup toolchain install stable`)
- KDE Plasma 6 for testing theme application
- Kvantum for Qt theming

```bash
cargo build
cargo run -- list
```

## Code Style

This project must stay clippy-clean with warnings denied.

```bash
# Format
cargo fmt

# Lint (warnings are errors)
cargo clippy --all-targets -- -D warnings

# Build
cargo build --release

# Audit dependencies
cargo audit
```

### Guidelines

- Use `snake_case` for functions/variables and `PascalCase` for types.
- Prefer explicit error handling over `.unwrap()` outside of tests.
- Document public APIs with `///` doc comments.
- Keep changes minimal and focused; avoid unrelated churn.
- Comments explain *why*, not *what*. Don't embed version numbers in comments.

## Theme Assets

When adding or editing KDE theme metadata, follow Plasma 6 conventions:

- Plasma desktop themes use `metadata.json` (KPlugin) plus `plasmarc` for
  `ContrastEffect`/`BlurBehindEffect`. Do not ship a Plasma 5 `metadata.desktop`.
- SDDM themes use `metadata.desktop` with `Type=sddm-theme`, `MainScript`,
  `ConfigFile`, `Theme-Id`, `Theme-API=2.0`, and `QtVersion=6`.
- Look & Feel packages use `metadata.json` with
  `"KPackageStructure": "Plasma/LookAndFeel"`.
- Aurorae decorations keep their `metadata.desktop` with `X-KDE-PluginInfo-*`.
- Apply settings via `kwriteconfig6` / `qdbus6` and the `plasma-apply-*` tools.

## Commit Messages

Follow conventional commits:

```
type(scope): description
```

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`.

Examples:

```
feat(tui): add layout preview pane
fix(installer): use qdbus6 to reload KWin on Plasma 6
docs(readme): restructure docs into topic folders
```

## Pull Requests

Before submitting:

1. Rebase on the latest `main`.
2. Run the full check suite:

   ```bash
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo build --release
   cargo audit
   ```

3. Update documentation when behavior changes.
4. Describe **what** changed, **why**, and **how** it was tested.

## Questions?

Open a [GitHub issue](https://github.com/ghostkellz/ghost-kde/issues) or check
the [documentation](docs/README.md).

## License

By contributing, you agree that your contributions will be licensed under the
MIT License.
