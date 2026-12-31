# Meownitor

[繁體中文](README.zh-Hant.md)

![The notice board of Meownitor with its charts, and the village below (sample data)](docs/meownitor.png)

A system monitor for the Mac, part of the world of [Meowpuut](https://github.com/Krysta1ll/Meowpuut). It lives in the menu bar; its window is a notice board with charts, and below it a village where each house is one job. Needs Apple silicon and macOS 14 or later. The interface is in Traditional Chinese.

- Processor, cores, graphics, memory, network, disks, battery, temperatures and the busiest programs, over 2 minutes to 24 hours. You choose what is shown, in which order and how large.
- Alerts on any measurement: above or below, for how long, and what happens then.
- Your own measurements from a command, a JSON file or an address.
- End programs, throw out caches and build folders, uninstall programs with what they leave behind, tidy Finder windows and the Dock.
- What Google Cloud costs, from the billing export in BigQuery. Nothing is fetched until you connect it.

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
