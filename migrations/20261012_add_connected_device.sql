-- One selected GATT target per adapter, shared by separate CLI invocations.
-- This row is not proof of a live connection; every GATT command checks BlueZ.
-- Clear it after an explicit disconnect, adapter shutdown/reset, or detected link loss.
CREATE TABLE IF NOT EXISTS connected_device (
  adapter TEXT PRIMARY KEY,
  device TEXT NOT NULL -- MAC address
);
