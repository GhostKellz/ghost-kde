use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "ghost-kde")]
#[command(author = "GhostKellz")]
#[command(version)]
#[command(about = "Ghost KDE Theme", long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Install theme components
    Install {
        /// Theme variant to install
        #[arg(short, long, value_enum, default_value = "night")]
        variant: ThemeVariant,

        /// Specific component to install (installs all if not specified)
        #[arg(short, long)]
        component: Option<String>,

        /// Apply theme immediately after installing
        #[arg(short, long)]
        apply: bool,

        /// Enable the translucent "glass" effect (defaults opacity to 88)
        #[arg(short = 't', long)]
        translucent: bool,

        /// Window opacity 0-100 for the glass effect (implies --translucent)
        #[arg(short = 'o', long, value_parser = clap::value_parser!(u8).range(0..=100))]
        opacity: Option<u8>,
    },

    /// Apply installed theme to current session
    Apply {
        /// Theme variant to apply
        #[arg(short, long, value_enum, default_value = "night")]
        variant: ThemeVariant,

        /// Enable the translucent "glass" effect (defaults opacity to 88)
        #[arg(short = 't', long)]
        translucent: bool,

        /// Window opacity 0-100 for the glass effect (implies --translucent)
        #[arg(short = 'o', long, value_parser = clap::value_parser!(u8).range(0..=100))]
        opacity: Option<u8>,
    },

    /// Uninstall theme components
    Uninstall {
        /// Specific component to uninstall (uninstalls all if not specified)
        #[arg(short, long)]
        component: Option<String>,
    },

    /// List available components and variants
    List,

    /// Show installation status
    Status,

    /// Backup current theme settings
    Backup {
        /// Backup file name (default: ghost-kde-backup-<date>.tar.gz)
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Restore theme from backup
    Restore {
        /// Backup file to restore from
        #[arg(short, long)]
        input: String,
    },
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub enum ThemeVariant {
    /// Tokyo Night - Classic dark theme
    Night,
    /// Tokyo Night Storm - Deeper, saturated dark
    Storm,
    /// Tokyo Night Moon - Softer, subdued dark
    Moon,
}

impl std::fmt::Display for ThemeVariant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThemeVariant::Night => write!(f, "TokyoNight-Night"),
            ThemeVariant::Storm => write!(f, "TokyoNight-Storm"),
            ThemeVariant::Moon => write!(f, "TokyoNight-Moon"),
        }
    }
}
