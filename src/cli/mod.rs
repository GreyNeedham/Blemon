pub mod adapter;
pub mod alias;
pub mod connect;
pub mod disconnect;
pub mod gatt;
pub mod history;
pub mod scan;

use clap::{Parser, Subcommand, ValueEnum};

/// BLE Monitoring Tool (blemon) is a command-line tool for scanning,
/// monitoring, inspecting,and managing Bluetooth Low Energy devices
/// and their historical activity on Linux.
#[derive(Debug, Parser)]
#[command(about, version, term_width = 80)]
pub struct Cli {
    /// Use a specific Bluetooth radio
    #[arg(long, short, global = true)]
    pub adapter: Option<String>,

    #[arg(long, short, global = true)]
    pub format: Option<Format>,

    /// Show additional available information in command output
    #[arg(long, short, global = true)]
    verbose: bool,

    /// Show only saved devices during scans and history listing, or save/list favorite adapters
    #[arg(long, short, global = true)]
    pub save: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum Format {
    Text,
    Json,
    Csv,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Scan(scan::Scan),
    History(history::History),
    Adapter(adapter::Adapter),
    Gatt(gatt::Gatt),
    Connect(connect::Connect),
    Disconnect(disconnect::Disconnect),
    Alias(alias::Alias),
}
