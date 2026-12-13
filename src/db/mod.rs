pub mod models;

mod aliases;
mod connected;
mod gatt;
mod database;
mod devices;
mod scans;
mod sightings;

pub use database::Database;

pub struct AddDevice {
    pub device_uuid: uuid::Uuid,
    pub device_name: Option<String>,
    pub mac_address: String,
    pub address_type: String,
    pub rssi_value: Option<i16>,
    pub advertisement_data: Vec<u8>,
    pub paired: Option<bool>,
    pub is_connected: Option<bool>,
    pub is_trusted: Option<bool>,
    pub tx_power: Option<i16>,
}

pub struct DeviceIDs {
    pub address_id: i32,
    pub rssi_id: Option<i32>,
    pub advertisement_id: i32,
}
