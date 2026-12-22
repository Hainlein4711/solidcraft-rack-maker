# Rack Maker for SolidCraft

![Rack Maker overview](images/workshop-card.png)

Parametric **10"** (`254 mm`) and **19"** (`482.6 mm`) EIA-310 homelab rack generator for [SolidCraft](https://solidcraft.io/): blank & vented front panels (with 2-piece split mode for 220 mm print beds), cooling fan panels, Keystone patch panels, cable management combs, SBC carriers, equipment shelf trays, custom-width device rack ears, and the vertical rack rails themselves.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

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
| `rack-maker.rails` | 10" or 19" (`1U`–`12U`) vertical rack rail with the EIA-310 hole pattern (three holes per U) for `M6`, `M5`, or `10-32` screws, with captive side-insertion hex-nut slots or plain clearance holes, an optional L-angle rear leg, and frame mounting tabs at both ends. |
| `rack-maker.save-defaults` | **Save Defaults** | Stores your preferred rack width (`10in` / `19in`) and panel thickness in SolidCraft user storage. |

### Rack rail options

| Option | Default | Range / values |
|---|---|---|
| Rack width | `10in` | `10in`, `19in` (sets where the holes sit from the rack opening's edge) |
| Rail height | `4` U | `1`–`12` U (`44.45 mm` each; holes at `6.35`, `22.225`, and `38.1 mm` in every U) |
| Rack screw | `M6` | `M6`, `M5`, `10-32` |
| Rack holes | Captive hex-nut slots | Nut slots (open on the inner edge) or plain clearance holes |
| Profile | Flat strip | Flat strip or L-angle with rear leg |
| Front flange width | `24 mm` | `16`–`40 mm` (an L-angle needs room for the screws beside its leg: hole inset + half the nut width + thickness, about `20.6 mm` for `M6` at `8 mm`) |
| Thickness | `8 mm` | `3`–`12 mm` (nut slots need nut height + clearance + `2 × 1.2 mm`, e.g. `7.7 mm` for `M6`) |
| L-angle leg depth | `20 mm` | `10`–`60 mm` |
| Frame mounting tabs at top and bottom | on | Mounting tab length `10`–`40 mm` (default `15 mm`), frame screw hole diameter `3`–`8.5 mm` (default `4.5 mm`; holes go through the flange and, on an L-angle, the leg) |
| Nut slot clearance | `0.3 mm` | `0`–`0.8 mm` |

The EIA-310 pattern is symmetric, so one rail design serves both sides: print it twice and turn one upside down.

## In SolidCraft

![Rack Maker in SolidCraft](images/in-app.png)

### Preview (`v0.3.0`)

| Rack rail with captive M6 nut slots |
|---|
| ![Rack rail](images/rails.png) |

### Preview (`v0.2.0`)

| Cooling fan panel | Cable management comb | SBC mount panel |
|---|---|---|
| ![Fan panel](images/fan-panel.png) | ![Cable comb](images/cable-comb.png) | ![SBC mount](images/sbc-mount.png) |

## Works well with

- **[Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts)** — Verify clearance for Raspberry Pi boards, fans, displays, and power modules.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Design matching DIN-rail or desktop electronics enclosures for your rack gear.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Split wide 19-inch parts with dowel pins and check bed fit before printing.
- **[Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets)** — Add heavy-duty mounting brackets, DIN clips, and desk clamps to your setup.

## Feedback

Found a bug or missing a rack module? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/rack-maker) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-rack-maker/issues). Every comment is read and answered.

## Build & Test

```sh
./build.sh
```

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Rack Maker is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
