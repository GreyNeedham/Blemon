# <span style="color:orange">Blemon</span> PostgreSQL Database
This document describes the <span style="color:orange">**Blemon**</span> `./src/db/devices.rs` file.

<span style="color: lightgreen">Last Updated: Davey Ottino Oct. 5, 2026 17:13</span>

## Item References
The keyword `use` creates a local name binding/alias to a path, like a shortcut, that allows you to use functions, variables, etc. without needing to write out the entire path for every use.

```go
// Result -> anyhow::Result<T> is defined as Result<T, anyhow::Error>
// This is used in place of verbose error types for error handling
use anyhow::Result;

// super -> The path of the parent module, in this case, mod.rs
use super::{
  database::Database,
  models::Device,
  AddDevice,
  DeviceIDs,
};
```

### Super Items
```go
pub use database::Database

// In which database::Database is defined as:
pub struct Database{
  pub(crate) pool: SqlitePool,
}

pub struct AddDevice {
  pub device_uuid: uuid::Uuid,
  pub device_name: Option<String>,
  pub mac_address: String,
  pub address_type: String,
  pub rssi_value: Option<i16>,
  pub advertisement_data: Vec<u8>,
  pub paired: Option<bool>,
}

pub struct DeviceIDs {
  pub address_id: i32,
  pub rssi_id: Option<i32>,
  pub advertisement_id: i32,
}

// models::Device
pub struct Device {
  pub device_uuid: Uuid,
  pub device_name: Option<String>,
  pub last_seen: DateTime<Utc>,
  pub deleted_at: Option<DateTime<Utc>>,
}
```

## Implements Database
```go
impl Database {
  // All functions and methods defined in the implementation are associated with the Database struct
}
```

## Get Device By Mac
Selects all device information where the device ID is found by the given MAC address. The function returns a `Device`.

```go
// A MAC address is passed into get_device_by_mac(), May return a Device
pub async fn get_device_by_mac(&self, mac_address: &str) -> Result<Option<Device>> {
  let device = sqlx::query_as::<_, Device>(
    "SELECT * FROM all_device_view WHERE device_uuid IN 
    (SELECT device_uuid FROM device_address WHERE mac_address = ?)"
  )
  .bind(mac_address)
  .fetch_optional(&self.pool)
  .await?;

  Ok(device)
}
```

## Add Address
Inserts a device UUID, MAC address, and address type into the `device_address` table. If a device already exists with that MAC address and address type, update the MAC address. This function returns an address ID.

```go
// A device UUID, MAC address, and address type are passed into add_address(), Returns an address ID
pub async fn add_address(&self, device_uuid: uuid::Uuid, mac_address: &str, address_type: &str) -> Result<i32> {
  let address_id = sqlx::query_scalar::<_, i32>(
    "INSERT INTO device_address (device_uuid, mac_address, address_type) VALUES (?, ?, ?)
    ON CONFLICT (device_uuid, mac_address, address_type) DO UPDATE SET mac_address = excluded.mac_address
    RETURNING address_id"
  )
  .bind(device_uuid)
  .bind(mac_address)
  .bind(address_type)
  .fetch_one(&self.pool)
  .await?;

  Ok(address_id)
}
```

## Add Advertisement
Inserts a device UUID, advertisement data, if a device is paired or not, and an advertisement timestamp into the `device_advertisement` table. This function returns an advertisement ID.

```go
// A device UUID, paired boolean, and advertisement data are passed into add_advertisement(), Returns an advertisement ID
pub async fn add_advertisement(&self, device_uuid: uuid::Uuid, paired: Option<bool>, advertisement_data: &Vec<u8>) 
-> Result<i32> {
  let advertisement_id = sqlx::query_scalar::<_, i32>(
    "INSERT INTO device_advertisement (device_uuid, advertisement_data, paired, advertisement_timestamp) 
    VALUES (?, ?, ?, ?) RETURNING advertisement_id"
  )
  .bind(device_uuid)
  .bind(advertisement_data)
  .bind(paired)
  .bind(chrono::Utc::now())
  .fetch_one(&self.pool)
  .await?;

  Ok(advertisement_id)
}
```

## Add Device to Scan
Inserts a scan ID, a device UUID and name, an address ID, RSSI ID, and advertisement ID into the `scan_device` table. Additionally, it counts how many devices were found during a scan and updates the scan device count.

```go
// A scan ID, device UUID, device name, and a DeviceIDs are passed into add_device_to_scan()
pub async fn add_device_to_scan(&self, scan_id: i32, device_uuid: uuid::Uuid, device_name: Option<&str>, ids: &DeviceIDs) 
-> Result<()> {
  sqlx::query(
    "INSERT INTO scan_device (scan_id, device_uuid, device_name, address_id, rssi_id, advertisement_id) 
    VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT (scan_id, device_uuid) DO UPDATE SET
      device_name = excluded.device_name, address_id = excluded.address_id,
      rssi_id = excluded.rssi_id, advertisement_id = excluded.advertisement_id"
  )
  .bind(scan_id)
  .bind(device_uuid)
  .bind(device_name)
  .bind(ids.address_id)
  .bind(ids.rssi_id)
  .bind(ids.advertisement_id)
  .execute(&self.pool)
  .await?;

  // Updates the scan with the number of devices found during the scan
  sqlx::query(
    "UPDATE scan SET device_count = (SELECT COUNT(*) FROM scan_device WHERE scan_id = ?) WHERE scan_id = ?"
  )
  .bind(scan_id)
  .bind(scan_id)
  .execute(&self.pool)
  .await?;
  
  Ok(())
}
```

## Add Device
Inserts a device UUID, name, and a last seen timestamp into the `device` table. If the device already exists, then the device name and last seen timestamp is updated. Additionally, it adds an address, advertisement, and RSSI (if any) entry using the above functions. It takes the returned IDs and links the device to the scan.

```go
// An AddDevice and a scan ID are passed into add_device()
pub async fn add_device(&self, device: &AddDevice, scan_id: i32) ->  Result<()> {
  sqlx::query(
    "INSERT INTO device (device_uuid, device_name, last_seen) 
    VALUES (?, ?, ?) ON CONFLICT (device_uuid) DO UPDATE SET
      device_name = COALESCE(excluded.device_name, device.device_name),
      last_seen = excluded.last_seen, deleted_at = NULL"
  )
  .bind(device.device_uuid)
  .bind(&device.device_name)
  .bind(chrono::Utc::now())
  .execute(&self.pool)
  .await?;

  // Fetches the DeviceIDs: address_id, advertisement_id, and rssi_id
  let ids = DeviceIDs {
    address_id: self.add_address(device.device_uuid, &device.mac_address, &device.address_type).await?,
    advertisement_id: self.add_advertisement(device.device_uuid, device.paired, &device.advertisement_data).await?,
    rssi_id: match device.rssi_value {
      // record_sighting() is from sightings.rs
      Some(rssi) => Some(self.record_sighting(device.device_uuid, rssi).await?.1),
      None => None,
    },
  };

  // Adds the device to the scan
  self.add_device_to_scan(scan_id, device.device_uuid, device.device_name.as_deref(), &ids).await?;

  Ok(())
}
```