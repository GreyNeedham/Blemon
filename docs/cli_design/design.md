# BLE Monitoring Tool (<span style="color:orange">Blemon</span>) Complete Design

This document defines the command hierarchy, options, and expected behavior of the <span style="color:orange">Blemon</span> command-line interface.

```
blemon
│
├── [Globals]
│   ├── -h, --help                  Display help for any command
│   ├── -a, --adapter <hciX>        Use a specific Bluetooth radio
│   ├── -f, --format <text|json|csv>
│   └── -v, --verbose               Show additional available information in command output
│
│   -v/--verbose requests a more detailed representation from commands that
│   display results. Commands with no additional useful information behave
│   normally.
│
├── help                             Display the manual and usage examples
│
├── scan                             Stream nearby BLE device observations
│   │
│   ├── [Scan behavior]
│   │   └── -t, --timeout <seconds> Abort after the given time
│   │
│   ├── [Output filters]
│   │   ├── --name <name>           Only display devices with matching names
│   │   ├── --address <MAC>         Only display devices with matching addresses
│   │   ├── --service <UUID>        Only display devices advertising a service
│   │   ├── --paired                Only display paired devices
│   │   ├── --bonded                Only display bonded devices
│   │   └── --rssi-min <dBm>        Only display devices at or above this RSSI
│   │
│   ├── [Stream behavior]
│   │   ├── --once                  Print each device only the first time it is seen
│   │   └── --changes               After first sighting, print only fields that changed
│   │
│   ├── [Presentation]
│   │   └── --timestamp             Include observation timestamps
│   │
│   └── [Storage]
│       ├── --no-store              Do not save this scan to history
│       └── --name-scan <name>      Assign a unique name to the saved scan
│
│   By default, scan prints the full normal representation of a device every
│   time it is observed.
│
│   -v/--verbose includes additional device and advertisement information.
│
│   --once suppresses all later observations of a device.
│
│   --changes prints the full device when first observed. On later observations,
│   only fields whose values changed are printed. For now, any RSSI difference
│   counts as a change.
│
│   --once and --changes are mutually exclusive.
│
│   Output filters affect displayed output only. Unless --no-store is used,
│   Blemon automatically creates a saved scan. All observed devices are saved
│   regardless of which output filters are active.
│
├── history                          Query saved devices, scans, and events
│   │
│   ├── devices                      Query saved device information
│   │   ├── ls                      List known devices
│   │   │   ├── --since <time>
│   │   │   ├── --until <time>
│   │   │   └── --new               Only devices first seen in the time window
│   │   ├── show [DEVICE]            Show saved information for matching devices
│   │   │   └── -s, --select <DEVICE...>
│   │   │                             Explicitly select multiple identifiers
│   │   ├── rssi [DEVICE]           Show recorded signal strengths
│   │   │   ├── -s, --select <DEVICE...>
│   │   │   │                         Explicitly select multiple identifiers
│   │   │   ├── --since <time>
│   │   │   ├── --until <time>
│   │   │   └── --graph             Draw a terminal RSSI chart
│   │   └── gatt [DEVICE]           Show the latest saved GATT snapshot (stretch)
│   │
│   │   DEVICE is a selector that accepts an exact name, MAC address, UUID,
│   │   unique UUID prefix, or user-defined alias.
│   │
│   │   A single DEVICE may still match multiple devices. Query commands
│   │   return all matches rather than silently choosing one.
│   │
│   │   history devices ls lists known devices:
│   │
│   │       blemon history devices ls
│   │
│   │   show requires a device selection.
│   │
│   │   A positional DEVICE is the convenient single-identifier form:
│   │
│   │       blemon history devices show beacon
│   │
│   │   -s/--select explicitly supplies multiple identifiers:
│   │
│   │       blemon history devices show --select beacon keyboard phone
│   │
│   │   Matches from all selectors are combined and duplicate devices removed.
│   │   The positional DEVICE and -s/--select are mutually exclusive.
│   │
│   │   For history devices show, text output adapts automatically:
│   │     0 matches: report that no devices were found
│   │     1 match:   show a detailed device summary
│   │     2+ matches: show a compact list
│   │
│   │   For history devices show, -v/--verbose expands the available information:
│   │     1 match:   show exhaustive useful information for the device
│   │     2+ matches: show expanded information for every returned device
│   │
│   │   JSON and CSV output for show retain consistent structures regardless
│   │   of the number of matches. show summarizes saved scan observations and
│   │   device metadata; detailed signal history is under devices rssi. It
│   │   does not connect to the device or include GATT details.
│   │   As an optional stretch goal, save a timestamped snapshot of the device's
│   │   services, characteristics, descriptors, and available metadata only
│   │   after a successful connection and completed GATT discovery. Each new
│   │   snapshot replaces the previous one for that device. history devices
│   │   gatt [DEVICE] displays the latest saved snapshot without a live
│   │   connection. A later failed connection or incomplete discovery leaves
│   │   the older snapshot in place, so show its capture time. If no snapshot
│   │   exists for a selected device, report that explicitly. With no selector,
│   │   history devices gatt lists devices with saved GATT snapshots.
│   │
│   ├── scans                        Manage saved scan snapshots
│   │   ├── ls                      List snapshots with timestamps, names, and IDs
│   │   ├── show <SCAN>             Show devices in a snapshot
│   │   ├── diff <SCAN-1> <SCAN-2>  Compare two snapshots
│   │   ├── rename <SCAN> <NAME>    Assign or replace a scan's name
│   │   └── delete [SCAN]
│   │       ├── -s, --select <SCAN...>     Explicitly select multiple identifiers
│   │       ├── --range <START> <END>      Delete an inclusive range of scans
│   │       ├── --before <SCAN>            Delete this scan and everything before it
│   │       ├── --after <SCAN>             Delete this scan and everything after it
│   │       └── --all                      Delete all saved scans
│   │
│   │   SCAN may be either a scan ID or a unique user-defined scan name.
│   │   Scan names may be used anywhere a scan ID is accepted.
│   │
│   │       blemon history scans show 42
│   │       blemon history scans show before-beacon
│   │
│   │       blemon history scans diff before-beacon after-beacon
│   │
│   │   rename replaces a scan's existing name, including an automatic name:
│   │
│   │       blemon history scans rename 42 before-beacon
│   │       blemon history scans rename before-beacon baseline
│   │
│   │   delete accepts one scan by default, or an arbitrary number of explicitly named scans:
│   │   by using the --select flag:
│   │
│   │       blemon history scans delete 42
│   │       blemon history scans delete -s 42 47 baseline test-scan
│   │
│   │   Or one bulk-selection option:
│   │
│   │       blemon history scans delete --range 42 60
│   │       blemon history scans delete --range baseline final-test
│   │       blemon history scans delete --before 42
│   │       blemon history scans delete --after baseline
│   │       blemon history scans delete --all
│   │
│   │   --range, --before, --after, and --all are mutually exclusive with
│   │   each other and with an explicit list of scans.
│   │
│   │   --range is inclusive of both endpoints.
│   │   --before includes the referenced scan.
│   │   --after includes the referenced scan.
│   │
│   │   Bulk deletion displays the scans that will be removed and asks for
│   │   confirmation before deleting them.
│   │
│   └── events                       View connection, disconnection, and error logs
│       ├── --device <DEVICE>
│       ├── --since <time>
│       └── --until <time>
│
├── alias                            Manage user-defined aliases
│   ├── ls                          List saved aliases of all types in one table
│   ├── device
│   │   ├── set <DEVICE> <ALIAS>     Assign or replace a device alias
│   │   └── remove <DEVICE>          Remove a device alias
│   ├── service
│   │   ├── set <SERVICE> <ALIAS>    Assign or replace a service alias
│   │   └── remove <SERVICE>         Remove a service alias
│   └── char
│       ├── set <CHARACTERISTIC> <ALIAS>
│       └── remove <CHARACTERISTIC>
│           Both actions accept --service <SERVICE> to override the saved scope.
│
│   alias device set requires DEVICE to resolve to exactly one device.
│
│   set requires a new alias; remove clears it explicitly. If the selected
│   device, service, or characteristic already has an alias, set replaces it.
│
│   If no device matches, Blemon reports that no matching device was found.
│   If multiple devices match, Blemon performs no action and lists the matches
│   so the user can provide a more specific selector.
│
├── gatt                             Explore a connected device's GATT structure
│   ├── --service <SERVICE>          Override the saved service for one command
│   ├── tree [--all]                 Print the selected service scope and its GATT tree
│   ├── service
│   │   ├── ls                       List all services on the active device
│   │   ├── info [SERVICE]           Show info for an explicit or saved service
│   │   ├── save <SERVICE>           Save or replace the default service
│   │   └── clear-saved              Clear the default service
│   └── char
│       ├── ls [--all]               List characteristics in the selected service scope
│       ├── info <CHARACTERISTIC>    Show metadata and permissions
│       ├── read <CHARACTERISTIC>    Read a value as hexadecimal bytes
│       ├── write <CHARACTERISTIC> <HEX_BYTES>
│       │                             Write one or more bytes
│       └── sub <CHARACTERISTIC>     Subscribe to notifications or indications
│
│   SERVICE is a selector that accepts a full service UUID, a unique UUID
│   prefix, a local service ID, or a user-defined alias within the active device.
│   CHARACTERISTIC is a selector that accepts a full characteristic UUID, a
│   unique UUID prefix, a local characteristic ID, or a user-defined alias within
│   the selected service scope.
│
│   Aliases identify a service or characteristic in its device/service context.
│   They must resolve to a currently available instance within the selected
│   scope and obey the same uniqueness and stale-selection rules as other inputs.
│
│   UUIDs identify service and characteristic types, not necessarily unique
│   instances. Listings must retain every instance even when UUIDs repeat.
│   Commands acting on one service or characteristic require exactly one match.
│   Zero matches report not found; multiple matches report ambiguity and list
│   the candidates without choosing one or performing the operation.
│
│   Local service and characteristic IDs identify discovered instances within
│   their device/service context, but may change when the device is rediscovered.
│   Numeric selectors resolve against the current discovery, and saved IDs or
│   alias bindings must be validated before use.
│
│   service info shows the recognized name (or Unknown), local service ID, UUID,
│   primary/secondary status, and included service IDs. It does not recursively
│   list characteristics or descriptors; gatt tree provides that view.
│
│   service info uses the supplied SERVICE when present; otherwise it uses the
│   saved service for the active adapter and device. An explicit SERVICE applies
│   only to this invocation and does not change the saved selection. If neither
│   is available, report that no service is selected and ask the user to supply
│   one or run service save first.
│
│   service save resolves exactly one service and saves it as the default for
│   service info, tree, and characteristic commands. Saving another service
│   replaces the old selection. save requires an explicit SERVICE to identify
│   the service to save. service ls always lists all services on the device,
│   regardless of the saved selection.
│
│   The selection is scoped to the adapter and active device, and identifies
│   the service instance as well as its UUID. It is shared by separate CLI
│   invocations. service clear-saved removes only this service selection; it
│   does not disconnect the device. Clearing an absent selection is harmless.
│
│   Changing the active device, disconnecting it, resetting/powering off the
│   adapter, or detecting stale service discovery invalidates the saved service.
│   A stale selection must be reported and cleared; the command must not silently
│   broaden its search or select another instance. Saved instance IDs must not
│   be trusted across rediscovery without validation.
│
│   tree and characteristic commands select their service scope in this order:
│     --service <SERVICE>: use that service for this invocation only.
│     Otherwise, a saved service: use the saved service.
│     Otherwise: search all services on the active device.
│
│   --service applies to tree and characteristic commands. It does not alter
│   the saved selection and may appear before or after their subcommands:
│
│       blemon gatt --service <SERVICE> char info <CHARACTERISTIC>
│       blemon gatt char info <CHARACTERISTIC> --service <SERVICE>
│       blemon gatt --service <SERVICE> tree
│
│   tree --all prints the whole device tree, and char ls --all lists
│   characteristics from all services, ignoring the saved selection. With no
│   saved service, --all is harmless. --all is available only on tree and char ls
│   and conflicts with --service.
│
│   Saving a service does not select a characteristic. char info, read, write,
│   and sub still require CHARACTERISTIC; write also requires HEX_BYTES.
│
│   char info, read, write, and sub use the same characteristic lookup rules
│   within the selected scope. A selected service narrows the search but does
│   not guarantee that a characteristic selector is unique within it. A selector
│   outside the selected scope is not found; commands do not retry in other
│   services.
│
│   GATT commands use concise output by default where appropriate.
│   -v/--verbose expands commands such as gatt tree and listing commands with
│   additional available metadata.
│   These commands inspect the live connected device; history devices gatt
│   reads the saved snapshot instead.
│
│   HEX_BYTES is a nonempty, even-length sequence of hexadecimal digits
│   representing the exact bytes to write. For example, 01ff20 writes the three
│   bytes 0x01, 0xff, and 0x20.
│
│   char sub continues printing received values until interrupted or until the
│   active target disconnects.
│
│   Blemon maintains at most one active GATT target per adapter. A successful
│   connect records the device as the active target for the selected adapter,
│   and all gatt commands operate on that target without requiring a device
│   selector. Active-target state is shared by all Blemon processes, including
│   commands running in different terminal windows.
│
│   A successful connect establishes the BlueZ connection once. Later Blemon
│   commands reuse it; ending a command does not intentionally disconnect the
│   device. The connection lasts until explicitly disconnected or otherwise
│   disrupted. The persisted adapter-to-device row records only which device
│   Blemon intends to use, not whether the radio link is still connected.
│   Before every live GATT operation, Blemon verifies the selected adapter,
│   device, and current connection through BlueZ. If the target is no longer
│   connected or available, Blemon clears the stale row, reports the lost
│   connection, and performs no GATT operation or implicit reconnection.
│
│   This restriction applies only to the target managed by Blemon. Other
│   applications and the operating system may have additional Bluetooth
│   devices connected through the same adapter.
│
├── adapter                          Manage Bluetooth hardware
│   ├── ls                           List available radios
│   ├── use <hciX>                   Save a default radio
│   ├── info [hciX]                  Show radio capabilities
│   ├── power <on|off>               Turn a radio on or off
│   └── reset                        Power-cycle a radio
│
│   Commands that display adapter information may show additional hardware and
│   capability information with -v/--verbose.
│
│   Powering off or resetting an adapter clears its active GATT target.
│
├── connect <DEVICE>                 Connect to exactly one matching device
├── disconnect <DEVICE>              Disconnect exactly one matching device
└── ui                               Launch the terminal interface

Single-device action commands such as connect, disconnect, and alias device set require
DEVICE to resolve to exactly one device.

If DEVICE matches zero devices, Blemon reports that nothing matched and performs
no action. If it matches multiple devices, Blemon performs no action and displays
the matching devices so the user can provide a more specific selector.

Blemon never silently chooses one device from an ambiguous selector.

If the selected adapter already has an active GATT target, connect performs no
action and reports that the existing target must be disconnected first.

A successful disconnect clears the device as the adapter's active GATT target.
```
