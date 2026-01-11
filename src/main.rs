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
        Some(Commands::Install { variant, component, apply }) => {
            installer::install(&variant, component.as_deref())?;
            if apply {
                installer::apply(&variant)?;
            }
        }
        Some(Commands::Apply { variant }) => {
            installer::apply(&variant)?;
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
