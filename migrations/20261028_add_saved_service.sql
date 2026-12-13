CREATE TABLE IF NOT EXISTS saved_service (
  adapter TEXT PRIMARY KEY,
  device TEXT,
  service_uuid TEXT NOT NULL, -- UUID
  service_id INTEGER
);
