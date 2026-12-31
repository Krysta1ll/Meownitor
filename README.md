# Meownitor

[繁體中文](README.zh-Hant.md)

![The notice board of Meownitor with its charts, and the village below (sample data)](docs/meownitor.png)

A system monitor for the Mac, part of the world of [Meowpuut](https://github.com/Krysta1ll/Meowpuut). It lives in the menu bar; its window is a notice board with charts, and below it a village where each house is one job. Needs Apple silicon and macOS 14 or later. The interface is in Traditional Chinese.

- Processor, cores, graphics, memory, network, Wi-Fi, delay and outages, disks, the battery and its health, watts of the Mac and its chip, temperatures and the busiest programs, over 2 minutes to 24 hours. You choose what is shown, in which order and how large.
- Alerts on any measurement: above or below, for how long, and what happens then.
- Your own measurements from a command, a JSON file or an address.
- Clean up: caches of programs and browsers, builds, simulators, old logs, installers, and what removed programs left. Only what comes back by itself and is not in use is ticked; each thing says what it means when it is gone. Sizes are the room you would really gain: nothing is counted twice, and what is shared with copies elsewhere is left out. It goes to the trash and can be put back (simulators are deleted at once, and it says so). Never touched: caches of the system, passwords and VPNs, history and logins, Git repositories. By itself only if you switch that on.
- End programs, uninstall programs with what they leave behind, tidy Finder windows and the Dock.
- What Google Cloud costs, from the billing export in BigQuery. Nothing is fetched until you connect it.

## What it connects to

While the delay of the net is on show (overview, menu bar, small window or alerts), it greets `captive.apple.com` now and then to take the time, and sends nothing; every Mac asks that address whether it is online. Take the panel away and it stops. The billing is only asked once you connect it, and an address of your own only once you add it. All else is read on this Mac.

The watts of the chip and the temperatures come from interfaces Apple has not published; a Mac that does not tell them has no such panel.

## Build

With Rust and Xcode:

```bash
bash scripts/bundle_app.sh             # tests, then .build/app/Meownitor.app
bash scripts/bundle_app.sh --install   # and into /Applications
```

The pictures are painted in Rust (`rust/meownitor-scene`), reading the machine is Rust and Swift (`rust/meownitor-core`, `Sources/MeownitorCore`), the window and the menu bar are AppKit (`Sources/Meownitor`).

## What it asks for

Every permission is optional; without it only the part named here is missing.

| Permission | For |
|---|---|
| Accessibility (from macOS 27.3 under System & App Protection Override) | keyboard shortcuts everywhere, the menus of other programs in the floating bar |
| Automation of Finder | the Finder windows |
| Full Disk Access | finding all that a program left behind |
| Notifications | alerts |

Keeping other programs' icons off the menu bar is off by default. It uses an interface Apple has not published, which the betas of macOS 27.4 refuse. The icons come back when Meownitor quits.

## Licence

The code is under the [MIT licence](LICENSE). The two cats and the app icon are not: see [ASSETS-LICENSE.md](ASSETS-LICENSE.md). Names and marks: [TRADEMARKS.md](TRADEMARKS.md). What comes from others: [THIRD_PARTY.md](THIRD_PARTY.md).
