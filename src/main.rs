#![allow(dead_code)]

use anyhow::{Context, Result};
use blemon::cli::{Cli, Commands};
use blemon::db::Database;
use clap::Parser;
use directories::ProjectDirs;
use std::fs;

#[tokio::main]
async fn main() -> Result<()> {
    let db_path = database_path()?;
    let database = Database::open(&db_path).await?;

    let cli = Cli::parse();

    match cli.command {
        Commands::Scan(command) => command.run(&database, cli.save, cli.adapter.clone()).await?,
        Commands::History(command) => command.run(&database, cli.save, cli.format).await?,
        Commands::Adapter(command) => command.run(&database, cli.adapter.clone(), cli.save, cli.format).await?,
        Commands::Gatt(command) => command.run(&database, cli.format, cli.adapter.clone()).await?,
        Commands::Connect(command) => command.run(&database, cli.adapter.clone()).await?,
        Commands::Disconnect(command) => command.run(&database).await?,
        Commands::Alias(command) => command.run(&database, cli.adapter, cli.format).await?,
    }

    Ok(())
}

fn database_path() -> Result<String> {
    let dirs =
        ProjectDirs::from("", "", "blemon").context("could not locate the OS data directory")?;

    let db_dir = dirs.data_dir();

    fs::create_dir_all(db_dir).context("failed to create database directory")?;

    db_dir
        .join("blemon.db")
        .to_str()
        .map(str::to_string)
        .context("database path contains invalid UTF-8")
}
