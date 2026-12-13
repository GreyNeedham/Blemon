use anyhow::Result;

use super::database::Database;

impl Database {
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

    pub async fn record_sighting(
        &self,
        device_uuid: uuid::Uuid,
        rssi_value: i16,
    ) -> Result<(i32, i32)> {
        let sighting_id = sqlx::query_scalar::<_, i32>("
            INSERT INTO device_sighting (device_uuid, first_sighted, initial_rssi, last_sighted, last_rssi) 
            VALUES (($1), ($2), ($3), ($2), ($3)) ON CONFLICT (device_uuid) 
            WHERE ended_at IS NULL DO UPDATE SET last_sighted = ($2), last_rssi = ($3) RETURNING sighting_id"
        )
        .bind(device_uuid)
        .bind(chrono::Utc::now())
        .bind(rssi_value)
        .fetch_one(&self.pool)
        .await?;
    
        let rssi_id = self.add_rssi(sighting_id, rssi_value).await?;

        Ok((sighting_id, rssi_id))
    }

    pub async fn find_device_in_sighting(&self, device_uuid: Option<uuid::Uuid>) -> Result<bool> {
        if device_uuid.is_none() {
            return Ok(false);
        }
        
        let sighting_id = sqlx::query_scalar::<_, Option<i32>>(
            "SELECT * FROM device_sighting WHERE device_uuid = ?"
        )
        .bind(device_uuid)
        .fetch_optional(&self.pool)
        .await?;
        Ok(sighting_id.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::Database;
    use crate::db::models::{Sighting, Rssi};
    use anyhow::Result;

    async fn find_sighting(db: &Database, sighting_id: i32) -> Result<Option<Sighting>> {
        let found = 
            sqlx::query_as::<_, Sighting>("SELECT * FROM all_device_sighting_view WHERE sighting_id = ?")
                .bind(sighting_id)
                .fetch_optional(&db.pool)
                .await?;
        Ok(found)
    }

    async fn find_rssi(db: &Database, rssi_id: i32) -> Result<Option<Rssi>> {
        let found = 
            sqlx::query_as::<_, Rssi>("SELECT * FROM all_device_rssi_view WHERE rssi_id = ?")
                .bind(rssi_id)
                .fetch_optional(&db.pool)
                .await?;
        Ok(found)
    }

    async fn add_device_to_test(db: &Database, device_uuid: uuid::Uuid) -> Result<() > {
        sqlx::query(
            "INSERT INTO device (device_uuid, device_name, last_seen) VALUES (?, ?, ?) 
            ON CONFLICT (device_uuid) DO UPDATE SET
                device_name = COALESCE(excluded.device_name, device.device_name),
                last_seen = excluded.last_seen, deleted_at = NULL"
        )
        .bind(device_uuid)
        .bind("Test Device")
        .bind(chrono::Utc::now())
        .execute(&db.pool)
        .await?;
        Ok(())
    }

    #[tokio::test]
    async fn test_record_sighting() {
        let db = Database::open_test().await.unwrap();

        let device_uuid = uuid::Uuid::new_v4();
        let rssi_value = -42;

        add_device_to_test(&db, device_uuid).await.unwrap();

        let (sighting_id, rssi_id) = db.record_sighting(device_uuid, rssi_value).await.unwrap();
        assert!(sighting_id > 0, "Sighting entry was improperly created");
        assert!(rssi_id > 0, "RSSI entry was improperly created");

        let found = find_sighting(&db, sighting_id).await.unwrap();
        assert!(found.is_some(), "Sighting was not found after creation");

        let found = find_rssi(&db, rssi_id).await.unwrap();
        assert!(found.is_some(), "RSSI was not found after creation");
    }
}
