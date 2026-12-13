use crate::db::Database;
use crate::selectors::{ServiceSelector, handle_service_selector};
use anyhow::{Context, Result, bail};
use bluer::{Adapter, Address, Device, Session, gatt::remote::Service};
use uuid::Uuid;

pub fn service_name(service_uuid: Uuid) -> String {
    let name = match bluer::id::Service::try_from(service_uuid) {
        Ok(service) => service.to_string(),
        Err(_) => "Unknown".to_owned(),
    };

    return name;
}

pub fn characteristic_name(characteristic_uuid: Uuid) -> String {
    let name = match bluer::id::Characteristic::try_from(characteristic_uuid) {
        Ok(characteristic) => characteristic.to_string(),
        Err(_) => "Unknown".to_owned(),
    };

    return name;
}

pub async fn connect(database: &Database, address: Address, global_adapter: Option<String>) -> Result<Device> {
    let session = Session::new().await?;
    let adapter = match global_adapter {
        Some(ref name) => session.adapter(name)?,
        None => session.default_adapter().await?,
    };

    if !adapter.is_powered().await? {
        anyhow::bail!("Bluetooth adapter '{}' is powered off.", adapter.name());
    }

    let device = adapter.device(address)?;
    if !device.is_connected().await? {
        device
            .connect()
            .await
            .with_context(|| format!("Failed to connect to device {address}"))?;

        database.clear_saved_service(adapter.name()).await?;
    }

    database
        .update_connected_device(&adapter, address)
        .await
        .context("Bluetooth connection succeeded, but failed to save the selected device")?;

    return Ok(device);
}

pub async fn disconnect(database: &Database) -> Result<Device> {
    let session = Session::new().await?;
    let adapter = session.default_adapter().await?;
    adapter.set_powered(true).await?;

    let device = get_connected_device(database, &adapter).await?;

    database
        .clear_saved_device(&adapter.name())
        .await
        .with_context(|| format!(
            "Failed to clear saved device {} for adapter {}; disconnection was not attempted",
            device.address(), adapter.name()
        ))?;

        device
            .disconnect()
            .await
            .with_context(|| format!(
                "Saved device cleared, but failed to disconnect from device {} on adapter {}",
                device.address(), adapter.name()
            ))?;

    return Ok(device);
}

pub async fn test_connection(device: &Device) -> Result<()> {
    let connected = device
        .is_connected()
        .await
        .with_context(|| format!("Failed to check connection to device {}", device.address()))?;

    if !connected {
        bail!(
            "Device {} is not connected; run `blemon connect` first",
            device.address()
        );
    }

    return Ok(());
}

pub async fn get_connected_device(database: &Database, adapter: &Adapter) -> Result<Device> {
    let address = database
        .get_connected_device(&adapter)
        .await
        .context("No device selected; run `blemon connect` first")?;

    let device = adapter.device(address)?;
    test_connection(&device).await?;

    return Ok(device);
}

pub async fn clear_saved_device(database: &Database) -> Result<()> {
    let session = Session::new().await?;
    let adapter = session.default_adapter().await?;
    database.clear_saved_service(adapter.name()).await?;
    database.clear_saved_device(adapter.name()).await?;

    return Ok(());
}


pub async fn save_service(
    database: &Database,
    device: &Device,
    selector: &ServiceSelector,
) -> Result<Service> {
    test_connection(device).await?;
    let service = handle_service_selector(database, device, selector).await?;

    database
        .update_saved_service(
            device.adapter_name(),
            device.address(),
            service.uuid().await?,
            service.id(),
        )
        .await
        .context("Failed to save the selected GATT service")?;

    return Ok(service);
}

pub async fn get_saved_service(database: &Database, device: &Device) -> Result<Option<Service>> {
    test_connection(device).await?;
    let saved = database
        .get_saved_service(device.adapter_name(), device.address())
        .await?;

    let (service_uuid, service_id) = match saved {
        Some(saved) => saved,
        None => return Ok(None),
    };

    for service in device.services().await? {
        if service.id() == service_id && service.uuid().await? == service_uuid {
            return Ok(Some(service));
        }
    }

    database.clear_saved_service(device.adapter_name()).await?;
    bail!("Saved service is no longer available; run `blemon gatt service save <SERVICE>` again");
}

pub async fn clear_saved_service(database: &Database) -> Result<()> {
    let session = Session::new().await?;
    let adapter = session.default_adapter().await?;
    database.clear_saved_service(adapter.name()).await?;

    return Ok(());
}
