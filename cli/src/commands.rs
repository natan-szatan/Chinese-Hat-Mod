use clap::Subcommand;

use crate::utils;

/// Available subcommands for the Spicetify CLI.
#[derive(Subcommand)]
pub enum Commands {
    /// Apply changes (themes, extensions, CSS/JS) to Spotify.
    Apply {
        /// Backup before applying.
        #[arg(short, long)]
        backup: bool,
    },
    /// Create a backup of the original Spotify files.
    Backup,
    /// Restore the original, unmodified Spotify client.
    Restore,
    /// List installed themes and extensions.
    List,
    /// Install a theme or extension from the Marketplace.
    Install {
        /// Name of the theme or extension to install.
        name: String,
    },
    /// View or change the configuration.
    Config {
        /// Show the full configuration.
        #[arg(short, long)]
        show: bool,
    },
    /// Print the Spicetify version.
    Version,
}

/// Runs the given subcommand.
pub fn run(cmd: Commands) -> Result<(), utils::Error> {
    match cmd {
        Commands::Apply { backup } => apply(backup),
        Commands::Backup => backup(),
        Commands::Restore => restore(),
        Commands::List => list(),
        Commands::Install { name } => install(&name),
        Commands::Config { show } => config(show),
        Commands::Version => version(),
    }
}

fn apply(with_backup: bool) -> Result<(), utils::Error> {
    let config = utils::load_config()?;

    if with_backup {
        utils::backup_files()?;
        println!("[OK] Backup created.");
    }

    println!("[INFO] Reading theme: {}", config.current_theme);
    let css = utils::read_theme_css(&config.current_theme)?;
    let js = utils::build_injected_js(&config)?;

    println!("[INFO] Injecting CSS ({} bytes).", css.len());
    println!("[INFO] Injecting JS ({} bytes).", js.len());

    utils::write_injected_files(&css, &js)?;
    println!("[OK] Changes applied. Restart Spotify to see the result.");
    Ok(())
}

fn backup() -> Result<(), utils::Error> {
    utils::backup_files()?;
    println!("[OK] Backup created successfully.");
    Ok(())
}

fn restore() -> Result<(), utils::Error> {
    utils::restore_files()?;
    println!("[OK] Original Spotify files restored.");
    Ok(())
}

fn list() -> Result<(), utils::Error> {
    let config = utils::load_config()?;

    println!("Current theme : {}", config.current_theme);
    println!("Color scheme  : {}", config.color_scheme);
    println!();

    println!("Extensions:");
    for ext in utils::installed_extensions()? {
        println!("  - {}", ext);
    }
    println!();

    println!("Themes:");
    for theme in utils::installed_themes()? {
        println!("  - {}", theme);
    }
    Ok(())
}

fn install(name: &str) -> Result<(), utils::Error> {
    let manifest = utils::fetch_marketplace_manifest(name)?;
    println!(
        "[INFO] Installing '{}' v{}",
        manifest.name, manifest.version
    );
    if !manifest.description.is_empty() {
        println!("[INFO] Description: {}", manifest.description);
    }
    if !manifest.scripts.is_empty() {
        println!("[INFO] Scripts: {}", manifest.scripts.join(", "));
    }
    utils::download_to_themes(name)?;
    println!("[OK] Installed. Run `spicetify apply` to enable it.");
    Ok(())
}

fn config(show: bool) -> Result<(), utils::Error> {
    let config = utils::load_config()?;
    if show {
        println!("{}", config);
    } else {
        println!("Use `spicetify config --show` to display the full configuration.");
        println!("Edit the file at: {}", utils::config_path()?.display());
    }
    Ok(())
}

fn version() -> Result<(), utils::Error> {
    println!("Spicetify CLI {}", env!("CARGO_PKG_VERSION"));
    Ok(())
}
