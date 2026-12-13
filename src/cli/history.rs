use crate::db::Database;
use crate::cli::Format;
use crate::render::{DeviceListTable, DeviceTable, DiffDeviceTable, DevicesShowTable, RSSITable, ScanTable};
use crate::format::format_info;
use anyhow::Result;
use asciigraph::{Config, plot};
use clap::{Args, Subcommand};
use itertools::{EitherOrBoth, Itertools};
// use tabled::grid::records;
use std::io::{self, Write};
use crate::selectors::{DeviceSelector, ScanSelector, handle_device_selector, handle_scan_selector};

/// Query saved devices, scans, and events
#[derive(Debug, Args)]
pub struct History {
    #[command(subcommand)]
    command: HistoryCommands,
}

impl History {
    pub async fn run(self, database: &Database, global_favorite: bool, global_format: Option<Format>) -> Result<()> {
        match self.command {
            HistoryCommands::Scans(scans) => scans.run(database, global_format).await?,
            HistoryCommands::Devices(devices) => devices.run(database, global_favorite, global_format).await?,
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Subcommand)]
enum HistoryCommands {
    Scans(Scans),
    Devices(Devices),
}

/// Manage saved scan snapshots
#[derive(Debug, Clone, Args)]
struct Scans {
    #[command(subcommand)]
    command: ScansCommands,
}

#[derive(Debug, Clone, Subcommand)]
enum ScansCommands {
    /// List snapshots with timestamps, names, and IDs
    Ls,
    /// Show devices in a snapshot by scan ID or name
    Show { scan: ScanSelector },
    /// Delete Scans
    Delete(ScansDeleteArgs),
    /// Compare two snapshots by scan ID or name
    Diff { old_scan: ScanSelector, new_scan: ScanSelector },
}

#[derive(Debug, Clone, Args)]
#[command(arg_required_else_help = true)]
struct ScansDeleteArgs {
    /// Delete all saved scans
    #[arg(long, conflicts_with = "scan")]
    all: bool,

    /// Delete a specific scan by ID or name
    scan: Option<ScanSelector>,
}
/// Manage saved devices
#[derive(Debug, Clone, Args)]
struct Devices {
    #[command(subcommand)]
    command: DevicesCommands,
}

#[derive(Debug, Clone, Subcommand)]
enum DevicesCommands {
    /// List saved devices
    Ls,
    /// Show scan history for one device (UUID, UUID prefix, MAC, name, or alias)
    Show { device: DeviceSelector, },
    /// Show stored RSSI values for a device (UUID, UUID prefix, MAC, name, or alias)
    Rssi {
        device: DeviceSelector,
        #[arg(long)]
        graph: bool,
    },
}

struct ListCommand;

impl ListCommand {
    pub async fn run(self, database: &Database, global_favorite: bool, global_format: Option<Format>) -> Result<()> {
        let mut list_data = Vec::new();
        let mut format = global_format;

        if format.is_none() {
            format = Some(Format::Text);
        }

        if global_favorite {
            let favorite_devices = database.get_favorite_devices().await?;

            if favorite_devices.is_empty() {
                format_info(format.unwrap(), &Vec::<DeviceListTable>::new())?;
                println!("No saved Bluetooth devices found.");
                return Ok(());
            }
            println!("Saved Bluetooth Devices:");

            for device in favorite_devices {
                let mac_address = database.get_device_mac(device.device_uuid).await?;
                list_data.push(DeviceListTable::from((device, mac_address)));
            }
        } else {
            let devices = database.get_all_active_devices().await?;

            if devices.is_empty() {
                println!("No Bluetooth devices found.");
                return Ok(());
            }
            println!("Bluetooth Devices:");

            for device in devices {
                let mac_address = database.get_device_mac(device.device_uuid).await?;
                list_data.push(DeviceListTable::from((device, mac_address)));
            }
        }
        format_info(format.unwrap(), &list_data)?;

        Ok(())
    }
}

#[allow(clippy::too_many_lines)]
impl Scans {
    pub async fn run(self, database: &Database, global_format: Option<Format>) -> Result<()> {
        match self.command {
            ScansCommands::Ls => {
                let scans = database.get_scan_history().await?;
                let mut format = global_format;

                if format.is_none() {
                    format = Some(Format::Text);
                }

                if scans.is_empty() {
                    format_info(format.unwrap(), &Vec::<ScanTable>::new())?;
                    println!("No scans found");
                    return Ok(());
                }

                let rows: Vec<ScanTable> = scans.into_iter().map(ScanTable::from).collect();
                format_info(format.unwrap(), &rows)?;
            }

            ScansCommands::Show { scan } => {
                let scan_id = handle_scan_selector(database, &scan).await?;
                let devices = database.get_scan_devices(scan_id).await?;
                let mut format = global_format;

                if format.is_none() {
                    format = Some(Format::Text);
                }

                if devices.is_empty() {
                    format_info(format.unwrap(), &Vec::<DeviceTable>::new())?;
                    println!("No devices found for Scan {scan_id}");
                    return Ok(());
                }

                let rows: Vec<DeviceTable> = devices.into_iter().map(DeviceTable::from).collect();
                format_info(format.unwrap(), &rows)?;
            }

            ScansCommands::Delete(args) => {
                if args.all {
                    print!("Delete all scan history? [y/N] ");
                    io::stdout().flush()?;
                    let mut response = String::new();
                    io::stdin().read_line(&mut response)?;

                    if matches!(response.trim(), "y" | "Y") {
                        database.delete_scans().await?;
                        println!("Deleted all scan history");
                    } else {
                        println!("Cancelled");
                    }
                } else if let Some(scan) = args.scan {
                    let scan_id = handle_scan_selector(database, &scan).await?;
                    if database.delete_scan(scan_id).await? {
                        println!("Deleted Scan {scan_id}");
                    } else {
                        println!("Scan {scan_id} does not exist");
                    }
                }
            }

            ScansCommands::Diff { old_scan, new_scan } => {
                let old_scan = handle_scan_selector(database, &old_scan).await?;
                let new_scan = handle_scan_selector(database, &new_scan).await?;
                let mut devices_1 = database.get_scan_devices(old_scan).await?;
                let mut devices_2 = database.get_scan_devices(new_scan).await?;
                let mut format = global_format;

                devices_1.sort_by_key(|d| d.device_uuid);
                devices_2.sort_by_key(|d| d.device_uuid);

                let mut added = Vec::new();
                let mut missing = Vec::new();
                let mut persisted = Vec::new();

                for i in devices_1
                    .into_iter()
                    .merge_join_by(devices_2, |one, two| one.device_uuid.cmp(&two.device_uuid))
                {
                    match i {
                        EitherOrBoth::Left(one) => missing.push(one),
                        EitherOrBoth::Right(two) => added.push(two),
                        EitherOrBoth::Both(_one, two) => persisted.push(two),
                    }
                }

                if format.is_none() {
                    format = Some(Format::Text);
                }

                println!("Diffing Scan {old_scan} and {new_scan}");
                println!("{}", "-".repeat(80));

                println!("New ({} devices)", added.len());
                if added.is_empty() {
                    format_info(format.clone().unwrap(), &Vec::<DiffDeviceTable>::new())?;
                    println!("No new devices between scans\n");
                } else {
                    let rows: Vec<DiffDeviceTable> = added.into_iter().map(DiffDeviceTable::from).collect();
                    format_info(format.clone().unwrap(), &rows)?;
                }

                println!("\n\nOld ({} devices)", missing.len());
                if missing.is_empty() {
                    format_info(format.clone().unwrap(), &Vec::<DiffDeviceTable>::new())?;
                    println!("No devices missing between scans\n");
                } else {
                    let rows: Vec<DiffDeviceTable> = missing.into_iter().map(DiffDeviceTable::from).collect();
                    format_info(format.clone().unwrap(), &rows)?;
                }

                println!("\n\nPersisted ({})", persisted.len());
                if persisted.is_empty() {
                    format_info(format.clone().unwrap(), &Vec::<DiffDeviceTable>::new())?;
                    println!("No devices persisted between scans\n");
                    return Ok(());
                }

                let rows: Vec<DiffDeviceTable> = persisted.into_iter().map(DiffDeviceTable::from).collect();
                format_info(format.clone().unwrap(), &rows)?;
            }
        }

        Ok(())
    }
}

impl Devices {
    pub async fn run(self, database: &Database, global_favorite: bool, global_format: Option<Format>) -> Result<()> {
        match self.command {
            DevicesCommands::Ls => ListCommand.run(database, global_favorite, global_format).await?,
            DevicesCommands::Show { device } => {
                let resolved_address = handle_device_selector(database, &device).await?;
                let search_mac = resolved_address.to_string().to_uppercase();
                let mut format = global_format;

                if format.is_none() {
                    format = Some(Format::Text);
                }

                let history = database.get_device_history(&search_mac).await?;

                if history.is_empty() {
                    println!("No scan history found for device: {}", search_mac);
                    return Ok(());
                }

                let alias = database.get_device_by_mac(&search_mac).await?
                    .and_then(|device| device.user_label);
                let rows: Vec<DevicesShowTable> = history.into_iter()
                    .map(|device| DevicesShowTable::from((device, alias.clone()))).collect();
                format_info(format.unwrap(), &rows)?;
            }

            DevicesCommands::Rssi { device, graph } => {
                let mac_address = handle_device_selector(database, &device).await?.to_string();
                let rssi_history = database.get_rssi_history(&mac_address).await?;
                let mut format = global_format;

                if graph {
                    if format.is_some() {
                        println!("Graphing does not support the format flag");
                        return Ok(());
                    }

                    if rssi_history.is_empty() {
                        println!("No RSSI data found to graph for {mac_address}");
                        return Ok(());
                    }

                    let plot_data: Vec<f64> =
                        rssi_history.iter().map(|row| f64::from(row.1)).collect();

                    let start_time = rssi_history
                        .iter()
                        .map(|(dt, _)| dt.timestamp())
                        .min()
                        .unwrap();
                    let end_time = rssi_history
                        .iter()
                        .map(|(dt, _)| dt.timestamp())
                        .max()
                        .unwrap();

                    let duration_secs = i32::try_from(end_time - start_time).unwrap_or(i32::MAX);
                    let duration = f64::from(duration_secs);

                    let config = Config::default()
                        .height(10)
                        .width(40)
                        .x_axis_range(0.0, duration)
                        .x_axis_tick_count(4)
                        .x_axis_value_formatter(Box::new(|secs: f64| {
                            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                            let total_secs = (secs as i64).max(0) as u64;
                            let mins = total_secs / 60;
                            let remainder_secs = total_secs % 60;

                            if mins > 0 {
                                format!("{mins}m{remainder_secs}s")
                            } else {
                                format!("{remainder_secs}s")
                            }
                        }));

                    let graph_string = plot(&plot_data, config);
                    println!("RSSI Graph for {mac_address}:\n{graph_string}");
                } else {
                    if format.is_none() {
                        format = Some(Format::Text);
                    }

                    println!("RSSI data for {mac_address}:");
                    let rows: Vec<RSSITable> = rssi_history.into_iter().map(RSSITable::from).collect();
                    format_info(format.unwrap(), &rows)?;
                }
            }
        }

        Ok(())
    }
}
