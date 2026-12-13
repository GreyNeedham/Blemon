use super::database::Database;
use anyhow::Result;
use bluer::Address;
use super::models::Adapter;

impl Database {
    pub async fn update_connected_device(&self, adapter: &bluer::Adapter, device: Address) -> Result<()> {
        let mut transaction = self.pool.begin().await?;

        sqlx::query(
            "DELETE FROM saved_service
            WHERE adapter = ? AND (device IS NULL OR device != ?)",
        )
        .bind(adapter.name())
        .bind(device.to_string())
        .execute(&mut *transaction)
        .await?;

        sqlx::query(
            "INSERT INTO connected_device (adapter, device)
            VALUES (?, ?)
            ON CONFLICT (adapter) DO UPDATE SET
                device = excluded.device",
        )
        .bind(adapter.name())
        .bind(device.to_string())
        .execute(&mut *transaction)
        .await?;

        transaction.commit().await?;

        Ok(())
    }

    pub async fn get_connected_device(&self, adapter: &bluer::Adapter) -> Result<Address> {
        let mac_str: String =
            sqlx::query_scalar("SELECT device FROM connected_device WHERE adapter = ?")
                .bind(adapter.name())
                .fetch_one(&self.pool)
                .await?;

        let mac_address: Address = mac_str.parse()?;

        Ok(mac_address)
    }

    pub async fn clear_saved_device(&self, adapter: &str) -> Result<()> {
        sqlx::query("DELETE FROM connected_device WHERE adapter = ?")
            .bind(adapter)
            .execute(&self.pool)
            .await?;

        return Ok(());
    }

    pub async fn get_favorite_adapters(&self) -> Result<Vec<Adapter>> {
        let adapters  = sqlx::query_as::<_, Adapter>(
            "SELECT * FROM all_adapter_view WHERE favorite = TRUE"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(adapters)
    }

    pub async fn set_favorite_adapter(&self, adapter_uuid: uuid::Uuid, favorite: bool) -> Result<()> {
        sqlx::query("UPDATE adapter SET favorite = ? WHERE adapter_uuid = ?")
            .bind(favorite)
            .bind(adapter_uuid)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn add_adapter(&self, adapter: &Adapter) -> Result<()> {
        sqlx::query(
            "INSERT INTO adapter (adapter_uuid, adapter_name, adapter_address, address_type, is_powered, is_discoverable, pairable, favorite)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT (adapter_uuid) DO UPDATE SET
                adapter_name = COALESCE(excluded.adapter_name, adapter.adapter_name),
                adapter_address = COALESCE(excluded.adapter_address, adapter.adapter_address),
                address_type = COALESCE(excluded.address_type, adapter.address_type),
                is_powered = COALESCE(excluded.is_powered, adapter.is_powered),
                is_discoverable = COALESCE(excluded.is_discoverable, adapter.is_discoverable),
                pairable = COALESCE(excluded.pairable, adapter.pairable),
                favorite = COALESCE(excluded.favorite, adapter.favorite)",
        )
        .bind(adapter.adapter_uuid)
        .bind(&adapter.adapter_name)
        .bind(&adapter.adapter_address)
        .bind(&adapter.address_type)
        .bind(adapter.is_powered)
        .bind(adapter.is_discoverable)
        .bind(adapter.pairable)
        .bind(adapter.favorite)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_adapter_by_name(&self, adapter_name: &str) -> Result<Option<Adapter>> {
        let adapter = sqlx::query_as::<_, Adapter>(
            "SELECT * FROM all_adapter_view WHERE adapter_name = ?",
        )
        .bind(adapter_name)
        .fetch_optional(&self.pool)
        .await?;

        Ok(adapter)
    }
}
