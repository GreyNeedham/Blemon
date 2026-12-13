# <span style="color:orange">Blemon</span> Database SQL Script
This document describes the <span style="color:orange">**Blemon**</span> database backend definition. This includes tables, indexes, and views. The file this document is referencing is `./migrations/20260926_initial_schema.sql`. 

I will be using the word **definition** to represent "table, views, functions, procedures, etc."

Additionally, do **NOT** rely on any text in `coded format` as column names. Those are not the names, the text is just emphasized for readability.

```
However, all code in coded blocks is accurate and can be used as a reference.
```
<span style="color: lightgreen">Last Updated: Davey Ottino Oct. 3, 2026 13:19</span>

## Entity Tables
Entity tables are tables that represent a single "thing". This "thing" can have many attributes, which are represented as columns.

### Service
Stores a `UUID` and `Name`. Both are indexed.

### Characteristic
Stores a `UUID` and `Name`. Both are indexed. It also stores characteristic properties like `read`, `write`, `write without response`, `notify`, and `indicate`. 

### Device
Stores a `UUID` and `Name`. Both are indexed. It also stores when the device was `last seen` and when the device was `deleted at`. The `deleted_at` column is so that a device can be "deleted" without losing history of that device.

### Adapter
Stores a `UUID`, `Brand`, and `Model`. It also stores the `Bluetooth version`, `maximum # of connections`, `maximun range in meters`, and when it was `last seen`. The `UUID` and `Bluetooth version` are indexed.

### Scan
Stores a `UUID`, `Name`, and when it was `Observed`. Additionally, it stores the `number of devices` that were scanned. The `UUID` and `Observed` are indexed.

## Relationship Tables
Relationship tables represent relationships between two or more entities.

### Device Service
Stores an `ID` and bridges the **Device** table and **Service** table through the `UUID` as a many-to-many relationship. It also stores whether the service is a `primary` service or not. Both `UUID`s are indexed.

### Service Characteristic
Bridges the **Service** table and **Characteristic** table through the `UUID` as a many-to-many relationship. Both `UUID`s are indexed.

### Device Characteristic
Stores an `ID` and bridges the **Device** table and **Characteristic** table through the `UUID` as a many-to-many relationship. This table exists so that **Device** does not have to go through **Service** in order to get to **Characteristic**. Both `UUID`s are indexed.

### Adapter Codec
Stores an **Adapter** `UUID` and a `Codec Name` because an adapter can support multiple codecs. Both are indexed.

### Adapter OS
Stores an **Adapter** `UUID` and an `OS Name` because an adapter can support multiple operating systems. Both are indexed.

### Device Sighting
Stores an `ID`, a **Device** `UUID`, the `first` it was sighted, the `last` or most recent sighting, and if the sighting `ended`—meaning it disappeared. It also stores the `initial rssi` and the `last rssi` values. The **Device** `UUID` is indexed twice. Once by all devices that have a null `ended` value and the other by `first` sighted.

### Device RSSI
Stores an `ID`, a **Device Sighting** `ID`, a `RSSI` value, and a `RSSI timestamp`. This allows for multiple RSSI values to be recorded for one device. The **Device Sighting** `ID` is indexed.

I suggest using **Aggregate Functions** for this table.

### Device Advertisment
Stores an `ID`, a **Device** `UUID`, `advertisement data`, if the device is `paired`, and an `advertisement timestamp`. This allows for multiple advertisements to be recorded for one device. The **Device** `UUID` is indexed.

There is a possibility of changing `paired` to a different table like **Device RSSI** or **Device Sighting**.

### Device Addresses
Stores an `ID`, a **Device** `UUID`, a `MacAddress`, and an address `Type`. This allows for multiple addresses to be recorded for one device. The `MacAddress` is indexed.

### Scan Device
Stores a **Scan** `ID`, a **Device** `UUID`, a `device name`, a **Device Addresses** `ID`, a **Device RSSI** `ID`, and a **Device Advertisement** `ID`. This allows a snapshot to record device information for multiple devices by querying for information the database already has. Both **Device** `UUID` and **Scan** `ID` are indexed.

## Views
Views are pre-defined table queries that are helpful for reading data. Views cannot be used to insert, update, or remove, **tuples** (a tuple is single row in a table). All views have a corrosponding **Model**, found in `./src/db/models.rs`.

```go
SELECT * FROM all_service_view;

SELECT * FROM all_characteristic_view;

SELECT * FROM all_device_view;

SELECT * FROM all_adapter_view;

SELECT * FROM all_scan_view;

SELECT * FROM all_device_service_view;

SELECT * FROM all_service_characteristic_view;

SELECT * FROM all_device_characteristic_view;

SELECT * FROM all_adapter_codec_view;

SELECT * FROM all_adapter_os_view;

SELECT * FROM all_device_sighting_view;

SELECT * FROM all_device_rssi_view;

SELECT * FROM all_device_advertisement_view;

SELECT * FROM all_device_address_view;

SELECT * FROM all_scan_device_view;
```