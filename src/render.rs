use crate::db::models::{DevicesShow, SavedAlias, Scan, ScanDevice};
use bluer::{
    Address, AddressType,
    gatt::CharacteristicFlags,
    gatt::remote::{CharacteristicProperty, Service, ServiceProperty},
};
use chrono::{DateTime, Utc};
use tabled::{
    Table, Tabled,
    settings::{Style, Width, peaker::Priority},
};
use terminal_size::terminal_size;
use uuid::Uuid;
use serde::Serialize;

#[derive(Tabled, Serialize)]
#[tabled(display(Option, "tabled::derive::display::option", "—"))]
pub struct AliasTable {
    kind: String,
    name: Option<String>,
    alias: String,
    uuid: Uuid,
    mac_address: Option<String>,
    device: String,
}

impl From<(SavedAlias, Option<String>)> for AliasTable {
    fn from((saved, mac_address): (SavedAlias, Option<String>)) -> Self {
        let name = saved.name.or_else(|| {
            let name = match saved.kind.as_str() {
                "service" => crate::gatt::service_name(saved.uuid),
                "char" => crate::gatt::characteristic_name(saved.uuid),
                _ => return None,
            };
            (name != "Unknown").then_some(name)
        });
        Self {
            kind: saved.kind,
            name,
            alias: saved.alias,
            uuid: saved.uuid,
            mac_address,
            device: saved.device_alias.or(saved.device_name)
                .unwrap_or_else(|| saved.device_uuid.to_string()),
        }
    }
}

#[derive(Tabled, Serialize)]
pub struct ListTable {
    name: String,
    address: String,
}

impl From<(String, Address)> for ListTable {
    fn from((name, address): (String, Address)) -> ListTable {
        return ListTable {
            name,
            address: address.to_string(),
        };
    }
}

#[derive(Tabled, Serialize)]
pub struct InfoTable {
    name: String,
    address: String,
    address_type: String,
    is_powered: bool,
    discoverable: bool,
    pairable: bool,
}

impl From<(String, Address, AddressType, bool, bool, bool)> for InfoTable {
    fn from(
        (name, address, address_type, is_powered, discoverable, pairable): (
            String,
            Address,
            AddressType,
            bool,
            bool,
            bool,
        ),
    ) -> InfoTable {
        return InfoTable {
            name,
            address: address.to_string(),
            address_type: address_type.to_string(),
            is_powered,
            discoverable,
            pairable,
        };
    }
}

#[derive(Tabled, Serialize)]
#[tabled(display(Option, "tabled::derive::display::option", "—"))]
pub struct DeviceListTable {
    device_name: Option<String>,
    alias: Option<String>,
    device_uuid: Uuid,
    mac_address: Option<String>,
    #[tabled(format("{}", self.last_seen.format("%Y-%m-%d %H:%M:%S UTC")))]
    last_seen: DateTime<Utc>,
}

impl From<(crate::db::models::Device, Option<String>)> for DeviceListTable {
    fn from((device, mac_address): (crate::db::models::Device, Option<String>)) -> Self {
        Self {
            device_name: device.device_name,
            alias: device.user_label,
            device_uuid: device.device_uuid,
            mac_address,
            last_seen: device.last_seen,
        }
    }
}

#[derive(Tabled, Serialize)]
pub struct DeviceInfoTable {
    device_name: String,
    device_uuid: Uuid,
    #[tabled(format("{}", self.last_seen.format("%Y-%m-%d %H:%M:%S UTC")))]
    last_seen: DateTime<Utc>,
}

impl From<(Uuid, String, DateTime<Utc>)> for DeviceInfoTable {
    fn from((device_uuid, device_name, last_seen): (Uuid, String, DateTime<Utc>)) -> Self {
        Self { device_name, device_uuid, last_seen }
    }
}

#[derive(Tabled, Serialize)]
#[tabled(display(Option, "tabled::derive::display::option", "—"))]
pub struct DevicesShowTable {
    scan_id: i32,
    device_name: Option<String>,
    alias: Option<String>,
    device_uuid: Uuid,
    mac_address: String,
    rssi_value: i16,
    #[tabled(format("{}", self.last_seen.format("%Y-%m-%d %H:%M:%S UTC")))]
    last_seen: DateTime<Utc>,
}

impl From<(DevicesShow, Option<String>)> for DevicesShowTable {
    fn from((device, alias): (DevicesShow, Option<String>)) -> Self {
        Self {
            scan_id: device.scan_id,
            device_name: device.device_name,
            alias,
            device_uuid: device.device_uuid,
            mac_address: device.mac_address,
            rssi_value: device.rssi_value,
            last_seen: device.last_seen,
        }
    }
}

#[derive(Tabled, Serialize)]
#[tabled(display(Option, "tabled::derive::display::option", "—"))]
pub struct DeviceAttributeTable {
    pub(crate) name: Option<String>,
    pub(crate) alias: Option<String>,
    pub(crate) device_uuid: Option<Uuid>,
    pub(crate) mac_address: String,
    pub(crate) rssi: Option<i16>,
    pub(crate) is_paired: bool,
    pub(crate) is_connected: bool,
    pub(crate) is_trusted: bool,
}

#[derive(Tabled, Serialize)]
#[tabled(display(Option, "tabled::derive::display::option", "—"))]
pub struct ServiceTable {
    service_id: u16,
    service_name: String,
    alias: Option<String>,
    service_uuid: Uuid,
}

impl From<(Option<String>, String, Uuid, Service)> for ServiceTable {
    fn from((alias, service_name, service_uuid, service): (Option<String>, String, Uuid, Service)) -> Self {
        Self { service_id: service.id(), service_name, alias, service_uuid }
    }
}

#[derive(Tabled, Serialize)]
pub struct ServicePropertyTable {
    property: &'static str,
    value: String,
}

impl From<ServiceProperty> for ServicePropertyTable {
    fn from(property: ServiceProperty) -> ServicePropertyTable {
        let (name, value) = match property {
            ServiceProperty::Primary(primary) => ("Primary", primary.to_string()),
            ServiceProperty::Uuid(uuid) => ("UUID", uuid.to_string()),
            ServiceProperty::Includes(services) => (
                "Includes",
                if services.is_empty() {
                    "None".to_owned()
                } else {
                    services
                        .into_iter()
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                },
            ),
            other => ("Unknown", format!("{other:?}")),
        };
        return ServicePropertyTable {
            property: name,
            value,
        };
    }
}

#[derive(Tabled, Serialize)]
#[tabled(display(Option, "tabled::derive::display::option", "—"))]
pub struct CharacteristicTable {
    char_id: u16,
    char_name: String,
    alias: Option<String>,
    char_uuid: Uuid,
    flags: String,
}

impl From<(Option<String>, u16, String, Uuid, CharacteristicFlags)> for CharacteristicTable {
    fn from((alias, char_id, char_name, char_uuid, flags): (Option<String>, u16, String, Uuid, CharacteristicFlags)) -> Self {
        Self { char_id, char_name, alias, char_uuid, flags: format_char_flags(flags) }
    }
}

#[derive(Tabled, Serialize)]
pub struct CharacteristicPropertyTable {
    property: &'static str,
    value: String,
}

impl From<CharacteristicProperty> for CharacteristicPropertyTable {
    fn from(property: CharacteristicProperty) -> CharacteristicPropertyTable {
        let (name, value) = match property {
            CharacteristicProperty::Uuid(uuid) => ("UUID", uuid.to_string()),
            CharacteristicProperty::Notifying(notifying) => ("Notifying", notifying.to_string()),
            CharacteristicProperty::Flags(flags) => ("Flags", format_char_flags(flags)),
            CharacteristicProperty::CachedValue(value) => {
                let mut bytes = Vec::new();
                for byte in value {
                    bytes.push(format!("{byte:02x}"));
                }

                let value = if bytes.is_empty() {
                    "Empty".to_owned()
                } else {
                    bytes.join(" ")
                };
                ("Cached Value", value)
            }
            CharacteristicProperty::Mtu(mtu) => ("MTU", mtu.to_string()),
            other => ("Unknown", format!("{other:?}")),
        };

        return CharacteristicPropertyTable {
            property: name,
            value,
        };
    }
}

pub(crate) fn format_char_flags(flags: CharacteristicFlags) -> String {
    let flag_names = [
        (flags.broadcast, "broadcast"),
        (flags.read, "read"),
        (flags.write_without_response, "write-without-response"),
        (flags.write, "write"),
        (flags.notify, "notify"),
        (flags.indicate, "indicate"),
        (flags.authenticated_signed_writes, "authenticated-signed-writes"),
        (flags.extended_properties, "extended-properties"),
        (flags.reliable_write, "reliable-write"),
        (flags.writable_auxiliaries, "writable-auxiliaries"),
        (flags.encrypt_read, "encrypt-read"),
        (flags.encrypt_write, "encrypt-write"),
        (flags.encrypt_authenticated_read, "encrypt-authenticated-read"),
        (flags.encrypt_authenticated_write, "encrypt-authenticated-write"),
        (flags.secure_read, "secure-read"),
        (flags.secure_write, "secure-write"),
        (flags.authorize, "authorize"),
    ];
    let mut enabled_flags = Vec::new();
    for (enabled, name) in flag_names {
        if enabled {
            enabled_flags.push(name);
        }
    }

    if enabled_flags.is_empty() {
        return "None".to_owned();
    }

    return enabled_flags.join(", ");
}

#[derive(Tabled, Serialize)]
#[tabled(display(Option, "tabled::derive::display::option", "—"))]
pub struct ScanTable {
    scan_id: i32,
    scan_name: String,
    #[tabled(format("{}", self.observed_at.format("%Y-%m-%d %H:%M:%S UTC")))]
    observed_at: DateTime<Utc>,
    device_count: Option<i32>,
}

impl From<Scan> for ScanTable {
    fn from(scan: Scan) -> Self {
        Self {
            scan_id: scan.scan_id,
            scan_name: scan.scan_name,
            observed_at: scan.observed_at,
            device_count: scan.device_count,
        }
    }
}

#[derive(Tabled, Serialize)]
#[tabled(display(Option, "tabled::derive::display::option", "—"))]
pub struct DeviceTable {
    device_name: Option<String>,
    alias: Option<String>,
    device_uuid: Uuid,
    mac_address: String,
    rssi_value: Option<i16>,
    paired: Option<bool>,
}

#[derive(Tabled, Serialize)]
#[tabled(display(Option, "tabled::derive::display::option", "—"))]
pub struct DiffDeviceTable {
    device_name: Option<String>,
    alias: Option<String>,
    device_uuid: Uuid,
    mac_address: String,
}

impl From<ScanDevice> for DeviceTable {
    fn from(device: ScanDevice) -> Self {
        Self {
            device_name: device.device_name,
            alias: device.device_label,
            device_uuid: device.device_uuid,
            mac_address: device.mac_address,
            rssi_value: device.rssi_value,
            paired: device.paired,
        }
    }
}

impl From<ScanDevice> for DiffDeviceTable {
    fn from(device: ScanDevice) -> Self {
        Self {
            device_name: device.device_name,
            alias: device.device_label,
            device_uuid: device.device_uuid,
            mac_address: device.mac_address,
        }
    }
}

#[derive(Tabled, Serialize)]
pub struct RSSITable {
    #[tabled(format("{}", self.timestamp.format("%Y-%m-%d %H:%M:%S UTC")))]
    timestamp: DateTime<Utc>,
    rssi_value: i16,
}

impl From<(DateTime<Utc>, i16)> for RSSITable {
    fn from((timestamp, rssi_value): (DateTime<Utc>, i16)) -> RSSITable {
        return RSSITable {
            timestamp,
            rssi_value,
        };
    }
}

pub fn make_table<T: Tabled>(rows: impl IntoIterator<Item = T>) -> Table {
    const DEFAULT_WIDTH: usize = 130;
    let mut width = DEFAULT_WIDTH;

    match terminal_size() {
        Some(dimensions) => {
            let (terminal_width, _terminal_height) = dimensions;
            let columns = terminal_width.0;

            if columns > 0 {
                width = usize::from(columns);
            }
        }
        None => {}
    }

    let mut table = Table::new(rows);

    table.with(Style::modern());

    let width_settings = Width::truncate(width)
        .suffix("...")
        .priority(Priority::max(false));

    table.with(width_settings);

    return table;
}

