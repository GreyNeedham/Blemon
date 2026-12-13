use crate::db::Database;
use crate::cli::Format;
use crate::format::format_info;
use crate::gatt;
use crate::render::AliasTable;
use crate::selectors::{CharacteristicSelector, DeviceSelector, ServiceSelector, handle_characteristic_selector, handle_device_selector, handle_service_selector};
use anyhow::{Context, Result};
use bluer::Session;
use clap::{Args, Subcommand};

#[derive(Debug, Subcommand)]
enum AliasCommand {
    /// Assign or replace a device alias
    Set { device: DeviceSelector, alias: String },
    /// Remove a device alias
    Remove { device: DeviceSelector },
}

/// Manage device, service, and characteristic aliases
#[derive(Debug, Args)]
pub struct Alias {
    #[command(subcommand)]
    command: AliasCommands,
}

#[derive(Debug, Subcommand)]
enum AliasCommands {
    /// List saved aliases of every type
    Ls,
    /// Manage device aliases
    #[command(subcommand)]
    Device(AliasCommand),
    /// Manage service aliases on the active device
    #[command(subcommand)]
    Service(ServiceAliasCommand),
    /// Manage characteristic aliases on the active device
    #[command(subcommand)]
    Char(CharacteristicAliasCommand),
}

#[derive(Debug, Subcommand)]
enum ServiceAliasCommand {
    /// Assign or replace a service alias
    Set { service: ServiceSelector, alias: String },
    /// Remove a service alias
    Remove { service: ServiceSelector },
}

#[derive(Debug, Subcommand)]
enum CharacteristicAliasCommand {
    /// Assign or replace a characteristic alias
    Set {
        characteristic: CharacteristicSelector,
        alias: String,
        /// Select a service for this command instead of the saved service
        #[arg(long, short = 'S', value_name = "SERVICE")]
        service: Option<ServiceSelector>,
    },
    /// Remove a characteristic alias
    Remove {
        characteristic: CharacteristicSelector,
        /// Select a service for this command instead of the saved service
        #[arg(long, short = 'S', value_name = "SERVICE")]
        service: Option<ServiceSelector>,
    },
}

impl Alias {
    pub async fn run(self, database: &Database, global_adapter: Option<String>, global_format: Option<Format>) -> Result<()> {
        match self.command {
            AliasCommands::Ls => {
                let mut rows = Vec::new();
                for alias in database.get_saved_aliases().await? {
                    let mac = database.get_device_mac(alias.device_uuid).await?;
                    rows.push(AliasTable::from((alias, mac)));
                }
                let format = global_format.unwrap_or(Format::Text);
                if rows.is_empty() && matches!(&format, Format::Text) {
                    println!("No saved aliases found.");
                }
                format_info(format, &rows)
            }
            AliasCommands::Device(command) => command.run(database).await,
            AliasCommands::Service(command) => command.run(database, global_adapter).await,
            AliasCommands::Char(command) => command.run(database, global_adapter).await,
        }
    }
}

impl ServiceAliasCommand {
    async fn run(self, database: &Database, global_adapter: Option<String>) -> Result<()> {
        let (selector, alias) = match self {
            Self::Set { service, alias } => (service, Some(alias)),
            Self::Remove { service } => (service, None),
        };
        if let Some(alias) = &alias {
            anyhow::ensure!(!alias.trim().is_empty(), "Alias cannot be empty");
        }
        let session = Session::new().await?;
        let adapter = match global_adapter {
            Some(name) => session.adapter(&name)?,
            None => session.default_adapter().await?,
        };
        let device = gatt::get_connected_device(database, &adapter).await?;
        let service = handle_service_selector(database, &device, &selector).await?;
        let stored_device = database.get_device_by_mac(&device.address().to_string()).await?
            .context("Device not found in database")?;
        database.set_service_alias(
            stored_device.device_uuid, service.uuid().await?, service.primary().await?, alias.as_deref(),
        ).await?;
        match alias {
            Some(alias) => println!("Service alias set to: {alias}"),
            None => println!("Service alias removed."),
        }
        Ok(())
    }
}

impl CharacteristicAliasCommand {
    async fn run(self, database: &Database, global_adapter: Option<String>) -> Result<()> {
        let (selector, alias, service) = match self {
            Self::Set { characteristic, alias, service } => (characteristic, Some(alias), service),
            Self::Remove { characteristic, service } => (characteristic, None, service),
        };
        if let Some(alias) = &alias {
            anyhow::ensure!(!alias.trim().is_empty(), "Alias cannot be empty");
        }
        let session = Session::new().await?;
        let adapter = match global_adapter {
            Some(name) => session.adapter(&name)?,
            None => session.default_adapter().await?,
        };
        let device = gatt::get_connected_device(database, &adapter).await?;
        let service = match service {
            Some(selector) => Some(handle_service_selector(database, &device, &selector).await?),
            None => gatt::get_saved_service(database, &device).await?,
        };
        let characteristic = handle_characteristic_selector(
            database, &device, service.as_ref(), &selector,
        ).await?;

        let stored_device = database.get_device_by_mac(&device.address().to_string()).await?
            .context("Device not found in database")?;
        database.set_characteristic_alias(
            stored_device.device_uuid, characteristic.uuid().await?, alias.as_deref(),
        ).await?;
        match alias {
            Some(alias) => println!("Characteristic alias set to: {alias}"),
            None => println!("Characteristic alias removed."),
        }
        Ok(())
    }
}

impl AliasCommand {
    pub async fn run(self, database: &Database) -> Result<()> {
        let (selector, label) = match self {
            Self::Set { device, alias } => (device, Some(alias)),
            Self::Remove { device } => (device, None),
        };
        let address = handle_device_selector(database, &selector).await?;
        let device = database.get_device_by_mac(&address.to_string()).await?
            .context("Device not found in database")?;

        if label.is_none() {
            database.set_device_label(device.device_uuid, None).await?;
            database.update_scan_device_label(device.device_uuid, None).await?;
            println!("Label for device {} removed.", selector);
            return Ok(());
        }

        database.set_device_label(device.device_uuid, label.as_deref()).await?;
        database.update_scan_device_label(device.device_uuid, label.as_deref()).await?;
        println!("Label for device {} set to: {:?}", selector, label.unwrap());
        Ok(())
    }
}
