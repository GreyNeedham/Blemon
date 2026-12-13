
# <span style="color:orange">Blemon</span>
<span style="color:orange">Blemon</span> is a Rust command-line application for monitoring and 
interacting with **Bluetooth Low Energy (BLE)** devices on Linux. It uses **BlueR** to access 
the Linux BlueZ Bluetooth stack and stores persistent device observations in a local **SQLite** 
database. The intended workflow moves from discovering nearby devices and filtering scan results 
to reviewing history, managing adapters, connecting to devices, and inspecting or interacting 
with GATT data. <span style="color:orange">Blemon</span> is inspired by apps like *WiFiman Wizard* 
and *nRF Connect for Mobile* which also allow for examining and interacting with Bluetooth devices, 
but is a super light weight terminal-based application that can run on virtually any Linux device 
with a working Bluetooth adapter, built primarily using BlueR, SQLx, and clap.

PUT ALL NOTES OR COMMENTS HERE

## CLI
This will be an overview of the CLI. (Temp)<br/>
PUT ALL NOTES OR COMMENTS HERE

### Running the CLI
1. Run the following command to scan for Bluetooth devices
```bash
cargo run -- scan
```
2. Run the following command to scan for `X` number of seconds
```bash
cargo run -- scan -t X
```
3. Run the following command to view scan history
```bash
cargo run -- history scans ls
```  
4. Run the following command to view the devices saved in a specific scan
```bash
cargo run -- history scans show <scan_id_or_name>
```  
Example:
```bash
cargo run -- history scans show 1
```

The `show`, `diff`, and `delete` commands accept a scan ID or an exact scan name
assigned with `scan --name-scan`. Numeric selectors are treated as IDs. Quote names
that contain spaces.

## Saved Devices and Adapters
Run the following command to view saved/favorited Bluetooth devices:
```bash
cargo run -- -s history devices ls
```
Run the following command to save/favorite a Bluetooth adapter:
```bash
cargo run -- -s adapter info <adapter_name>
```
Run the following command to view saved/favorited Bluetooth adapters:
```bash
cargo run -- -s adapter ls
```

## Device Aliases

List saved device, service, and characteristic aliases together:

```bash
blemon alias ls
blemon -f json alias ls
```

The table shows `kind`, `name`, `alias`, `uuid`, `mac_address`, and the owning
`device`. Listing aliases does not require a Bluetooth connection.

```bash
blemon history devices ls
blemon history devices show mouse
blemon alias device set mouse desk-mouse
blemon alias device remove desk-mouse
```

`set` requires the new alias; `remove` clears it explicitly. Device selectors
accept a MAC, UUID, UUID prefix, name, or existing alias.

## Service Selectors

`gatt service info`, `gatt service save`, and `--service` accept a local service
ID, full UUID, UUID prefix, or user-defined alias:

```bash
blemon gatt service info 12
blemon gatt service info 0000180f-0000-1000-8000-00805f9b34fb
blemon gatt service info 0000180f
blemon alias service set 12 battery
blemon gatt service save battery
blemon gatt --service battery char ls
blemon alias service remove battery
```

Use the IDs printed by `gatt service ls`. Aliases are stored in
`device_service.user_label`, per device and service UUID. Repeated instances of
the same UUID share an alias; multiple matches report an error and require an ID.

## Characteristic Selectors

After connecting to a device, `gatt char info`, `read`, and `write` accept a local
characteristic ID, full UUID, UUID prefix, or user-defined alias:

```bash
blemon gatt char info 42
blemon gatt char info 00002a19-0000-1000-8000-00805f9b34fb
blemon gatt char info 00002a19
blemon alias char set 42 battery-level
blemon gatt char read battery-level
```

Use the IDs printed by `blemon gatt char ls`. Decimal IDs select current instances;
UUID prefixes match the start of the full UUID, ignoring case and hyphens.

Commands search an explicit `--service <SERVICE>`, otherwise the saved service, or
all services when neither is selected. To assign an alias in an explicit service:

```bash
blemon alias char set 42 battery-level --service 0000180f-0000-1000-8000-00805f9b34fb
```

Use `remove` to clear the selected characteristic's alias:

```bash
blemon alias char remove battery-level
```

Aliases are stored in `device_characteristic.user_label`, per device and
characteristic UUID. Missing characteristic and device-link rows are created when
assigning an alias. Repeated instances of the same UUID share that alias; use
`--service` or a local ID to distinguish them. Multiple matches report an error.

## Table Output

Identity columns come first: local ID when applicable, name, alias, UUID, and MAC
when applicable. Scan, service, and characteristic IDs always lead their tables.
Headers use lowercase field names such as `alias`, `device_uuid`,
and `mac_address`. Status, measurements, and timestamps follow. Alias means a
user-defined Blemon alias. Missing optional values display as `—` in text and `null` in JSON;
RSSI is shown in dBm and timestamps in UTC.

<span style="color: lightgreen">Last Updated: Davey Ottino Oct. 18, 2026 15:57</span>
