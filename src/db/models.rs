use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

// TABLES
#[derive(FromRow)]
pub struct SavedAlias {
    pub kind: String,
    pub name: Option<String>,
    pub alias: String,
    pub uuid: Uuid,
    pub device_uuid: Uuid,
    pub device_name: Option<String>,
    pub device_alias: Option<String>,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct Service {
    pub service_uuid: Uuid,
    pub service_name: Option<String>,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct Characteristic {
    pub characteristic_uuid: Uuid,
    pub characteristic_name: Option<String>,
    pub can_read: Option<bool>,
    pub can_write: Option<bool>,
    pub can_write_without_response: Option<bool>,
    pub can_notify: Option<bool>,
    pub can_indicate: Option<bool>,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct Device {
    pub device_uuid: Uuid,
    pub device_name: Option<String>,
    pub last_seen: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub favorite: bool,
    pub user_label: Option<String>,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct DevicesShow {
    pub scan_id: i32,
    pub device_uuid: Uuid,
    pub device_name: Option<String>,
    pub mac_address: String,
    pub rssi_value: i16,
    pub last_seen: DateTime<Utc>,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct Adapter {
    pub adapter_uuid: Uuid,
    pub adapter_name: String,
    pub adapter_address: String,
    pub address_type: String,
    pub is_powered: bool,
    pub is_discoverable: bool,
    pub pairable: bool,
    pub favorite: bool,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct Scan {
    pub scan_id: i32,
    pub scan_name: String,
    pub observed_at: DateTime<Utc>,
    pub device_count: Option<i32>,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct DeviceService {
    pub device_service_id: i32,
    pub device_uuid: Uuid,
    pub service_uuid: Uuid,
    #[sqlx(rename = "is_primary_service")]
    pub is_primary: bool,
    pub user_label: Option<String>,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct ServiceCharacteristic {
    pub service_uuid: Uuid,
    pub characteristic_uuid: Uuid,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct DeviceCharacteristic {
    pub device_characteristic_id: i32,
    pub device_uuid: Uuid,
    pub characteristic_uuid: Uuid,
    pub user_label: Option<String>,
}

// Adapter
#[derive(FromRow, PartialEq, Eq)]
pub struct Codec {
    pub adapter_uuid: Uuid,
    pub codec_name: String,
}

// Adapter
#[derive(FromRow, PartialEq, Eq)]
pub struct Os {
    pub adapter_uuid: Uuid,
    pub os_name: String,
}

// Device
#[derive(FromRow, PartialEq, Eq)]
pub struct Sighting {
    pub sighting_id: i32,
    pub device_uuid: Uuid,
    pub first_sighted: DateTime<Utc>,
    pub initial_rssi: i16,
    pub last_sighted: Option<DateTime<Utc>>,
    pub last_rssi: Option<i16>,
    pub ended_at: Option<DateTime<Utc>>,
}

// Device
#[derive(FromRow, PartialEq, Eq)]
pub struct Rssi {
    pub rssi_id: i64,
    pub sighting_id: i32,
    pub rssi_value: i16,
    pub rssi_timestamp: DateTime<Utc>,
}

// Device
#[derive(FromRow, PartialEq, Eq)]
pub struct Advertisement {
    pub advertisement_id: i32,
    pub device_uuid: Uuid,
    pub advertisement_data: Vec<u8>,
    pub paired: Option<bool>,
    pub advertisement_timestamp: DateTime<Utc>,
}

// Device
#[derive(FromRow, PartialEq, Eq)]
pub struct Address {
    pub address_id: i32,
    pub device_uuid: Uuid,
    pub mac_address: String,
    pub address_type: String,
}

#[derive(FromRow, PartialEq, Eq)]
pub struct ScanDevice {
    pub scan_id: i32,
    pub device_uuid: Uuid,
    pub device_name: Option<String>,
    pub mac_address: String,
    pub rssi_value: Option<i16>,
    pub paired: Option<bool>,
    pub advertisement_data: Vec<u8>,
    pub observed_at: DateTime<Utc>,
    pub device_label: Option<String>,
    pub is_connected: Option<bool>,
    pub is_trusted: Option<bool>,
    pub tx_power: Option<i16>,
    pub address_type: String,
}
