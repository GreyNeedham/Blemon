use crate::db::Database;
use crate::gatt;
use anyhow::Result;
use clap::Args;

/// Disconnect from exactly one matching device
#[derive(Debug, Args)]
pub struct Disconnect;

impl Disconnect {
    pub async fn run(self, database: &Database) -> Result<()> {
        gatt::disconnect(database).await?;
        Ok(())
    }
}