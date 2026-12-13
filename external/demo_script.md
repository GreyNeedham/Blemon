# Blemon demo script

## Intro

Hi everyone, my name is [your name]. *(Introduce the other group members.)* We're **Capstone Team Seven**, and we built **Blemon**, which stands for Bluetooth Low Energy Monitor. Blemon's main purpose is to **collect and work with BLE device data, both passively and actively**. We do this with a lightweight, intuitive command-line tool for Linux that has an integrated SQLite database for easy, persistent data storage and access.

A little bit of context before we dive in: our **sponsor** asked us to build a Bluetooth monitoring tool for Linux using Rust, focusing on **user-first development** and weekly **MVP sprints**. **User stories were a huge part of our development.** Since none of us had experience with Bluetooth or Rust, we did **market research** to figure out what users of similar tools needed.

We wanted to make sure we were finding **real-world scenarios** where users had issues with current tools, then develop Blemon to solve those issues on top of its other functionality. One of our inspirations was **nRF Connect for Mobile**. While looking at its Play Store reviews, we saw one about using the app to find missing Bluetooth earbuds in an apartment. That's how we found our first user story.

## 1. Find a missing device

```text
As a General Hobbyist I’ve lost my ble device and I want to find it but they don’t have any built-in tracking or pinging functionality.
```

Say you've **lost a BLE device** that has no built-in tracking feature (not an Apple device with Find My, for example). To accomplish this, we needed the foundation of working with Bluetooth: **scanning for nearby devices**.

*(Run `blemon scan` or `blemon scan --changes`. Stop the scan before showing its history.)*

What we're really focusing on here is **RSSI: the received signal strength indicator**. The **higher that value is, the stronger the signal**, which generally means the device is closer. RSSI is usually shown as a negative number, so -40 dBm is stronger than -80 dBm. You can carry your laptop around the house, watch the signal get stronger or weaker, and use that change to narrow down where the device is. Additionally, Blemon **automatically logs this data** in its database as we scan, so we can look back at it afterward.

*(Run `blemon history devices rssi <device> --graph`, replacing `<device>` with the device name or alias used in the demo.)*

The **RSSI history graph** makes those readings easy to see. A spike suggests the device may be in the room you just entered, though signal strength isn't a precise distance measurement.

Which leads us into our next user story: using that saved BLE data in **automated testing**.

## 2. Test BLE advertising in a GitHub Actions workflow

```text
As a DevOps engineer my cron job or automated git actions in my CI/CD pipeline struggle to test my BLE hardware. It won’t parse the standard terminal output correctly so I need a way to format the output so that my automated tests can read it.
```

Say you work for a **small organization developing BLE firmware** on GitHub. You use **GitHub Actions** to catch errors before release, including whether the device **still advertises** after a firmware change.

Because Blemon is a command-line tool, you can **put it directly into your CI/CD pipeline** to test the BLE hardware. An action might look like this.

*(Show `external/action.yaml`.)*

At the bottom of this YAML file, you can see the Blemon commands. The first **scans for 15 seconds**. The next shows the **saved history** for the device whose firmware you're developing. You're hoping to see a new observation of that device from the scan.

*(Point to the scan and device history commands in the YAML.)*

What makes this work in a pipeline is the **global format flag** we created. It can format the output as normal text, CSV, or JSON. Here, **`--format json`** turns Blemon's table into JSON, which we pipe into **`jq`**, another command-line tool that parses JSON so the GitHub Action can check it automatically.

*(Show the JSON output, then point to `jq` in the YAML.)*

In the YAML, `jq` checks that the device was found in the new scan and that its **RSSI is at least -80 dBm**. If either condition isn't met, **the action fails**. As the developer, you see that failure and think, "I might have broken the device's advertising with my firmware change." You go back, investigate, fix any bug you find, and rerun the check before release.

So far, we've collected BLE device data and worked with it passively. But what if you want to **actively work with a BLE device**?

## 3. Control a smart bulb directly

```text
As a BLE device owner, I want to send reverse-engineered payloads directly from my computer so I can customize my device in ways the manufacturer’s app doesn’t expose, without depending on that app or a SaaS platform.
```

You have a **smart bulb** with a phone app for changing its color. Proprietary apps can limit your controls or put features behind a **SaaS subscription**. **AI tools can help with parts of reverse engineering** the Bluetooth protocol. Once you know the commands, Blemon lets you send them directly. That's the **SaaS freedom** we're after: using your hardware without relying on the manufacturer's app.

The core of that direct control is **GATT reads and writes**. Reads let us inspect a characteristic's value; writes let us send payloads. We used the bulb's app and **Wireshark** to find the characteristic it writes to and reverse engineer its color payload. Blemon shows us the bulb's GATT structure, and we **manually write that payload** to change its behavior.

*(Point to the bulb. Run `blemon connect light`, then `blemon gatt tree --all`. Identify service `FFFF` and characteristic `FF01`, which the bulb scripts write to.)*

Since this is a CLI tool, we can easily write **Bash scripts** to do this for us. Our rainbow script loops through hues and writes each payload to the bulb, producing an effect directly from our computer.

*(Show `external/bash_scripts/rainbow`, especially the `gatt --service ... char write ...` command. Run the rainbow effect, then demonstrate red, blue, and the fading effect with the prepared scripts.)*

The same approach can work with other BLE devices once we understand their protocols.

## Outro

That concludes our demo! Thank you very much. Does anybody have any questions, or would anyone like to see any of the other features?

*(Stop any looping bulb script, run the reset script, and disconnect from the bulb.)*
