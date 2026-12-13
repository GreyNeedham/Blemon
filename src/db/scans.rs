use anyhow::Result;

use super::{
    database::Database,
    models::{Scan, ScanDevice},
};

impl Database {
    pub async fn add_scan(&self) -> Result<i32> {
        let now = chrono::Utc::now();
        let name = format!(
            "scan-{}-{}",
            now.format("%Y%m%d-%H%M%S"),
            uuid::Uuid::new_v4()
        );
        let scan_id = sqlx::query_scalar::<_, i32>(
            "INSERT INTO scan (scan_name, observed_at, device_count) VALUES (?, ?, 0) RETURNING scan_id"
        )
        .bind(name)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;
        Ok(scan_id)
    }

    pub async fn set_scan_label(&self, scan_id: i32, label: Option<&String>) -> Result<()> {
        sqlx::query("UPDATE scan SET scan_name = ? WHERE scan_id = ?")
            .bind(label)
            .bind(scan_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
  
    pub async fn get_scan_history(&self) -> Result<Vec<Scan>> {
        let scan_history = 
            sqlx::query_as::<_, Scan>("SELECT * FROM all_scan_view ORDER BY observed_at ASC")
                .fetch_all(&self.pool)
                .await?;
        Ok(scan_history)
    }

    pub async fn get_scan(&self, scan_id: i32) -> Result<Option<Scan>> {
        let found = 
            sqlx::query_as::<_, Scan>("SELECT * FROM all_scan_view WHERE scan_id = ?")
              .bind(scan_id)
              .fetch_optional(&self.pool)
              .await?;
        Ok(found)
    }

    pub async fn get_scan_by_name(&self, name: &str) -> Result<Option<Scan>> {
        let found = sqlx::query_as::<_, Scan>(
            "SELECT * FROM all_scan_view WHERE scan_name = ?",
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;
        Ok(found)
    }

    pub async fn get_previous_scan(&self) -> Result<Option<i32>> {
        let previous_scan = 
            sqlx::query_scalar::<_, i32>("SELECT scan_id FROM all_scan_view ORDER BY scan_id DESC LIMIT 1")
              .fetch_optional(&self.pool)
              .await?;
        Ok(previous_scan)
    }
  
    pub async fn get_scan_devices(&self, scan_id: i32) -> Result<Vec<ScanDevice>> {
        let scan_devices = sqlx::query_as::<_, ScanDevice>(
            "SELECT * FROM all_scan_device_view WHERE scan_id = ? ORDER BY device_uuid"
        )
        .bind(scan_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(scan_devices)
    }

    pub async fn get_all_scan_device(&self, device_uuid: uuid::Uuid, scan_id: i32) -> Result<Vec<ScanDevice>> {
        let scan_device = sqlx::query_as::<_, ScanDevice>(
            "SELECT * FROM all_scan_device_view WHERE device_uuid = ? AND scan_id = ? ORDER BY observed_at DESC"
        )
        .bind(device_uuid)
        .bind(scan_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(scan_device)
    }

    pub async fn delete_scan(&self, scan_id: i32) -> Result<bool> {
        let result = sqlx::query("DELETE FROM scan WHERE scan_id = ?")
            .bind(scan_id)
            .execute(&self.pool)
            .await?;
        sqlx::query("DELETE FROM scan_device WHERE scan_id = ?")
            .bind(scan_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_scans(&self) -> Result<()> {
        sqlx::query("DELETE FROM scan_device")
            .execute(&self.pool)
            .await?;
        sqlx::query("DELETE FROM scan")
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Database;
    use crate::db::models::Scan;
    use anyhow::Result;

    async fn find_scan(db: &Database, scan_id: i32) -> Result<Option<Scan>> {
        let found = 
            sqlx::query_as::<_, Scan>("SELECT * FROM all_scan_view WHERE scan_id = ?")
              .bind(scan_id)
              .fetch_optional(&db.pool)
              .await?;
        Ok(found)
    }

    #[tokio::test]
    async fn test_add_and_delete_scan() {
        let db = Database::open_test().await.unwrap();

        let scan_id: i32 = db.add_scan().await.unwrap();
        assert!(scan_id > 0, "Scan entry was improperly created");

        let mut found = find_scan(&db, scan_id).await.unwrap();
        assert!(found.is_some(), "Scan was not added, found no matching result");

        db.delete_scan(scan_id).await.unwrap();
        found = find_scan(&db, scan_id).await.unwrap();
        assert!(found.is_none(), "Scan was not deleted, found a matching result");

        for _ in 0..3 {
            let scan_id: i32 = db.add_scan().await.unwrap();
            assert!(scan_id > 0, "Scan entry was improperly created");
        }

        db.delete_scans().await.unwrap();
        let history = db.get_scan_history().await.unwrap();
        assert!(history.is_empty(), "Scans were not deleted, found matching results");
    }

    #[tokio::test]
    async fn test_get_scan_history_and_devices() {
        let db = Database::open_test().await.unwrap();

        let scan_id: i32 = db.add_scan().await.unwrap();
        assert!(scan_id > 0, "Scan entry was improperly created");

        let history = db.get_scan_history().await.unwrap();
        assert!(!history.is_empty(), "Scan history is empty after adding a scan");

        let devices = db.get_scan_devices(scan_id).await.unwrap();
        assert!(devices.is_empty(), "Scan devices should be empty for a new scan");
    }
}
