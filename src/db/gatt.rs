use super::database::Database;
use anyhow::{Context, Result};
use bluer::Address;
use uuid::Uuid;

impl Database {
    pub async fn get_service_alias(&self, device: Address, service_uuid: Uuid) -> Result<Option<String>> {
        let alias: Option<Option<String>> = sqlx::query_scalar(
            "SELECT user_label FROM device_service WHERE service_uuid = ? AND device_uuid IN (
                 SELECT device_uuid FROM device_address WHERE mac_address = ?
             )",
        )
        .bind(service_uuid)
        .bind(device.to_string())
        .fetch_optional(&self.pool)
        .await?;
        Ok(alias.flatten())
    }

    pub async fn get_characteristic_alias(&self, device: Address, characteristic_uuid: Uuid) -> Result<Option<String>> {
        let alias: Option<Option<String>> = sqlx::query_scalar(
            "SELECT user_label FROM device_characteristic WHERE characteristic_uuid = ? AND device_uuid IN (
                 SELECT device_uuid FROM device_address WHERE mac_address = ?
             )",
        )
        .bind(characteristic_uuid)
        .bind(device.to_string())
        .fetch_optional(&self.pool)
        .await?;
        Ok(alias.flatten())
    }

    pub async fn get_services_by_alias(&self, device: Address, alias: &str) -> Result<Vec<Uuid>> {
        let matches = sqlx::query_scalar::<_, Uuid>(
            "SELECT service_uuid FROM device_service
             WHERE user_label = ? AND device_uuid IN (
                 SELECT device_uuid FROM device_address WHERE mac_address = ?
             )",
        )
        .bind(alias)
        .bind(device.to_string())
        .fetch_all(&self.pool)
        .await?;
        Ok(matches)
    }

    pub async fn set_service_alias(
        &self,
        device_uuid: Uuid,
        service_uuid: Uuid,
        is_primary: bool,
        alias: Option<&str>,
    ) -> Result<()> {
        sqlx::query("INSERT INTO service (service_uuid) VALUES (?) ON CONFLICT DO NOTHING")
            .bind(service_uuid)
            .execute(&self.pool)
            .await?;
        sqlx::query(
            "INSERT INTO device_service (device_uuid, service_uuid, is_primary_service, user_label)
             VALUES (?, ?, ?, ?) ON CONFLICT (device_uuid, service_uuid)
             DO UPDATE SET user_label = excluded.user_label, is_primary_service = excluded.is_primary_service",
        )
        .bind(device_uuid)
        .bind(service_uuid)
        .bind(is_primary)
        .bind(alias)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_characteristics_by_alias(&self, device: Address, alias: &str) -> Result<Vec<Uuid>> {
        let matches = sqlx::query_scalar::<_, Uuid>(
            "SELECT characteristic_uuid FROM device_characteristic
             WHERE user_label = ? AND device_uuid IN (
                 SELECT device_uuid FROM device_address WHERE mac_address = ?
             )",
        )
        .bind(alias)
        .bind(device.to_string())
        .fetch_all(&self.pool)
        .await?;
        Ok(matches)
    }

    pub async fn set_characteristic_alias(
        &self,
        device_uuid: Uuid,
        characteristic_uuid: Uuid,
        alias: Option<&str>,
    ) -> Result<()> {
        sqlx::query("INSERT INTO characteristic (characteristic_uuid) VALUES (?) ON CONFLICT DO NOTHING")
            .bind(characteristic_uuid)
            .execute(&self.pool)
            .await?;
        sqlx::query(
            "INSERT INTO device_characteristic (device_uuid, characteristic_uuid, user_label)
             VALUES (?, ?, ?) ON CONFLICT (device_uuid, characteristic_uuid)
             DO UPDATE SET user_label = excluded.user_label",
        )
        .bind(device_uuid)
        .bind(characteristic_uuid)
        .bind(alias)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn update_saved_service(
        &self,
        adapter: &str,
        device: Address,
        service_uuid: Uuid,
        service_id: u16,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO saved_service (adapter, device, service_uuid, service_id)
            VALUES (?, ?, ?, ?)
            ON CONFLICT (adapter) DO UPDATE SET
                device = excluded.device,
                service_uuid = excluded.service_uuid,
                service_id = excluded.service_id",
        )
        .bind(adapter)
        .bind(device.to_string())
        .bind(service_uuid.to_string())
        .bind(i64::from(service_id))
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_saved_service(
        &self,
        adapter: &str,
        device: Address,
    ) -> Result<Option<(Uuid, u16)>> {
        let saved: Option<(String, i64)> = sqlx::query_as(
            "SELECT service_uuid, service_id FROM saved_service
            WHERE adapter = ? AND device = ? AND service_id IS NOT NULL",
        )
        .bind(adapter)
        .bind(device.to_string())
        .fetch_optional(&self.pool)
        .await?;

        match saved {
            Some((service_uuid, service_id)) => {
                let service_uuid = service_uuid
                    .parse::<Uuid>()
                    .context("Saved service contains an invalid UUID")?;
                let service_id = u16::try_from(service_id)
                    .context("Saved service contains an invalid instance ID")?;

                return Ok(Some((service_uuid, service_id)));
            }
            None => return Ok(None),
        }
    }

    pub async fn clear_saved_service(&self, adapter: &str) -> Result<()> {
        sqlx::query("DELETE FROM saved_service WHERE adapter = ?")
            .bind(adapter)
            .execute(&self.pool)
            .await?;

        return Ok(());
    }
}
