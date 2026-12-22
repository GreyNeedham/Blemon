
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

--------------------------------------------------------------------------------------------------\
## History:
Blemon is a 1st place award winning Capstone project at the University of Louisville for the Fall 2026 EDIS.

## Collaborators: 
Sponsors: Eric Sage and Dr. Jeffery Squyres.
Capstone Team 7: Grey Needham, Jason Priebe, Davey Ottino, and Dev Soni.

## Documentation
If you would like to see documentation on Blemon, we have extensive documentation regarding CLI and DB design as well as use cases in our docs folder. 

## Table Output

Identity columns come first: local ID when applicable, name, alias, UUID, and MAC
when applicable. Scan, service, and characteristic IDs always lead their tables.
Headers use lowercase field names such as `alias`, `device_uuid`,
and `mac_address`. Status, measurements, and timestamps follow. Alias means a
user-defined Blemon alias. Missing optional values display as `—` in text and `null` in JSON;
RSSI is shown in dBm and timestamps in UTC.

<span style="color: lightgreen">Last Updated: Grey Needham Dec. 22, 2026 15:44</span>
