# BLE Monitoring Tool (<span style="color:orange">Blemon</span>) User Stories

This document presents representative user stories for the <span style="color:orange">Blemon</span> CLI and shows the command flow for each scenario.

---

## 1. Identify an Unknown BLE Device Using Scan Comparison

### User Story

As a smart home tinkerer, I need to identify which anonymous Bluetooth MAC address belongs to a specific keychain beacon so I can use it to trigger my home automation routines.

### Command Flow

1. Scan the environment without the beacon present. BLEMON saves the scan;
   `--name-scan` assigns it the name `before-beacon`.

   ```text
   blemon scan -t 10 --name-scan before-beacon
   ```

2. Turn on or introduce the beacon, then scan the same environment again.

   ```text
   blemon scan -t 10 --name-scan after-beacon
   ```

3. Compare the two saved scans and identify the device that appeared after the beacon was introduced.

   ```text
   blemon history scans diff before-beacon after-beacon
   ```

4. Inspect the identified device's saved observations and metadata.

   ```text
   blemon history devices show <MAC>
   ```

5. View the identified device's recorded signal strength and verify that its RSSI changes as the beacon is moved farther away.

   ```text
   blemon history devices rssi <MAC> --graph
   ```

---

## 2. Diagnose and Recover a Frozen Bluetooth Adapter

### User Story

As a systems administrator running remote Linux gateways, I need to diagnose and recover crashed Bluetooth hardware without rebooting the entire server so I can avoid disrupting other active network services.

### Command Flow

1. Check whether the operating system still recognizes the Bluetooth radio.

   ```text
   blemon adapter ls
   ```

2. Inspect the affected radio and confirm its current state.

   ```text
   blemon adapter info hciX
   ```

3. Power-cycle the selected Bluetooth radio.

   ```text
   blemon -a hciX adapter reset
   ```

4. Ensure that the selected radio is powered on after the reset.

   ```text
   blemon -a hciX adapter power on
   ```

5. Perform a short test scan using the recovered radio and verify that it is receiving BLE advertisements again without saving the diagnostic scan to history.

   ```text
   blemon -a hciX scan -t 10 --no-store
   ```

---

## 3. Reverse Engineer a Proprietary Smart Bulb

### User Story

As a security researcher, I need to map the hidden capabilities of a proprietary smart bulb and inspect its responses so I can build a custom, local-only API for controlling it.

### Command Flow

1. Display nearby devices with sufficiently strong signals and print each only once, making it easier to identify the smart bulb.

   ```text
   blemon scan --rssi-min -60 --once
   ```

2. Establish a BLE connection to the identified smart bulb. The bulb becomes
   the active GATT target for the selected adapter, so the following GATT
   commands operate on it without another device selector.

   ```text
   blemon connect <MAC>
   ```

3. Export a detailed representation of the bulb's services, characteristics, descriptors, and available metadata in a machine-readable format.

   ```text
   blemon -v -f json gatt tree
   ```

4. Send test data to a characteristic and observe how the bulb responds.

   ```text
   blemon gatt char write <UUID> 01ff20
   ```

5. Disconnect from the bulb after testing is complete.

   ```text
   blemon disconnect <MAC>
   ```

6. Inspect recorded connection, disconnection, and error events to determine whether the bulb rejected the request, disconnected unexpectedly, or produced an error.

   ```text
   blemon history events --device <MAC>
   ```

---

## 4. Verify Custom BLE Sensor Firmware

### User Story

As an embedded engineer writing custom BLE firmware, I need to verify that my prototype sensor advertises correctly and successfully sends real-time notifications so I can pass quality assurance testing.

### Command Flow

1. Display observations from the prototype sensor and show only fields that change after its initial advertisement. This makes it easier to verify live advertising behavior and determine the sensor's Bluetooth address.

   ```text
   blemon scan --name sensor-name --changes
   ```

2. Establish a BLE connection to the prototype sensor. The sensor becomes the
   active GATT target for the selected adapter, so the following GATT commands
   operate on it without another device selector.

   ```text
   blemon connect <MAC>
   ```

3. Inspect the sensor's services, characteristics, and descriptors, then locate the characteristic that exposes the expected sensor data.

   ```text
   blemon gatt tree
   ```

4. Read the characteristic and verify that the sensor exposes the expected value.

   ```text
   blemon gatt char read <UUID>
   ```

5. Subscribe to notifications or indications from the characteristic and confirm that real-time sensor updates are received successfully.

   ```text
   blemon gatt char sub <UUID>
   ```

6. Disconnect from the sensor after testing is complete.

   ```text
   blemon disconnect <MAC>
   ```

---

## 5. Review a Saved GATT Snapshot (Stretch Goal)

### User Story

As an embedded engineer, I need to inspect the last completed GATT discovery
after the sensor is disconnected so I can compare its services and
characteristics without reconnecting.

### Command Flow

1. Connect to the sensor, then complete a live GATT discovery. If the optional
   snapshot feature is implemented, the completed discovery saves a timestamped
   snapshot for that device.

   ```text
   blemon connect <MAC>
   blemon gatt tree
   ```

2. Disconnect the sensor and read the saved snapshot. This command does not
   require a live connection.

   ```text
   blemon disconnect <MAC>
   blemon history devices gatt <MAC>
   ```

The saved result shows its capture time. A later failed connection or incomplete
discovery leaves that previous complete snapshot available.
