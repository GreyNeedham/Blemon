# <span style="color:orange">Blemon</span> PostgreSQL Database
> Historical reference: `src/bluetooth.rs` has been removed. Scanning and observation recording now live in [`src/cli/scan.rs`](../../src/cli/scan.rs); shared connection helpers live in [`src/gatt.rs`](../../src/gatt.rs), called by [`src/cli/connect.rs`](../../src/cli/connect.rs) and [`src/cli/gatt.rs`](../../src/cli/gatt.rs).

This document describes the <span style="color:orange">**Blemon**</span> `./src/bluetooth.rs` file.

<span style="color: lightgreen">Last Updated: Davey Ottino Oct. 5, 2026 18:11</span>

## Item References
The keyword `use` creates a local name binding/alias to a path, like a shortcut, that allows you to use functions, variables, etc. without needing to write out the entire path for every use.

```go
// Path for Database and AddDevice struct
use crate::db::{Database, AddDevice};

// AdapterEvent -> Represents changes and events related to the Bluetooth adapter
// Adapter -> Represents the System's Bluetooth adapter interface
// Address -> Represents a Bluetooth Address
// Session -> Used to link to the application's BlueZ Bluetooth daemon on Linux. Essentially, it connects your program to the local Bluetooth service
use bluer::{AdapterEvent, Adapter, Address, Session};

// StreamExt -> Provides helper methods for chaining, filtering, and transforming asynchronous streams
use futures::StreamExt;

// Uuid -> Used to generate, parse, and format UUIDs
use uuid::Uuid;

// Result -> anyhow::Result<T> is defined as Result<T, anyhow::Error>
// This is used in place of verbose error types for error handling
use anyhow::Result;
```

## Register Device
Registers a device if necessary and saves its data for a scan.

```go
// A Database, scan ID, MAC address, name, address type, paired boolean, and RSSI value are passed into register_device(), Returns a device UUID
pub async fn register_device(
  database: &Database,
  scan_id: i32,
  addr: &Address,
  name: Option<String>,
  addr_type: String,
  paired: bool,
  rssi: Option<i16>,
) -> Result<Uuid> {
  // Reuse the UUID for a known address; otherwise create a new logical device.

  // Gets the MAC address
  let mac_address = addr.to_string();

  // If the MAC address is already registered with a device, return that device's UUID, else create a new UUID
  let uuid = match database.get_device_by_mac(&mac_address).await? {
      Some(dev) => dev.device_uuid,
      None => Uuid::new_v4(),
  };

  // Upsert creates new devices, refreshes known names, and restores soft-deleted devices.
  // Adds device to snapshot (required for device count).
  database.add_device(&AddDevice {
      device_uuid: uuid,
      device_name: name,
      mac_address,
      address_type: addr_type,
      paired: Some(paired),
      rssi_value: rssi,
      // Preserve the existing scanner's empty advertisement payload.
      advertisement_data: Vec::new(),
  }, scan_id).await?;

  Ok(uuid)
}
```

## Handle Device Event
Get all device information from the adapter and calls `register_device()`.

```go
// A Database, scan ID, Adapter, and a MAC address are passed into handle_device_event()
async fn handle_device_event(database: &Database, scan_id: i32, adapter: &Adapter, addr: Address) -> Result<()> {
  // Gets the device
  let dev = adapter.device(addr)?;

  // Gets the device information
  let name = dev.name().await.ok().flatten();
  let alias = dev.alias().await?;
  let paired = dev.is_paired().await?;
  let conn = dev.is_connected().await?;
  let trust = dev.is_trusted().await?;
  let rssi = dev.rssi().await?;
  let tx_pwr = dev.tx_power().await?;
  let addr_type = dev.address_type().await?;

  println!(
    DEVICE_SUMMARY_TEMPLATE!(),
    addr,
    name.as_deref().unwrap_or("None"),
    alias,
    paired,
    conn,
    trust,
    rssi,
    tx_pwr,
    addr_type
  );

  // Calls register_device()
  register_device(database, scan_id, &addr, name, addr_type.to_string(), paired, rssi).await?;

  Ok(())
}
```

## Scan
This function adds a scan entry to the database, opens a new adapter session, and starts discovering devices. Then it gets the address of a found device and calls `handle_device_event()`.

```go
// A Database object is passed into scan()
pub async fn scan(database: &Database) -> Result<()> {
  // From scans.rs -> Adds a scan and returns a scan ID
  let scan_id = database.add_scan().await?;

  println!("Started scan snapshot {scan_id}");

  // Creates a new connection to the local Bluetooth service -> Session::new()
  let session = Session::new().await?;

  // Creates an interface for the adapter -> .default_adapter()
  let adapter = session.default_adapter().await?;

  // Ensures the adapter is turned on -> .set_powered(true)
  adapter.set_powered(true).await?;

  // Starts a discovery session -> .discover_devices()
  let discovery = adapter.discover_devices().await?;

  // Pins the session to the stack -> futures::pin_mut! (macro)
  futures::pin_mut!(discovery);
  // What is pinning? It basically guarantees an object will never move in the memory after it is pinned. Rust moves everything by default. This is especially important when using async

  // While an AdapterEvent is happening and does not cause an error (essentially, keep the stream open until error), do the following
  // Some() -> Rust does not have "null", therefore, something either exists or doesn't. When something doesn't exist, Rust will throw an error. Some() is just a way for Rust to expect that something may not exist.
  // .next() -> From futures::StreamExt, used to keep a stream open
  while let Some(event) = discovery.next().await {
    // If the AdapterEvent was that a Device with an address was discovered
    let AdapterEvent::DeviceAdded(addr) = event else { continue };

    // Call handle_device_event
    handle_device_event(database, scan_id, &adapter, addr).await?;
  }

  Ok(())
}
```
