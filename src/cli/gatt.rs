use crate::render::{CharacteristicPropertyTable, CharacteristicTable, ServicePropertyTable, ServiceTable};
use crate::cli::Format;
use crate::format::format_info;
use anyhow::{Context, Result, bail};
use bluer::{Device, Session, gatt::remote::Service};
use clap::{Args, Subcommand};

use crate::db::Database;
use crate::gatt::{self, service_name};
use crate::selectors::{CharacteristicSelector, ServiceSelector, handle_characteristic_selector, handle_service_selector};

/// Explore the active device's live GATT structure
#[derive(Debug, Args)]
pub struct Gatt {
    /// Override the saved service for one command
    #[arg(long, short = 'S', global = true, value_name = "SERVICE")]
    service: Option<ServiceSelector>,

    #[command(subcommand)]
    command: GattCommands,
}

#[derive(Debug, Subcommand)]
enum GattCommands {
    /// Print the explicit or saved service tree, or the whole device
    Tree {
        /// Show the whole device, ignoring the saved service
        #[arg(long, conflicts_with = "service")]
        all: bool,
    },

    /// List, inspect, or save services on the active device
    #[command(subcommand)]
    Service(GattServiceCommands),

    /// List or operate on characteristics in the selected service scope
    #[command(subcommand)]
    Char(GattCharCommands),
}

#[derive(Debug, Subcommand)]
enum GattServiceCommands {
    /// List all services on the active device
    Ls,

    /// Show information for an explicit or saved service
    Info {
        #[arg(value_name = "SERVICE")]
        selector: Option<ServiceSelector>,
    },

    /// Save or replace the default service
    Save {
        #[arg(value_name = "SERVICE")]
        selector: ServiceSelector,
    },

    /// Clear the saved service without disconnecting the device
    ClearSaved,
}

#[derive(Debug, Subcommand)]
enum GattCharCommands {
    /// List characteristics in the selected service scope
    Ls {
        /// List characteristics from all services, ignoring the saved service
        #[arg(long, conflicts_with = "service")]
        all: bool,
    },

    /// Show metadata and permissions for one characteristic
    Info {
        /// ID, UUID, UUID prefix, or alias within the selected service scope
        characteristic: CharacteristicSelector,
    },

    /// Read a characteristic value as hexadecimal bytes
    Read {
        /// ID, UUID, UUID prefix, or alias within the selected service scope
        characteristic: CharacteristicSelector,
    },

    /// Write hexadecimal bytes to a characteristic
    Write {
        /// ID, UUID, UUID prefix, or alias within the selected service scope
        characteristic: CharacteristicSelector,

        /// Hexadecimal bytes to write, such as 01ff20
        hex_bytes: String,
    },
}

impl Gatt {
    pub async fn run(self, database: &Database, global_format: Option<Format>, global_adapter: Option<String>) -> Result<()> {
        let session = Session::new().await?;
        let adapter = match global_adapter {
            Some(name) => session.adapter(&name)?,
            None => session.default_adapter().await?,
        };

        if !adapter.is_powered().await? {
            anyhow::bail!(
                "Cannot scan: current Bluetooth adapter '{}' is unavailable. Power on adapter first.", adapter.name()
            )
        }

        let device = gatt::get_connected_device(database, &adapter).await?;

        let mut service_selector = self.service;
        let mut use_saved_service = true;

        match &self.command {
            GattCommands::Service(GattServiceCommands::Info { selector }) => {
                if service_selector.is_none() {
                    service_selector = selector.clone();
                }
            }
            GattCommands::Service(_) => {
                service_selector = None;
                use_saved_service = false;
            }
            GattCommands::Tree { all } => {
                use_saved_service = !*all;
            }
            GattCommands::Char(GattCharCommands::Ls { all }) => {
                use_saved_service = !*all;
            }
            _ => {}
        }

        let mut service = None;
        if let Some(selector) = service_selector {
            service = Some(handle_service_selector(database, &device, &selector).await?);
        } else if use_saved_service {
            service = gatt::get_saved_service(database, &device).await?;
        }

        match self.command {
            GattCommands::Tree { all: _ } => {
                let services = match service {
                    Some(service) => vec![service],
                    None => device.services().await.context("Failed to list services")?,
                };
                if services.is_empty() {
                    println!("No GATT services found");
                }

                for service in services {
                    let uuid = service.uuid().await?;
                    println!("Service '{}' (ID {}, UUID {}):", service_name(uuid), service.id(), uuid);
                    let characteristics = service.characteristics().await
                        .context("Failed to list characteristics")?;
                    if characteristics.is_empty() {
                        println!("  No GATT characteristics found");
                    }
                    for (index, characteristic) in characteristics.iter().enumerate() {
                        let last = index + 1 == characteristics.len();
                        let branch = if last { "└──" } else { "├──" };
                        let indent = if last { "    " } else { "│   " };
                        let uuid = characteristic.uuid().await?;
                        let flags = crate::render::format_char_flags(characteristic.flags().await?);
                        println!("  {branch} Characteristic '{}' (ID {}, UUID {}) [{}]",
                            gatt::characteristic_name(uuid), characteristic.id(), uuid, flags);

                        let descriptors = characteristic.descriptors().await
                            .context("Failed to list descriptors")?;
                        for (index, descriptor) in descriptors.iter().enumerate() {
                            let branch = if index + 1 == descriptors.len() { "└──" } else { "├──" };
                            let uuid = descriptor.uuid().await?;
                            let name = match bluer::id::Descriptor::try_from(uuid) {
                                Ok(descriptor) => descriptor.to_string(),
                                Err(_) => "Unknown".to_owned(),
                            };
                            println!("  {indent}{branch} Descriptor '{}' (ID {}, UUID {})",
                                name, descriptor.id(), uuid);
                        }
                    }
                    println!();
                }
            }
            GattCommands::Service(command) => command.run(database, &device, service, global_format.clone()).await?,
            GattCommands::Char(command) => command.run(database, &device, service, global_format.clone()).await?,
        }

        Ok(())
    }
}

impl GattServiceCommands {
    async fn run(self, database: &Database, device: &Device, service: Option<Service>, global_format: Option<Format>) -> Result<()> {
        match self {
            Self::Ls => {
                let services = device.services().await?;
                let mut format = global_format;

                if format.is_none() {
                    format = Some(Format::Text);
                }

                if services.is_empty() {
                    format_info(format.unwrap(), &Vec::<ServiceTable>::new())?;
                    println!("No GATT services found");
                    return Ok(());
                }

                let mut rows = Vec::new();
                for service in services {
                    let service_uuid = service.uuid().await?;
                    let service_name = gatt::service_name(service_uuid);
                    let alias = database.get_service_alias(device.address(), service_uuid).await?;
                    rows.push(ServiceTable::from((alias, service_name, service_uuid, service)));
                }
                format_info(format.unwrap(), &rows)?;
            }
            Self::Info { .. } => {
                let service = service.context("No service selected; provide a selector or run `blemon gatt service save` first")?;
                let service_uuid = service.uuid().await?;
                let mut format = global_format;

                if format.is_none() {
                    format = Some(Format::Text);
                }

                println!("Showing info for service '{}' with UUID '{}':\n", service_name(service_uuid), service_uuid);

                let rows: Vec<ServicePropertyTable> = service
                    .all_properties()
                    .await?
                    .into_iter()
                    .map(ServicePropertyTable::from).collect();
                format_info(format.unwrap(), &rows)?;
            },
            Self::Save { selector } => {
                let service = gatt::save_service(database, device, &selector).await?;
                let service_uuid = service.uuid().await?;
                println!(
                    "Saved service '{}' with UUID '{}' and ID {}",
                    service_name(service_uuid),
                    service_uuid,
                    service.id()
                );
            }
            Self::ClearSaved => {
                gatt::clear_saved_service(database).await?;
                println!("Cleared saved service");
            }
        }

        Ok(())
    }
}

impl GattCharCommands {
    async fn run(self, database: &Database, device: &Device, service: Option<Service>, global_format: Option<Format>) -> Result<()> {
        match self {
            Self::Ls { .. } => {
                let services = match service {
                    Some(service) => vec![service],
                    None => device.services().await?,
                };
                let mut format = global_format;

                if format.is_none() {
                    format = Some(Format::Text);
                }

                if services.is_empty() {
                    format_info(format.clone().unwrap(), &Vec::<ServicePropertyTable>::new())?;
                    println!("No GATT services found");
                    return Ok(());
                }

                for service in services {
                    let service_uuid = service.uuid().await?;
                    let mut rows = Vec::new();
                    for characteristic in service.characteristics().await? {
                        let characteristic_uuid = characteristic.uuid().await?;
                        let alias = database.get_characteristic_alias(device.address(), characteristic_uuid).await?;
                        rows.push(CharacteristicTable::from((
                            alias,
                            characteristic.id(),
                            gatt::characteristic_name(characteristic_uuid),
                            characteristic_uuid,
                            characteristic.flags().await?,
                        )));
                    }

                    println!(
                        "Service '{}' (ID {}, UUID {}):",
                        service_name(service_uuid),
                        service.id(),
                        service_uuid
                    );
                    if rows.is_empty() {
                        format_info(format.clone().unwrap(), &Vec::<CharacteristicTable>::new())?;
                        println!("No GATT characteristics found");
                    } else {
                        format_info(format.clone().unwrap(), &rows)?;
                    }
                    println!();
                }
            }
            Self::Info { characteristic } => {
                let characteristic = handle_characteristic_selector(database, device, service.as_ref(), &characteristic).await?;
                let mut format = global_format;

                if format.is_none() {
                    format = Some(Format::Text);
                }

                let rows: Vec<CharacteristicPropertyTable> = characteristic
                    .all_properties()
                    .await?
                    .into_iter()
                    .map(CharacteristicPropertyTable::from).collect();
                format_info(format.unwrap(), &rows)?;
            }
            Self::Read { characteristic } => {
                let characteristic = handle_characteristic_selector(database, device, service.as_ref(), &characteristic).await?;
                let value = characteristic.read().await.context("Failed to read characteristic")?;
                let bytes: Vec<String> = value.iter().map(|byte| format!("{byte:02x}")).collect();
                println!("{}", if bytes.is_empty() { "Empty".to_owned() } else { bytes.join(" ") });
            }
            Self::Write {
                characteristic,
                hex_bytes,
            } => {
                let value = parse_hex_bytes(&hex_bytes)?;
                let characteristic = handle_characteristic_selector(database, device, service.as_ref(), &characteristic).await?;
                let flags = characteristic.flags().await
                    .context("Failed to get write permissions")?;
                let op_type = if flags.write {
                    bluer::gatt::WriteOp::Request
                } else if flags.write_without_response {
                    bluer::gatt::WriteOp::Command
                } else {
                    bail!("Characteristic does not support writes");
                };
                let request = bluer::gatt::remote::CharacteristicWriteRequest {
                    op_type,
                    ..Default::default()
                };
                characteristic.write_ext(&value, &request).await.context("Failed to write characteristic")?;
                println!("Value written successfully.");
            }
        }

        Ok(())
    }
}

fn parse_hex_bytes(input: &str) -> Result<Vec<u8>> {
    if input.is_empty() {
        bail!("Hex input is empty");
    }
    if !input.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        bail!("Invalid hexadecimal digits");
    }
    if input.len() % 2 != 0 {
        bail!("Hex input must have an even number of digits");
    }

    (0..input.len()).step_by(2)
        .map(|index| u8::from_str_radix(&input[index..index + 2], 16)
            .context("Invalid hexadecimal byte"))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::cli::Cli;
    use clap::Parser;

    #[test]
    fn service_selectors_work_in_gatt_and_alias_commands() {
        for selector in ["12", "0000180f-0000-1000-8000-00805f9b34fb", "0000180f", "battery"] {
            for command in ["info", "save"] {
                assert!(Cli::try_parse_from(["blemon", "gatt", "service", command, selector]).is_ok());
            }
            assert!(Cli::try_parse_from(["blemon", "gatt", "--service", selector, "char", "ls"]).is_ok());
            assert!(Cli::try_parse_from(["blemon", "gatt", "char", "read", "42", "--service", selector]).is_ok());
            assert!(Cli::try_parse_from(["blemon", "alias", "service", "set", selector, "power"]).is_ok());
            assert!(Cli::try_parse_from(["blemon", "alias", "service", "remove", selector]).is_ok());
            assert!(Cli::try_parse_from(["blemon", "alias", "char", "set", "42", "level", "--service", selector]).is_ok());
            assert!(Cli::try_parse_from(["blemon", "alias", "char", "remove", "42", "--service", selector]).is_ok());
        }
        assert!(Cli::try_parse_from(["blemon", "gatt", "service", "info"]).is_ok());
        assert!(Cli::try_parse_from(["blemon", "gatt", "char", "ls", "--all", "--service", "battery"]).is_err());
    }
}
