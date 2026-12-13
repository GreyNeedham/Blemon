# <span style="color:orange">Blemon</span> PostgreSQL Database
This document describes the <span style="color:orange">**Blemon**</span> `./src/db/sightings.rs` file.

<span style="color: lightgreen">Last Updated: Davey Ottino Oct. 5, 2026 17:23</span>

## Item References
The keyword `use` creates a local name binding/alias to a path, like a shortcut, that allows you to use functions, variables, etc. without needing to write out the entire path for every use.

```go
// Result -> anyhow::Result<T> is defined as Result<T, anyhow::Error>
// This is used in place of verbose error types for error handling
use anyhow::Result;

// super -> The path of the parent module, in this case, mod.rs
use super::database::Database;
```

### Super Items
```go
pub use database::Database

// In which database::Database is defined as:
pub struct Database{
  pub(crate) pool: SqlitePool,
}
```


## Implements Database
```go
impl Database {
  // All functions and methods defined in the implementation are associated with the Database struct
}
```

## Add RSSI
Inserts a sighting ID, RSSI value, and an RSSI timestamp into the `device_rssi` table. This function returns an RSSI ID.

```go
// A sighting ID and RSSI value are passed into add_rssi(), returns an RSSI ID
pub async fn add_rssi(&self, sighting_id: i32, rssi_value: i16) -> Result<i32> {
  let rssi_id = sqlx::query_scalar::<_, i32>(
    "INSERT INTO device_rssi (sighting_id, rssi_value, rssi_timestamp) VALUES (?, ?, ?) RETURNING rssi_id"
  )
  .bind(sighting_id)
  .bind(rssi_value)
  .bind(chrono::Utc::now())
  .fetch_one(&self.pool)
  .await?;
  
  Ok(rssi_id)
}
```

## Record Sighting
Inserts a device UUID, first and last sighted timestamp, and an initial and last RSSI into the `device_sighting` table. This function returns a sighting ID and/or an RSSI ID.

```go
// A device UUID and RSSI value are passed into record_sighting(), Returns a sighting ID and an RSSI ID
pub async fn record_sighting(&self, device_uuid: uuid::Uuid, rssi_value: i16) -> Result<(i32, i32)> {
  let sighting_id = sqlx::query_scalar::<_, i32>(
    "INSERT INTO device_sighting (device_uuid, first_sighted, initial_rssi, last_sighted, last_rssi) 
    VALUES (($1), ($2), ($3), ($2), ($3))
    ON CONFLICT (device_uuid) WHERE ended_at IS NULL DO UPDATE SET last_sighted = ($2), last_rssi = ($3)
    RETURNING sighting_id"
  )
  .bind(device_uuid)
  .bind(chrono::Utc::now())
  .bind(rssi_value)
  .fetch_one(&self.pool)
  .await?;

  // Fetches the RSSI ID
  let rssi_id = self.add_rssi(sighting_id, rssi_value).await?;
  
  Ok((sighting_id, rssi_id))
}
```