mod cli;
mod config;
mod installer;
mod theme;
mod tui;

use clap::Parser;
use color_eyre::Result;

use cli::{Cli, Commands};
use tui::App;

fn main() -> Result<()> {
    color_eyre::install()?;

    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Install {
            variant,
            component,
            apply,
            translucent,
            opacity,
        }) => {
            let glass_on = translucent || opacity.is_some();
            let glass_opacity = opacity.unwrap_or(88);
            installer::install(&variant, component.as_deref(), glass_on, glass_opacity)?;
            if apply {
                installer::apply(&variant, glass_on, glass_opacity)?;
            }
        }
        Some(Commands::Apply {
            variant,
            translucent,
            opacity,
        }) => {
            // Re-use the stored glass setting unless overridden on the CLI.
            let cfg = config::Config::load().unwrap_or_default();
            let glass_on = translucent || opacity.is_some() || cfg.translucent;
            let glass_opacity = opacity.unwrap_or(cfg.opacity);
            installer::apply(&variant, glass_on, glass_opacity)?;
        }
        Some(Commands::Uninstall { component }) => {
            installer::uninstall(component.as_deref())?;
        }
        Some(Commands::List) => {
            theme::list_components();
        }
        Some(Commands::Status) => {
            installer::status()?;
        }
        Some(Commands::Backup { output }) => {
            installer::backup(output.as_deref())?;
        }
        Some(Commands::Restore { input }) => {
            installer::restore(&input)?;
        }
        None => {
            // Launch TUI when no command specified
            let mut app = App::new()?;
            app.run()?;
        }
    }

    Ok(())
}
