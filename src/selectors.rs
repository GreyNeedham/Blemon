use anyhow::{Context, Result, bail};
use bluer::{Address, Device, gatt::remote::{Characteristic, Service}};
use sqlx::FromRow;
use std::str::FromStr;
use uuid::Uuid;

use crate::db::Database;

#[derive(Debug, Clone)]
pub enum DeviceSelector {
    Mac(Address),
    Uuid(Uuid),
    UuidPrefix(String),
    Text(String), // device name or user-defined alias
}

impl std::fmt::Display for DeviceSelector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Mac(address) => address.fmt(formatter),
            Self::Uuid(uuid) => uuid.fmt(formatter),
            Self::Text(text) | Self::UuidPrefix(text) => text.fmt(formatter),
        }
    }
}

impl FromStr for DeviceSelector {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if let Ok(address) = input.parse::<Address>() {
            return Ok(Self::Mac(address));
        }

        if let Ok(uuid) = Uuid::parse_str(input) {
            return Ok(Self::Uuid(uuid));
        }

        let possible_prefix = input.replace('-', "");

        if possible_prefix.len() >= 4
            && possible_prefix.len() < 32
            && possible_prefix.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Ok(Self::UuidPrefix(input.to_owned()));
        }

        Ok(Self::Text(input.to_owned()))
    }
}

#[derive(Debug, Clone, FromRow, PartialEq, Eq)]
pub struct ResolvedDevice {
    pub device_uuid: Uuid,
    pub device_name: Option<String>,
    pub mac_address: String,
    pub address_type: String,
}

async fn resolve_device_selector(
    database: &Database,
    selector: &DeviceSelector,
) -> Result<Vec<ResolvedDevice>> {
    let mut devices = match selector {
        DeviceSelector::Mac(address) => database.get_devices_by_mac(&address.to_string()).await?,
        DeviceSelector::Uuid(uuid) => database.get_device_by_uuid(*uuid).await?,
        DeviceSelector::UuidPrefix(prefix) => database.get_devices_by_uuid_prefix(prefix).await?,
        DeviceSelector::Text(text) => database.get_devices_by_name(text).await?,
    };

    for device in database.get_devices_by_alias(&selector.to_string()).await? {
        if !devices.iter().any(|matched| matched.device_uuid == device.device_uuid) {
            devices.push(device);
        }
    }

    let mut resolved = Vec::with_capacity(devices.len());
    for device in devices {
        if let Some(address) = database
            .get_latest_address_for_device(device.device_uuid)
            .await?
        {
            resolved.push(ResolvedDevice {
                device_uuid: device.device_uuid,
                device_name: device.device_name,
                mac_address: address.mac_address,
                address_type: address.address_type,
            });
        }
    }

    Ok(resolved)
}

pub async fn handle_device_selector(
    database: &Database,
    selector: &DeviceSelector,
) -> Result<Address> {
    let matches = resolve_device_selector(database, selector).await?;

    let selected = match matches.as_slice() {
        [] => bail!("no device matched selector \"{selector}\""),
        [device] => device,
        devices => {
            let candidates = devices
                .iter()
                .map(|device| {
                    format!(
                        "  {}  {}  {}",
                        device.device_uuid,
                        device.mac_address,
                        device.device_name.as_deref().unwrap_or("Unknown"),
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");

            bail!(
                "selector \"{selector}\" matched multiple devices:\n{candidates}\nuse a more specific selector"
            );
        }
    };

    let address = selected.mac_address.parse::<Address>().with_context(|| {
        format!(
            "database contains an invalid Bluetooth address for device {}",
            selected.device_uuid,
        )
    })?;

    Ok(address)
}

#[derive(Debug, Clone)]
pub enum ScanSelector {
    Id(i32),
    Name(String),
}

impl std::fmt::Display for ScanSelector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Id(id) => id.fmt(formatter),
            Self::Name(name) => name.fmt(formatter),
        }
    }
}

impl FromStr for ScanSelector {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.trim().is_empty() {
            return Err("expected a scan ID or scan name".to_owned());
        }

        match input.parse::<i32>() {
            Ok(id) => Ok(Self::Id(id)),
            Err(_) => Ok(Self::Name(input.to_owned())),
        }
    }
}

pub async fn handle_scan_selector(database: &Database, selector: &ScanSelector) -> Result<i32> {
    let scan = match selector {
        ScanSelector::Id(id) => database.get_scan(*id).await?,
        ScanSelector::Name(name) => database.get_scan_by_name(name).await?,
    };

    let scan = scan.with_context(|| format!("no scan matched selector \"{selector}\""))?;
    Ok(scan.scan_id)
}

#[derive(Debug, Clone)]
pub enum GattSelector {
    Id(u16),
    Uuid(Uuid),
    UuidPrefix(String),
    Alias(String),
}

pub type CharacteristicSelector = GattSelector;
pub type ServiceSelector = GattSelector;

impl std::fmt::Display for GattSelector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Id(id) => id.fmt(formatter),
            Self::Uuid(uuid) => uuid.fmt(formatter),
            Self::UuidPrefix(prefix) | Self::Alias(prefix) => prefix.fmt(formatter),
        }
    }
}

impl FromStr for GattSelector {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.trim().is_empty() {
            return Err("expected an ID, UUID, UUID prefix, or alias".to_owned());
        }
        if let Ok(uuid) = Uuid::parse_str(input) {
            return Ok(Self::Uuid(uuid));
        }
        if let Ok(id) = input.parse::<u16>() {
            return Ok(Self::Id(id));
        }
        let prefix = input.replace('-', "");
        if (4..32).contains(&prefix.len()) && prefix.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Ok(Self::UuidPrefix(input.to_owned()));
        }
        Ok(Self::Alias(input.to_owned()))
    }
}

pub async fn handle_service_selector(
    database: &Database,
    device: &Device,
    selector: &ServiceSelector,
) -> Result<Service> {
    let aliases = database.get_services_by_alias(device.address(), &selector.to_string()).await?;
    let mut matches = Vec::new();
    for service in device.services().await? {
        let uuid = service.uuid().await?;
        let selected = match selector {
            ServiceSelector::Id(id) => service.id() == *id,
            ServiceSelector::Uuid(value) => uuid == *value,
            ServiceSelector::UuidPrefix(prefix) => uuid.simple().to_string()
                .starts_with(&prefix.replace('-', "").to_ascii_lowercase()),
            ServiceSelector::Alias(_) => false,
        };
        if selected || aliases.contains(&uuid) {
            matches.push(service);
        }
    }
    match matches.len() {
        0 => bail!("Service not found: {selector}"),
        1 => Ok(matches.remove(0)),
        _ => bail!("Multiple services match '{selector}'; use a service ID"),
    }
}

pub async fn handle_characteristic_selector(
    database: &Database,
    device: &Device,
    service: Option<&Service>,
    selector: &CharacteristicSelector,
) -> Result<Characteristic> {
    let services = match service {
        Some(service) => vec![service.clone()],
        None => device.services().await?,
    };
    let aliases = database.get_characteristics_by_alias(device.address(), &selector.to_string()).await?;
    let mut matches = Vec::new();
    for service in services {
        for characteristic in service.characteristics().await? {
            let uuid = characteristic.uuid().await?;
            let selected = match selector {
                CharacteristicSelector::Id(id) => characteristic.id() == *id,
                CharacteristicSelector::Uuid(value) => uuid == *value,
                CharacteristicSelector::UuidPrefix(prefix) => uuid.simple().to_string()
                    .starts_with(&prefix.replace('-', "").to_ascii_lowercase()),
                CharacteristicSelector::Alias(_) => false,
            };
            if selected || aliases.contains(&uuid) {
                matches.push(characteristic);
            }
        }
    }

    match matches.len() {
        0 => bail!("Characteristic not found: {selector}"),
        1 => Ok(matches.remove(0)),
        _ => bail!("Multiple characteristics match '{selector}'; use an ID or --service"),
    }
}
