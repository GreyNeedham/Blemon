use anyhow::Result;

use super::{
    AddDevice, DeviceIDs,
    database::Database,
    models::{Address, Device, DevicesShow},
};
use uuid::Uuid;

impl Database {
    pub async fn get_device_by_mac(&self, mac_address: &str) -> Result<Option<Device>> {
        let device = sqlx::query_as::<_, Device>(
            "SELECT * FROM all_device_view WHERE device_uuid IN (SELECT device_uuid FROM device_address WHERE mac_address = ?)"
        )
        .bind(mac_address)
        .fetch_optional(&self.pool)
        .await?;
        Ok(device)
    }

    pub async fn get_devices_by_mac(&self, mac_address: &str) -> Result<Vec<Device>> {
        let devices = sqlx::query_as::<_, Device>(
            "SELECT d.* FROM all_device_view d
       WHERE d.deleted_at IS NULL
         AND EXISTS (
           SELECT 1 FROM device_address a
           WHERE a.device_uuid = d.device_uuid AND a.mac_address = ?
         )
       ORDER BY d.device_uuid",
        )
        .bind(mac_address)
        .fetch_all(&self.pool)
        .await?;
        Ok(devices)
    }
    
pub async fn get_device_history(&self, mac_address: &str) -> Result<Vec<DevicesShow>> {
        let records = sqlx::query_as::<_, DevicesShow>(
            r"
            SELECT scan_id, device_uuid, device_name, mac_address, rssi_value, observed_at as last_seen
            FROM all_scan_device_view
            WHERE mac_address = ?
            ORDER BY observed_at ASC
            ",
        )
        .bind(mac_address)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }

    pub async fn get_device_by_uuid(&self, device_uuid: Uuid) -> Result<Vec<Device>> {
        let devices = sqlx::query_as::<_, Device>(
            "SELECT * FROM all_device_view
       WHERE deleted_at IS NULL AND device_uuid = ?",
        )
        .bind(device_uuid)
        .fetch_all(&self.pool)
        .await?;
        Ok(devices)
    }

    pub async fn get_devices_by_uuid_prefix(&self, prefix: &str) -> Result<Vec<Device>> {
        let normalized = prefix.replace('-', "").to_ascii_lowercase();
        let devices = sqlx::query_as::<_, Device>(
            "SELECT * FROM all_device_view
       WHERE deleted_at IS NULL
         AND substr(
           CASE WHEN typeof(device_uuid) = 'blob' THEN lower(hex(device_uuid))
                ELSE lower(replace(device_uuid, '-', '')) END,
           1, length(?)
         ) = ?
       ORDER BY device_uuid",
        )
        .bind(&normalized)
        .bind(&normalized)
        .fetch_all(&self.pool)
        .await?;
        Ok(devices)
    }

    pub async fn get_devices_by_name(&self, name: &str) -> Result<Vec<Device>> {
        let devices = sqlx::query_as::<_, Device>(
            "SELECT * FROM all_device_view
       WHERE deleted_at IS NULL AND device_name = ?
       ORDER BY device_uuid",
        )
        .bind(name)
        .fetch_all(&self.pool)
        .await?;
        Ok(devices)
    }

    pub async fn get_devices_by_alias(&self, alias: &str) -> Result<Vec<Device>> {
        let devices = sqlx::query_as::<_, Device>(
            "SELECT * FROM all_device_view
       WHERE deleted_at IS NULL AND user_label = ?
       ORDER BY device_uuid",
        )
        .bind(alias)
        .fetch_all(&self.pool)
        .await?;
        Ok(devices)
    }

    pub async fn get_latest_address_for_device(
        &self,
        device_uuid: Uuid,
    ) -> Result<Option<Address>> {
        let address = sqlx::query_as::<_, Address>(
            "SELECT a.* FROM all_device_address_view a
       WHERE a.device_uuid = ?
       ORDER BY (
         SELECT MAX(sd.scan_id) FROM scan_device sd
         WHERE sd.address_id = a.address_id
       ) DESC, a.address_id DESC
       LIMIT 1",
        )
        .bind(device_uuid)
        .fetch_optional(&self.pool)
        .await?;
        Ok(address)
    }

    pub async fn get_all_active_devices(&self) -> Result<Vec<Device>> {
        let devices = sqlx::query_as::<_, Device>(
            "SELECT * FROM all_device_view
       WHERE deleted_at IS NULL
       ORDER BY device_uuid",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(devices)
    }

    pub async fn get_device_mac(&self, device_uuid: Uuid) -> Result<Option<String>> {
        let mac_address = sqlx::query_scalar::<_, String>(
            "SELECT mac_address FROM device_address da
       JOIN device d ON da.device_uuid = d.device_uuid
       WHERE da.device_uuid = ? AND d.deleted_at IS NULL
       LIMIT 1",
        )
        .bind(device_uuid)
        .fetch_optional(&self.pool)
        .await?;
        Ok(mac_address)
    }

    pub async fn get_favorite_devices(&self) -> Result<Vec<Device>> {
        let devices = sqlx::query_as::<_, Device>(
            "SELECT * FROM all_device_view
       WHERE deleted_at IS NULL AND favorite = TRUE
       ORDER BY device_uuid",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(devices)
    }

    pub async fn set_favorite_device(&self, device_uuid: Uuid, favorite: bool) -> Result<()> {
        sqlx::query(
            "UPDATE device SET favorite = ? WHERE device_uuid = ?",
        )
        .bind(favorite)
        .bind(device_uuid)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn add_device(&self, device: &AddDevice, scan_id: i32) -> Result<()> {
        sqlx::query(
            "INSERT INTO device (device_uuid, device_name, last_seen) VALUES (?, ?, ?)
      ON CONFLICT (device_uuid) DO UPDATE SET
        device_name = COALESCE(excluded.device_name, device.device_name),
        last_seen = excluded.last_seen, deleted_at = NULL",
        )
        .bind(device.device_uuid)
        .bind(&device.device_name)
        .bind(chrono::Utc::now())
        .execute(&self.pool)
        .await?;

        let ids = DeviceIDs {
            address_id: self
                .add_address(
                    device.device_uuid,
                    &device.mac_address,
                    &device.address_type,
                )
                .await?,
            advertisement_id: self
                .add_advertisement(
                    device.device_uuid,
                    device.paired,
                    &device.advertisement_data,
                )
                .await?,
            // Missing RSSI produces no RSSI/sighting row, as in the original scanner.
            rssi_id: match device.rssi_value {
                Some(rssi) => Some(self.record_sighting(device.device_uuid, rssi).await?.1),
                None => None,
            },
        };

        self.add_device_to_scan(
            scan_id,
            device.device_uuid,
            device.device_name.as_deref(),
            &ids,
            device.is_connected,
            device.is_trusted,
            device.tx_power,
            &device.address_type,
        )
        .await?;

        Ok(())
    }

    pub async fn add_address(
        &self,
        device_uuid: uuid::Uuid,
        mac_address: &str,
        address_type: &str,
    ) -> Result<i32> {
        let address_id = sqlx::query_scalar::<_, i32>("INSERT INTO device_address (device_uuid, mac_address, address_type) VALUES (?, ?, ?)
      ON CONFLICT (device_uuid, mac_address, address_type) DO UPDATE SET mac_address = excluded.mac_address
      RETURNING address_id")
      .bind(device_uuid)
      .bind(mac_address)
      .bind(address_type)
      .fetch_one(&self.pool)
      .await?;
        Ok(address_id)
    }

    pub async fn add_advertisement(
        &self,
        device_uuid: uuid::Uuid,
        paired: Option<bool>,
        advertisement_data: &Vec<u8>,
    ) -> Result<i32> {
        let advertisement_id = sqlx::query_scalar::<_, i32>("INSERT INTO device_advertisement (device_uuid, advertisement_data, paired, advertisement_timestamp) VALUES (?, ?, ?, ?) RETURNING advertisement_id")
      .bind(device_uuid)
      .bind(advertisement_data)
      .bind(paired)
      .bind(chrono::Utc::now())
      .fetch_one(&self.pool)
      .await?;
        Ok(advertisement_id)
    }

    pub async fn add_device_to_scan(
        &self,
        scan_id: i32,
        device_uuid: uuid::Uuid,
        device_name: Option<&str>,
        ids: &DeviceIDs,
        is_connected: Option<bool>,
        is_trusted: Option<bool>,
        tx_power: Option<i16>,
        address_type: &str
    ) -> Result<()> {
        sqlx::query("INSERT INTO scan_device (scan_id, device_uuid, device_name, address_id, rssi_id, advertisement_id, is_connected, is_trusted, tx_power, address_type) 
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT (scan_id, device_uuid) DO UPDATE SET
            device_name = excluded.device_name, address_id = excluded.address_id,
            rssi_id = excluded.rssi_id, advertisement_id = excluded.advertisement_id")
      .bind(scan_id)
      .bind(device_uuid)
      .bind(device_name)
      .bind(ids.address_id)
      .bind(ids.rssi_id)
      .bind(ids.advertisement_id)
      .bind(is_connected)
      .bind(is_trusted)
      .bind(tx_power)
      .bind(address_type)
      .execute(&self.pool)
      .await?;
        sqlx::query("UPDATE scan SET device_count = (SELECT COUNT(*) FROM scan_device WHERE scan_id = ?) WHERE scan_id = ?")
      .bind(scan_id)
      .bind(scan_id)
      .execute(&self.pool)
      .await?;
        Ok(())
    }

    pub async fn set_device_label(&self, device_uuid: uuid::Uuid, label: Option<&str>) -> Result<()> {
        sqlx::query("UPDATE device SET user_label = ? WHERE device_uuid = ?")
      .bind(label)
      .bind(device_uuid)
      .execute(&self.pool)
      .await?;
        Ok(())
    }

    pub async fn update_scan_device_label(&self, device_uuid: uuid::Uuid, label: Option<&str>) -> Result<Option<String>> {
        let label = sqlx::query_scalar::<_, Option<String>>("UPDATE scan_device SET device_label = ?  WHERE device_uuid = ?")
      .bind(label)
      .bind(device_uuid)
      .fetch_optional(&self.pool)
      .await?;
        Ok(label.flatten())
    }

    pub async fn get_rssi_history(
        &self,
        mac_address: &str,
    ) -> Result<Vec<(chrono::DateTime<chrono::Utc>, i16)>> {
        let records = sqlx::query_as::<_, (chrono::DateTime<chrono::Utc>, i16)>(r"SELECT dr.rssi_timestamp, dr.rssi_value FROM device_rssi dr
          JOIN device_sighting ds ON dr.sighting_id = ds.sighting_id JOIN device_address da ON ds.device_uuid = da.device_uuid
          WHERE da.mac_address = ? ORDER BY dr.rssi_timestamp ASC")
      .bind(mac_address)
      .fetch_all(&self.pool)
      .await?;

        Ok(records)
    }
}

#[cfg(test)]
mod tests {
  use super::{Database, AddDevice};

  #[tokio::test]
  async fn test_add_device() {
    let db = Database::open_test().await.unwrap();

    let device_uuid = uuid::Uuid::new_v4();
    let mac_address = "00:11:22:33:44:55";
    let address_type = "public";
    let advertisement_data = vec![0x01, 0x02, 0x03];
    let rssi_value = Some(-42);
    let device_name = Some("Test Device".to_string());

    let add_device = AddDevice {
        device_uuid,
        device_name,
        mac_address: mac_address.to_string(),
        address_type: address_type.to_string(),
        advertisement_data,
        paired: Some(false),
        rssi_value,
        is_connected: Some(false),
        is_trusted: Some(false),
        tx_power: None,
    };

    let scan_id = db.add_scan().await.unwrap();
    db.add_device(&add_device, scan_id).await.unwrap();

    let retrieved_device = db.get_device_by_mac(mac_address).await.unwrap();
    assert!(retrieved_device.is_some(), "Device was not added to the database");

    let scan_devices = db.get_scan_devices(scan_id).await.unwrap();
    assert_eq!(scan_devices.len(), 1, "Scan device entry was not created");
  }
}
