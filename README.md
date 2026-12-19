# Rack Maker for SolidCraft

![Rack Maker overview](images/workshop-card.png)

Parametric **10"** (`254 mm`) and **19"** (`482.6 mm`) EIA-310 homelab rack generator for [SolidCraft](https://solidcraft.io/): blank & vented front panels (with 2-piece split mode for 220 mm print beds), Keystone patch panels, equipment shelf trays, and custom-width device rack ears.

## Install

1. **SolidCraft Workshop:** Open Rack Maker on [SolidCraft Workshop](https://workshop.solidcraft.io) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-rack-maker
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

| Tool | Description |
|---|---|
| `rack-maker.blank-panel` | 10" or 19" (`1U`–`3U`) blank or vertically vented rack panel with rear stiffening ribs and optional 2-half split with joiner flanges. |
| `rack-maker.keystone-panel` | 10" or 19" (`1U`–`2U`) Keystone patch panel with standard `14.7 × 19.3 mm` snap-in apertures. |
| `rack-maker.fan-panel` | 10" or 19" (`1U`–`3U`) cooling fan panel for `40`, `60`, `80`, or `120 mm` fans with optional finger guards and 19" split mode. |
| `rack-maker.cable-comb` | 10" or 19" (`1U`–`2U`) slotted cable management comb with retention fingers. |
| `rack-maker.sbc-mount` | 10" or 19" (`1U`–`2U`) 1–4 bay Raspberry Pi / SBC carrier panel with front port windows and PCB standoffs. |
| `rack-maker.shelf-tray` | 10" or 19" (`1U`–`3U`) rack shelf tray with ventilated floor, side walls, and optional front device cutout window. |
| `rack-maker.rack-ears` | Pair of left and right rack-mount adapter ears for custom-width switches, routers, or mini PCs. |

### Preview (`v0.2.0`)

| Cooling fan panel | Cable management comb | SBC mount panel |
|---|---|---|
| ![Fan panel](images/fan-panel.png) | ![Cable comb](images/cable-comb.png) | ![SBC mount](images/sbc-mount.png) |

## Feedback

Found a bug or missing a rack module? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/rack-maker) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-rack-maker/issues).

## Build & Test

```sh
./build.sh
```

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Rack Maker is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
