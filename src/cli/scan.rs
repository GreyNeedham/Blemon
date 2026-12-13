use crate::db::{AddDevice, Database};
use crate::render::{DeviceAttributeTable, make_table};
use crate::cli::Format;
use crate::format::{format_info, format_changes};
use anyhow::Result;
use bluer::{AdapterEvent, Address, Session};
use clap::Args;
use futures::StreamExt;
use std::collections::HashSet;
use std::time::Duration;
use uuid::Uuid;

/// Stream nearby BLE device observations
#[derive(Debug, Args)]
pub struct Scan {
    /// Abort after the given time (seconds)
    #[arg(long, short)]
    timeout: Option<u64>,

    /// Skip repeat observations
    #[arg(long)]
    once: bool,

    /// Only display devices whose attributes have changed since the last scan
    #[arg(long, short)]
    changes: bool,

    /// Display scan results without saving scans or device observations
    #[arg(long)]
    no_store: bool,

    /// Name for the scan snapshot
    #[arg(long)]
    name_scan: Option<String>,

    #[command(flatten)]
    filters: ScanFilters,
}

#[derive(Debug, Args)]
pub struct ScanFilters {
    /// Only display devices whose name or alias contains NAME (case-insensitive)
    #[arg(long)]
    pub name: Option<String>,

    /// Only display this complete Bluetooth MAC address
    #[arg(long, value_name = "MAC", value_parser = parse_address)]
    pub address: Option<Address>,

    /// Only display devices paired with this host
    #[arg(long)]
    pub paired: bool,

    /// Only display devices at or above this RSSI in dBm
    #[arg(long, allow_negative_numbers = true)]
    pub rssi_min: Option<i16>,
}

fn parse_address(input: &str) -> Result<Address, String> {
    let error = "expected a complete Bluetooth MAC address in AA:BB:CC:DD:EE:FF format";
    if input.len() != 17
        || !input
            .split(':')
            .all(|part| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_hexdigit()))
    {
        return Err(error.to_owned());
    }
    input.parse().map_err(|_| error.to_owned())
}

impl ScanFilters {
    pub fn is_active(&self) -> bool {
        self.name.is_some() || self.address.is_some() || self.paired || self.rssi_min.is_some()
    }
}

impl Scan {
    pub async fn run(self, database: &Database, saved_only: bool, global_adapter: Option<String>) -> Result<()> {
        let timeout = self.timeout;
        let once = self.once;
        let changes = self.changes;
        let name_scan = self.name_scan;
        let filters = self.filters;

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

        let previous_scan = database.get_previous_scan().await?;
        
        if changes {
            if previous_scan.is_none() {
                println!("No previous scan found. Use the --changes option after a scan has been performed.");
                return Ok(());
            }
        }

        let scan_id = if self.no_store {
            None
        } else {
            Some(database.add_scan().await?)
        };

        if let (Some(name), Some(scan_id)) = (name_scan, scan_id) {
            if !name.trim().is_empty() {
                database.set_scan_label(scan_id, Some(&name)).await?;
            }
        }

        let scan_title = match scan_id {
            Some(scan_id) => format!("Scan snapshot {scan_id}"),
            None => "Scan (not stored)".to_owned(),
        };
        println!("Started {}", scan_title.to_lowercase());
        let discovery = adapter.discover_devices().await?;
        let stop = async move {
            match timeout {
                Some(seconds) => tokio::time::sleep(Duration::from_secs(seconds)).await,
                None => futures::future::pending::<()>().await,
            }
        };

        let discovery = discovery.take_until(stop);
        futures::pin_mut!(discovery);

        let mut scan_table = Vec::new();
        let mut device_addresses: Vec<Address> = Vec::new();
        let mut observed_addresses = HashSet::new();

        while let Some(event) = discovery.next().await {
            let AdapterEvent::DeviceAdded(addr) = event else {
                continue;
            };

            if once {
                if self.no_store && !observed_addresses.insert(addr) {
                    continue;
                }
                let device = database
                    .get_device_by_mac(&addr.to_string())
                    .await?
                    .map(|d| d.device_uuid);

                if !self.no_store && database.find_device_in_sighting(device).await? {
                    continue;
                }
            }

            let observation = async {
                let device = adapter.device(addr)?;
                let name = device.name().await?;
                let paired = device.is_paired().await?;
                let conn = device.is_connected().await?;
                let trust = device.is_trusted().await?;
                let rssi = device.rssi().await?;
                let tx_pwr = device.tx_power().await?;
                let addr_type = device.address_type().await?;

                Ok::<_, bluer::Error>((name, paired, conn, trust, rssi, tx_pwr, addr_type))
            }.await;

            let (name, paired, conn, trust, rssi, tx_pwr, addr_type) =
                match observation {
                    Ok(values) => values,
                    Err(error) if error.kind == bluer::ErrorKind::NotFound => continue,
                    Err(error) => return Err(error.into()),
                };
            
            let stored_device = database.get_device_by_mac(&addr.to_string()).await?;
            let alias = stored_device.as_ref().and_then(|device| device.user_label.clone());
            let mut device_uuid = stored_device.as_ref().map(|device| device.device_uuid);
            let change_name = name.clone();

            let saved = !saved_only || stored_device.as_ref()
                .is_some_and(|device| device.favorite && device.deleted_at.is_none());
            let matches = filters.name.as_ref().is_none_or(|query| {
                let query = query.to_lowercase();
                !query.is_empty()
                    && (name
                        .as_ref()
                        .is_some_and(|name| name.to_lowercase().contains(&query))
                        || alias.as_ref().is_some_and(|alias| alias.to_lowercase().contains(&query)))
            }) && filters.address.is_none_or(|address| address == addr)
                && (!filters.paired || paired)
                && filters
                    .rssi_min
                    .is_none_or(|minimum| rssi.is_some_and(|value| value >= minimum))
                && saved;

            if let Some(scan_id) = scan_id {
                let mac_address = addr.to_string();
                let uuid = device_uuid.unwrap_or_else(Uuid::new_v4);

                database
                    .add_device(
                        &AddDevice {
                            device_uuid: uuid,
                            device_name: name.clone(),
                            mac_address,
                            address_type: addr_type.to_string(),
                            paired: Some(paired),
                            rssi_value: rssi,
                            advertisement_data: Vec::new(),
                            is_connected: Some(conn),
                            is_trusted: Some(trust),
                            tx_power: tx_pwr,
                        },
                        scan_id,
                    )
                    .await?;
                device_uuid = Some(uuid);
            }

            if !matches {
                continue;
            }

            let row = DeviceAttributeTable {
                alias,
                name,
                device_uuid,
                mac_address: addr.to_string(),
                rssi,
                is_paired: paired,
                is_connected: conn,
                is_trusted: trust,
            };

            if changes {
                let find_device = database.get_device_by_mac(&addr.to_string()).await?;
                let device = match find_device {
                    Some(find_device) => find_device,
                    None => continue,
                };

                let previous_device = database.get_all_scan_device(device.device_uuid, previous_scan.unwrap()).await?;
                let mut device_changes: Vec<String> = Vec::new();

                if !previous_device.is_empty() {
                    if change_name != previous_device[0].device_name {
                        device_changes.push(format!(
                            "Device name changed from {} to {}", 
                            format_changes(previous_device[0].device_name.as_ref()), 
                            format_changes(change_name)
                        ));
                    }
                    if device.user_label != previous_device[0].device_label {
                        device_changes.push(format!(
                            "Device label changed from {} to {}", 
                            format_changes(previous_device[0].device_label.as_ref()), 
                            format_changes(device.user_label.as_ref())
                        ));
                    }
                    if Some(paired) != previous_device[0].paired {
                        device_changes.push(format!(
                            "Device paired status changed from {} to {}", 
                            format_changes(previous_device[0].paired.as_ref()), 
                            format_changes(Some(paired))
                        ));
                    }
                    if Some(conn) != previous_device[0].is_connected {
                        device_changes.push(format!(
                            "Device connection status changed from {} to {}", 
                            format_changes(previous_device[0].is_connected.as_ref()), 
                            format_changes(Some(conn))
                        ));
                    }
                    if Some(trust) != previous_device[0].is_trusted {
                        device_changes.push(format!(
                            "Device trust status changed from {} to {}", 
                            format_changes(previous_device[0].is_trusted.as_ref()), 
                            format_changes(Some(trust))
                        ));
                    }
                    if rssi != previous_device[0].rssi_value {
                        device_changes.push(format!(
                            "Device RSSI changed from {} to {}", 
                            format_changes(previous_device[0].rssi_value.as_ref()), 
                            format_changes(rssi)
                        ));
                    }
                    if tx_pwr != previous_device[0].tx_power {
                        device_changes.push(format!(
                            "Device TX Power changed from {} to {}", 
                            format_changes(previous_device[0].tx_power.as_ref()), 
                            format_changes(tx_pwr)
                        ));
                    }
                    if addr_type.to_string() != previous_device[0].address_type {
                        device_changes.push(format!(
                            "Device address type changed from {} to {}", 
                            format_changes(Some(previous_device[0].address_type.as_str())), 
                            format_changes(Some(addr_type.to_string()))
                        ));
                    }
                }
                
                if device_changes.is_empty() {
                    continue;
                }
                println!("\nDevice changes for device: {:?} | {}", addr, device.user_label.unwrap_or(device.device_name.unwrap_or("Unknown".to_string())));
                format_info(Format::Json, &device_changes)?;   
            } else {
                match device_addresses.iter().position(|known| *known == addr) {
                    Some(index) => scan_table[index] = row,
                    None => {
                        device_addresses.push(addr);
                        scan_table.push(row);
                    }
                }
                print!("\x1b[2J\x1b[H"); // clear screen and move cursor to top left
                println!("Scan snapshot {} | Devices: {}", scan_title, scan_table.len());
                println!("{}", make_table(&scan_table));
            }
        }

        if (filters.is_active() || saved_only) && scan_table.is_empty() {
            println!("No devices matched the specified filter.");
        }

        Ok(())
    }
}
