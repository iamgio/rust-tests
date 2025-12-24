pub mod format;

use clap::{Parser, Subcommand};

#[derive(Subcommand)]
pub enum Command {
    Add { description: String },
    List,
    Complete { id: u32 },
}

#[derive(Parser)]
#[clap(name = "Todo CLI")]
struct Cli {
    #[clap(subcommand)]
    command: Command,
}

// Parse with clap
impl Command {
    pub fn from_args() -> Self {
        Cli::parse().command
    }
}
