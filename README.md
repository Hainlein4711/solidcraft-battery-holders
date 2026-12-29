# Battery Holders for SolidCraft

![Battery Holders overview](images/workshop-card.png)

Parametric 3D-printable battery holders in clean-room Rust/WebAssembly: cylindrical cell cradles (`18650`, `21700`, `AA`, `AAA`, `18350`), slide-lid battery boxes with switch cutouts, coin cell holders (`CR2032`, `CR2025`, `CR2016`, `CR2450`), Li-ion pack spacer frames, and combined cell + `TP4056` USB-C charger bays.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open Battery Holders on [SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/battery-holders) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-battery-holders
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All five tools are in the **Battery Holders** drop-down.

| Tool | In the Battery Holders drop-down | Description |
|---|---|---|
| `cell-holder` | **Cylindrical Cell Holder** | 1–6 cell cradle for `18650`, `21700`, `AA`, `AAA`, or `18350` (with optional `+4 mm` protected-cell length), Keystone 5209 / wire / spring-tab contact slots, floor eject slots, and M3 mounting ears. |
| `slide-lid-box` | **Slide-Lid Battery Box** | Two-piece slide-lid battery box for `AAA`, `AA`, `18650`, `21700`, or `9 V` (`Battery Box` + `Battery Box Lid` on `Z = 0`), internal dividers, SS12D00 slide-switch cutout, and wire exit hole. |
| `coin-cell-holder` | **Coin Cell Holder** | `CR2032`, `CR2025`, `CR2016`, or `CR2450` holder with front thumb push-out slot, top/bottom contact slots, and M2.5 mounting tabs. |
| `pack-spacer` | **Li-Ion Pack Spacer** | Parametric `18650`/`21700` cell spacer grid (`1–8 × 1–6`) with optional `2.2 mm` top channels for nickel-strip busbars. |
| `charger-bay` | **Cell + USB-C Charger Bay** | Unified `18650`/`21700` cell cradle beside a recessed `TP4056 USB-C` or `1S BMS` PCB pocket with USB-C port cutout and M3 mounting ears. |

## Previews

| 18650 2-Cell Holder | AAA 4-Cell Slide-Lid Box | CR2032 Coin Cell Holder |
|---|---|---|
| ![18650 2-cell holder](images/cell-holder.png) | ![AAA 4-cell slide-lid box](images/slide-lid-box.png) | ![CR2032 coin cell holder](images/coin-cell-holder.png) |

| 18650 3×2 Pack Spacer | 18650 + TP4056 USB-C Bay | AA 4-Cell Holder |
|---|---|---|
| ![18650 3x2 pack spacer](images/pack-spacer.png) | ![18650 + TP4056 USB-C charger bay](images/charger-bay.png) | ![AA 4-cell holder](images/cell-holder-aa.png) |

## Works well with

- [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts) — true-size boards, displays, and battery placeholders for enclosure layouts
- [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures) — screw-mount, snap-fit, and DIN-rail electronics enclosures
- [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit) — heat-set inserts, print preflight, and tolerance tests

## Build & Test

```bash
./build.sh
```

## Feedback

Found a bug or missing a cell or charger size? [Open an issue](https://github.com/Hainlein4711/solidcraft-battery-holders/issues) or leave a comment on the Workshop page. Every comment is read and answered.

## Support

If this plugin saves you time, you can support its maintenance via [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
