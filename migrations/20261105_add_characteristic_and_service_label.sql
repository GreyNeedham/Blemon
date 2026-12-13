ALTER TABLE device_characteristic ADD COLUMN user_label TEXT;

DROP VIEW IF EXISTS all_device_characteristic_view;
CREATE VIEW all_device_characteristic_view AS
SELECT device_characteristic_id, device_uuid, characteristic_uuid, user_label
FROM device_characteristic;

ALTER TABLE device_service ADD COLUMN user_label TEXT;

DROP VIEW IF EXISTS all_device_service_view;
CREATE VIEW all_device_service_view AS
SELECT device_service_id, device_uuid, service_uuid, is_primary_service, user_label
FROM device_service;