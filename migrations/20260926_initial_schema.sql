-- The migration script is used to create the initial database schema for the Bluetooth Monitor application. 
-- It includes the creation of the schemas, tables, views, functions, and procedures.
-- It is not intended to be run multiple times, as it will drop existing schemas and tables if they exist.


-- ENTITY TABLES
-- The service table is used to store information about the Bluetooth services that are detected during scans.
CREATE TABLE IF NOT EXISTS service (
  service_uuid TEXT PRIMARY KEY, -- UUID
  service_name TEXT
);
CREATE INDEX IF NOT EXISTS idx_service_name ON service(service_name);

-- The characteristic table is used to store information about the characteristics of Bluetooth services.
CREATE TABLE IF NOT EXISTS characteristic (
  characteristic_uuid TEXT PRIMARY KEY, -- UUID
  characteristic_name TEXT,
  can_read BOOLEAN, -- Uses type NUMERIC
  can_write BOOLEAN,
  can_write_without_response BOOLEAN,
  can_notify BOOLEAN,
  can_indicate BOOLEAN
);
CREATE INDEX IF NOT EXISTS idx_characteristic_name ON characteristic(characteristic_name);

-- The device table is used to store information about the Bluetooth devices that are detected during scans.
-- The deleted_at column is used to mark a device as deleted without actually removing it from the database, allowing for historical tracking of devices.
CREATE TABLE IF NOT EXISTS device (
  device_uuid TEXT PRIMARY KEY, -- UUID
  device_name TEXT,
  last_seen TEXT NOT NULL, -- Timestamp, default to current timestamp
  deleted_at TEXT DEFAULT NULL -- Timestamp, NULL if not deleted
);
CREATE INDEX IF NOT EXISTS idx_device_name ON device(device_name);

-- The adapter table is used to store information about the Bluetooth adapters that are used to scan for devices.
CREATE TABLE IF NOT EXISTS adapter (
  adapter_uuid TEXT PRIMARY KEY, -- UUID
  adapter_brand TEXT,
  adapter_model TEXT,
  bluetooth_version REAL, -- Floating point number
  max_connections INTEGER CHECK (max_connections > 0),
  max_range_meters INTEGER CHECK (max_range_meters > 0),
  last_seen TEXT NOT NULL -- Timestamp, default to current timestamp
);
CREATE INDEX IF NOT EXISTS idx_adapter_bluetooth_version ON adapter(bluetooth_version);

-- The scan table is used to store information about the scans that are performed by the Bluetooth Monitor application.
CREATE TABLE IF NOT EXISTS scan (
  scan_id INTEGER PRIMARY KEY,
  scan_name TEXT UNIQUE NOT NULL,
  observed_at TEXT NOT NULL, -- Timestamp, default to current timestamp
  device_count INTEGER
);
CREATE INDEX IF NOT EXISTS idx_scan_observed_at ON scan(observed_at DESC);


-- RELATIONSHIP TABLES
-- A device can have multiple services, and a service can belong to multiple devices. This is a many-to-many relationship.
-- The is_primary_service column indicates whether the service is the primary service for the device.
CREATE TABLE IF NOT EXISTS device_service (
  device_service_id INTEGER PRIMARY KEY,
  device_uuid TEXT NOT NULL REFERENCES device(device_uuid) ON DELETE CASCADE, -- UUID
  service_uuid TEXT NOT NULL REFERENCES service(service_uuid), -- UUID
  is_primary_service BOOLEAN NOT NULL,
  UNIQUE (device_uuid, service_uuid)
);
CREATE INDEX IF NOT EXISTS idx_ds_service_uuid ON device_service(service_uuid);

-- A service can have multiple characteristics, and a characteristic can belong to multiple services. This is a many-to-many relationship.
CREATE TABLE IF NOT EXISTS service_characteristic (
  service_uuid TEXT NOT NULL REFERENCES service(service_uuid) ON DELETE CASCADE, -- UUID
  characteristic_uuid TEXT NOT NULL REFERENCES characteristic(characteristic_uuid), -- UUID
  PRIMARY KEY (service_uuid, characteristic_uuid)
);
CREATE INDEX IF NOT EXISTS idx_sc_characteristic_uuid ON service_characteristic(characteristic_uuid);

-- A device can have multiple characteristics, and a characteristic can belong to multiple devices. This is a many-to-many relationship.
CREATE TABLE IF NOT EXISTS device_characteristic (
  device_characteristic_id INTEGER PRIMARY KEY,
  device_uuid TEXT NOT NULL REFERENCES device(device_uuid) ON DELETE CASCADE, -- UUID
  characteristic_uuid TEXT NOT NULL REFERENCES characteristic(characteristic_uuid), -- UUID
  UNIQUE (device_uuid, characteristic_uuid)
);
CREATE INDEX IF NOT EXISTS idx_dc_characteristic_uuid ON device_characteristic(characteristic_uuid);

-- The adapter_codec table is used to store the codecs supported by each Bluetooth adapter. This is a many-to-many relationship.
CREATE TABLE IF NOT EXISTS adapter_codec (
  adapter_uuid TEXT NOT NULL REFERENCES adapter(adapter_uuid) ON DELETE CASCADE, -- UUID
  codec_name TEXT NOT NULL,
  PRIMARY KEY (adapter_uuid, codec_name)
);
CREATE INDEX IF NOT EXISTS idx_codec_name ON adapter_codec(codec_name);

-- The adapter_os table is used to store the operating systems supported by each Bluetooth adapter. This is a many-to-many relationship.
CREATE TABLE IF NOT EXISTS adapter_os (
  adapter_uuid TEXT NOT NULL REFERENCES adapter(adapter_uuid) ON DELETE CASCADE, -- UUID
  os_name TEXT NOT NULL,
  PRIMARY KEY (adapter_uuid, os_name)
);
CREATE INDEX IF NOT EXISTS idx_os_name ON adapter_os(os_name);

-- The device_sighting table is used to store information about the sightings of Bluetooth devices during scans.
-- The first_sighted column records the timestamp of the first sighting, and the last_sighted column records the timestamp of the last sighting.
-- The ended_at column is used to mark the end of a sighting session, allowing for historical tracking of device sightings.
CREATE TABLE IF NOT EXISTS device_sighting (
  sighting_id INTEGER PRIMARY KEY,
  device_uuid TEXT NOT NULL REFERENCES device(device_uuid), -- UUID
  first_sighted TEXT NOT NULL, -- Timestamp, default to current timestamp
  initial_rssi INTEGER NOT NULL,
  last_sighted TEXT DEFAULT NULL, -- Timestamp, NULL if not last sighted
  last_rssi INTEGER DEFAULT NULL,
  ended_at TEXT DEFAULT NULL, -- Timestamp, NULL if not ended
  CHECK (ended_at IS NULL OR ended_at >= first_sighted),
  CHECK (last_sighted IS NULL OR last_sighted >= first_sighted),
  CHECK (ended_at IS NULL OR last_sighted IS NULL OR ended_at >= last_sighted)
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_sighting_device_uuid ON device_sighting(device_uuid) WHERE ended_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_sighting_history ON device_sighting(device_uuid, first_sighted DESC);

-- This table is used to store the RSSI values of a device during a sighting session. 
-- Each entry corresponds to a specific sighting session and records the RSSI value at a specific timestamp.
CREATE TABLE IF NOT EXISTS device_rssi (
  rssi_id INTEGER PRIMARY KEY,
  sighting_id INTEGER NOT NULL REFERENCES device_sighting(sighting_id),
  rssi_value INTEGER NOT NULL,
  rssi_timestamp TEXT NOT NULL -- Timestamp, default to current timestamp
);
CREATE INDEX IF NOT EXISTS idx_rssi_sighting_id ON device_rssi(sighting_id, rssi_timestamp DESC);

-- This table is used to store the advertisement data received from a device during a Bluetooth scan.
-- The paired column indicates whether the device is paired with the scanning device. It can be NULL if the pairing status is unknown.
CREATE TABLE IF NOT EXISTS device_advertisement (
  advertisement_id INTEGER PRIMARY KEY,
  device_uuid TEXT NOT NULL REFERENCES device(device_uuid), -- UUID
  advertisement_data BLOB NOT NULL,
  paired BOOLEAN DEFAULT NULL,
  advertisement_timestamp TEXT NOT NULL -- Timestamp, default to current timestamp
);
CREATE INDEX IF NOT EXISTS idx_advertisement_device_uuid ON device_advertisement(device_uuid, advertisement_timestamp DESC);

-- This table is used to store the addresses associated with a device. 
-- A device can have multiple addresses, and each address can be of a different type (e.g., public, random).
CREATE TABLE IF NOT EXISTS device_address (
  address_id INTEGER PRIMARY KEY,
  device_uuid TEXT NOT NULL REFERENCES device(device_uuid) ON DELETE CASCADE, -- UUID
  mac_address TEXT NOT NULL, -- MAC address
  address_type TEXT NOT NULL,
  UNIQUE (device_uuid, mac_address, address_type)
);
CREATE INDEX IF NOT EXISTS idx_mac_address ON device_address(mac_address);

-- This table is used to store the snapshots of scans performed by the Bluetooth Monitor application.
-- It captures the state of a device at the time of the scan, including its name, MAC address, RSSI value, and advertisement data.
CREATE TABLE IF NOT EXISTS scan_device (
  scan_id INTEGER NOT NULL REFERENCES scan(scan_id) ON DELETE CASCADE,
  device_uuid TEXT NOT NULL REFERENCES device(device_uuid), -- UUID
  device_name TEXT,
  address_id INTEGER NOT NULL REFERENCES device_address(address_id),
  rssi_id INTEGER REFERENCES device_rssi(rssi_id),
  advertisement_id INTEGER NOT NULL REFERENCES device_advertisement(advertisement_id),
  PRIMARY KEY (scan_id, device_uuid)
);
CREATE INDEX IF NOT EXISTS idx_sd_device_uuid ON scan_device(device_uuid, scan_id);


-- VIEWS
-- These views are created to simplify the retrieval of data from the database. They provide a way to query the data without having to write complex SQL queries.
CREATE VIEW all_service_view AS
SELECT s.service_uuid, s.service_name
FROM service s;

CREATE VIEW all_characteristic_view AS
SELECT c.characteristic_uuid, c.characteristic_name, c.can_read, c.can_write, c.can_write_without_response, c.can_notify, c.can_indicate
FROM characteristic c;

CREATE VIEW all_device_view AS
SELECT d.device_uuid, d.device_name, d.last_seen, d.deleted_at
FROM device d;

CREATE VIEW all_adapter_view AS
SELECT a.adapter_uuid, a.adapter_brand, a.adapter_model, a.bluetooth_version, a.max_connections, a.max_range_meters, a.last_seen
FROM adapter a;

CREATE VIEW all_scan_view AS
SELECT s.scan_id, s.scan_name, s.observed_at, s.device_count
FROM scan s;

CREATE VIEW all_device_service_view AS
SELECT ds.device_service_id, ds.device_uuid, ds.service_uuid, ds.is_primary_service
FROM device_service ds;

CREATE VIEW all_service_characteristic_view AS
SELECT sc.service_uuid, sc.characteristic_uuid
FROM service_characteristic sc;

CREATE VIEW all_device_characteristic_view AS
SELECT dc.device_characteristic_id, dc.device_uuid, dc.characteristic_uuid
FROM device_characteristic dc;

CREATE VIEW all_adapter_codec_view AS
SELECT ac.adapter_uuid, ac.codec_name
FROM adapter_codec ac;

CREATE VIEW all_adapter_os_view AS
SELECT ao.adapter_uuid, ao.os_name
FROM adapter_os ao;

CREATE VIEW all_device_sighting_view AS
SELECT dfs.sighting_id, dfs.device_uuid, dfs.first_sighted, dfs.initial_rssi, d.device_name, dfs.last_sighted, dfs.last_rssi, dfs.ended_at
FROM device_sighting dfs
JOIN device d ON dfs.device_uuid = d.device_uuid;

CREATE VIEW all_device_rssi_view AS
SELECT dr.rssi_id, dr.sighting_id, dr.rssi_value, dr.rssi_timestamp
FROM device_rssi dr;

CREATE VIEW all_device_advertisement_view AS
SELECT da.advertisement_id, da.device_uuid, da.advertisement_data, da.paired, da.advertisement_timestamp
FROM device_advertisement da;

CREATE VIEW all_device_address_view AS
SELECT da.address_id, da.device_uuid, da.mac_address, da.address_type
FROM device_address da;

CREATE VIEW all_scan_device_view AS
SELECT sd.scan_id, sd.device_uuid, sd.device_name, da.mac_address, dr.rssi_value, adv.paired, adv.advertisement_data, s.observed_at
FROM scan_device sd
JOIN device_address da ON sd.address_id = da.address_id
LEFT JOIN device_rssi dr ON sd.rssi_id = dr.rssi_id
JOIN device_advertisement adv ON sd.advertisement_id = adv.advertisement_id
JOIN scan s ON sd.scan_id = s.scan_id;