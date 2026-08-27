use clap::Parser;

mod commands;
mod utils;

use commands::Commands;

/// Command-line tool to customize the Spotify client.
#[derive(Parser)]
#[command(
    name = "spicetify",
    version,
    about = "Make Spotify truly yours.",
    long_about = "Spicetify is a command-line tool to customize Spotify. \
It allows you to install themes, extensions and custom apps, and to modify \
the CSS and JavaScript of the desktop client."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

fn main() {
    let cli = Cli::parse();

    if let Err(err) = commands::run(cli.command) {
        eprintln!("[ERROR] {}", err);
        std::process::exit(1);
    }
}
