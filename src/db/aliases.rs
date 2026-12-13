use super::{Database, models::SavedAlias};
use anyhow::Result;

impl Database {
    pub async fn get_saved_aliases(&self) -> Result<Vec<SavedAlias>> {
        let aliases = sqlx::query_as::<_, SavedAlias>(
            "WITH aliases AS (
                SELECT 'device' AS kind, device_uuid AS uuid, device_uuid,
                       device_name AS name, user_label AS alias FROM device
                UNION ALL
                SELECT 'service', s.service_uuid, ds.device_uuid, s.service_name, ds.user_label
                FROM device_service ds JOIN service s ON s.service_uuid = ds.service_uuid
                UNION ALL
                SELECT 'char', c.characteristic_uuid, dc.device_uuid, c.characteristic_name, dc.user_label
                FROM device_characteristic dc JOIN characteristic c ON c.characteristic_uuid = dc.characteristic_uuid
             )
             SELECT a.*, d.device_name, d.user_label AS device_alias
             FROM aliases a JOIN device d ON d.device_uuid = a.device_uuid
             WHERE d.deleted_at IS NULL AND a.alias IS NOT NULL AND trim(a.alias) != ''
             ORDER BY CASE a.kind WHEN 'device' THEN 0 WHEN 'service' THEN 1 ELSE 2 END,
                      a.alias, a.device_uuid, a.uuid",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(aliases)
    }
}
