-- Adding a new column to the device table to track whether a device is marked as a favorite or not.
ALTER TABLE device ADD COLUMN favorite BOOLEAN NOT NULL DEFAULT FALSE;

DROP VIEW IF EXISTS all_device_view;

CREATE VIEW all_device_view AS
SELECT d.device_uuid, d.device_name, d.last_seen, d.deleted_at, d.favorite
FROM device d;

DROP TABLE IF EXISTS adapter;

CREATE TABLE adapter (
    adapter_uuid TEXT PRIMARY KEY,
    adapter_name TEXT NOT NULL,
    adapter_address TEXT NOT NULL,
    address_type TEXT NOT NULL,
    is_powered BOOLEAN NOT NULL,
    is_discoverable BOOLEAN NOT NULL,
    pairable BOOLEAN NOT NULL,
    favorite BOOLEAN NOT NULL DEFAULT FALSE
);

DROP VIEW IF EXISTS all_adapter_view;

CREATE VIEW all_adapter_view AS
SELECT a.adapter_uuid, a.adapter_name, a.adapter_address, a.address_type, a.is_powered, a.is_discoverable, a.pairable, a.favorite
FROM adapter a;
