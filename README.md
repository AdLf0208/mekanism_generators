# Mekanism: Generators — Horizon port

Adds Mekanism's early power generators — Heat, Solar, Wind and Advanced Solar — with real heat, sun and altitude maths and FE output.

## Overview

Mekanism: Generators is part of the Mekanism mod family by Aidan C. Brady and the Mekanism contributors, adding power generation machines to Minecraft.

This repository is a clean-room Horizon port shipped as one flat `.hmod` package (mod API `0.2`). It carries the blocks, items, models, textures, lang, loot and recipes from the MIT-licensed upstream jar together with the Rust behaviour.

## Original mod

| | |
|---|---|
| Upstream mod | Mekanism: Generators 10.7.19.85 (NeoForge 1.21.1) |
| Original authors | Aidan C. Brady, Mekanism contributors |
| Port author | AdLf0208 |
| Upstream repository | https://github.com/mekanism/Mekanism |
| Project page | [Modrinth](https://modrinth.com/mod/mekanism-generators) |
| Port kind | Clean-room Rust rewrite; carried content comes from the MIT-licensed upstream jar. |

## Features

- **Heat Generator** — turns burnable items into lava (80 mB a coal), holds 24,000 mB of lava and a 160,000 FE buffer filled through Carnot conversion (112 FE/t on fuel, 96 FE/t on six lava sides, 39 FE/t in the Nether); emits up to 1,020 FE/t from its `facing` side.
- **Heat Generator capabilities** — exposes block energy (`horizon:energy`) and lava-only fluid (`horizon:fluids`) capabilities, an `active` state, comparator output and a vanilla menu on the fuel slot.
- **Solar Generator** — sun-only power into a 96,000 FE buffer (50 FE/t at peak sun brightness in a peak-multiplier-1 biome, a fifth in rain), emitting from the bottom face.
- **Wind Generator** — altitude power into a 200,000 FE buffer (60 FE/t at minimum height rising to 480 FE/t at the logical ceiling, read four blocks above), emitting from front and bottom.
- **Advanced Solar Generator** — 200,000 FE buffer at 300 FE/t peak, averaged over the nine sky-check cells two blocks above in a 3×3 layer, emitting from front and bottom.
- **Readouts** — `/mekanismgenerators info` prints the generator state to an operator or a player within 8 blocks; `/mekanismgenerators energy` supports the harness.

### Not yet ported

- Other Mekanism generators, reactors and turbine, upstream’s custom GUI screen and the `active` model — see `notes.md` gaps.

## Install

1. Install the [Horizon launcher](https://github.com/horizon-rust/horizon/releases).
2. Download `mekanismgenerators.hmod` from the latest release (or build it below).
3. Add the package to the instance's mods; the launcher checks the manifest pin.

## Compatibility

- Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, Minecraft Java 26.3
- Mod API `0.2`; package kind `native-mod`; side `both`
- Package file `mekanismgenerators.hmod`; pins are owned by `horizon-mod.toml`.

## Build, test and verification

Validation history is recorded per version in `VALIDATION.md`, `notes.md` and (where present) `RECEIPT.md`; the campaign runs slice acceptance in hosted GitHub Actions and the recorded logs remain the source of truth.

For maintainers inspecting a checkout: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, then `cargo horizon-mod build`, `cargo horizon-mod check` and `cargo horizon-mod fits --build <pin>`.

Verification record:
- The ladder, package digest and in-game assertions (including fail-capable counterfactuals where recorded) for each version are in `VALIDATION.md`, `notes.md` and `RECEIPT.md` when present.

## Licensing

**Code licence:** MIT — see [`LICENSE`](LICENSE).

**Assets:** The carried block/item models, textures, lang, loot, recipe and creative tab are the MIT-licensed upstream files; see `LICENSE-NOTICE.md` for the plate-texture provenance.

**Attribution / source:** Mekanism: Generators by Aidan C. Brady and the Mekanism contributors. The upstream and port MIT notices are preserved in `LICENSE`; the Rust is a clean-room rewrite, not a translation of the Java.

**Files:** `LICENSE`, `LICENSE-NOTICE.md`.

## Links and media

- Upstream repository: https://github.com/mekanism/Mekanism
- Official Modrinth page: https://modrinth.com/mod/mekanism-generators

**Media policy:** No upstream screenshots or ARR images are copied into this repository; link the official gallery instead or use generated visuals with a recorded licence basis.

## Project guide

- `notes.md` — slice boundary, deviations, gaps and migration record.
- `FINDINGS.md` — upstream analysis and numbers.
- `VALIDATION.md` — ladder and in-game evidence.
- `RECEIPT.md` — package digest and verification.
