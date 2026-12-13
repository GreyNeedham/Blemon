# <span style="color:orange">Blemon</span> PostgreSQL Database
This document describes the <span style="color:orange">**Blemon**</span> `./src/db/scans.rs` file.

<span style="color: lightgreen">Last Updated: Davey Ottino Oct. 5, 2026 17:39</span>

## Item References
The keyword `use` creates a local name binding/alias to a path, like a shortcut, that allows you to use functions, variables, etc. without needing to write out the entire path for every use.

```go
// Result -> anyhow::Result<T> is defined as Result<T, anyhow::Error>
// This is used in place of verbose error types for error handling
use anyhow::Result;

// super -> The path of the parent module, in this case, mod.rs
use super::{
  database::Database,
  models::{
    Scan,
    ScanDevice,
  },
};
```

### Super Items
```go
pub use database::Database

// In which database::Database is defined as:
pub struct Database{
  pub(crate) pool: SqlitePool,
}

// models::Scan
pub struct Scan {
  pub scan_id: i32,
  pub scan_name: String,
  pub observed_at: DateTime<Utc>,
  pub device_count: Option<i32>,
}

// models::ScanDevice
pub struct ScanDevice {
  pub scan_id: i32,
  pub device_uuid: Uuid,
  pub device_name: Option<String>,
  pub mac_address: String,
  pub rssi_value: Option<i16>,
  pub paired: Option<bool>,
  pub advertisement_data: Vec<u8>,
  pub observed_at: DateTime<Utc>,
}
```

## Implements Database
```go
impl Database {
  // All functions and methods defined in the implementation are associated with the Database struct
}
```

## Add Scan
Inserts a scan name, an observed at timestamp, and a device count into the `scan` table. This function returns a scan ID.

```go
// Nothing is passed into add_scan(), Returns a scan ID
pub async fn add_scan(&self) -> Result<i32> {
  // Gets the current time
  let now = chrono::Utc::now();

  // Formats the name from the date and a UUID
  let name = format!("scan-{}-{}", now.format("%Y%m%d-%H%M%S"), uuid::Uuid::new_v4());

  let scan_id = sqlx::query_scalar::<_, i32>(
    "INSERT INTO scan (scan_name, observed_at, device_count) VALUES (?, ?, 0) RETURNING scan_id"
  )
  .bind(name)
  .bind(now)
  .fetch_one(&self.pool)
  .await?;

  Ok(scan_id)
}
```

## Get Scan History
Selects all scans from `all_scan_view` ordered by most recently observed. This function returns a vector of `Scan`s.

```go
// Nothing is passed into get_scan_history(), Returns a vector of Scans
pub async fn get_scan_history(&self) -> Result<Vec<Scan>> {
  let scan_history = sqlx::query_as::<_, Scan>(
    "SELECT * FROM all_scan_view ORDER BY observed_at ASC"
  )
  .fetch_all(&self.pool)
  .await?;

  Ok(scan_history)
}
```

## Get Scan Devices
Selects all devices from `all_scan_device_view` where they belong to a specific scan. This function returns a vector of `ScanDevice`s.

```go
// A scan ID is passed into get_scan_devices(), Returns a vector of ScanDevices
pub async fn get_scan_devices(&self, scan_id: i32) -> Result<Vec<ScanDevice>> {
  let scan_devices = sqlx::query_as::<_, ScanDevice>(
    "SELECT * FROM all_scan_device_view WHERE scan_id = ? ORDER BY device_uuid"
  )
  .bind(scan_id)
  .fetch_all(&self.pool)
  .await?;

  Ok(scan_devices)
}
```