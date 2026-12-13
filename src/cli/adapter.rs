use crate::db::Database;
use crate::cli::Format;
use crate::render::{InfoTable, ListTable};
use crate::format::format_info;
use anyhow::Result;
use bluer::Session;
use clap::{Args, Parser, Subcommand, ValueEnum};
use tokio::time::{Duration, sleep};

/// Interact with available Bluetooth adapters
#[derive(Debug, Args)]
pub struct Adapter {
    #[command(subcommand)]
    command: AdapterCommands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum AdapterCommands {
    /// List all Bluetooth adapters
    Ls(ListCommand),
    /// Display detailed info of adapter
    Info(InfoCommand),
    /// Turns adapter on or off
    Power(PowerCommand),
    /// Power cycle an adapter
    Reset(ResetCommand),
}

#[derive(Debug, Clone, Parser)]
pub struct ListCommand;

#[derive(Debug, Clone, Parser)]
pub struct InfoCommand {
    adapter: String,
}

#[derive(Debug, Clone, Parser)]
pub struct PowerCommand {
    /// desired power state
    #[arg(value_enum)]
    pub state: PowerState,
}

#[derive(Debug, Clone, ValueEnum, PartialEq)]
pub enum PowerState {
    On,
    Off,
}

#[derive(Debug, Clone, Parser)]
pub struct ResetCommand;

impl Adapter {
    pub async fn run(self, database: &Database, global_adapter: Option<String>, global_favorite: bool, global_format: Option<Format>) -> Result<()> {
        let session = Session::new().await?;
        match self.command {
            AdapterCommands::Ls(adapter) => adapter.run(&database, &session, global_favorite, global_format).await?,
            AdapterCommands::Info(adapter) => adapter.run(&database, &session, global_favorite, global_format).await?,
            AdapterCommands::Power(adapter) => adapter.run(&session, global_adapter).await?,
            AdapterCommands::Reset(adapter) => adapter.run(&session, global_adapter).await?,
        }
        Ok(())
    }
}

impl ListCommand {
    pub async fn run(self, database: &Database, session: &Session, global_favorite: bool, global_format: Option<Format>) -> Result<()> {
        let mut list_data = Vec::new();
        let mut format = global_format;

        if format.is_none() {
            format = Some(Format::Text);
        }

        if global_favorite {
            let favorite_adapters = database.get_favorite_adapters().await?;

            if favorite_adapters.is_empty() {
                format_info(format.unwrap(), &Vec::<ListTable>::new())?;
                println!("No saved Bluetooth adapters found.");
                return Ok(());
            }
            println!("Saved Bluetooth Adapters:");

            for adapter in favorite_adapters {
                let address = adapter.adapter_address.parse::<bluer::Address>()?;
                list_data.push(ListTable::from((adapter.adapter_name, address)));
            }
        } else {
            let adapter_names = session.adapter_names().await?;

            if adapter_names.is_empty() {
                format_info(format.unwrap(), &Vec::<ListTable>::new())?;
                println!("No Bluetooth adapters found.");
                return Ok(());
            }
            println!("Detected Bluetooth Adapters:");

            for adapter_name in adapter_names {
                let adapter = session.adapter(&adapter_name)?;

                let name = adapter_name;
                let address = adapter.address().await?;

                database.add_adapter(&crate::db::models::Adapter {
                    adapter_uuid: uuid::Uuid::new_v4(),
                    adapter_name: name.clone(),
                    adapter_address: address.to_string(),
                    address_type: adapter.address_type().await?.to_string(),
                    is_powered: adapter.is_powered().await?,
                    is_discoverable: adapter.is_discoverable().await?,
                    pairable: adapter.is_pairable().await?,
                    favorite: false,
                }).await?;
                list_data.push(ListTable::from((name, address)));
            }
        }
        format_info(format.unwrap(), &list_data)?;

        Ok(())
    }
}

impl InfoCommand {
    pub async fn run(&self, database: &Database, session: &Session, global_favorite: bool, global_format: Option<Format>) -> Result<()> {
        let adapter_names = session.adapter_names().await?;
        let mut format = global_format;

        if format.is_none() {
            format = Some(Format::Text);
        }

        if !adapter_names.contains(&self.adapter) {
            format_info(format.unwrap(), &Vec::<InfoTable>::new())?;
            println!("No Bluetooth adapters found.");
            return Ok(());
        }

        let found = database.get_adapter_by_name(&self.adapter).await?;

        if global_favorite {
            if let Some(adapter) = found {
                database.set_favorite_adapter(adapter.adapter_uuid, true).await?;
            }
        }

        let adapter = session.adapter(&self.adapter)?;

        let address = adapter.address().await?;
        let address_type = adapter.address_type().await?;
        let is_powered = adapter.is_powered().await?;
        let discoverable = adapter.is_discoverable().await?;
        let pairable: bool = adapter.is_pairable().await?;

        let info = InfoTable::from((
            self.adapter.clone(),
            address,
            address_type,
            is_powered,
            discoverable,
            pairable,
        ));
        format_info(format.unwrap(), &[info])?;

        Ok(())
    }
}

impl PowerCommand {
    pub async fn run(
        &self,
        session: &Session,
        global_adapter: Option<String>,
    ) -> anyhow::Result<()> {
        let adapter_name = match global_adapter {
            Some(name) => name.clone(),
            None => session
                .adapter_names()
                .await?
                .into_iter()
                .next()
                .ok_or_else(|| anyhow::anyhow!("No Bluetooth adapters found"))?,
        };

        let target_state = self.state == PowerState::On;
        let state_str = if target_state { "on" } else { "off" };

        println!("Setting adapter '{adapter_name}' to {state_str}...");

        session
            .adapter(&adapter_name)?
            .set_powered(target_state)
            .await?;

        println!("Adapter '{adapter_name}' powered {state_str}.");

        Ok(())
    }
}

impl ResetCommand {
    pub async fn run(&self, session: &Session, global_adapter: Option<String>) -> Result<()> {
        let adapter_name = match global_adapter {
            Some(name) => name,
            None => session
                .adapter_names()
                .await?
                .into_iter()
                .next()
                .ok_or_else(|| anyhow::anyhow!("No Bluetooth adapters found"))?,
        };

        println!("Resetting adapter '{adapter_name}'...");

        let adapter = session.adapter(&adapter_name)?;

        adapter.set_powered(false).await?;

        sleep(Duration::from_secs(2)).await;

        adapter.set_powered(true).await?;

        println!("Adapter '{adapter_name}' successfully restarted.");

        Ok(())
    }
}
