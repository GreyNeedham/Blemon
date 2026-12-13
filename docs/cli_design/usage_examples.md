# BLE Monitoring Tool (<span style="color:orange">Blemon</span>) Usage Examples

This document demonstrates the current <span style="color:orange">Blemon</span> CLI design through example commands and representative output.

Exact output formatting is illustrative. The purpose of this document is to show how commands, options, selectors, scan references, and output modes are expected to behave.

---

# 1. Help

## Display top-level help

```text
blemon -h
```

```text
Usage: blemon [OPTIONS] <COMMAND>

Commands:
  help
  scan
  history
  alias
  gatt
  adapter
  connect
  disconnect
  ui
```

## Display extended manual and examples

```text
blemon help
```

```text
BLEMON - BLE Monitoring Tool

Scan nearby Bluetooth Low Energy devices, inspect GATT databases,
manage Bluetooth adapters, and query historical observations.

Examples:
  blemon scan
  blemon history devices ls
  blemon history scans ls
  blemon connect beacon
  ...
```

## Display help for a specific command

```text
blemon scan --help
```

```text
Usage: blemon scan [OPTIONS]

Options:
  -t, --timeout <seconds>
      --name <name>
      --address <MAC>
      --service <UUID>
      --paired
      --bonded
      --rssi-min <dBm>
      --once
      --changes
      --timestamp
      --no-store
      --name-scan <name>
```

---

# 2. Global Options

## Select a Bluetooth adapter

```text
blemon -a hci1 scan -t 5
```

BLEMON uses `hci1` instead of the configured/default Bluetooth adapter.

```text
Pixel 9          D4:18:...    -51 dBm
MX Keys          A2:44:...    -43 dBm
Unknown          CE:91:...    -72 dBm
```

---

## Explicit text output

```text
blemon -f text history devices ls
```

```text
ALIAS              NAME              ADDRESS              LAST RSSI
keyboard           MX Keys           A2:44:...            -43
beacon             Unknown           CE:91:...            -58
                   Pixel 9           D4:18:...            -51
```

---

## JSON output

```text
blemon -f json history devices show beacon
```

```json
{
  "alias": "beacon",
  "name": null,
  "address": "CE:91:32:81:7A:04",
  "last_rssi": -58,
  "paired": false,
  "bonded": false
}
```

---

## CSV output

```text
blemon -f csv history devices ls
```

```csv
alias,name,address,last_rssi,paired,bonded
keyboard,MX Keys,A2:44:19:71:22:09,-43,true,true
beacon,,CE:91:32:81:7A:04,-58,false,false
,Pixel 9,D4:18:61:28:90:32,-51,true,true
```

---

## Verbose output

Normal:

```text
blemon history devices show beacon
```

```text
Beacon

Alias:       beacon
Address:     CE:91:32:81:7A:04
Last RSSI:   -58 dBm
First seen:  2026-09-20 18:42
Last seen:   2026-09-26 01:37
```

Verbose:

```text
blemon -v history devices show beacon
```

```text
Beacon

Alias:                beacon
Address:              CE:91:32:81:7A:04
Address type:         Random
Last RSSI:            -58 dBm
First seen:           2026-09-20 18:42
Last seen:            2026-09-26 01:37
Observation count:    318
Paired:               No
Bonded:               No
TX power:             -8 dBm
Advertised services:  FEAA, 180F
Manufacturer data:    ...
Service data:         ...
```

`-v` may be used with commands that have a more detailed representation. Commands without additional information simply behave normally.

---

# 3. Scan

By default, BLEMON continuously prints the normal representation of every device observation it receives.

Unless `--no-store` is specified, every observed device is stored in the scan regardless of output filters.

## Basic scan

```text
blemon scan
```

```text
MX Keys          A2:44:19:71:22:09    -43 dBm
Pixel 9          D4:18:61:28:90:32    -51 dBm
Unknown          CE:91:32:81:7A:04    -62 dBm
MX Keys          A2:44:19:71:22:09    -45 dBm
Unknown          CE:91:32:81:7A:04    -59 dBm
...
```

The same device may appear repeatedly.

---

## Scan with a timeout

```text
blemon scan -t 10
```

BLEMON scans for ten seconds and then exits.

```text
MX Keys          A2:44:...    -43 dBm
Pixel 9          D4:18:...    -51 dBm
Unknown          CE:91:...    -62 dBm

Scan finished after 10 seconds.
Scan 84 saved as "scan-84".
```

---

# 4. Scan Output Filters

Output filters change what the user sees, not what BLEMON stores.

## Filter by name

```text
blemon scan --name "MX Keys"
```

```text
MX Keys    A2:44:19:71:22:09    -43 dBm
MX Keys    A2:44:19:71:22:09    -46 dBm
...
```

Other observed devices are still stored.

---

## Filter by address

```text
blemon scan --address CE:91:32:81:7A:04
```

```text
Unknown    CE:91:32:81:7A:04    -58 dBm
Unknown    CE:91:32:81:7A:04    -55 dBm
...
```

---

## Filter by advertised service

```text
blemon scan --service 180F
```

```text
Beacon         CE:91:32:81:7A:04    -58 dBm
Heart Sensor   91:AA:42:18:C3:21    -67 dBm
```

Only devices advertising the requested service are displayed.

---

## Show only paired devices

```text
blemon scan --paired
```

```text
MX Keys       A2:44:19:71:22:09    -43 dBm
Pixel 9       D4:18:61:28:90:32    -51 dBm
```

---

## Show only bonded devices

```text
blemon scan --bonded
```

```text
MX Keys       A2:44:19:71:22:09    -43 dBm
Pixel 9       D4:18:61:28:90:32    -51 dBm
```

---

## Filter by minimum RSSI

```text
blemon scan --rssi-min -60
```

```text
MX Keys       A2:44:19:71:22:09    -43 dBm
Pixel 9       D4:18:61:28:90:32    -51 dBm
Beacon        CE:91:32:81:7A:04    -58 dBm
```

A device observed at `-75 dBm` is still stored but is not displayed.

---

## Combine output filters

```text
blemon scan --service 180F --rssi-min -60
```

Only devices satisfying both display conditions are shown.

---

# 5. Scan Stream Behavior

## Print every observation

This is the default.

```text
blemon scan
```

```text
Beacon    CE:91:...    -61 dBm
Beacon    CE:91:...    -58 dBm
Beacon    CE:91:...    -59 dBm
```

---

## Print each device only once

```text
blemon scan --once
```

```text
Beacon      CE:91:...    -61 dBm
MX Keys     A2:44:...    -43 dBm
Pixel 9     D4:18:...    -51 dBm
```

Later observations of those devices are not displayed.

They may still be stored.

---

## Print only changes after the first observation

```text
blemon scan --changes
```

Initial observation:

```text
Beacon

Address:   CE:91:32:81:7A:04
RSSI:      -61 dBm
Paired:    No
Services:  180F
```

The next observation differs only in RSSI:

```text
Beacon:
  RSSI: -61 -> -58 dBm
```

A later observation changes several fields:

```text
Beacon:
  RSSI: -58 -> -52 dBm
  Paired: No -> Yes
  Services: [180F] -> [180F, 180A]
```

If nothing changes, nothing is printed.

For now, any RSSI difference counts as a change.

`--once` and `--changes` cannot be used together.

---

# 6. Scan Presentation

## Include timestamps

```text
blemon scan --timestamp
```

```text
02:14:31.482  MX Keys     A2:44:...    -43 dBm
02:14:31.793  Beacon      CE:91:...    -61 dBm
02:14:32.104  Beacon      CE:91:...    -58 dBm
```

---

## Verbose scan output

```text
blemon -v scan --once
```

```text
MX Keys
  Address:              A2:44:19:71:22:09
  RSSI:                 -43 dBm
  Address type:         Random
  Paired:               Yes
  Bonded:               Yes
  TX power:             -8 dBm
  Advertised services:  1812
  Manufacturer data:    ...
```

---

# 7. Scan Storage

## Automatically save a scan

```text
blemon scan -t 10
```

```text
...
Scan 85 saved as "scan-85".
```

No additional flag is necessary. The automatic names shown here are illustrative.

---

## Name a scan

```text
blemon scan -t 10 --name-scan before-beacon
```

```text
...
Scan 86 saved as "before-beacon".
```

The name may later be used anywhere a scan ID is accepted.

---

## Do not store a scan

```text
blemon scan -t 10 --no-store
```

```text
...
Scan finished after 10 seconds.
Scan was not saved.
```

---

# 8. Device History

`SELECTOR` may be an exact device name, MAC address, UUID, unique UUID prefix, or user-defined alias.

One selector may resolve to multiple devices.

`history devices show` summarizes saved observations and device metadata. Detailed
signal history is under `history devices rssi`; saved GATT snapshots, if
implemented, are under `history devices gatt`.

## Query every known device

```text
blemon history devices ls
```

```text
ALIAS       NAME          ADDRESS              LAST RSSI
keyboard    MX Keys       A2:44:...            -43
beacon      Unknown       CE:91:...            -58
            Pixel 9       D4:18:...            -51
            AirPods       B1:72:...            -66
```

---

## Query using an alias

```text
blemon history devices show beacon
```

One result produces a detailed summary.

```text
Beacon

Alias:       beacon
Address:     CE:91:32:81:7A:04
Last RSSI:   -58 dBm
First seen:  2026-09-20 18:42
Last seen:   2026-09-26 01:37
```

---

## Query using a MAC address

```text
blemon history devices show CE:91:32:81:7A:04
```

```text
Beacon

Alias:       beacon
Address:     CE:91:32:81:7A:04
Last RSSI:   -58 dBm
...
```

---

## Query using a UUID

```text
blemon history devices show 7c9e6679-7425-40de-944b-e07fc1f90ae7
```

```text
Prototype Sensor

UUID:       7c9e6679-7425-40de-944b-e07fc1f90ae7
Address:    C4:29:...
...
```

---

## Query using a unique UUID prefix

```text
blemon history devices show 7c9e6679
```

If that prefix uniquely identifies the UUID:

```text
Prototype Sensor

UUID:       7c9e6679-7425-40de-944b-e07fc1f90ae7
Address:    C4:29:...
...
```

---

## One selector resolving to several devices

```text
blemon history devices show AirPods
```

```text
2 devices matched "AirPods":

NAME       ADDRESS              LAST RSSI
AirPods    B1:72:41:...         -66
AirPods    72:91:C2:...         -73
```

BLEMON does not assume that one selector means one result.

---

## No matching devices

```text
blemon history devices show nonexistent-device
```

```text
No devices matched "nonexistent-device".
```

---

## View saved GATT snapshots (stretch goal)

If the optional snapshot feature is implemented, a completed GATT discovery
saves a timestamped snapshot. Listing saved snapshots does not require a live
connection:

```text
blemon history devices gatt
```

```text
DEVICE              CAPTURED AT
Prototype Sensor    2026-09-26 01:37
```

Show the latest saved snapshot for one device:

```text
blemon history devices gatt "Prototype Sensor"
```

```text
Prototype Sensor
Captured: 2026-09-26 01:37
Generic Access
└── Device Name

Battery Service
└── Battery Level
```

If the selected device has no saved snapshot, BLEMON reports that explicitly.
A later failed connection or incomplete discovery leaves the older snapshot
available with its original capture time.

```text
blemon history devices gatt "MX Keys"
```

```text
No saved GATT snapshot exists for MX Keys.
```

---

# 9. Explicit Multi-Device Selection

## Select several identifiers

```text
blemon history devices show -s beacon keyboard phone
```

```text
ALIAS       NAME          ADDRESS              LAST RSSI
beacon      Unknown       CE:91:...            -58
keyboard    MX Keys       A2:44:...            -43
phone       Pixel 9       D4:18:...            -51
```

Each identifier is resolved independently.

---

## Duplicate matches are removed

```text
blemon history devices show -s beacon CE:91:32:81:7A:04
```

Both selectors refer to the same device.

```text
Beacon

Alias:       beacon
Address:     CE:91:32:81:7A:04
Last RSSI:   -58 dBm
...
```

The device appears only once in the result set.

---

# 10. Device History Time Filters

## Devices observed since a time

```text
blemon history devices ls --since 2h
```

Shows devices observed during the last two hours.

---

## Devices observed until a time

```text
blemon history devices ls --until "2026-09-25 18:00"
```

Shows devices satisfying the query through the specified time.

---

## Query a bounded time window

```text
blemon history devices ls --since "2026-09-25 12:00" --until "2026-09-25 18:00"
```

Shows devices observed within the requested window.

---

## Show only newly discovered devices

```text
blemon history devices ls --since 24h --new
```

```text
NAME               ADDRESS              FIRST SEEN
Prototype Sensor   C4:29:...            2026-09-25 16:41
Unknown            A7:82:...            2026-09-25 22:18
```

Only devices whose first-ever observation occurred in the requested window are returned.

---

# 11. RSSI History

## Show RSSI history for one device

```text
blemon history devices rssi beacon
```

```text
TIME                 RSSI
01:30:02             -58
01:30:07             -61
01:30:12             -64
01:30:17             -70
```

---

## Select multiple devices

```text
blemon history devices rssi -s beacon phone keyboard
```

```text
TIME       DEVICE       RSSI
01:30:02   beacon       -58
01:30:02   phone        -51
01:30:03   keyboard     -43
...
```

---

## RSSI observations since a time

```text
blemon history devices rssi beacon --since 10m
```

Only observations from the last ten minutes are shown.

---

## RSSI observations until a time

```text
blemon history devices rssi beacon --until "2026-09-26 01:30"
```

---

## RSSI within a time range

```text
blemon history devices rssi beacon --since 1h --until 10m
```

---

## Draw a terminal graph

```text
blemon history devices rssi beacon --graph
```

```text
RSSI (dBm)

 -40 |
 -45 |     ●
 -50 |   ●   ●
 -55 | ●       ●
 -60 |           ●
 -65 |             ●
 -70 |               ●
     +-------------------------
       01:20           01:40
```

---

# 12. Saved Scans

## List scans

```text
blemon history scans ls
```

```text
ID    NAME             OBSERVED AT           DEVICES
82    before-beacon    2026-09-26 01:10      17
83    after-beacon     2026-09-26 01:12      18
84    scan-84          2026-09-26 01:23      21
85    bedroom-test     2026-09-26 01:41      14
```

---

## Show a scan by ID

```text
blemon history scans show 82
```

```text
Scan 82: before-beacon
Observed: 2026-09-26 01:10

NAME        ADDRESS              RSSI
MX Keys     A2:44:...            -43
Pixel 9     D4:18:...            -51
Unknown     CE:91:...            -71
...
```

---

## Show a scan by name

```text
blemon history scans show before-beacon
```

Produces the same scan.

---

## Compare two scans by ID

```text
blemon history scans diff 82 83
```

```text
Added:
  CE:91:32:81:7A:04    Unknown    -58 dBm

Removed:
  None

Changed:
  D4:18:61:28:90:32    RSSI -51 -> -55
```

---

## Compare two scans by name

```text
blemon history scans diff before-beacon after-beacon
```

```text
Added:
  CE:91:32:81:7A:04    Unknown    -58 dBm

Removed:
  None

Changed:
  D4:18:61:28:90:32    RSSI -51 -> -55
```

---

# 13. Renaming Scans

## Replace an automatic scan name

```text
blemon history scans rename 84 office-test
```

```text
Scan 84 renamed from "scan-84" to "office-test".
```

---

## Replace an existing scan name

```text
blemon history scans rename office-test office-baseline
```

```text
Scan 84 renamed from "office-test" to "office-baseline".
```

The old name is replaced.

---

# 14. Deleting Scans

Bulk deletion shows the affected scans and requests confirmation.

## Delete one scan

```text
blemon history scans delete 84
```

```text
The following scan will be deleted:

84    office-baseline    2026-09-26 01:23

Delete this scan? [y/N]
```

---

## Explicitly select several scans

```text
blemon history scans delete -s 82 83 bedroom-test
```

```text
The following 3 scans will be deleted:

82    before-beacon
83    after-beacon
85    bedroom-test

Delete these scans? [y/N]
```

---

## Delete an inclusive ID range

```text
blemon history scans delete --range 40 50
```

```text
11 scans will be deleted:

40
41
42
...
50

Delete these scans? [y/N]
```

Both `40` and `50` are included.

---

## Delete an inclusive range using names

```text
blemon history scans delete --range monday-start friday-end
```

Deletes every scan from `monday-start` through `friday-end`, including both referenced scans.

---

## Delete everything before a scan

```text
blemon history scans delete --before baseline
```

The referenced scan itself is included.

```text
The following scans will be deleted:

1
2
3
...
42    baseline

Delete these scans? [y/N]
```

---

## Delete everything after a scan

```text
blemon history scans delete --after baseline
```

The referenced scan itself is included.

```text
The following scans will be deleted:

42    baseline
43
44
...

Delete these scans? [y/N]
```

---

## Delete all scans

```text
blemon history scans delete --all
```

```text
All 86 saved scans will be deleted.

Delete all saved scans? [y/N]
```

The positional scan, `-s/--select`, `--range`, `--before`, `--after`, and `--all` selection forms are mutually exclusive.

---

# 15. Event History

## View all recorded events

```text
blemon history events
```

```text
TIME                 DEVICE       EVENT
01:31:04             beacon       connected
01:31:21             beacon       disconnected
01:42:18             smart-bulb   connection error
```

---

## Filter events by device

```text
blemon history events --device smart-bulb
```

```text
TIME                 EVENT
01:42:18             connected
01:42:39             write error
01:42:40             disconnected
```

---

## Filter events since a time

```text
blemon history events --since 1h
```

---

## Filter events until a time

```text
blemon history events --until "2026-09-26 01:00"
```

---

## Combine event filters

```text
blemon history events --device smart-bulb --since 30m --until 5m
```

Shows only matching events within the requested time window.

---

# 16. Device Aliases

## Assign an alias

```text
blemon alias device set CE:91:32:81:7A:04 beacon
```

```text
Alias "beacon" assigned to CE:91:32:81:7A:04.
```

The alias can immediately be used as a selector:

```text
blemon history devices show beacon
```

---

## Replace an existing alias

```text
blemon alias device set beacon keychain-beacon
```

```text
Alias "beacon" replaced with "keychain-beacon".
```

---

## Remove an alias

```text
blemon alias device remove keychain-beacon
```

```text
Alias "keychain-beacon" removed.
```

---

## Ambiguous selector during an action

Suppose two known devices are both named `AirPods`.

```text
blemon alias device set AirPods headphones
```

BLEMON does not choose one:

```text
Selector "AirPods" matched multiple devices:

AirPods    B1:72:41:...
AirPods    72:91:C2:...

No alias was assigned.

Use a more specific selector.
```

---

# 17. Connecting to Devices

BLEMON maintains at most one active GATT target per adapter. A successful
connection records the device as the active target for the selected adapter.
This active-target state is shared by BLEMON commands in every terminal window.
Other applications and the operating system may still have additional Bluetooth
devices connected through that adapter.

BLEMON persists the selected target but never trusts persisted connection state.
A successful `connect` establishes the BlueZ connection once; later commands,
including those in another terminal window, reuse it. Ending a BLEMON command
does not intentionally disconnect the device. The connection may still be lost.
Before every live GATT operation, BLEMON verifies the adapter, device, and
connection through BlueZ. If the target was disconnected outside BLEMON or is
no longer available, BLEMON clears the stale row, reports the lost connection,
and performs no GATT operation or implicit reconnection.

## Connect using a MAC address

```text
blemon connect CE:91:32:81:7A:04
```

```text
Connected to CE:91:32:81:7A:04.
```

---

## Connect using an alias

```text
blemon connect beacon
```

```text
Connected to beacon (CE:91:32:81:7A:04).
```

---

## No matching device

```text
blemon connect nonexistent-device
```

```text
No device matched "nonexistent-device".
No connection was attempted.
```

---

## Ambiguous selector

```text
blemon connect AirPods
```

```text
Selector "AirPods" matched multiple devices:

AirPods    B1:72:41:...
AirPods    72:91:C2:...

No connection was attempted.

Use a more specific selector.
```

BLEMON never silently chooses a device for a single-device action.

---

## Another GATT target is already active

Suppose `beacon` is already the active GATT target on `hci0`:

```text
blemon connect sensor
```

```text
hci0 already has an active GATT target: beacon (CE:91:32:81:7A:04).
Disconnect it before connecting another GATT target.
No connection was attempted.
```

---

# 18. Disconnecting Devices

```text
blemon disconnect beacon
```

```text
Disconnected from beacon (CE:91:32:81:7A:04).
```

The same zero-match and ambiguous-selector rules used by `connect` apply. A
successful disconnect also clears the device as the adapter's active GATT
target.

---

# 19. GATT Tree

After connecting to a device, GATT commands operate on the active target for the
selected adapter, so they do not require a device selector. They inspect the
live device; `history devices gatt` reads the saved snapshot instead.

The tree uses the saved service when one is selected. With no saved service,
it shows the whole device:

```text
blemon gatt tree
```

```text
Generic Access
├── Device Name
└── Appearance

Battery Service
└── Battery Level

Custom Light Service
├── Power
├── Brightness
└── Color
```

Use `--all` to show the whole device even when a service is saved, or
`--service` to inspect a different service without changing the saved selection:

```text
blemon gatt tree --all
blemon gatt --service 0000180f-0000-1000-8000-00805f9b34fb tree
```

---

## Active target disconnected outside BLEMON

If the device disconnects between commands, the next live GATT command reports
the lost connection and clears the saved target. It does not reconnect:

```text
blemon gatt tree
```

```text
The active GATT target is no longer connected. Cleared the saved target.
No GATT operation was performed.
```

To use that device again, connect explicitly before issuing another GATT command.

---

## Verbose GATT tree

```text
blemon -v gatt tree
```

```text
Battery Service
UUID: 0000180F-0000-1000-8000-00805F9B34FB
│
└── Battery Level
    UUID: 00002A19-0000-1000-8000-00805F9B34FB
    Properties:
      read
      notify
    Descriptors:
      Client Characteristic Configuration
      UUID: 00002902-0000-1000-8000-00805F9B34FB
```

---

## Verbose JSON GATT tree

```text
blemon -v -f json gatt tree
```

```json
{
  "services": [
    {
      "uuid": "0000180f-0000-1000-8000-00805f9b34fb",
      "name": "Battery Service",
      "characteristics": [
        {
          "uuid": "00002a19-0000-1000-8000-00805f9b34fb",
          "name": "Battery Level",
          "properties": ["read", "notify"]
        }
      ]
    }
  ]
}
```

---

# 20. GATT Services

## List services

This always lists all services on the active device, including when a service
is saved.

```text
blemon gatt service ls
```

```text
UUID                                      NAME
00001800-0000-1000-8000-00805F9B34FB      Generic Access
0000180F-0000-1000-8000-00805F9B34FB      Battery Service
AC91F001-....                              Custom Light Service
```

## Inspect and save a service

Supply a service selector to inspect a specific service:

```text
blemon gatt service info 0000180f-0000-1000-8000-00805f9b34fb
```

Save it once, then omit the service selector in later commands:

```text
blemon gatt service save 0000180f-0000-1000-8000-00805f9b34fb
blemon gatt service info
blemon gatt tree
blemon gatt char ls
```

All three commands use the saved Battery Service. An explicit selector on
`service info` or a `--service` override on tree/characteristic commands affects
only that invocation. Saving another service replaces the default.

`service info` without a selector or a saved service reports that no service is
selected. `service save` requires a selector, and `service clear-saved` removes
the default without disconnecting the device:

```text
blemon gatt service clear-saved
```

---

# 21. GATT Characteristics

Characteristic commands operate on the selected adapter's active GATT target.
They use an explicit `--service` override first, then the saved service, or all
services when neither is present. `char ls --all` ignores the saved service;
`--all` and `--service` cannot be combined.

Commands that act on one characteristic still require a characteristic selector:
a full UUID, unique UUID prefix, local characteristic ID, or user-defined alias
within that service scope. If a selector matches multiple characteristic
instances, BLEMON lists the matches and performs no operation.

Values read from or written to characteristics are represented as hexadecimal
bytes.

## List characteristics

```text
blemon gatt char ls
```

```text
UUID                                      NAME             PROPERTIES
00002A00-...                              Device Name      read
00002A19-...                              Battery Level    read, notify
AC91F002-...                              Brightness       read, write
```

---

## Inspect one characteristic

```text
blemon gatt char info AC91F002
```

```text
Brightness

UUID:        AC91F002-...
Service:     Custom Light Service
Properties:  read, write
```

Verbose:

```text
blemon -v gatt char info AC91F002
```

shows additional available metadata and permissions.

---

## Read a characteristic

```text
blemon gatt char read AC91F002
```

```text
Value: 4b
```

---

## Write a characteristic

```text
blemon gatt char write AC91F002 4b
```

```text
Value written successfully.
```

`4b` writes one byte with the hexadecimal value `0x4b`. Multiple bytes are
written as one even-length sequence; for example, `01ff20` writes `0x01`,
`0xff`, and `0x20`.

---

## Subscribe to notifications or indications

```text
blemon gatt char sub 00002A19
```

```text
Subscribed to Battery Level.

52
51
51
50
...
```

The displayed values are hexadecimal bytes. The command continues receiving
updates until interrupted or until the active target disconnects.

---

# 22. Bluetooth Adapters

## List adapters

```text
blemon adapter ls
```

```text
ADAPTER    POWERED    DEFAULT
hci0       yes        yes
hci1       no         no
```

---

## Save a default adapter

```text
blemon adapter use hci1
```

```text
Default Bluetooth adapter set to hci1.
```

Future commands use `hci1` unless overridden with `-a/--adapter`.

---

## Show default adapter information

```text
blemon adapter info
```

```text
Adapter:     hci1
Powered:     Yes
Discovering: No
Address:     9C:FC:...
```

---

## Show information for a specific adapter

```text
blemon adapter info hci0
```

```text
Adapter:     hci0
Powered:     Yes
Discovering: No
Address:     84:7B:...
```

---

## Verbose adapter information

```text
blemon -v adapter info hci0
```

```text
Adapter:              hci0
Address:              84:7B:...
Powered:              Yes
Discoverable:         No
Pairable:             Yes
Discovering:          No
Supported UUIDs:      ...
Supported settings:   ...
...
```

---

## Power an adapter off

```text
blemon -a hci1 adapter power off
```

```text
hci1 powered off.
```

---

## Power an adapter on

```text
blemon -a hci1 adapter power on
```

```text
hci1 powered on.
```

---

## Reset an adapter

```text
blemon -a hci1 adapter reset
```

```text
Resetting hci1...
hci1 powered off.
hci1 powered on.
Reset complete.
```

Powering off or resetting an adapter clears its active GATT target.

---

# 23. Terminal Interface

```text
blemon ui
```

BLEMON launches its interactive web interface (locally hosted).

```text
Now hosting blemon on port xxxxx: https://localhost:xxxxx/.
```

---

# 24. Combined Workflows

## Identify an unknown beacon

```text
blemon scan -t 10 --name-scan before-beacon
blemon scan -t 10 --name-scan after-beacon
blemon history scans diff before-beacon after-beacon
blemon alias device set CE:91:32:81:7A:04 beacon
blemon history devices rssi beacon --graph
```

---

## Monitor one known device for changing advertisement data

```text
blemon scan --address CE:91:32:81:7A:04 --changes --timestamp
```

```text
02:31:04.217  Beacon
              RSSI: -61 dBm
              Services: [180F]

02:31:05.441  Beacon:
              RSSI: -61 -> -57 dBm

02:31:08.103  Beacon:
              RSSI: -57 -> -59 dBm
              Services: [180F] -> [180F, 180A]
```

---

## Diagnose an adapter without polluting history

```text
blemon adapter ls
blemon -v adapter info hci1
blemon -a hci1 adapter reset
blemon -a hci1 adapter power on
blemon -a hci1 scan -t 10 --no-store
```

---

## Inspect a proprietary BLE device

```text
blemon scan --rssi-min -60 --once
blemon connect CE:91:32:81:7A:04
blemon -v -f json gatt tree
blemon gatt char info AC91F002
blemon gatt char read AC91F002
blemon gatt char write AC91F002 4b
blemon history events --device CE:91:32:81:7A:04
blemon disconnect CE:91:32:81:7A:04
```

---

## Inspect several known devices

```text
blemon history devices show -s beacon keyboard phone
```

Then request exhaustive output:

```text
blemon -v history devices show -s beacon keyboard phone
```

Or compare their RSSI histories:

```text
blemon history devices rssi -s beacon keyboard phone --graph
```

---

## Clean up old scan history

Inspect the existing scans:

```text
blemon history scans ls
```

Rename something worth preserving:

```text
blemon history scans rename 72 baseline
```

Delete several failed tests:

```text
blemon history scans delete -s 73 74 75
```

Or remove everything through an old baseline:

```text
blemon history scans delete --before baseline
```

BLEMON displays the affected scans and asks for confirmation before bulk deletion.
