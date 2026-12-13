use crate::db::Database;
use crate::gatt;
use crate::selectors::{DeviceSelector, handle_device_selector};
use anyhow::Result;
use clap::Args;

/// Connect to exactly one matching device
#[derive(Debug, Args)]
pub struct Connect {
    device: DeviceSelector,
}

impl Connect {
    pub async fn run(self, database: &Database, global_adapter: Option<String>) -> Result<()> {
        let device_address = handle_device_selector(database, &self.device).await?;
        gatt::connect(database, device_address, global_adapter).await?;
        Ok(())
    }
}
