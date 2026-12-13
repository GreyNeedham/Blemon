DROP VIEW IF EXISTS all_scan_device_view;

ALTER TABLE scan_device ADD COLUMN is_connected BOOLEAN DEFAULT FALSE;
ALTER TABLE scan_device ADD COLUMN is_trusted BOOLEAN DEFAULT FALSE;
ALTER TABLE scan_device ADD COLUMN tx_power INTEGER DEFAULT NULL;
ALTER TABLE scan_device ADD COLUMN address_type TEXT NOT NULL DEFAULT 'unknown';

CREATE VIEW all_scan_device_view AS
SELECT sd.scan_id, sd.device_uuid, sd.device_name, da.mac_address, dr.rssi_value, adv.paired, adv.advertisement_data, s.observed_at, 
  sd.device_label, sd.is_connected, sd.is_trusted, sd.tx_power, da.address_type
FROM scan_device sd
JOIN device_address da ON sd.address_id = da.address_id
LEFT JOIN device_rssi dr ON sd.rssi_id = dr.rssi_id
JOIN device_advertisement adv ON sd.advertisement_id = adv.advertisement_id
JOIN scan s ON sd.scan_id = s.scan_id;