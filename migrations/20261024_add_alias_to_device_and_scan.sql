DROP VIEW IF EXISTS all_device_view;
DROP VIEW IF EXISTS all_scan_device_view;

ALTER TABLE device ADD COLUMN user_label TEXT;

CREATE VIEW all_device_view AS
SELECT d.device_uuid, d.device_name, d.last_seen, d.deleted_at, d.favorite, d.user_label
FROM device d;

ALTER TABLE scan_device ADD COLUMN device_label TEXT;

CREATE VIEW all_scan_device_view AS
SELECT sd.scan_id, sd.device_uuid, sd.device_name, da.mac_address, dr.rssi_value, adv.paired, adv.advertisement_data, s.observed_at, sd.device_label
FROM scan_device sd
JOIN device_address da ON sd.address_id = da.address_id
LEFT JOIN device_rssi dr ON sd.rssi_id = dr.rssi_id
JOIN device_advertisement adv ON sd.advertisement_id = adv.advertisement_id
JOIN scan s ON sd.scan_id = s.scan_id;