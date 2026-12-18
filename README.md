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
| `rack-maker.shelf-tray` | 10" or 19" (`1U`–`3U`) rack shelf tray with ventilated floor, side walls, and optional front device cutout window. |
| `rack-maker.rack-ears` | Pair of left and right rack-mount adapter ears for custom-width switches, routers, or mini PCs. |

## Build & Test

```sh
./build.sh
```

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
