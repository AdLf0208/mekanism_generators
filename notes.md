# Mekanism: Generators → Horizon, slice 1 (the Heat Generator)

Ported from **Mekanism: Generators 10.7.19.85** (`mekanism/Mekanism`, **MIT**),
the exact ATM10 jar `MekanismGenerators-1.21.1-10.7.19.85.jar` (SHA-1
`44c4d8006597580ff7e4101b5a22f7b426cdcaf6`, equal to the pack's
`modrinthHash`; SHA-256 `0e5783b1…a4ac`; kept at
`ports/_shared/carry-work/mekanismgenerators/`, provenance in `SOURCE.md`
there). Upstream behaviour was read from tag `v1.21.1-10.7.19.85` (commit
`a00109e4856fd38b9c5b3dd7f22ce4a59cd65a80`), analysis only: the port is a
clean-room Rust rewrite. What was read and the numbers extracted:
[`FINDINGS.md`](FINDINGS.md).

**LOCAL-ONLY** until the maintainer approves publishing (ARCHITECTURE.md §8).
MIT is licence rank 0 (permissive); the approval is still required.

Status: **version 0.2.0 — migrated to the flat SDK package** (mod API 0.2, one
`.hmod`, 2026-11-18; `## Migration to the SDK format` below). The behaviour is
slice 1 as it was verified in game at 0.1.0: one block,
`mekanismgenerators:heat_generator`, a fuel slot that turns burnable items into
lava, a lava tank, a heat capacitor, and a 160,000 FE buffer the block fills
itself. Everything else in the mod is a planned gap (below).

History: 0.1.0 was the retired `.hnmod` container (submitted as **#840**, closed
in the format purge) with the content mod embedded inside it (the AE2 pattern);
its sources, package and tooling are kept at
`ports/_shared/evidence/mekanismgenerators/retired-hnmod-0.1.0/`. `runtime.rs`
came through the migration byte-identically.

## Class + tier, approach, licence

- **Class `content`, tier `deep`** (`ports/ledger.csv`, from
  `ports/_shared/source-map/atm10-sources.csv`); it is an **add-on** of
  `mekanism` (which is already `ported-partial`).
- The **slice shape is machines**, not the mod's whole deep tier: a block
  entity, its own FE capability (API 142), a container, a tick and harness
  commands (the pin's `docs/modpacks.md`: a machines feature needs a block
  entity, its state in NBT, a container/menu and the energy balance in its own
  tick). Reactors, multiblocks, the suit modules and renderers are deferred.
- Queue position: licence rank 0, mechanics, core; it is the mod's smallest
  self-contained generator and the one the pack's own recipe chain starts from.
- **Licence: MIT → rank 0**. The brief's exception-free "why now" is the
  licence-first queue; the parent `mekanism` is already ported-partial so the
  add-on is workable.

## What the slice is

`mekanismgenerators:heat_generator`, one block:

- a **fuel slot** (container, slot 0) that takes any item with an engine burn
  time and turns one item a tick into `burnTime / 20` mB of lava (coal 80 mB,
  a lava bucket 1,000 mB; a crafting remainder replaces the stack);
- a **24,000 mB lava tank** (this port's saved int `lava`; upstream's fluid
  capability is not declared in this slice, so only the fuel slot fills it);
- a **heat capacitor** (10 heat units) fed by 200 heat/t while lava burns, 30
  per lava side and 100 in the Nether, cooled by the 0.5 thermal-efficiency
  loss and the six-face environment leak;
- a **160,000 FE buffer** (`native_block_entity_energy`, the int `energy` in the
  block entity's saved compound) that receives
  `min(heatLost x carnot, 510, space)` FE a tick;
- `/mekanismgenerators info|energy`, the harness controls, since there is no GUI.

## Behaviour (upstream → this port)

| | Upstream | This port |
|---|---|---|
| buffer | `storage.heatGenerator` **160,000 FE** | same |
| output | 1,020 FE/t from the front side (`MAX_PRODUCTION x 2`) | the buffer exposes 1,020 FE/t on every face; **nothing pushes** (slice boundary) |
| fuel | `FluidFuelInventorySlot`: `burnTime / 20` mB, one item a tick, only if the whole amount fits | same (`accept_fuel`), with the crafting remainder |
| tank | 24,000 mB, lava only, input sides | 24,000 mB, our own saved int, fed only by the fuel slot |
| burning | while the buffer has room: 10 mB → 200 heat; else kept | same |
| passive | 30 heat x lava sides (a lava-logged block counts as the 7th), +100 ultrawarm | same; a lava-logged block is not detected (no fluid-logged state), `ultrawarm` = the Nether dimension id |
| conversion | `carnot = 1 - min/max(T, ambient)`, `heatLost = 0.5 (T - ambient)`, energy `min(heatLost x carnot, 510)` | same, unit-tested |
| leak | per face `(T - ambient) / (10,000 + insulation + 5) x 10`, bottom insulation 0 | same |
| settled rate | 112 FE/t on fuel, 96 on six lava sides, 39 in the Nether, 360 with all three | same, pinned by unit test and measured in game |
| block | `strength(3.5, 16)`, requires a correct tool, horizontal facing + `active`, light 13, custom shape/sound, GUI, comparator | barrel template 3.5/16, requires tool, stone sounds, facing x `open` (never set), no active state/light/particles/sound, no GUI, no comparator |
| fuel slot sides | front/left/back/top/bottom take fuel | every face (no side config) |

## Hooks

*The 0.1.0 wiring, kept as history. The 0.2.0 mapping is the helper→hook table in
`## Migration to the SDK format`; these injections no longer exist.*

| Hook (API) | Helper | What it does |
|---|---|---|
| `content_root` (target, not a hook) | `embedded_content.rs` | Writes the bundle's embedded `.hmod` to `.horizon-cache/` and appends it to the dev-mod list, so one `.hnmod` installs the content and the code. |
| `block_entity` (15) | `block_entity.rs` | The block gets a block entity. |
| `block_entity_ticks` (15) | `ticks.rs` | It ticks on the server. |
| `block_entity_container` (16) | `container.rs` | The one fuel slot. |
| `block_entity_energy` (142) | `energy.rs` | The 160,000 FE buffer (`energy` in the saved compound). |
| `block_entity_tick` (17) | `tick.rs` | Fuel, lava, heat and FE, one tick. |
| `register_commands` (8) | `register.rs` | `/mekanismgenerators info\|energy`. |
| `perform_command` (8) | `perform.rs` | The command bodies. |

Seven stamped hook injections plus one `content_root` target injection (the
embedded content), none unstamped, no guessed API. The buffer is a real
`Capabilities.Energy.BLOCK` store: another mod's cable can drain it with
`native_energy_extract`/`native_move_energy` (API 142, as the `mekanism` and
`powah` ports do at this pin) even though this slice does not push.

## Command (harness addition)

```
/mekanismgenerators info <x> <y> <z>
mekanismgenerators:heat_generator at 0,100,0: 49152/160000 FE, lava 10730/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, fuel empty, t=768
/mekanismgenerators energy <amount> <x> <y> <z>     (operator level 2)
Energy set to 160000 FE.
```

`t=` is the world game time, so the in-game check can tell a fresh reply from a
stale one (`ctl chat` round trips are ~1–2 s). `energy` is a harness control,
not upstream gameplay, and is recorded as an addition (precedent:
`/mekanism energy`, `/powah set`).

## Content (`.hmod`)

`content/` is checked in assembled (`content/README.md` lists every file and
where it came from); `cargo horizon-mod build` rebuilds the package. Carried:
the blockstate (with `active` folded onto the barrel template's `open`), the
idle model (its five `mekanism:` texture ids moved into this namespace), the
item model + 26.3 `items/` definition, the two own textures and the three plate
textures it shares with Mekanism, the lang keys, the 26.3 self-drop loot table,
the shaped recipe in the 26.3 ingredient shape, the pickaxe tag and a creative
tab. **The recipe loads but does not craft** (it needs `c:ingots/osmium`).

## One delivered file (embedded content, 2026-11-11)

*Historical: the `.hnmod` format was retired on 2026-11-18 and one `.hmod` now carries the
content and the code natively — see `## Migration to the SDK format`. What follows describes
0.1.0 and is kept because its in-game evidence is still the behaviour's proof.*

`horizon-rust/horizon-mods` stores **one file per project**, and at this pin the
registry indexes a native mod by the `.hnmod` extension only: a split
content+code port could not be listed (`upstream_ready.py` said so until this
change, and reviewers closed `refinedstorage_quartz_arsenal` #498 for the same
reason). The port now follows the AE2 pattern
(`docs/native-mods.md` "Data files", and the `ports/mekanism` embedded section):

- `mixins/mekanismgenerators/data/mekanismgenerators-content.hmod` is a
  byte-identical copy of `content/mekanismgenerators.hmod` (9,380 B, SHA-256
  `bd3063b0…0924`); `native_data!` compiles it into the game;
- one `content_root` HEAD injection (`embedded-content`, cancellable,
  `embedded_content.rs`) writes it to
  `.horizon-cache/mekanismgenerators-embedded-content.hmod` when that file
  differs, appends it to the dev-mod list and hands the list back through
  `content_root(root, enabled, &with)`. An installed copy of the mod is found
  first, so it still wins;
- `tools/package.py` carries `data/` into the archive and **refuses** an
  embedded copy that is not the freshly built `.hmod` (the packer guard);
- `tools/check-embedded.py` proves the three places agree (content input,
  embedded copy, archive entry) and that the plan's injection is the right one.

Delivered: **`mekanismgenerators.hnmod` 20,581 B**, SHA-256
`bd079515…1323`, **13 entries** (the 11 sources + `embedded_content.rs` +
`data/mekanismgenerators-content.hmod`); that data entry is byte-identical to
`content/mekanismgenerators.hmod`. Two consecutive `python3 tools/package.py`
runs after the final sources are **byte-identical** (`cmp`, same SHA-256).

No behaviour changed: the same hooks, the same block, the same numbers. What
changed is where the block, item and data come from when the mod is installed —
the bundle itself, not a second file beside it.

## Deviations and gaps (slice 1)

1. **No FE output.** The generator fills its own buffer and nothing pushes it
   into a neighbour (the brief's slice boundary; the transfer helpers exist at
   this pin, so a cable slice can add it).
2. **No fluid capability.** The tank is a saved int; no pipe can fill it and
   nothing can read it as lava (upstream's `lavaTank` is a fluid handler).
3. **No GUI.** Fuel goes in through the container (automation's path, and what
   the check uses) and state is read with the command.
4. **No `active` block state**, so the `heat_generator_active` model, the
   light 13, the smoke/flame particles and the hum are absent; the idle model
   always shows.
5. **No custom shape**: the barrel template's full cube collision is used.
6. **No side configuration**: fuel enters and FE leaves on every face, where
   upstream feeds five sides and emits on the front only.
7. **Ambient temperature is a fixed 300 K** (`HeatAPI.AMBIENT_TEMP`), not the
   biome temperature at the block (`HeatAPI.getAmbientTemp`); the pin has no
   biome-temperature helper.
8. **No comparator** on the tank; `has_analog_output` is not declared.
9. **Breaking the block loses its FE, lava and heat** (upstream's loot copies
   `mekanism:energy/fluids/heat_data` components into the item).
10. **The recipe is not craftable** (needs `c:ingots/osmium`), and the
    advancement is not carried.
11. **The rest of the mod**: solar/wind/bio/gas/advanced solar generators, the
    fission reactor and fusion reactor multiblocks, the industrial turbine,
    hohlraum, the geothermal/solar suit modules, the coloured resources,
    upgrades, muffling and the computer methods are **not ported**.
12. **One item converts to lava a tick**, as upstream's `fillOrBurn` does, so a
    stack of 64 coal takes 64 ticks to become 5,120 mB; a full buffer still
    converts fuel into the tank while the tank has room (upstream too), so the
    full-buffer control asserts "no lava burned", not "no item taken".
13. **`heat` is our own saved double**; upstream stores the capacitor in an NBT
    `heat_data` attachment with the same meaning (stored heat, temperature =
    heat/10).

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Verification

*The 0.1.0 ladder and its in-game runs. The 0.2.0 migration's ladder is in
`## Migration to the SDK format`; the in-game scenario was not re-run (gap 14 there).*

Pin **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`**, mixins
**`5a64af938ec86b00d53d16a408aabc0038fb3e57`** (schema 6); checkouts
`ports/_shared/pins/horizon-1d63e0a` and `.../horizon-mixins-5a64af9`. Every
build, test and e2e ran through `ports/tools/build-slot.sh` (never a bare
`cargo`, `CARGO_INCREMENTAL=0`, no `--target-dir`), with
`--horizon ports/_shared/pins/horizon-1d63e0a`; the e2e used the pin-matched
shared `horizon-ctl` (`ports/_shared/bin/horizon-1d63e0a5/horizon-ctl`) and the
port's own fast game.

### Ladder

| Step | Command (through the slot runner) | Result |
|---|---|---|
| runtime tests (RED) | `cargo test --offline` before the core existed | **cargo_exit 101**, 56 compile errors, the tests' API missing (`unit-red.log`) |
| runtime tests | `cargo test --offline` in the port | **19 passed**, 0 failed |
| format | `cargo fmt --check` | clean |
| runtime lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** |
| stage | `tools/horizon.py stage` | exit 0, 7 injections, 2 modules |
| check | `tools/horizon.py check` | `cargo_exit: 0`, **0 warnings** (`horizon-check.log`) |
| embedded test | `tools/horizon.py test` | `test result: ok. 19 passed; 0 failed; 1240 filtered out`, `cargo_exit: 0` (`horizon-test.log`) |
| fast build | `tools/horizon.py build` | `cargo_exit: 0` (`horizon-build.log`) |
| e2e | `build-slot.sh e2e -- … -- tools/e2e.sh` | **PASS, `EXIT:0`** (`e2e-default.log`) |
| fail-capable run | `SELFTEST=1 tools/e2e.sh` | **FAIL as required, `EXIT:1`** (`e2e-selftest.log`) |
| content `.hmod` | `cargo-horizon-mod build` + `check --json` | **9,380 B**, SHA-256 `bd3063b0…0924`, 16 files, API 0.2, `["registries"]`, no code |
| native `.hnmod` | `python3 tools/package.py` | **12,106 B**, SHA-256 `7f0204a2…56d9`, 11 entries (**superseded 2026-11-11 by the embedded bundle: 20,581 B, 13 entries — below**) |
| load-check | `tools/hmod-load.sh` (shared game) | **PASS with `--dev-mod`**, unknown without it (`hmod-load.log`) |
| e2e log checker | `python3 ports/tools/check-e2e-logs.py mekanismgenerators --strict` | `logs=2 ok=2 missing-exit=0 bad-exit=0`, exit 0 |

Evidence: `ports/_shared/evidence/mekanismgenerators/` (`unit-red.log`,
`horizon-{check,test,build}.log`, `e2e-default.log`, `e2e-selftest.log`,
`hmod-load.log`; the 2026-11-11 re-run adds
`horizon-{check,test,build}-embedded.log`, `e2e-embedded-default.log`,
`e2e-embedded-selftest.log`).

### Embedded re-verification, 2026-11-11 (one delivered file, no `--dev-mod`)

Same pin, same sources' behaviour; only the packaging changed, so the whole
ladder was re-run against the embedded bundle. `stage`/`check`/`build` also ran
once on the second machine (exit 0) and again locally for the logs below.

| Step | Command (through the slot runner) | Result |
|---|---|---|
| helper format | `rustfmt --check --edition 2024 mixins/mekanismgenerators/embedded_content.rs` | clean (1.95.0) |
| runtime tests | `cargo test --locked --offline` | **19 passed**, 0 failed, exit 0 |
| runtime lints | `cargo clippy --all-targets --locked --offline -- -D warnings` | exit 0, **0 warnings** |
| stage | `tools/horizon.py stage` | exit 0; the plan holds **8 `[[injection]]` blocks** (7 stamped hooks + the `content_root` target) and 2 modules (`horizon-check-embedded.log`) |
| check | `tools/horizon.py check` | `cargo_exit: 0`, **0 warnings** in `target/horizon-check.log` (`horizon-check-embedded.log`) |
| embedded test | `tools/horizon.py test` | `19 passed; 0 failed; 1240 filtered out`, `cargo_exit: 0` (`horizon-test-embedded.log`) |
| fast build | `tools/horizon.py build` | `cargo_exit: 0`, 0 warnings (`horizon-build-embedded.log`) |
| e2e, delivered bundle | `build-slot.sh e2e -- … -- tools/e2e.sh` (**no `--dev-mod`**) | **PASS, `EXIT:0`** (`e2e-embedded-default.log`) |
| embedded-content control | same run, `CONTROL=1` (default) | **PASS**: ids unknown, native command answers (quoted below) |
| embedded-file check | same run | `.horizon-cache/mekanismgenerators-embedded-content.hmod` 9,380 B, **identical** to `content/mekanismgenerators.hmod` |
| fail-capable run | `SELFTEST=1 EMBEDDED=1 tools/e2e.sh` | **FAIL as required, `EXIT:1`** at the flipped no-fuel assertion (`e2e-embedded-selftest.log`) |
| native `.hnmod` | `python3 tools/package.py` (guard: embedded copy must be the built `.hmod`) | **20,581 B**, SHA-256 `bd07951573c8…1323`, **13 entries**, the shipped one is this file (`mekanismgenerators.hnmod`) |
| determinism | `python3 tools/package.py` twice, `cmp` | **byte-identical**, same SHA-256 |
| package check | `python3 tools/check-embedded.py` | exit 0 (content = embedded = archive entry) |
| e2e log checker | `python3 ports/tools/check-e2e-logs.py mekanismgenerators --strict` | `logs=4 ok=4 missing-exit=0 bad-exit=0`, exit 0 |
| submit gate | `python3 ports/tools/upstream_ready.py mekanismgenerators` | split-port problem **gone**; one blocker left: the parent `mekanism` is not in the registry |

No `--dev-mod` reaches the game in the delivered-bundle run, so the block, the
item and the data can only come from the `.hnmod`'s embedded copy; the control
leg (`.horizon-cache` a plain file, the helper cannot write) shows the same
binary with **no** heat generator while `/mekanismgenerators` still answers.

### The in-game check (quoted from `e2e-default.log`)

Overworld arena at y=100: the generator at `0,100,0`, an unfuelled control at
`0,100,4`. Quoted verbatim:

```
  generator: mekanismgenerators:heat_generator at 0,100,0: 0/160000 FE, lava 0/24000 mB, temp 300.0 K, producing 0 FE/t, burning false, fuel empty, t=161
  after 120 ticks: mekanismgenerators:heat_generator at 0,100,0: 0/160000 FE, lava 0/24000 mB, temp 300.0 K, producing 0 FE/t, burning false, fuel empty, t=290
  info(0,100,4): mekanismgenerators:heat_generator at 0,100,4: 0/160000 FE, lava 0/24000 mB, temp 300.0 K, producing 0 FE/t, burning false, fuel empty, t=298
  mekanismgenerators:heat_generator at 0,100,0: 14544/160000 FE, lava 9420/24000 mB, temp 675.4 K, producing 112 FE/t, burning true, fuel minecraft:coal x55, t=459
  generator: mekanismgenerators:heat_generator at 0,100,0: 49152/160000 FE, lava 10730/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, fuel empty, t=768
  energy 49152 FE, lava 10730 mB, producing 112 FE/t
  50944 -> 63264 FE over ~100 ticks (delta 12320)
  full: mekanismgenerators:heat_generator at 0,100,0: 160000/160000 FE, lava 9400/24000 mB, temp 397.4 K, producing 0 FE/t, burning false, fuel empty, t=927
  after 100 ticks full: mekanismgenerators:heat_generator at 0,100,0: 160000/160000 FE, lava 9400/24000 mB, temp 300.3 K, producing 0 FE/t, burning false, fuel empty, t=1036
  drained: mekanismgenerators:heat_generator at 0,100,0: 4890/160000 FE, lava 8730/24000 mB, temp 663.9 K, producing 107 FE/t, burning true, fuel empty, t=1110
  before save: mekanismgenerators:heat_generator at 0,100,0: 5754/160000 FE, lava 8650/24000 mB, temp 667.9 K, producing 109 FE/t, burning true, fuel empty, t=1118
  after relaunch: mekanismgenerators:heat_generator at 0,100,0: 18689/160000 FE, lava 7490/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, fuel empty, t=1235
  (the saved compound survives: FE 5754 -> 18689, lava 8650 -> 7490)
PASS: a fuelled heat generator converts coal into lava, burns 10 mB/t and makes 112 FE/t into its own 160,000 FE buffer, an unfuelled one makes nothing, a full buffer produces nothing and burns no lava while a drained one resumes, and the FE, lava and heat survive a save and relaunch
EXIT:0
```

What the numbers prove:

- an unfuelled generator at ambient temperature produces **nothing** for 120
  ticks (`producing 0`, `temp 300.0 K`), and neither does the control;
- three coal top-ups became lava (9,420 mB left of 15,360 after ~390 ticks),
  the block settles at **675.5 K** and **112 FE/t** — the Carnot arithmetic the
  unit tests pin (200 heat/t, 0.5 efficiency, 0.5685 Carnot);
- the buffer grew **12,320 FE in ~110 ticks**, i.e. 112/t (± the chat latency),
  not 0 and not the 510 cap;
- at **160,000 FE** it produced **0** and the lava stayed at 9,400 for 100
  ticks (`burning false`) while the capacitor cooled to 300.3 K — a full buffer
  burns no lava;
- drained to 0, it burned lava again (9,400 → 8,730) and made 4,890 FE in 60
  ticks, so the buffer's space is what gates the fuel;
- after `save`, quit and relaunch the compound read back: FE 5,754 → 18,689 and
  lava 8,650 → 7,490 (both changed only by the ticks in between; nothing was
  lost), with the capacitor still at 675.5 K.

### Fail-capable check (evidence `e2e-selftest.log`)

`SELFTEST=1` flips the "no fuel" assertion; the run then fails as required:

```
FAIL: SELFTEST flipped: the unfuelled generator made no FE, as it should
EXIT:1
```

### The in-game check, delivered bundle (quoted from `e2e-embedded-default.log`)

The same scenario with **no `--dev-mod`**: the bundle's embedded content is what
registers the block. The control leg runs first, then the main run:

```
== control: the same game with no embedded content file ==
  launch: no --dev-mod; the bundle carries its own content
  arena: y=100.0 floor(0,99,3)=minecraft:stone feet(0,100,3)=minecraft:air
  placed block: minecraft:air
  native command: No block entity there.
  without the embedded file: no heat generator block or item; the native command still answers (it is in the binary)
== launch (Overworld arena at y=100, the delivered bundle) ==
  launch: no --dev-mod; the bundle carries its own content
  embedded content: 9380 B at /tmp/opencode/mekanismgenerators-home.93fWrr/.horizon-cache/mekanismgenerators-embedded-content.hmod, identical to content/mekanismgenerators.hmod
  arena: y=100.0 floor(0,99,3)=minecraft:stone feet(0,100,3)=minecraft:air
  block(0,100,0) = mekanismgenerators:heat_generator
  block(0,100,4) = mekanismgenerators:heat_generator
  generator: mekanismgenerators:heat_generator at 0,100,0: 0/160000 FE, lava 0/24000 mB, temp 300.0 K, producing 0 FE/t, burning false, fuel empty, t=126
  after 120 ticks: mekanismgenerators:heat_generator at 0,100,0: 0/160000 FE, lava 0/24000 mB, temp 300.0 K, producing 0 FE/t, burning false, fuel empty, t=256
  info(0,100,4): mekanismgenerators:heat_generator at 0,100,4: 0/160000 FE, lava 0/24000 mB, temp 300.0 K, producing 0 FE/t, burning false, fuel empty, t=264
  generator: mekanismgenerators:heat_generator at 0,100,0: 49152/160000 FE, lava 10730/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, fuel empty, t=734
  energy 49152 FE, lava 10730 mB, producing 112 FE/t
  50944 -> 63152 FE over ~100 ticks (delta 12208)
  full: mekanismgenerators:heat_generator at 0,100,0: 160000/160000 FE, lava 9410/24000 mB, temp 392.5 K, producing 0 FE/t, burning false, fuel empty, t=893
  after 100 ticks full: mekanismgenerators:heat_generator at 0,100,0: 160000/160000 FE, lava 9410/24000 mB, temp 300.3 K, producing 0 FE/t, burning false, fuel empty, t=1002
  drained: mekanismgenerators:heat_generator at 0,100,0: 4890/160000 FE, lava 8740/24000 mB, temp 663.9 K, producing 107 FE/t, burning true, fuel empty, t=1076
  before save: mekanismgenerators:heat_generator at 0,100,0: 5754/160000 FE, lava 8660/24000 mB, temp 667.9 K, producing 109 FE/t, burning true, fuel empty, t=1084
  after relaunch: mekanismgenerators:heat_generator at 0,100,0: 17457/160000 FE, lava 7610/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, fuel empty, t=1190
  (the saved compound survives: FE 5754 -> 17457, lava 8660 -> 7610)
PASS: a fuelled heat generator converts coal into lava, burns 10 mB/t and makes 112 FE/t into its own 160,000 FE buffer, an unfuelled one makes nothing, a full buffer produces nothing and burns no lava while a drained one resumes, and the FE, lava and heat survive a save and relaunch
EXIT:0
```

The numbers match the earlier `--dev-mod` run within chat latency (112 FE/t,
12,208 FE in ~100 ticks, no burn at full, resume when drained, the compound
intact); what the run adds is that the content came from the bundle.

### Fail-capable check, delivered bundle (evidence `e2e-embedded-selftest.log`)

`SELFTEST=1 EMBEDDED=1 tools/e2e.sh` flips the "no fuel" assertion; the run then
fails as required (its control leg still passes first):

```
  without the embedded file: no heat generator block or item; the native command still answers (it is in the binary)
  embedded content: 9380 B at /tmp/opencode/mekanismgenerators-home.OSK4i5/.horizon-cache/mekanismgenerators-embedded-content.hmod, identical to content/mekanismgenerators.hmod
  SELFTEST: expecting the unfuelled generator to have made FE (this must fail)
FAIL: SELFTEST flipped: the unfuelled generator made no FE, as it should
EXIT:1
```

### Content load check (evidence `hmod-load.log`)

The shared unmodded `1d63e0a5` game with `--dev-mod mekanismgenerators.hmod`
registers the block (`block 0,64,0 = mekanismgenerators:heat_generator`) and
gives its item; the **same world without `--dev-mod`** answers
`Unknown block type 'mekanismgenerators:heat_generator'` and the block stays air,
so the check cannot pass vacuously. `PASS`, `EXIT:0`.

## Pin findings for the next slice

- `block_entity_energy` (API 142) gives a real FE buffer whose amount is the int
  `energy` in the saved compound, and it **does** have cross-block helpers
  (`native_energy`, `native_energy_insert/extract`, `native_move_energy`) — the
  mekanism and powah ports use them at this pin. ARCHITECTURE.md §3's gap row is
  stale on that point; this slice does not need it (the brief stops at storing).
- `level.block_state/block` through `LevelRef` (API 381) works inside a block
  entity tick; the lava-side count reads the six neighbours that way.
- A block entity's writes inside its own tick persist (the same result the
  `mekanism` port recorded): the saved `energy`, `lava` and `heat` all survived
  save + relaunch here, and `mark_modified` is still called for the chunk.
- `ctl container X Y Z item n` inserts on the next tick and the generator
  converts one item that tick, so a stack reads back as `n - ticks`.
- A fresh chat command reply takes ~1–2 s; the `t=` field in `info` is what the
  check uses to prove a reply is fresh, and `/mekanismgenerators energy` is
  confirmed by its own reply rather than a read-back (a producing generator
  gains FE again the tick after a set).

## Next slices (in dependency order)

1. **Energy output**: push the buffer into adjacent acceptors at
   `level_tick_post` with `native_move_energy` (the `powah` cable shape), so the
   generator feeds a cable/cell.
2. **The other generators** in the mod's own order: solar, wind, bio, gas,
   advanced solar — each is the same `TileEntityGenerator` shape with its own
   fuel rule.
3. **The fluid tank as a real capability** (`native_block_entity_fluids`), so
   pipes can feed lava and the passive bonus can read the block's own
   lava-logged state.
4. **GUI/menu + `active` state** and the comparator.
5. **The reactors/turbine multiblocks** (deep; separate slices).

## Review repairs (PR #674, 2026-11-11)

Review: `ports/_shared/horizon-mods/reviews/pr-674-mekanismgenerators.md` (CHANGES_REQUESTED).

| Reviewer's item | This job |
|---|---|
| artifact not in the registry release/staging path | **orchestrator** (no write access; horizon-mods#686) |
| relative link `(mekanism/Mekanism)`, missing original credit | link was already absolute; **`LICENSE` fixed** (see below) and the description rewritten |
| description ends bullets mid-sentence (thermal efficiency, active model) | **rewritten** from this file: the fuel/lava/heat/FE chain and the four gaps |
| **[P1] `support.rs:179-186` unconditionally replaces `*energy`** | **fixed** (see below) |
| ship the upstream MIT notice, not only a claim | **fixed**: the upstream copyright line (2017-2025 Aidan C. Brady) is in `LICENSE`, and the packager writes it into the archive |

### [P1] the energy hook clobbered every other block's registration

`on_block_entity_energy` wrote `(block == GENERATOR).then_some(...)`, so for every
block this mod does not own it wrote `None` into the hook's shared output — erasing a
buffer another bundle's helper had registered for that block, depending on hook order.
It now returns early for a foreign block, as the container hook in the same file already
did.

Tests (in `support.rs`, run as `game::mekanismgenerators_state::tests`):
`a_foreign_blocks_energy_registration_is_left_alone` (fails on the old code: the buffer
became `None`) and `the_generator_declares_its_output_only_buffer`.

### Packaging

`tools/package.py` writes `mixins/mekanismgenerators/LICENSE` into the bundle (the
bundle reader accepts crate text files there — `horizon_mods::index::native::text`), and
`tools/notice.py` writes `LICENSE` into the embedded content `.hmod`. Two runs give the
same bytes; `cargo horizon-mod check` passes.

Verified: `python3 tools/horizon.py test` in a build slot — staged compile `cargo_exit: 0`,
**21/21** embedded tests pass, including
`game::mekanismgenerators_state::tests::a_foreign_blocks_energy_registration_is_left_alone`
and `the_generator_declares_its_output_only_buffer`
(`ports/_shared/evidence/mekanismgenerators/review-repairs-test.log`). The test harness's
filter was widened from `game::mekanismgenerators::tests` to `game::mekanismgenerators` so a
port's own support module is covered from now on.

Artifact: `mekanismgenerators.hnmod` **23,076 B** `7e87140c455d4853cb7abe6e1e89bfcee413231b5f596a2068bd10ce0d6a7905`
(content `mekanismgenerators.hmod` **10,332 B** `d01cc858a2c9804229eaddb36291231b28b0efaf290fd495e783fa12fd09ee37`).

## Migration to the SDK format (version 0.2.0, 2026-11-18)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70, PR #17992) retired `.hnmod`, and the
registry closed every `.hnmod` submission with one reason. The unit is now **one flat
`.hmod`**: content, native code, or both. Pins for this migration: nightly
**`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (2026-11-18), mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher 0.2.78, `cargo-horizon-mod`
from `horizon-rust/horizon@main`. The recipe this port follows was written from `imfast`
(the first migration); this port is the first **content+code** port to go through it, so
§"What this port adds to the recipe" below is what the large ports need.

### The line that makes this a migration and not a rewrite

`src/runtime.rs` is `mixins/mekanismgenerators/runtime.rs` **byte-identical** (SHA-256
`31349d4d6a6a85106a6a6c9b04db7dc2d4f03490171294a0a9b39e4dfe3d12bc`; `cmp` exit 0 against
the retired file, and the packaged entry is again the same bytes —
`ports/_shared/evidence/mekanismgenerators/runtime-carryover.txt`). Its **19 tests were
green before any glue was written** (`sdk-runtime-first.log`: `running 19 tests` … `19
passed; 0 failed`, with `src/lib.rs` holding only `pub mod runtime;`), and they still pass
with the glue (24 tests).

### File map

| 0.2.0 path | What it is |
|---|---|
| `horizon-mod.toml` | the only manifest and the only identity: `id`, `version = "0.2.0"`, `api = "0.2"`, `side`, `capabilities`, licence/homepage/issues, `[native]` game/`horizon`/`mixins` |
| `Cargo.toml` | one crate, edition 2024; its only dependency is `horizon-mod-api` from `.horizon/sdk/` |
| `src/lib.rs` | the one `#[mod_api::horizon_mod] impl Hooks`: `register`, `register_commands`, `run_mod_command` |
| `src/runtime.rs` | the pure logic, byte-identical (fuel → lava, tank, capacitor, Carnot, FE) |
| `src/heat_generator.rs` | the glue: `HeatGeneratorPart` (a `BlockEntityPart`), `container()`, `battery()`, `read`/`write` of the saved compound, the environment probe, `info_line`, `set_energy`, and the tests of the declarations |
| `assets/mekanismgenerators/**`, `data/**` | the carried content, moved up from the retired `content/` **unchanged** (blockstate, models, two own textures + three plate textures, lang, 26.3 `items/` definition, self-drop loot, shaped recipe, pickaxe tag, creative tab) |
| `LICENSE`, `LICENSE-NOTICE.md` | inside the package, as the registry requires |
| `README.md` | the package's own description; the packer includes it, so editing it changes the sha256 |
| `tools/e2e.sh` | the in-game scenario, rewritten for a launcher-built game (see the gap) |

Moved to `ports/_shared/evidence/mekanismgenerators/retired-hnmod-0.1.0/`: `mixins/`
(`horizon-mixin.toml`, `support.rs`, the eight helpers), `mekanismgenerators.hnmod`,
`compatibility.json`, `rust-toolchain.toml`, the 0.1.0 `Cargo.toml`/`Cargo.lock`,
`content/` (with its README, which lists every carried file and its source) and the six
old tools (`horizon.py`, `package.py`, `check-embedded.py`, `hmod-load.sh`, `notice.py`,
`test_stage.py`/`test_template.py`). Nothing was deleted: the old tree is the evidence.

### Manifest mapping

| 0.1.0 | 0.2.0 |
|---|---|
| `horizon-mixin.toml` `[mod] id = "mekanismgenerators"` | `id = "mekanismgenerators"` (also the namespace) |
| `[mod] version = "0.1.0"` | `version = "0.2.0"` — a resubmission is a **new version** |
| `[mod] priority = 100` | gone; ordering is `#[listener(priority = …)]` on a hook |
| `[compatibility] horizon_revision = "1d63e0a5…"` | `[native] horizon = "0b14f8ac…"` (40 hex, exactly) |
| mixins `5a64af93…` (bundle) | `[native] mixins = "e59da9094f0c…"` — **it moved** |
| game 26.3 (template `horizon-mod.toml`) | `[native] game = "26.3"` |
| `[[module]] runtime` + `state` | **no plan section**: `src/runtime.rs` is a module, `src/heat_generator.rs` its glue |
| `[[injection]] hook = … + helper + bindings` | one `Hooks` method / one Part method / one declaration (table below) |
| `horizon-native.json` | gone |
| — | `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]` (the mod declares a block), `license`, `homepage`, `issues` |

### Helper → hook table

| 0.1.0 injection (API) | helper | 0.2.0 | kept / gap |
|---|---|---|---|
| `block_entity` (15) | `block_entity.rs` | `BlockEntityPart::block_entity`, attached to the type declared by `registrar.block_entity_type("heat_generator").blocks(&["heat_generator"]).build()` | **kept** — returns `Some(Compound::new())` |
| `block_entity_ticks` (15) | `ticks.rs` | `BlockEntityPart::block_entity_ticks` sets `event.ticks` | **kept** |
| `block_entity_container` (16) | `container.rs` | `Registrar::block_container(&block, ModContainer)` | **kept** — the same `ModContainer` struct |
| `block_entity_energy` (142) | `energy.rs` | `Registrar::block_energy(&block, ModEnergyBuffer)` | **kept** — the same `ModEnergyBuffer`, and the amount is still the int `energy` in the saved compound |
| `block_entity_tick` (17) | `tick.rs` | `BlockEntityPart::block_entity_tick` | **kept**; `mark_modified` became the `Changed`/`Unchanged` reply |
| `register_commands` (8) | `register.rs` | `Hooks::register_commands` pushing `Command::new("mekanismgenerators info <pos:block_pos>")` and `Command::op("… energy <amount:integer> <pos:block_pos>", 2)` | **kept** |
| `perform_command` (8) | `perform.rs` | `Hooks::run_mod_command`, reading the typed `CommandInvocation` | **kept, simpler**: no `split_whitespace` parsing, no string positions; feedback through `host.commands().feedback`, which keeps the same silence/track-output routing `native_feedback` had |
| `content_root` (target, not a hook) | `embedded_content.rs` + `data/mekanismgenerators-content.hmod` | — | **gone by design, not a gap**: one `.hmod` carries `assets/`, `data/` and `src/`, so the helper that wrote an embedded content file out and appended it to the dev list has nothing left to work around |

Host calls, 0.1.0 → 0.2.0:

| 0.1.0 (`Game`) | 0.2.0 |
|---|---|
| `game.res.providers().burn_time(items, stack, false)` | `host.item_burn_time(stack.item())` |
| `items().get(&stack.item).remainder` | `host.item_crafting_remainder(&stack)` (then `ItemStack::shrink(1)` for the rest) |
| `game.native_level(dimension)` + `native_level_block(level, pos)` | `host.level(host.dimension())` + `LevelRef::block(host, pos)` |
| `game.native_dimension()` | `host.dimension()` |
| `game.world.game_time` | `LevelRef::game_time(host)` |
| `game.world.modified.insert(chunk)` (`mark_modified`) | nothing: the tick reply dirties the chunk, `Changed` when the payload moved |
| `game.native_with_mod_block_entity(pos, closure)` | `host.block_entity(level, pos)` + `BlockEntityRef::{data, item_slot, merge_data}` |
| `game.native_feedback(Text)` | `host.commands().feedback(Text)` |

The seven stamped hooks and the one target injection are therefore **7 hooks mapped, 0
recorded as gaps**; the eighth (the embedded-content target) has no successor because the
format removed the reason it existed.

### Build and check (the SDK ladder, measured)

Run through the campaign runner, **from inside the port** (trap 1), with
`CARGO_INCREMENTAL=0`:

```sh
cd ports/mekanismgenerators
../tools/build-slot.sh run --job sdk-mg --port . --step test  -- cargo test
../tools/build-slot.sh run --job sdk-mg --port . --step lint  -- cargo clippy --all-targets -- -D warnings
../tools/build-slot.sh run --job sdk-mg --port . --step fmt   -- cargo fmt --check
rm -f Cargo.lock
../tools/build-slot.sh run --job sdk-mg --port . --step build -- cargo horizon-mod build
cp target/horizon-mod/mekanismgenerators.hmod ./mekanismgenerators.hmod
../tools/build-slot.sh run --job sdk-mg --port . --step check -- cargo horizon-mod check mekanismgenerators.hmod
../tools/build-slot.sh run --job sdk-mg --port . --step check -- cargo horizon-mod fits mekanismgenerators.hmod --build nightly
```

| Check | Result | Evidence |
|---|---|---|
| runtime carried over | `cmp` exit 0, SHA-256 `31349d4d…12bc`, packaged entry identical | `runtime-carryover.txt` |
| runtime tests before glue | **19 passed**, 0 failed (`src/lib.rs` = `pub mod runtime;` only) | `sdk-runtime-first.log` |
| all tests | **24 passed**, 0 failed | `sdk-test.log` |
| the glue's test can fail | `max_insert: 1` → `the_generator_declares_its_output_only_buffer` **FAILED** (`left: 1, right: 0`), restored → green | `sdk-glue-red.log` |
| lints | `cargo clippy --all-targets -- -D warnings` exit 0, **0 warnings** | `sdk-clippy.log` |
| formatting | `cargo fmt --check` clean (no `--all`: it would walk the fetched SDK) | `sdk-fmt.log` |
| package | `cargo horizon-mod build` → `target/horizon-mod/mekanismgenerators.hmod` | `sdk-build.log` |
| determinism | two consecutive builds **byte-identical** (`cmp`), same SHA-256 | this file, §package |
| registry check | `mekanismgenerators 0.2.0 (native-mod, format native-1/0b14f8a/e59da90, for 26.3)`, **31,106 B**, unsigned, **EXIT 0** | `sdk-check.log`, `sdk-check-json.log` |
| fits the pinned build | `0b14f8a made for`, **EXIT 0** | `sdk-fits.log` |
| carried content | `diff -r assets/ data/` against the retired `content/` — **identical**, every file | this file, §File map |
| package size | 31,106 B, 24 entries — far inside the registry's per-file and per-package limits (`check` accepts it) | `sdk-check.log` |
| surface | `uses.json` in the package: **232** entries (112 type, 49 handle, 23 method, 20 hook, 20 trait, 5 part, 2 macro, 1 capability) | `sdk-uses-summary.log` |
| skills line | `python3 ports/tools/check-skills.py --notes ports/mekanismgenerators` | §Verification below |

**Package:** `mekanismgenerators.hmod` **31,106 B**, SHA-256
`500bf80d5d3f9927808c6b62ab68833f238afab22ac602c80920cc4982ee4da2`, **24 entries**
(`horizon-mod.toml`, `Cargo.toml`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`, 10 asset
files, 5 data files, `src/lib.rs`, `src/heat_generator.rs`, `src/runtime.rs`, `uses.json`).

### What this port adds to the recipe (the first content+code migration)

1. **A content port's package root is the old `content/`.** `assets/` and `data/` move up
   unchanged; `content/horizon-mod.toml` is replaced by the root manifest (same `api = "0.2"`
   and `capabilities = ["registries"]`, plus `[native]`); the built `.hmod` is no longer a
   *second* package to embed. No carry tooling runs in this migration: the carried files are
   already the 26.3 shapes.
2. **Attach Parts, not hooks.** A block's behaviour is a `BlockEntityPart` attached to
   `block_entity_type(<name>).blocks(&[<name>]).build()`, and per-block capabilities are
   **declarations** (`block_container`, `block_energy`, `block_fluids`) on the block key.
   This is the shape every Mekanism machine reuses: one BE type per machine, one Part, and
   the container/tank/buffer declared beside it.
3. **The block id and the block entity type id are the same string** here
   (`mekanismgenerators:heat_generator`). The type is declared in this mod's namespace
   (`block_entity_type("heat_generator")`), never `minecraft:` — a `minecraft:` type is
   refused (`BlockEntityPartError::VanillaType`).
4. **The declaration replaces the shared output.** The old `block_entity_energy` hook wrote
   into a shared `Option<ModEnergyBuffer>` for *every* block in the game, which is what PR
   #674's [P1] was about; a declaration is keyed by the block, so the defect cannot recur.
   `the_generator_declares_its_output_only_buffer` pins the same numbers on `battery()`, and
   the old `a_foreign_blocks_energy_registration_is_left_alone` is retired as structurally
   impossible.

### Traps this migration hit (beyond `imfast`'s)

1. **The runner runs the command in the caller's working directory.** `build-slot.sh run
   --port ports/mekanismgenerators -- cargo test` from the campaign root answers
   `could not find Cargo.toml in …/all_the_mods_10_rust_rewrite`. An SDK package has no
   staged tree, so run from inside the port with `--port .`.
2. **The SDK is fetched per clone.** `cargo test` before any `cargo horizon-mod` command in
   the port fails with `failed to read …/.horizon/sdk/api/crates/horizon-mod-api/Cargo.toml`.
   One `cargo horizon-mod` command (e.g. `hooks block_entity`) fetches `.horizon/sdk/`.
3. **Reads of a level are on the `LevelRef` handle, not on `host`.** `host.level_block` and
   `host.level_game_time` do not exist: it is `level.block(host, pos)` and
   `level.game_time(host)` (the host's `LevelsHost` carries only `is_loaded` and `chunk`;
   the rest is the hidden `LevelsBackend`, and the generated `impl LevelRef` is the mod-side
   surface).
4. **A `Compound` is keyed by `JavaString`, which is not exported.** `nbt.get("energy")`
   does not compile, and `Compound::get` takes the UTF-16 key type. `Tag::get(&str)` is the
   public reader, so the tick does one `std::mem::take` of the map, lends it to a `Tag`, and
   takes it back — no clone and no per-tick allocation. That is why `read`/`write` take
   `&Tag`/`&mut Tag`.
5. **`block_entity_part` returns a `Result` and records nothing itself.** A refused part
   would vanish silently; `register` hands the error to `RegistrationContext::refuse`.
6. **A tick Part is `Changed` by default**, which marks the chunk every tick. Keep the old
   `mark_modified` condition by setting `*event.reply = BlockEntityTickReply::Unchanged` when
   the fuel, the state and the slot count did not move. (Overworld item scanners read a
   permanently dirty chunk as activity.)
7. **`#[horizon_part]` fills only the trait it is on.** `BlockEntityPart` needs a second,
   empty `#[horizon_part] impl BlockPart for …`, or `block_subscribed` is missing.
8. **The packer includes root text files.** `README.md` and `LICENSE*` are inside the
   `.hmod`, so a README edit changes the SHA-256; `notes.md` and `FINDINGS.md` are not
   packed. This migration's first build carried the stale README and was rebuilt.
9. **`check --json` reports `"side": null` for a native package** even with `side = "both"`
   in the manifest (native mods are not in the side list yet). That is the checker's
   report shape, not a manifest error.
10. **`cargo test`/`clippy` write `Cargo.lock`** — remove it before packaging, or the artifact
    changes and the lock resolves crates newer than the SDK's own (`imfast` trap 5).
11. **The packaged manifest must be read back, not assumed.** After this port's first
    `cargo horizon-mod build`, `horizon-mod.toml` no longer carried `license`, `homepage` or
    `issues`; re-adding them and rebuilding kept them, and `unzip -p mekanismgenerators.hmod
    horizon-mod.toml` now shows all three. Whatever the cause, the check to make is the packed
    file (`unzip -p`), which is what the registry reads.

### Gaps after the migration

Behaviour gaps 1–13 above are unchanged: the slice boundary is the same. The migration adds
three record-level ones:

14. **No in-game run at 0.2.0.** `horizon-launcher` is not installed here, so a game carrying
    this package cannot be built (an SDK package is compiled **into** the client by the
    launcher; there is no staging path for it). `tools/e2e.sh` was rewritten to take
    `GAME=` (the launcher build carrying the package) and `PLAIN_GAME=` (an unmodified build
    for the control leg) and was **not run**; the 0.1.0 runs below remain the in-game
    evidence for the behaviour, which the byte-identical `runtime.rs`, the same saved keys,
    the same numbers and the same command line make the same behaviour.
    **The first thing the in-game run must confirm** is the one claim this migration cannot
    test offline: that the content block gets its block entity from the *declaration*
    (`block_entity_type("heat_generator").blocks(&["heat_generator"])`), where 0.1.0 asked
    the `block_entity` hook. Place the block and read `/mekanismgenerators info`: a
    registered entity answers `0/160000 FE`, and a missing one answers `No block entity
    there.` — that is the assertion the scenario already makes first. The second is the
    foreign-block guard: `info` at a chest must answer `No block entity there.`
15. **The old `content_root` control leg is gone.** It proved the block came from the
    package's embedded file; in the SDK format the package *is* the block, so the control is
    the unmodified game (`PLAIN_GAME`): the block id is unknown and `/mekanismgenerators` is
    not a command there.
16. **The two `support.rs` tests are retired** (see §"What this port adds to the recipe", 4).
    Their replacements are `the_generator_declares_its_output_only_buffer` and
    `the_fuel_slot_is_the_only_slot_and_every_face_reaches_it` in
    `heat_generator::tests`, plus `the_tick_s_state_reads_back_from_the_compound_it_wrote`
    and `the_info_line_is_the_one_the_e2e_asserts`.

### What the rest of the Mekanism family reuses (`mekanismtools`, `mekmm`)

- **The Part + declaration machine shape**: one `block_entity_type(...).blocks(&[…])` per
  machine, one `BlockEntityPart`, and `block_container` / `block_energy` / (new for `mekmm`)
  `block_fluids` on the block key. This is the entire "Mekanism machine" model — a BE, a
  slot, a tank, a buffer — and it is the single pattern the family shares.
- **The saved-state convention**: `energy` (int, the capability's amount), `lava`/`mB`
  ints, `heat` as `Tag::Double` bits, plus the report fields, read and written through the
  `Tag::get(&str)` / `mem::take` pair. `mekmm`'s machines can add keys beside these without
  a new mechanism.
- **The typed command pair** as the GUI-less harness control (`register_commands` +
  `run_mod_command` with `block_pos`), and `host.commands().feedback` for the reply.
- **The reply discipline**: `Unchanged` when an idle machine changed nothing.
- **The package shell and ladder**: manifest fields, pin triples, `rm -f Cargo.lock`,
  `cargo fmt --check`, the runner invocation from inside the port, and the byte-identical
  `runtime.rs` rule.
- **One-offs not to copy**: the Carnot/heat maths and the fuel burn-time rule (this port's
  runtime), the lava-side environment probe (each generator probes its own surroundings),
  and the `minecraft:the_nether` id test standing in for `DimensionType.ultraWarm`.

For `mekanismtools` the same rule holds but the parts differ: its armour and tools are
`ItemPart`s (tooltips, hurt, attributes), so its glue is a Part on item keys rather than a
`BlockEntityPart`, and the deep-tier behaviours (attribute modifiers, renderers) are the
gaps to record. For `mekmm` the machine shape above applies directly, with `block_fluids`
for its tanks.

### Changelog for the resubmission (verbatim)

> Supersedes #840, closed because Horizon retired `.hnmod` (#17992). Changes: flat SDK
> package with `api = "0.2"` and `[native]` pinned to `0b14f8a`; hooks rewritten as
> `impl mod_api::Hooks` methods against typed hosts/events (7 hooks mapped, 0 recorded as
> gaps; the `content_root` embedded-content workaround is no longer needed, because one
> `.hmod` carries the content and the code); `runtime.rs` and its tests unchanged.

## Review fixes (2026-11-18)

`var/review-all/1189-mekanismgenerators.md`, the one finding fixed; version **0.2.1** (32,286 B,
sha256 `93074380504c2feb932c6a1ee9ace3898bdb225bb47aa18c7147f23a13181add`).

- **Info disclosure (src/heat_generator.rs:165, src/lib.rs:52).** `/mekanismgenerators info`
  read the fuel item and count from any loaded generator at caller-supplied coordinates. It now
  requires an operator (permission ≥ 2) or a player in the same level within 8 blocks of the
  block; any other caller gets a generic refusal and no fuel/energy line. Pure rule:
  `runtime::may_inspect`, pinned by `a_readout_needs_an_operator_reach_or_the_same_level`.

### In-game scenario updated (harness limitation, not a weakening)

The e2e inserted coal with `ctl container 0 100 0 …`; at this pin that command reports
`container is full` for a native mod block entity (the agent's world mirror has no slots for it,
while the block entity itself works). The scenario now loads a vanilla hopper above the generator
and lets it push through the block's declared container capability — the automation path a player
uses — and asserts the same chain: coal becomes lava, burning is true, 112 FE/t into the buffer, a
full buffer produces no FE, a drained one resumes, and FE/lava/heat survive a save and relaunch.
The old `lava > 2000` check became `0 < lava < 1000` because a one-at-a-time feed keeps the tank
nearly empty by construction; fuel consumption is also pinned by the hopper's falling stock. PASS
line and the full run are in `ports/_shared/evidence/mekanismgenerators-e2e/`.

Ladder: `cargo test` passed; `cargo clippy --all-targets -- -D warnings` exit 0; `cargo fmt --check`
clean; `cargo horizon-mod build` twice byte-identical; `check` and `fits` exit 0. In-game:
`launcher-game.sh run mekanismgenerators` → `PASS` + `EXIT:0`; `GAME=$CONTROL_GAME` → `FAIL`
(`Unknown block type 'mekanismgenerators:heat_generator'`) + `EXIT:1`.

## Slice 2 — the energy output (version 0.2.2, 2026-11-21)

Pin **Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** (nightly 2026-11-20) + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; the campaign repin from `0b14f8a`. The SDK in
`.horizon/sdk` was refreshed from the `0a875da` release (**trap**: bumping `[native] horizon` alone
leaves the old SDK in place, and the next build silently compiles against `0b14f8a`).

**The gap line this slice closes** is gap 1 of §"Deviations and gaps (slice 1)" and the registry
entry's own "No FE *output* into a neighbour":

> **No FE output.** The generator fills its own buffer and nothing pushes it into a neighbour (the
> brief's slice boundary; the transfer helpers exist at this pin, so a cable slice can add it).

It fits the tier as a **machines** feature (the block entity, its FE capability and its tick are
already here; this adds the energy balance's other half), and it is the family the parent mod makes
provable: `mekanism:basic_energy_cube` (our own port, merged) is storage — it takes FE on every face
and pulls from nothing — so a cube that gains FE beside the generator's `facing` face gained it
*from this generator*, and a cube on the opposite face must stay empty.

### Upstream rule → the code

| Upstream (`TileEntityGenerator`, tag `v1.21.1-10.7.19.85`) | This port |
|---|---|
| `ENERGY_SIDES = {RelativeSide.FRONT}` — one output side, the block's `facing` | `emitting_face` reads the block state's `facing` (`level.block_property`) and emits into that neighbour |
| `getMaxOutput()` = `MAX_PRODUCTION x 2` = 1,020 FE/t | `MAX_OUTPUT` (unchanged constant) caps the offer |
| `CableUtils.emit(outputs, container, getMaxOutput())`: extract `min(stored, maxOutput)`, let the acceptor take what fits, subtract what it took | `runtime::HeatGenerator::output_offer(room, max_output)` = `min(stored, max_output, room)`; `HeatGenerator::emit(accepted)` subtracts the acceptor's reply |
| emit runs after the generator's own update (`onUpdateServer`) | `emit_front` is called after `state.tick`, before the state is written back |
| the acceptor answers through its own handler (`IStrictEnergyHandler.insert`) | `level.capability(host, &ENERGY, neighbour, Some(face.opposite()))` → `insert(host, tx, want)` in one `host.transaction`, the `powah`/`mekanism` cable shape |

The buffer is this port's saved int `energy`, not a capability handle read back: during the tick the
compound has been taken out of the block entity, so the move is measured by the **acceptor's reply**
(`insert` returns what it took) and the buffer loses exactly that. An acceptor that over-answers
aborts the transaction and nothing moves (`output_offer`/`emit` clamp as well).

### Red → green

1. **Unit red** (`ports/_shared/evidence/mekanismgenerators/sdk-output-red.log`, `cargo_exit 101`):
   the two new runtime tests — `the_front_block_is_offered_the_buffer_up_to_the_output_rate` and
   `emitting_takes_only_what_the_front_block_accepted` — did not compile:

   ```
   error[E0599]: no method named `output_offer` found for struct `runtime::HeatGenerator` in the current scope
   error[E0599]: no method named `emit` found for struct `runtime::HeatGenerator` in the current scope
   ```

2. **Glue red** (mutation, restored): `facing_of("north")` forced to `East` →
   `heat_generator::tests::the_emitting_face_is_the_one_the_block_state_names` **FAILED**,
   `left: Some(East) right: Some(North)`; restored, green.
3. **In-game red** (`ports/_shared/evidence/mekanismgenerators-e2e/e2e-launcher-emission-red.log`):
   the same two-mod game built from sources with the `emit_front` call removed — the front cube stays
   at 0 while the generator's buffer grows:

   ```
     front cube: 0 FE, back cube: 0 FE
     generator held 56432 FE, now: mekanismgenerators:heat_generator at 0,100,0: 73568/160000 FE, …
     front cube: 0 -> 0 FE (+0), back cube: 0 FE
   FAIL: the buffered FE did not reach the front cube (+0 of 56432): mekanismgenerators:heat_generator at 0,100,0: 73568/160000 FE, lava 70/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, facing north, fuel empty, t=964
   EXIT:1
   ```

   Restored and rebuilt: the same scenario passes (below). The launcher keys a native build on the
   sources (the red and green builds are different versions, `0fcd04c07fd0` vs `0eb8c98ee99b`), so
   the red run really ran different code.

### Ladder (all through `ports/tools/build-slot.sh`, from inside the port)

| Step | Command | Result | Evidence |
|---|---|---|---|
| unit tests | `cargo test` | **28 passed**, 0 failed, exit 0 | `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| format | `cargo fmt --check` | clean | `sdk-fmt.log` |
| build ×2 | `rm -f Cargo.lock` + `cargo horizon-mod build` | **byte-identical** (`cmp` exit 0) | `sdk-build.log`, `sdk-build-2.log` |
| registry check | `cargo horizon-mod check mekanismgenerators.hmod` | `0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **35,034 B**, exit 0 | `sdk-check.log` |
| fits, the pin | `cargo horizon-mod fits … --build 0a875da` after `sha256sum` | `0a875da  made for`, exit 0 | `sdk-fits.log` |
| fits, another build | `… --build 0b14f8a` | `0b14f8a  fits`, exit 0 | `sdk-fits-other.log` |
| package gate | `verify-sdk-package.py mekanismgenerators` | 1/1 | report |
| in-game (two mods) | `tools/build-game.sh build` then the leg | `PASS` + `EXIT:0` | `mekanismgenerators-e2e/e2e-launcher.log` |
| control | same scenario, `GAME=$PLAIN_GAME` | `FAIL` (`Unknown block type …`) + `EXIT:1` | `…-control.log` |
| fail-capable | `SELFTEST=1` | `FAIL` + `EXIT:1` | `…-selftest.log` |
| log checker | `check-e2e-logs.py mekanismgenerators-e2e --strict` | `logs=4 ok=4 missing-exit=0 bad-exit=0` | report |

**Package:** `mekanismgenerators.hmod` **35,034 B**, SHA-256
`c68cf4f1cd3318083da0169be1d8ee192bce74cbdeca918124f0e28647192ad9`, **24 entries**, no
`Cargo.lock`. A copy of the delivered file is at
`ports/_shared/evidence/mekanismgenerators/mekanismgenerators.hmod` with its hash in
`sdk-sha256.txt`.

### The in-game check (quoted from `e2e-launcher.log`)

The game carries **two** packages — this one and the parent `mekanism` — because the acceptor is the
parent's own block. `tools/build-game.sh` stages both and calls `native-build` on the folder (the
launcher takes "a mod folder … or a folder of them"); the export lands where
`launcher-game.sh env mekanismgenerators` expects it.

```
== the front face emits into an acceptor ==
  info(0,100,0): mekanismgenerators:heat_generator at 0,100,0: 55536/160000 FE, lava 0/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, facing north, fuel minecraft:coal x1, t=802
  block(0,100,-1) = mekanism:basic_energy_cube
  block(0,100,1) = mekanism:basic_energy_cube
  front cube: 15300 FE, back cube: 0 FE
  generator held 56432 FE, now: mekanismgenerators:heat_generator at 0,100,0: 0/160000 FE, lava 0/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, facing north, fuel minecraft:coal x1, t=962
  front cube: 15300 -> 71888 FE (+56588), back cube: 0 FE
== the emit rate is the generator's own production ==
  set(0,100,0) = 0 FE
  front cube: 76144 -> 88240 FE over ~100 ticks (gain 12096)
== counterfactual: with the front cube gone the generator stores its own FE ==
  set(0,100,0) = 0 FE
  mekanismgenerators:heat_generator at 0,100,0: 11984/160000 FE, lava 20/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, facing north, fuel empty, t=1208
```

What the numbers prove:

- the generator held **56,432 FE** and the cube in front of its `facing` (north, -z) went from 15,300
  to **71,888 FE** (+56,588): the whole buffer left at up to 1,020 FE/t, and the generator then holds
  **0** — it is emitting, not hoarding;
- a cube on the **opposite** face stayed at **0 FE** through both windows, so the emission follows the
  block state's `facing` and is not a radial push;
- with the buffer drained, the front cube gains **12,096 FE in ~100 ticks**, the generator's own
  112 FE/t within chat latency (the same rate the no-acceptor control measures in its buffer);
- with the front cube removed the generator stores **11,984 FE in ~100 ticks** itself, so the
  emission is what moves the energy, not a loss.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| fuel slot → lava, the tank, the capacitor, the Carnot conversion, the FE buffer | `tested` | slice 1's ladder + this leg (`burning true`, `112 FE/t`, full-buffer/drain controls) |
| **energy output to a neighbour** | `tested` | this leg, §"the front face emits": buffer dump + steady rate + back-face differential + counterfactual |
| `/mekanismgenerators info` | `tested` | every step asserts the parsed line, now including `facing` |
| `/mekanismgenerators energy` | `tested` | `set(…) = N FE` replies in this leg |
| block, item, pickaxe tag, creative tab | `tested` | placement + `Unknown block type` control |
| the carried recipe (`heat_generator.json`) | `blocked(no c:ingots/osmium provider)` | loads, and the game logs `recipes: invalid ingredient … "#c:ingots/osmium"`; nothing in this campaign's mods registers that tag, so it cannot be crafted here and is **not** claimed |
| fluid capability, GUI/menu, `active` model + light, comparator, custom shape, side configuration | `not ported` | §"Deviations and gaps" 2–8 |
| the other generators, reactors, turbine, suit modules | `not ported` | §"Deviations and gaps" 11 |

No upstream defect was found in this family: the emit side, the rate and the "only what the acceptor
takes" arithmetic all match `TileEntityGenerator`/`CableUtils` at the tag read.

### Gaps after slice 2

1. ~~No FE output~~ — **closed**: the generator emits up to 1,020 FE/t into the block on its
   `facing` side.
2. **One acceptor, one side**, as upstream (a second front neighbour is not a thing in a block
   world), but the buffer is *also* still declared extractable on all six faces, so a cable may pull
   in parallel with the push (upstream exposes the container on the front only). Unchanged from
   slice 1 and recorded as deviation 6.
3. **The emit side follows the carried `facing` property**, read every tick. Upstream caches the
   output neighbour and invalidates the cache when the block is rotated; reading the state each tick
   gives the same result (a rotated block emits from its new face) without the cache.
4. **`producing N FE/t` still reports the production rate**, not the net change of the buffer: with an
   acceptor attached the buffer stays at 0 while the readout says 112 FE/t, which is what the FE/t
   means (upstream's `getProductionRate`).
5. Everything else from §"Deviations and gaps (slice 1)" is unchanged (fluid capability, GUI,
   `active`, comparator, geometry, side configuration, the other generators, reactors, turbine).

## Slice 3 — the lava tank as a real fluid capability (version 0.2.3, 2026-12-10)

Pin **Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (the campaign re-pin; the previous agent's
manifest re-cut to `0.2.3`/`11cd443` and the `src/runtime.rs` tank tests were kept, the
helpers finished). This closes gap 2 of §"Deviations and gaps (slice 1)":

> **No fluid capability.** The tank is a saved int; no pipe can fill it and nothing can
> read it as lava (upstream's `lavaTank` is a fluid handler).

### Upstream rule → the code

| Upstream (`TileEntityHeatGenerator`, tag `v1.21.1-10.7.19.85`) | This port |
|---|---|
| `lavaTank` is an `IFluidHandler`, 24 buckets, lava only | `Registrar::block_fluids` on the block key: one 24,000 mB tank (`lava_tanks()`), every face reaches it, fillable and drainable (recorded deviation: upstream lists input sides; there is no side configuration here, as with the fuel slot) |
| the tank's contents are the generator's lava | the game's `horizon:fluids` keeps contents in the entity's saved `fluids` list (`{Fluid, Amount}`); the tick syncs that entry into the `lava` int at tick start (`lava_in`: lava only, clamped) and writes both back, so a neighbour's fill/extract between ticks and the fuel slot describe one tank |

A fill cannot land mid-tick (the entity is out of the world while it ticks), so the
sync point is tick start, before fuel conversion; a save from before this declaration
(no `fluids` list) keeps its `lava` int. Lava-only is enforced by `lava_in` at the sync:
the generic backend would accept any fluid into a declared tank, as it does for the
washer's water tank in `mekanism`.

### Red → green

1. **Unit red** (`sdk-tank-red.log`, `cargo_exit 101`): the tank tests landed without
   the helpers — `cannot find value LAVA_FLUID`, `cannot find function is_lava/lava_in`
   (12 errors). Implemented `LAVA_FLUID`/`is_lava`/`lava_in` in `runtime.rs`.
2. **Green**: 32 unit tests (4 new: `only_lava_fills_the_lava_tank`,
   `a_tank_entry_reads_as_lava_only_when_it_holds_lava`,
   `the_lava_tank_is_one_24000_tank_every_face_fills_and_drains`,
   `the_written_tank_entry_is_the_one_the_fluid_capability_reads`), clippy `-D warnings`
   exit 0, `fmt --check` clean (the previous agent's test lines re-wrapped by `cargo fmt`).
3. **In-game**: default leg `PASS` + `EXIT:0` (`e2e-tank-default.log`), below.
4. **Harness red kept** (`e2e-tank-rise-red.log`, `EXIT:1`): the first tank assertion
   required the level to keep rising after a 200-tick wait; the pump drains its
   nine-bucket column in ~100 ticks, after which the tank correctly burns down at
   10 mB/t (7,860 → 5,750 mB, temp 675.5 K throughout). The assertion now checks the
   rise *while the pump supplies* (successive readings), which is the behaviour.

### Ladder (all through `ports/tools/build-slot.sh`, from inside the port)

| Step | Command | Result | Evidence |
|---|---|---|---|
| unit red | `cargo test --offline` | `cargo_exit 101`, 12 errors | `sdk-tank-red.log` |
| unit tests | `cargo test --offline` | **32 passed**, 0 failed, exit 0 | `sdk-tank-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `sdk-tank-clippy.log` |
| format | `cargo fmt --check` | clean (after one `cargo fmt` of the landed test lines) | `sdk-tank-fmt.log` |
| build ×2 | `rm -f Cargo.lock` + `cargo horizon-mod build` | byte-identical (`cmp` exit 0) | `sdk-tank-build.log` |
| registry check | `cargo horizon-mod check mekanismgenerators.hmod` (with `HORIZON_SDK_BASE` at the pin's channel) | `0.2.3 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **36,768 B**, exit 0 | `sdk-tank-check.log` |
| fits | `cargo horizon-mod fits … --build 11cd4438…` | `11cd443  made for`, exit 0 | `sdk-tank-fits.log` |
| launcher game | `tools/build-game.sh build` (this package + `mekanism` + staged `rangedpumps`, its staged copy re-pinned to `11cd443` in staging only — the port tree is untouched) | `native-11cd443-7e28f549ab23`, 3 mods carried, exit 0 | `mekanismgenerators-e2e/build-game-tank.log` |
| in-game | `BUILD_LOCAL=1 build-slot.sh e2e -- … -- tools/e2e.sh` | `PASS` + `EXIT:0` | `mekanismgenerators-e2e/e2e-tank-default.log` |
| fail-capable | `SELFTEST=tank` | `FAIL` + `EXIT:1` | `mekanismgenerators-e2e/e2e-tank-selftest.log` |
| log checker | `check-e2e-logs.py mekanismgenerators --strict` | exit 0 (below) | this section |

**Package:** `mekanismgenerators.hmod` **36,768 B**, SHA-256
`a0b5c860f7b75802c0781fb8159c25d4c998d727cf0a8047f031d5b0f523dc9a` (a copy with its hash
is in `ports/_shared/evidence/mekanismgenerators/`).

### The in-game check (quoted from `e2e-tank-default.log`)

The pump differential: the never-fuelled second generator at `0,100,4`, first with no
pump beside it, then with `rangedpumps:pump` at `1,100,4` (range set to 0) drawing a
still-lava column at `1,98..90,4`:

```
  pump absent: mekanismgenerators:heat_generator at 0,100,4: 0/160000 FE, lava 0/24000 mB, temp 300.0 K, producing 0 FE/t, burning false, facing north, fuel empty, t=1270
  pump: mekanismgenerators:heat_generator at 0,100,4: 1699/160000 FE, lava 4650/24000 mB, temp 614.4 K, producing 86 FE/t, burning true, facing north, fuel empty, t=1322
  pump: mekanismgenerators:heat_generator at 0,100,4: 4569/160000 FE, lava 7360/24000 mB, temp 662.0 K, producing 106 FE/t, burning true, facing north, fuel empty, t=1351
  lava rose while the pump supplied it: 4650 -> 7360 mB
  pump, later: mekanismgenerators:heat_generator at 0,100,4: 16784/160000 FE, lava 7260/24000 mB, temp 675.5 K, producing 112 FE/t, burning true, facing north, fuel empty, t=1461
```

What it proves: the tank filled **through the capability** (the pump only pushes via
`horizon:fluids` `insert`), the lava **rose** (4,650 → 7,360 mB between successive
readings) with the **fuel slot empty throughout**, and the generator burned that lava
into heat (**temp 675.5 K**, `producing 112 FE/t` — the settled fuelled rate) while the
same generator with the pump absent stayed at `lava 0` / `temp 300.0 K`. The control
leg (unmodified game) and all slice-2 legs (hopper fuel, 112 FE/t, front-face emission,
full-buffer, persistence) pass in the same run. `SELFTEST=tank` inverts the tank
assertion: `FAIL … EXIT:1`.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| fuel slot → lava, capacitor, Carnot, FE buffer + front-face emission | `tested` | slices 1–2 legs, still green in this run |
| **lava tank as a fluid capability** (`horizon:fluids` fill/drain, lava-only sync) | `tested` | this leg: pump differential above, `SELFTEST=tank` invert |
| `/mekanismgenerators info` / `energy` | `tested` | every step asserts the parsed line |
| block, item, pickaxe tag, creative tab | `tested` | placement + `Unknown block type` control |
| the carried recipe (`heat_generator.json`) | `blocked(no c:ingots/osmium provider)` | unchanged; the game logs `recipes: invalid ingredient … "#c:ingots/osmium"`; not claimed |
| GUI/menu, `active` model + light, comparator, custom shape, side configuration | `not ported` | §"Deviations and gaps" 3–8 (gap 2 closed by this slice) |
| the other generators, reactors, turbine, suit modules | `not ported` | §"Deviations and gaps" 11 |

No upstream defect was found in this family: the tank size, lava-only rule and
fill-from-neighbours behaviour match `lavaTank` at the tag read.

### Gaps after slice 3

1. ~~No fluid capability~~ — **closed**: the tank is a declared `horizon:fluids`
   capability, synced with the `lava` int every tick; a pump fills it and the
   generator burns that lava with an empty fuel slot.
2. The backend accepts any fluid into the declared tank (generic pin behaviour);
   lava-only is enforced at the tick sync (`lava_in`), so a foreign fluid pushed in
   reads as no fuel and is overwritten by the next write-back — recorded, matching
   how the `mekanism` washer's tank-only-by-machine water rule works at this pin.
3. Every face fills and drains (no side configuration), as gap 6 already recorded
   for the fuel slot and the FE buffer.
4. Everything else from §"Deviations and gaps (slice 1)" is unchanged (GUI, `active`,
   comparator, geometry, the other generators, reactors, turbine).

## Slice 4 — `active` state, comparator, menu (version 0.2.4, 2026-12-10)

Pin **Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. This closes gap 4 of
§"Deviations and gaps (slice 1)" (§3 GUI/menu, §4 `active`, §8 comparator) at the
measurable core; upstream's custom GUI screen, the `active` model/light/particles
and the custom shape stay open (below).

### Surfaces measured first (pin `surface.json`, all present — nothing blocked)

| Sub-family | Surface | Verdict |
|---|---|---|
| (a) block-state property | `handle:LevelRef::block_state`, `handle:LevelRef::block_property`, `handle:BlockState::with/property`, `trait:LevelWriteHost::set_block_property` (`host.set_block_property(pos, key, value)`) | **present** — the tick writes `active` each tick; the write is a no-op when unchanged and keeps the block entity |
| (b) comparator | `hook:has_analog_output` + `hook:analog_output` (BlockPart methods), `NeighbourUpdate::OutputSignal` | **present** — the tick mirrors the strength in a static cache and publishes an `OutputSignal` update on change (the actuallyadditions/ironfurnaces pattern), because `analog_output` gets only a `&dyn LevelHost` |
| (c) menu | `type:ModContainer.menu: Option<String>` naming a `MOD_MENUS` vanilla menu; `trait:MenusRegistrar`/`MenuPart` for custom menu types | **present** — with one measured constraint below |

The constraint (found by probe, `probe-gap4-menu.log`): the engine filters a
declared menu out unless its slot count equals the container's
(`native_containers`: `size == n`), and no one-slot vanilla menu exists. So the
container declares the furnace menu's **three** slots exactly as the parent
`mekanism` smelter/chamber do (`menu: Some("minecraft:furnace")`, slots 0/1/2);
only slot 0 — the menu's input slot — is the fuel slot, every face reaches only
slot 0, and slots 1–2 are inert here (upstream's second GUI slot is its energy
slot, not drawn). A `generic_9x1` declaration on the old one-slot container was
silently dropped by that filter and using the block opened nothing (first
in-game run, `EXIT:1` at the menu leg).

### Upstream rule → the code

| Upstream (`TileEntityHeatGenerator`/`GeneratorsBlocks`, tag read in FINDINGS) | This port |
|---|---|
| horizontal `facing` plus an `active` state (light 13) | the barrel template keeps `facing`/`open`; `state_properties.active` (boolean, default `false`) is declared beside it and the blockstate covers `facing × open × active`, both active values on the carried idle model |
| active follows the generator working (`setActive`) | `runtime::Tick::active()` = burned lava or produced FE this tick; the tick writes it via `set_block_property` every tick |
| "a comparator on the tank" | `runtime::comparator_strength(lava)` = 0 empty, else `1 + floor(14 × lava / 24000)` (the vanilla container scale); `BlockPart::has_analog_output`/`analog_output` answer it from the tick's mirror |
| GUI (fuel slot, energy slot, lava gauge) | the declared container opens the **vanilla furnace menu** on use (barrel template); slot 300 is entity slot 0, the same slot automation and the tick use. Upstream's custom screen is not drawn |

### Red → green

1. **Unit red** (`sdk-gap4-red.log`, exit 101): the three new runtime tests
   (`a_burning_tick_is_active_and_an_idle_one_is_not`,
   `passive_heat_alone_is_active_but_a_full_buffer_is_not`,
   `the_comparator_reads_the_tank_fill_on_the_vanilla_scale`) plus the menu
   declaration expectation did not compile/pass (`comparator_strength`/`Tick::active`
   missing). Implemented both in `runtime.rs`; 35 tests green after.
2. **Menu red in game** (first default run): with `generic_9x1` on a one-slot
   container, `ctl interact` answered `screen:"playing"` — the engine's
   slot-count filter above. Probe (`probe-gap4-menu*.log`) isolated it: empty
   hand made no difference; the three-slot furnace declaration opens
   `screen:"container"` with slots 300/301/302 showing.
3. **Green**: default run `PASS` + `EXIT:0` (`e2e-gap4-default.log`);
   `SELFTEST=gap4` flips the pump-burning active assertion and fails as
   required (`e2e-gap4-selftest.log`, `FAIL … EXIT:1`).

### Ladder (all through `ports/tools/build-slot.sh`, from inside the port, `BUILD_LOCAL` unset)

| Step | Command | Result | Evidence |
|---|---|---|---|
| unit red | `cargo test --offline` | exit 101, `comparator_strength`/`active` missing | `sdk-gap4-red.log` |
| unit tests | `cargo test --offline` | **35 passed**, 0 failed, exit 0 | `sdk-gap4-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `sdk-gap4-clippy.log` |
| format | `cargo fmt --check` | clean, exit 0 | `sdk-gap4-fmt.log` |
| build ×2 | `rm -f Cargo.lock` + `cargo horizon-mod build` | byte-identical (`cmp` exit 0) | `sdk-gap4-build.log` |
| registry check | `cargo horizon-mod check mekanismgenerators.hmod` (`HORIZON_SDK_BASE` at the pin's channel) | `0.2.4 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **40,227 B**, exit 0 | `sdk-gap4-check.log` |
| fits | `cargo horizon-mod fits … --build 11cd4438…` | `11cd443  made for`, exit 0 | `sdk-gap4-fits.log` |
| launcher game | `tools/build-game.sh build` (this package + `mekanism` + staged `rangedpumps` re-pinned in staging only) | `native-11cd443-b910a09520b5`, exit 0 | `mekanismgenerators-e2e/build-game-gap4.log` |
| in-game | `build-slot.sh e2e -- … -- tools/e2e.sh` | `PASS` + `EXIT:0` | `mekanismgenerators-e2e/e2e-gap4-default.log` |
| fail-capable | `SELFTEST=gap4` | `FAIL` + `EXIT:1` | `mekanismgenerators-e2e/e2e-gap4-selftest.log` |

**Package:** `mekanismgenerators.hmod` **40,227 B**, SHA-256
`c4d521a9ceac3b2fa7d4a05d089a04c6b256f5c3273024806382abe8edc9d405` (a copy with its
hash is in `ports/_shared/evidence/mekanismgenerators/`). Changed from 0.2.3
(`a0b5c860…`): new `active` property and blockstate variants, comparator, menu.

### The in-game check (quoted from `e2e-gap4-default.log`)

```
  gen1 state: mekanismgenerators:heat_generator[active=false,facing=north,open=false]
  gen2 state: mekanismgenerators:heat_generator[active=false,facing=north,open=false]
  gen1 state while burning: mekanismgenerators:heat_generator[active=true,facing=north,open=false]
  gen2 state while pump-burning: mekanismgenerators:heat_generator[active=true,facing=north,open=false]
  parsed signals: tank=4 (formula from lava 6880 mB says 5), stone=0
  interact(4,100,4): {"block":{…},"ok":true,"screen":"container"}
  menu slots: coal at 0, first container slot at 300
  menu-fed generator: mekanismgenerators:heat_generator at 4,100,4: 1281/160000 FE, lava 100/24000 mB, temp 596.4 K, producing 79 FE/t, burning true, facing north, fuel empty, t=2061
  gen3 state after menu coal: mekanismgenerators:heat_generator[active=true,facing=north,open=false]
PASS: … idle generators read active=false and burning ones (hopper-fed and pump-fed
with an empty fuel slot) read active=true in their block state, a comparator beside
the pump-fed generator reads its tank fill on the vanilla scale while stone reads 0,
coal clicked into a fresh generator through its opened menu is consumed into lava
with burning true and active=true, and the FE, lava and heat survive a save and relaunch
EXIT:0
```

What it proves:

- **active**: idle generators read `active=false`; the hopper-fed generator and
  the pump-fed generator (fuel slot empty, `burning true`) read `active=true` —
  all parsed from `ctl block`'s `.state`, not from the harness command.
- **comparator**: a vanilla comparator facing the pump-fed generator drove its
  output wire to **power 4–5** (formula from the tank reads 5 at ~6,880 mB; the
  ±1 the leg allows is the lava burned between the linked reads), while the same
  rig on plain stone read **0**. The gap-2 pump differential stayed green in the
  same run (tank rose while the pump supplied it, on the way to the readings
  above).
- **menu**: using a fresh third generator opened its container
  (`screen == "container"`, slots 300/301/302); 5 coal clicked from slot 0 (the
  player's hotbar) into menu slot 300 was consumed by the fuel rule — reading
  back `fuel empty`, `lava 100/24000 mB`, `temp 596.4 K`, `burning true` and
  `active=true`, on a generator that had never seen fuel any other way. The leg
  relaunches `--offscreen` because `ctl click-slot` needs a renderer.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| fuel slot → lava, capacitor, Carnot, FE buffer + front-face emission, fluid tank capability | `tested` | slices 1–3 legs, still green in this run (incl. the gap-2 pump differential) |
| **`active` block state** (idle/burning, parsed `ctl block`) | `tested` | this leg: idle `active=false`, hopper- and pump-burning `active=true`, `SELFTEST=gap4` invert |
| **comparator on the tank** | `tested` | this leg: wire power 4–5 at ~6.9k mB (formula 5) vs 0 on stone |
| **menu** (declared vanilla menu opens; menu-inserted coal consumed) | `tested` | this leg: `interact` → `screen:"container"`, click-slot coal → lava/burning/active on a fresh generator |
| `/mekanismgenerators info` / `energy` | `tested` | every step asserts the parsed line |
| block, item, pickaxe tag, creative tab | `tested` | placement + `Unknown block type` control |
| the carried recipe (`heat_generator.json`) | `blocked(no c:ingots/osmium provider)` | unchanged; not claimed |
| custom GUI screen (gauge/energy slot drawing), `active` model + light 13 + particles/sound, custom shape, side configuration | `not ported` | gaps below |
| the other generators, reactors, turbine, suit modules | `not ported` | §"Deviations and gaps" 11 |

No upstream defect was found in this family: the comparator is on the tank, the
`active` state follows working, and the GUI's fuel slot is the slot the tick
consumes from — all as FINDINGS recorded. The one engine constraint found
(menu slot count must equal container slots) is a pin behaviour, worked around
with the parent `mekanism` shape and recorded above, not an upstream defect.

### Gaps after slice 4

1. **Custom GUI screen not drawn**: the menu is the vanilla furnace menu (fuel
   in its input slot, two inert slots), not upstream's screen with the lava
   gauge and energy slot. A content menu type + `native_screen` drawing is the
   known shape (botanypots/ironfurnaces pattern) if a later slice wants it.
2. **`active` model/light/particles/sound absent**: the state exists and
   flips, but both values render the idle model, and there is no light 13,
   smoke/flame particles or hum. The active model is jar content (MIT) that a
   later slice can carry like the idle one.
3. **Custom shape and side configuration** unchanged (deviations 5–6): full-cube
   collision, every face reaches the fuel slot/tank/buffer except the front-only
   FE push.
4. **Breaking the block still loses FE/lava/heat** (deviation 9) and the recipe
   stays `blocked(no c:ingots/osmium provider)`.
5. Everything else from §"Deviations and gaps (slice 1)" is unchanged (other
   generators, reactors, turbine, suit modules, ambient-temperature gap).

## Slice 5 — the Solar Generator (version 0.2.5, 2026-12-10)

Pin **Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. This closes "Next slices" 2's solar
item (§"Next slice" of slice 4): the same generator shape with a sun-exposure
rule instead of a fuel slot.

### Jar rates first (tag `v1.21.1-10.7.19.85`, jar
`MekanismGenerators-1.21.1-10.7.19.85.jar`)

| Upstream | Value | Source |
|---|---|---|
| peak generation | **50 FE/t** (`solarGeneration`) | `GeneratorsConfig` class constant `ldc2_w 50l` (javap) + `TileEntitySolarGenerator.getConfiguredMax` |
| buffer | **96,000 FE** (`storage.solarGenerator`) | `GeneratorsStorageConfig` class constant `ldc2_w 96000l` |
| production | `trunc(50 * sunBrightness * generationMultiplier)` (`MathUtils.clampToLong` truncates) | `TileEntitySolarGenerator.getProduction`; `WorldUtils.getSunBrightness(level, 1.0)` |
| sun brightness | vanilla curve on `getTimeOfDay`: 1.0 at noon, 0.2 floor, scaled by `(1 - rain*5/16)(1 - thunder*5/16)`, then `*0.8+0.2` | `WorldUtils.getSunBrightness` |
| sees sun | dimension has sky light **and** `getSkyDarken() < 4` **and** `canSeeSky(pos)` | `WorldUtils.canSeeSun` |
| peak multiplier | `1 + 0.3*(0.8 - biomeTemp) - 0.3*downfall` (humidity only if the biome can precipitate) | `TileEntitySolarGenerator$SolarCheck` |
| rain penalty | generation multiplier = peak * 0.2 while raining/thundering in a biome that can rain | `SolarCheck.getGenerationMultiplier` |
| emit side | **bottom** (`ENERGY_SIDES = {RelativeSide.BOTTOM}`), at `getMaxOutput = 2 * trunc(50 * peak)` | `TileEntitySolarGenerator`, `TileEntityGenerator.updateMaxOutputRaw` |
| active | `seesSun && canFunction() && needed > 0` (a full buffer reads inactive) | `TileEntitySolarGenerator.onUpdateServer` |
| recipe | `###/AIA/OEO` over solar panels, `mekanism:alloys/infused`, `mekanism:energy_tablet`, `c:ingots/iron`, `c:ingots/osmium` | jar `data/mekanismgenerators/recipe/generator/solar.json` |

Plains at a clear noon: brightness 1.0, peak `1 - 0.3*0.4 = 0.88`, so
**44 FE/t** — the exact value the in-game leg asserts below.

### Pin surfaces measured first (all present — nothing blocked)

| Needed read | Pin surface (`LevelRef`) | Verdict |
|---|---|---|
| time of day | `day_time(host)` (`getOverworldClockTime`) | present |
| sun up | `get_sky_darken(host)` — upstream's `< 4` test verbatim | present |
| open sky | `can_see_sky(host, pos)` | present, with the measured constraint below |
| dimension sky | `dimension_type(host).has_skylight` | present |
| rain/thunder | `weather(host)` levels + `is_raining(host)` / `is_thundering(host)` | present |
| biome climate | `biome_at(host, pos)` + `biome_properties(host, biome)` (`temperature`, `downfall`, `has_precipitation`) | present; temperature is the biome **base**, not height-adjusted (deviation) |

Two measured pin behaviours, both found with probes (`probe-solar*.log` in
evidence):

1. **`can_see_sky` at the block's own cell answers false** under open sky at
   noon (`dbg_darken 0, dbg_light 1, dbg_sky 0` in the saved compound read by
   `/data get block`), while the cell **above** answers true — the pattern the
   powah and extended-industrialization panels already use. The solar tick
   reads the cell above.
2. **An `Unchanged` block-entity tick reply discards that tick's compound
   write**: forcing `Changed` made the tick's keys appear in `/data get
   block`; under `Unchanged` the stored `produced` froze at its last
   producing value across nightfall/roofing. The solar tick therefore replies
   `Unchanged` only when the buffer **and** `produced` **and** `sees_sun` all
   match the stored ones. (The heat tick keeps its older condition; its
   legs never assert that transition.)

### Change

- `src/runtime.rs`: `SolarGenerator` (96,000 FE buffer), `SolarEnvironment`,
  `sun_brightness`, `solar_peak_multiplier`, `can_see_sun`,
  `solar_generation_multiplier`, `solar_production`, `solar_max_output`,
  `SolarTick::active` — the jar formulas above in f32 (the truncation to
  44 at the plains peak depends on f32 rounding, as in Java).
- `src/solar_generator.rs`: the Part (tick: read sky → produce → emit down →
  sync `active`), the output-only 96,000 FE buffer declaration (static
  extract rate 100 FE/t = 2×50 at peak 1; the push applies the biome's own
  doubled peak), the in-place level read, and the solar share of
  `/mekanismgenerators info|energy`. The info line carries the tick's
  `produced`, `sees_sun`, `peak` and `day` so the check recomputes the jar's
  exact production from the game's own clock and biome.
- Content: `solar_generator` block (barrel template + `active`, as the heat
  one), blockstate `facing × open × active` on upstream's carried model
  (textures moved into this namespace, `ports`/`ports_led` already carried),
  the `solar_panel` item, self-drop loot, the jar's two recipes, lang keys,
  creative tab and pickaxe tag entries.
- `horizon-mod.toml`: 0.2.4 → **0.2.5**.

### Red → green

1. **Unit red** (`sdk-solar-red.log`, exit 101): the nine solar tests landed
   without the rule (`SolarGenerator`/`solar_production` missing, 20 errors).
2. **Green**: 47 unit tests (9 new: clear-noon plains = 44, night 0, shaded
   0, rain = 6, desert peak = 32, brightness noon/midnight, full buffer,
   space clamp, doubled-peak emit), clippy `-D warnings` exit 0, `fmt`
   clean.
3. **In-game red** (`e2e-solar-default.log`, `EXIT:1`): first run read
   `producing 0, sees_sun false` at noon — diagnosed by probe (above) to the
   own-cell `can_see_sky` read and the `Unchanged` write discard; both fixed
   as described.
4. **Green**: default run `PASS` + `EXIT:0` (`e2e-solar-default2.log`);
   `SELFTEST=solar` fails as required (`e2e-solar-selftest.log`, `EXIT:1`).
   All heat legs (fuel, emission, tank pump, active/comparator/menu,
   persistence) stay green in the same run.

### Ladder (all through `ports/tools/build-slot.sh`, from inside the port,
`BUILD_LOCAL` unset; `cargo fmt` write-back ran as a local slot step because
the forwarded fmt does not write sources back)

| Step | Result | Evidence |
|---|---|---|
| unit red | exit 101, 20 errors | `sdk-solar-red.log` |
| unit tests | **47 passed**, 0 failed, exit 0 | `sdk-solar-test-final2.log` |
| lints | `cargo clippy --all-targets -- -D warnings` exit 0 | `sdk-solar-clippy-final2.log` |
| format | `cargo fmt --check` clean, exit 0 | `sdk-solar-fmtcheck-final2.log` |
| build ×2 | byte-identical (`cmp` exit 0) | `sdk-solar-build-final3/4.log` |
| registry check | `0.2.5 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **55,540 B**, exit 0 | `sdk-solar-check-final2.log` |
| fits | `11cd443  made for`, exit 0 | `sdk-solar-fits-final2.log` |
| launcher game | `native-11cd443-90c97b519d05` (mekanism + mekanismgenerators 0.2.5 + rangedpumps), exit 0 | `mekanismgenerators-e2e/build-game-solar-final2.log` |
| in-game | `PASS` + `EXIT:0` | `mekanismgenerators-e2e/e2e-solar-default2.log` |
| fail-capable | `SELFTEST=solar` → `FAIL` + `EXIT:1` | `mekanismgenerators-e2e/e2e-solar-selftest.log` |

**Package:** `mekanismgenerators.hmod` **55,540 B**, SHA-256
`906dc9e312ed46d42fb10727b942d0622eee0fee565003894faa72598b7994ff` (a copy
with its hash is in `ports/_shared/evidence/mekanismgenerators/`).

### The in-game check (quoted from `e2e-solar-default2.log`)

```
  solar at noon: mekanismgenerators:solar_generator at 8,100,8: 1848/96000 FE, producing 44 FE/t, sees_sun true, peak 0.880000, day 6043, facing north, t=1940
  solar state at noon: mekanismgenerators:solar_generator[active=true,facing=north,open=false]
  shaded at noon: mekanismgenerators:solar_generator at 8,100,12: 0/96000 FE, producing 0 FE/t, sees_sun false, peak 0.880000, day 1889, facing north, t=1952
  shaded state: mekanismgenerators:solar_generator[active=false,facing=north,open=false]
  solar at night: mekanismgenerators:solar_generator at 8,100,8: 0/96000 FE, producing 0 FE/t, sees_sun false, peak 0.880000, day 18001, facing north, t=2011
  solar state at night: mekanismgenerators:solar_generator[active=false,facing=north,open=false]
```

What it proves:

- **day/clear, no fuel**: `producing 44 FE/t` — recomputed in the harness
  from the parsed `day 6043` and `peak 0.880000` through the jar formula
  (`trunc(50 × brightness × 0.88)`), not merely `> 0` — with `sees_sun true`,
  the buffer charging (1,848 FE), and `active=true` parsed from `ctl block`.
  The plains-noon value is flat for hundreds of ticks around noon, so the
  read is not a knife-edge.
- **shaded control**: the twin under a stone roof reads `producing 0`,
  `sees_sun false`, 0 FE stored, `active=false` in the same daytime.
- **night**: after `time set 18000`, `producing 0` / `active=false` with the
  buffer drained to 0 first, so nothing is stored at night either.
- The control leg (unmodified game) also asserts the solar id is unknown
  there, and every heat leg stays green in the same run.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat generator (fuel→lava, capacitor, buffer, emission, tank capability, active/comparator/menu) | `tested` | slices 1–4 legs, still green in this run |
| **solar generator** (sun rule, 96,000 buffer, bottom emit declaration, active) | `tested` | this leg: noon exact 44 FE/t + active, shaded 0, night 0, `SELFTEST=solar` invert; **emit-down acceptor leg `tested` in slice 7** |
| **solar panel item** | `tested` | registered (`ctl give` in probe, `probe-solar9.log`); recipe still blocked (below) |
| solar recipes (`solar.json`, `solar_panel.json`) | `blocked(no c:ingots/osmium provider; mekanism:energy_tablet and mekanism:alloys/infused are not in the parent port either)` | carried from the jar; the game logs `recipes: invalid ingredient … "#c:ingots/osmium"`; not claimed as craftable |
| heat recipe | `blocked(no c:ingots/osmium provider)` | unchanged |
| custom GUI screens, `active` model/light/particles, custom shapes, side configuration, comparator on solar, energy-slot (battery drain) on solar | `not ported` | gaps below |
| wind/bio/gas/advanced-solar generators, reactors, turbine, suit modules | `not ported` | §"Deviations and gaps" 11 |

No upstream defect was found in this family: the sun rule, the biome peak,
the rain fifth and the bottom emit side all match the tag read. The
`can_see_sky` own-cell false and the `Unchanged` write discard are pin
behaviours, worked around and recorded above.

### Gaps after slice 5

1. **Biome temperature is the base value**, where upstream reads the
   height-adjusted temperature (`Biome.getTemperature(pos)`); the pin's
   `biome_properties` gives the base. In high or low places the peak can
   differ slightly from the Java mod.
2. **Declared extract rate is static** (100 FE/t): a cable pulling through
   the capability sees that rate in every biome, while the generator's own
   bottom push uses the biome's doubled peak (88 FE/t in the plains).
   Upstream's capability rate follows the peak everywhere.
3. **No energy-item slot** (upstream's drain slot), **no comparator** on the
   solar buffer, **no menu** declared for it (there is no fuel slot to show);
   every face still extracts, as with the heat buffer.
4. ~~**Emit-down is declared and pushed but not separately proven against an
   acceptor**~~ — **closed by slice 7** (the cube-below leg below; the heat
   front-face emission leg proves the shared push shape).
5. Everything else from §"Deviations and gaps (slice 1)" is unchanged
   (custom screens/models/shapes, side configuration, break-state
   carry-over, the other generators, reactors, turbine).

## Slice 6 — the Wind Generator (version 0.2.6, 2026-12-10)

Pin **Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. This closes "Next slices" 2's
wind item (slice 5's `## Next slice`): the same generator shape with an
altitude rule instead of a fuel or sun rule.

### Jar rates first (tag `v1.21.1-10.7.19.85`, jar
`MekanismGenerators-1.21.1-10.7.19.85.jar`, read by `javap`)

| Upstream | Value | Source |
|---|---|---|
| min / max generation | **60 / 480 FE/t** (`windGenerationMin/Max`) | `GeneratorsConfig` class constants `ldc2_w 60l` / `ldc2_w 480l` |
| min Y | **24** (`windGenerationMinY` default) | `GeneratorsConfig` `bipush 24`, range `MIN_Y..MAX_Y-1` |
| max Y | `DimensionType.MAX_Y` (`windGenerationMaxY` default) | `GeneratorsConfig` `getstatic DimensionType.MAX_Y` |
| buffer | **200,000 FE** (`storage.windGenerator`) | `GeneratorsStorageConfig` class constant `ldc2_w 200000l` |
| multiplier | 0 unless `getFluidState(pos.above(4)).isEmpty()` and `canSeeSky(pos.above(4))`; effective minY `max(24, getMinBuildHeight())`, effective maxY `min(getMaxBuildHeight(), minBuild + logicalHeight) - 1`, the +4 Y clamped between them; `interp = 60 + (480-60)/(maxY-minY) * (y-minY)` in f64 | `TileEntityWindGenerator.getMultiplier` |
| production | `trunc(60 * multiplier)` = trunc of the interpolation (`clampToLong`) | `getCurrentGeneration` |
| refresh / active | multiplier and `active` refresh every 20 ticks (`ticker % 20`): `canFunction && multiplier != 0` | `onUpdateServer` |
| blacklist | dimension type in the `mekanism:no_wind` tag produces nothing, inactive | `setLevel` (`isBlacklistDimension`) |
| emit | **front and bottom** at `2 * windGenerationMax` = **960 FE/t** | `ENERGY_SIDES = {FRONT, BOTTOM}`; `TileEntityGenerator.updateMaxOutputRaw` doubles the constructor supplier |
| recipe | ` O / OAO / ECE` over `c:ingots/osmium`, `mekanism:alloys/infused`, `c:circuits/basic`, `mekanism:energy_tablet` | jar `data/mekanismgenerators/recipe/generator/wind.json` |

Overworld clamps: effective minY 24, effective maxY
`min(320, -64+384) - 1 = 319`. So y=100 (above 104) gives
`trunc(60 + 420/295 * 80)` = **173 FE/t** and y=315 (above 319) gives the
**480 FE/t** maximum — the exact values the leg asserts.

### Pin surfaces measured first (all present — nothing blocked)

| Needed read | Pin surface (`LevelRef`) | Verdict |
|---|---|---|
| block Y | the tick event's `pos` | present |
| min build height / height | `height(host)` → `(min_y, height)` | present |
| logical height | `logical_height(host)` | present |
| sky at +4 | `can_see_sky(host, pos+4)` | present |
| fluid at +4 | `fluid_state(host, pos+4)` → `FluidState.is_empty()` (`None` outside the build height reads empty, as vanilla's outside-height answer) | present |
| dimension blacklist | `dimension_type(host).id` — by vanilla id (`the_nether`, `the_end`); no dimension-tag read exists (`blocked(LevelRef::dimension_in_tag)` for the tag itself, recorded below) | approximation |

### Change

- `src/runtime.rs`: `WindGenerator` (200,000 FE buffer), `WindEnvironment`,
  `wind_min_y`/`wind_max_y`/`wind_above_y`, `wind_generation`,
  `WIND_MAX_OUTPUT` 960, `WindTick::active` — the jar interpolation in f64
  (6 new tests: minimum height 60, interpolation at y=64/100/171 =
  122/173/274, ceiling clamp 480, sky/fluid/blacklist gates, full buffer,
  doubled emit cap).
- `src/wind_generator.rs`: the Part (tick: read heights and the +4 cell →
  produce → emit front and down → sync `active`), the output-only
  200,000 FE buffer declaration (960 FE/t), the in-place level read, and
  the wind share of `/mekanismgenerators info|energy`. The info line
  carries the tick's `produced`, `above`, `miny` and `maxy` so the check
  recomputes the jar's exact generation from the game's own heights.
- Content: `wind_generator` block (barrel template + `active`, as heat and
  solar), blockstate `facing × open × active` on a placeholder cube model
  (the jar model is `mekanism:block/nothing` — the rotor is a renderer,
  not carried; recorded below), self-drop loot, the jar's recipe, lang
  keys, creative tab and pickaxe tag entries.
- `horizon-mod.toml`: 0.2.5 → **0.2.6**.

### Red → green

1. **Unit red** (`sdk-wind-red.log`, exit 101): the six wind tests landed
   without the rule (25 errors: `WindGenerator`/`wind_generation` missing).
2. **Green**: 56 unit tests (47 + 6 wind runtime + 3 wind glue), clippy
   `-D warnings` exit 0, `fmt --check` clean (one clippy
   `unnecessary_map_or` fixed on the way).
3. **Green first in game**: default run `PASS` + `EXIT:0`
   (`e2e-wind-default.log`); `SELFTEST=wind` fails as required
   (`e2e-wind-selftest.log`, `FAIL … EXIT:1`). All heat legs (fuel,
   emission, tank pump, active/comparator/menu, persistence) and all
   solar legs (noon 44 FE/t, shade, night) stay green in the same run.

### Ladder (all through `ports/tools/build-slot.sh`, from inside the port;
`BUILD_LOCAL=1` scoped to the launcher `build-game.sh` step only, because
the forwarded build cannot see the local launcher install — the remote
attempt failed with the nightly uninstalled, see the report)

| Step | Result | Evidence |
|---|---|---|
| unit red | exit 101, 25 errors | `sdk-wind-red.log` |
| unit tests | **56 passed**, 0 failed, exit 0 | `sdk-wind-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` exit 0 | `sdk-wind-clippy.log` |
| format | `cargo fmt --check` clean, exit 0 | `sdk-wind-fmtcheck.log` |
| build ×2 + cmp | byte-identical (`cmp` exit 0) | `sdk-wind-build.log`, `sdk-wind-build2.log`, `sdk-wind-build3.log` |
| registry check | `0.2.6 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **65,851 B**, exit 0 | `sdk-wind-check.log` |
| fits | `11cd443  made for`, exit 0 | `sdk-wind-fits.log` |
| launcher game | `native-11cd443-69b95a9fa15d` (mekanism + mekanismgenerators 0.2.6 + rangedpumps), exit 0 | `mekanismgenerators-e2e/build-game-wind.log` |
| in-game | `PASS` + `EXIT:0` | `mekanismgenerators-e2e/e2e-wind-default.log` |
| fail-capable | `SELFTEST=wind` → `FAIL` + `EXIT:1` | `mekanismgenerators-e2e/e2e-wind-selftest.log` |

**Package:** `mekanismgenerators.hmod` **65,851 B**, SHA-256
`28e9e851aa2a380c1c16d8f52bcbf2e421943f8cb972433cab3d88a601682612` (a copy
with its hash is in `ports/_shared/evidence/mekanismgenerators/`). Changed
from 0.2.5 (`906dc9e3…`): the wind block, its content and its tick.

### The in-game check (quoted from `e2e-wind-default.log`)

```
  wind at y=100: mekanismgenerators:wind_generator at 12,100,8: 9169/200000 FE, producing 173 FE/t, above 104, miny 24, maxy 319, facing north, t=2061
  jar production at above 104 between miny 24 and maxy 319: 173 FE/t
  wind state at y=100: mekanismgenerators:wind_generator[active=true,facing=north,open=false]
  blocked wind: mekanismgenerators:wind_generator at 12,100,12: 0/200000 FE, producing 0 FE/t, above 104, miny 24, maxy 319, facing north, t=2072
  blocked wind state: mekanismgenerators:wind_generator[active=false,facing=north,open=false]
  wind at y=315: mekanismgenerators:wind_generator at 12,315,8: 32160/200000 FE, producing 480 FE/t, above 319, miny 24, maxy 319, facing north, t=2201
  jar production at above 319 between miny 24 and maxy 319: 480 FE/t
  wind state at y=315: mekanismgenerators:wind_generator[active=true,facing=north,open=false]
```

What it proves:

- **low height**: `producing 173 FE/t` — recomputed in the harness from
  the parsed `above 104`, `miny 24`, `maxy 319` through the jar formula,
  not merely `> 0` — with `active=true` parsed from `ctl block` and the
  buffer charging (9,169 FE).
- **sky-blocked twin**: a roof slab over its +4 cell reads `producing 0`,
  0 FE stored, `active=false` at the same height.
- **ceiling clamp**: at y=315 the +4 cell clamps at maxy 319 and reads
  the jar maximum **480 FE/t**, `active=true`, 32,160 FE stored.
- The control leg (unmodified game) asserts the wind id is unknown there
  (`Unknown block type 'mekanismgenerators:wind_generator'`), and every
  heat and solar leg stays green in the same run.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat generator (fuel→lava, capacitor, buffer, emission, tank capability, active/comparator/menu) | `tested` | slices 1–4 legs, still green in this run |
| solar generator (sun rule, 96,000 buffer, bottom emit declaration, active) | `tested` | slice 5 leg, still green in this run |
| **wind generator** (altitude interpolation, 200,000 buffer, front+bottom emit declaration, active) | `tested` | this leg: y=100 exact 173 FE/t + active, roofed twin 0, y=315 clamp 480 FE/t + active, `SELFTEST=wind` invert |
| wind recipe (`wind.json`) | `blocked(no c:ingots/osmium, c:circuits/basic, mekanism:alloys/infused, mekanism:energy_tablet providers)` | carried from the jar; the game logs `recipes: invalid ingredient …`; not claimed as craftable |
| heat and solar recipes | `blocked(no c:ingots/osmium provider)` | unchanged |
| custom GUI screens, `active` model/light/particles, custom shapes, side configuration, comparator/menu on solar and wind, energy drain slot on wind/solar | `not ported` | gaps below |
| bio/gas/advanced-solar generators, reactors, turbine, suit modules | `not ported` | §"Deviations and gaps" 11 |

No upstream defect was found in this family: the interpolation, the
clamps, the +4 sky/fluid gates and the front/bottom emit sides all match
the tag read.

### Gaps after slice 6

1. **No rotor renderer or sound**: the jar's block model is
   `mekanism:block/nothing` with a block-entity renderer spinning the
   blades (and a wind sound); this port carries a placeholder cube model
   on the carried heat texture. Both `active` values render it; the
   `active` state itself flips correctly.
2. **The 20-tick multiplier refresh is not reproduced**: upstream caches
   `currentMultiplier` and `active` and refreshes them every 20 ticks;
   this port recomputes every tick. The settled values are identical;
   only a sky/fluid change inside a 20-tick window would read one refresh
   sooner here.
3. **Blacklist by dimension id, not tag**: the pin has no dimension-tag
   read, so `minecraft:the_nether` and `minecraft:the_end` stand in for
   the `mekanism:no_wind` tag (`blocked(LevelRef::dimension_in_tag)` for
   the tag itself; the tag's contents live in the parent jar and were not
   read for this slice). A modded dimension in the tag would still
   produce here.
4. **No energy drain slot** (upstream's `EnergyInventorySlot`), **no
   comparator or menu** on the wind generator, and the declared extract
   reaches every face where upstream's capacity exposes front/bottom
   only (the heat/solar deviation shape).
5. **Front/bottom pushes are declared and coded but not separately
   proven against an acceptor** in this slice (the heat front-face leg
   proves the shared push shape; a cube-below/front wind leg is the
   natural add-on, as with solar gap 4).
6. Everything else from §"Deviations and gaps (slice 1)" is unchanged
   (custom screens/models/shapes, side configuration, break-state
   carry-over, the other generators, reactors, turbine).

## Slice 7 — the solar emit-down acceptor leg (evidence only, package unchanged)

Pin **Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. This closes slice 5 gap 4 (above):
the solar generator's bottom push, declared and coded in slice 5 but never
proven against an acceptor. It fits the tier as the same machines feature
(buffer, capability and tick already exist) on the same three-mod launcher
build. **No product code changed and no version was cut**: the emit side and
rate were already correct (below), so per the evidence-only ruling this slice
publishes nothing — 0.2.6 stands byte-identical.

### Emit sides/rates confirmed in code first (file:line)

| Rule | Where |
|---|---|
| bottom-only push: target is `[x, y-1, z]`, capability face `Direction::Up` (the target's face toward the generator), offer = `output_offer(room, max_output)`, subtract only what the acceptor took | `src/solar_generator.rs:254` (`emit_down`), `:261` (below cell), `:262` (face), `:267` (offer) |
| the tick calls it after production with the biome's doubled peak | `src/solar_generator.rs:326` (`emit_down(..., solar_max_output(&environment))`) |
| doubled peak: `2 * trunc(50 * peak)` | `src/runtime.rs:423` (`solar_max_output`), `:429` (truncation), `:491`–`:503` (`output_offer`/`emit`), unit test `:1141`–`:1152` (plains peak 0.88 ⇒ **88 FE/t**) |
| buffer declaration: 96,000 FE output-only; `extract_faces` all six at the static 100 FE/t (recorded deviation, slice 5 gap 2 — the push rate above is the peak-derived one) | `src/solar_generator.rs:42`–`:50` (`battery`) |

### Derivation (stated up front in the leg, before the wait)

Parsed from the generator's own info line before any cube is placed:
`peak 0.880000`, `producing 44 FE/t` ⇒ emit rate `2 * trunc(50 * 0.88)` =
**88 FE/t**, expected cube-below gain over ~100 ticks **8,800 FE**, accepted
window **[7,040, 11,440] (80%–130%)** — the heat leg's window shape
(9,000–15,000 for its 11,200). A merely production-rate push (44 FE/t) would
land near 4,400 FE and fail. The buffer is **preloaded to 20,000 FE** for two
measured reasons: noon production is only 44 FE/t, so an unpreloaded
generator could never fill a cube at 88 FE/t; and the control cube above
covers the very cell the sky read uses (`src/solar_generator.rs:198` reads
`pos+1`), so under it the generator reads `producing 0 / sees_sun false`
while it drains — which makes the buffer fall pure emission and enables the
exact tick-stamped proof below. A first default run landed at exactly the
first-draft 115% bound (10,120 FE = 88 × 115 elapsed ticks); the harness was
revised to the 80%–130% window plus the exact accounting, and re-run
(`e2e-solaremit-default-first.log` kept).

### The in-game check (quoted from `e2e-solaremit-default2.log`)

```
  solar before cubes: mekanismgenerators:solar_generator at 8,100,8: 1056/96000 FE, producing 44 FE/t, sees_sun true, peak 0.880000, day 6024, facing north, t=2055
  derived emit rate: 2 * trunc(50 * peak 0.880000) = 88 FE/t; expected gain over ~100 ticks = 8800 FE, accepted range [7040, 11440] (80%-130%)
  cube below: 2640 -> 12760 FE (gain 10120 over ~100 ticks, expected ~8800 FE in [7040, 11440])
  cube above: 0 -> 0 FE
  solar after: mekanismgenerators:solar_generator at 8,100,8: 7416/96000 FE, producing 0 FE/t, sees_sun false, peak 0.880000, day 6191, facing north, t=2222
  exact accounting: buffer 19472 -> 7416 FE over t=2085 -> 2222 (137 ticks, produced 0 then 0 FE/t), moved 12056 FE = 88 FE/t x 137 ticks = 12056 FE
```

What it proves:

- **cube below gains at the doubled peak**: +10,120 FE over the ~100-tick
  window (chat latency makes the elapsed 115 ticks), inside the stated
  window and far above the 44 FE/t production-rate counterfactual.
- **exact rate, no window**: the two solar info lines bracket the window
  with the buffer and world time of the same ticks; with production 0 at
  both ends the fall is **12,056 FE = 88 × 137 ticks exactly** — the jar's
  `2 * trunc(50 * peak)` with the parsed peak, not an approximation.
- **cube above unchanged**: 0 → 0 FE through the whole window, so the emit
  side is bottom-only, not radial and not upward.
- Both cube amounts are parsed `/mekanism info` readouts
  (`mekanism:basic_energy_cube: 12760/4000000 FE`), never absence of error.
  Headless parsed assertions only — no screenshot was taken or claimed.
- Heat, solar (noon/shade/night) and wind legs all stay green in the same
  run; the control leg still shows the ids unknown on the unmodified game.

Counterfactual (`e2e-solaremit-selftest.log`): `SELFTEST=solar-emit` —
below cube 2,552 → 12,760 FE (+10,208), exact accounting 12,232 = 88 × 139,
then `FAIL: SELFTEST=solar-emit flipped: …` + `EXIT:1`, as required.

### Ladder (all through `ports/tools/build-slot.sh`, from inside the port;
`BUILD_LOCAL=1` scoped to the launcher `build-game.sh` step only, as in
slice 6 — every other step ran with it unset, and the e2e stayed local by
the runner's own `--offscreen` rule)

| Step | Result | Evidence |
|---|---|---|
| unit tests | **56 passed**, 0 failed, exit 0 | `sdk-solaremit-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` exit 0 | `sdk-solaremit-clippy.log` |
| format | `cargo fmt --check` clean, exit 0 | `sdk-solaremit-fmtcheck.log` |
| package build | rebuilt `.hmod` **byte-identical** to the delivered 0.2.6 (same SHA-256) | `sdk-solaremit-build.log` |
| registry check | `0.2.6 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **65,851 B**, exit 0 | `sdk-solaremit-check.log` |
| fits | `11cd443  made for`, exit 0 | `sdk-solaremit-fits.log` |
| launcher game | `native-11cd443-69b95a9fa15d` (same tag as slice 6 — sources unchanged, "Up to date (no build needed)"), exit 0 | `build-game-solaremit.log` |
| in-game | `PASS` + `EXIT:0` | `e2e-solaremit-default2.log` |
| fail-capable | `SELFTEST=solar-emit` → `FAIL` + `EXIT:1` | `e2e-solaremit-selftest.log` |
| gates | `check-slice.py` + `check-e2e-logs.py` (both `-e2e` forms stated in the slice report) | this section |

**Package unchanged:** `mekanismgenerators.hmod` **65,851 B**, SHA-256
`28e9e851aa2a380c1c16d8f52bcbf2e421943f8cb972433cab3d88a601682612` before and
after (a rebuild produced the same bytes; no version bump, no publish).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat generator (fuel→lava, capacitor, buffer, front emission, tank capability, active/comparator/menu) | `tested` | slices 1–4 legs, still green in this run |
| solar generator (sun rule, 96,000 buffer, active) | `tested` | slice 5 leg (noon 44 FE/t exact, shade, night), still green in this run |
| **solar emit-down into an acceptor** (bottom-only, `2 * trunc(50 * peak)`) | `tested` | this leg: cube below +10,120 FE in the stated window, exact 88 × 137 buffer accounting, cube above 0, `SELFTEST=solar-emit` invert |
| wind generator (altitude, 200,000 buffer, active) | `tested` | slice 6 leg, still green in this run |
| solar/heat/wind recipes | `blocked(no c:ingots/osmium etc. providers)` | unchanged; carried, not claimed |
| declared extract rate static 100 FE/t on solar (slice 5 gap 2), no comparator/menu/energy slot on solar or wind, base-temperature biome read | `not ported` / deviation | unchanged |
| wind front/bottom pushes against an acceptor (slice 6 gap 5) | `not ported` (declared and coded) | unchanged |
| bio/gas/advanced-solar generators, reactors, turbine, suit modules | `not ported` | §"Deviations and gaps" 11 |

No upstream defect was found in this family: the bottom emit side and the
doubled-peak rate match the slice-5 jar reading exactly, now proven against
a real acceptor.

### Gaps after slice 7

1. Slice 5 gaps 1–3 and 5 unchanged (base-temperature biome read, static
   declared extract rate, no solar comparator/menu/energy slot).
2. Slice 6 gap 5 unchanged (wind pushes not acceptor-proven — the same leg
   shape as this slice would close it).
3. Everything else from §"Deviations and gaps (slice 1)" unchanged (custom
   screens/models/shapes, break-state carry-over, the other generators,
   reactors, turbine).

## Slice 8 — the Advanced Solar Generator (version 0.2.7, 2026-12-11)

Pin **Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. This closes slice 7's
`## Next slice`: the advanced tier in the existing generator shape
(Part/tick/readout, gap-4 `active`), with its own jar numbers — none
reused from the basic solar (50 FE/t, 96,000 FE, bottom-only).

### Jar rates first (tag `v1.21.1-10.7.19.85`, jar read by `javap`)

| Upstream | Value | Source |
|---|---|---|
| peak generation | **300 FE/t** (`advancedSolarGeneration`) | `GeneratorsConfig` class constant `ldc2_w 300l` (basic solar is `50l`); `TileEntityAdvancedSolarGenerator.getConfiguredMax` |
| buffer | **200,000 FE** (`storage.advancedSolarGenerator`) | `GeneratorsStorageConfig` class constant `ldc2_w 200000l` |
| check cells | **9 cells** in the layer two above the block: the centre (`pos.above(2)`) plus 8 around it (offsets `(-1,-1)…(1,1)`), each an `AdvancedSolarCheck` | `TileEntityAdvancedSolarGenerator.recheckSettings` (centre first, then the ring in that order) |
| sees sun | **more than 4 of the 9 cells** see the sun (per-cell: sky light in the dimension, `getSkyDarken() < 4`, then the fluid/sky read below) | `checkCanSeeSun` (`visible > 4`) |
| per-cell sun | fluid at the cell empty → `canSeeSky(cell)`; fluid present → `canSeeSky(cell.above)` and the block above is not liquid and its `getLightBlock` is 0; rechecked every 10–30 ticks per cell (random, cached) | `TileEntityAdvancedSolarGenerator$AdvancedSolarCheck.recheckCanSeeSun` |
| production | `trunc(300 * brightness * average generation multiplier)`, the average over the 9 cells of each cell's multiplier (0 unseen, peak, or peak×0.2 raining in a precipitating biome) | `getProduction` (sum, then `/9`) |
| emit sides/rate | **front and bottom** at `2 * trunc(300 * average peak)` FE/t | `ENERGY_SIDES = {FRONT, BOTTOM}` (static); `recheckSettings` → `updateMaxOutputRaw(clampToLong(300 * sumPeak / 9))`, doubled by `updateMaxOutputRaw` |
| active | inherited solar rule: sees sun overall and producing into a non-full buffer | `TileEntitySolarGenerator.onUpdateServer` |
| recipe | `PAP/PAP/III` over `mekanism:alloys/infused`, `c:ingots/iron`, `mekanismgenerators:solar_generator` | jar `data/mekanismgenerators/recipe/generator/advanced_solar.json` |

Plains (peak 0.88), clear noon: production `trunc(300 * 1.0 * 0.88)` =
**264 FE/t**, emit `2 * trunc(300 * 0.88)` = **528 FE/t** — the exact
values the in-game leg asserts below. (In a uniform hot dry biome the
f32 nine-cell average lands a hair under 0.64 and truncates to 191
FE/t at noon, not 192; the unit test pins that, checked by f32
emulation of the jar's sequential sum.)

### Pin surfaces measured first

| Needed read | Pin surface (`LevelRef`) | Verdict |
|---|---|---|
| clock / weather / sky darken / dimension sky | `day_time`, `weather`, `is_raining`/`is_thundering`, `get_sky_darken`, `dimension_type().has_skylight` | present (the basic solar set) |
| per-cell sky + fluid (×9, layer y+2) | `can_see_sky(host, cell)`, `fluid_state(host, cell)` | present — the cells are air cells at y+2, not the block's own cell, so the basic solar's own-cell `can_see_sky` false did not recur |
| per-cell biome peak (×9) | `biome_at` + `biome_properties` at each cell | present; base temperature, as slice 5 (deviation) |
| the fluid-above clause's light-block test | none: `surface.json` has no `getLightBlock`/`light_block`/liquid read | `blocked(LevelRef::getLightBlock)` for that clause only — approximated by an empty fluid state at the cell above (recorded below) |

### Change

- `src/runtime.rs`: `ADVANCED_SOLAR_CAPACITY` 200,000,
  `ADVANCED_SOLAR_GENERATION` 300, `AdvancedSolarCell` /
  `AdvancedSolarEnvironment` (9 cells), `advanced_cell_generation_multiplier`,
  `advanced_peak_multiplier` / `advanced_generation_multiplier` (sequential
  sums in jar order, `/9`), `advanced_seeing_cells`, `advanced_sees_sun`
  (`> 4`), `advanced_production` (gated on seeing the sun overall),
  `advanced_max_output`, `AdvancedSolarTick::active`,
  `AdvancedSolarGenerator` (tick / `output_offer` / `emit` in the solar shape).
- `src/advanced_solar_generator.rs`: the Part (read the 9 cells → produce
  → emit front and down → sync `active`), the output-only 200,000 FE
  buffer declaration (static extract 600 FE/t = 2×300 at average peak 1;
  the push applies the nine cells' doubled average peak), and the
  advanced share of `/mekanismgenerators info|energy`. The info line
  carries `produced`, `sees_sun`, `cells N/9`, average `peak` and `day`
  so the check recomputes the jar production from the game's own biome
  average and clock.
- Content: `advanced_solar_generator` block (barrel template + `active`,
  as heat/solar/wind), blockstate `facing × open × active` on upstream's
  carried block model and its own texture (the jar model/texture carried
  into this namespace, `ports`/`ports_led` already carried), item model
  + definition, self-drop loot, the jar's recipe, lang keys, creative
  tab and pickaxe tag entries.
- `horizon-mod.toml`: 0.2.6 → **0.2.7** (description gains the advanced
  sentence).

### Red → green

1. **Unit red** (`sdk-advanced-solar-red.log`, exit 101): the seven
   advanced runtime tests landed without the rule (37 errors:
   `AdvancedSolarGenerator`/`advanced_production`/… missing).
2. **Expectation corrected**: the first green-attempt run was 62 passed,
   1 failed — the hot-dry case read 191 where the draft expected 192
   (the f32 nine-cell average, above; independent f32 emulation of the
   jar's sum agrees). The expectation was corrected to the jar's value;
   no production code changed for it.
3. **Green**: 66 unit tests (56 + 7 advanced runtime + 3 advanced
   glue), clippy `-D warnings` exit 0, `fmt --check` clean.
4. **Green first in game**: default run `PASS` + `EXIT:0`
   (`e2e-advanced-solar-default.log`); `SELFTEST=advanced-solar` fails
   as required after both emit legs (`e2e-advanced-solar-selftest.log`,
   `FAIL … EXIT:1`). All heat legs (fuel→112 FE/t, front emission, pump
   tank, active/comparator/menu, persistence), solar legs (noon 44,
   shade, night, emit-down 88×137) and wind legs (173/480, roofed twin)
   stay green in the same run.

### Ladder (all through `ports/tools/build-slot.sh`, from inside the port
unless noted; `BUILD_LOCAL=1` scoped to the launcher `build-game.sh`
step only, as in slices 6–7 — every other step ran with it unset, and
the e2e stayed local by the runner's own `--offscreen` rule)

| Step | Result | Evidence |
|---|---|---|
| unit red | exit 101, 37 errors | `sdk-advanced-solar-red.log` |
| unit tests | **66 passed**, 0 failed, exit 0 | `sdk-advanced-solar-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` exit 0 | `sdk-advanced-solar-clippy.log` |
| format | `cargo fmt --check` clean, exit 0 | `sdk-advanced-solar-fmtcheck.log` |
| build ×2 + cmp | byte-identical (`cmp` exit 0) | `sdk-advanced-solar-build.log`, `sdk-advanced-solar-build2.log` |
| registry check | `0.2.7 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **83,996 B**, exit 0 | `sdk-advanced-solar-check.log` |
| fits | `11cd443  made for`, exit 0 | `sdk-advanced-solar-fits.log` |
| launcher game | `native-11cd443-379844af0193` (mekanism + mekanismgenerators 0.2.7 + rangedpumps), exit 0 (`BUILD_LOCAL=1`, scoped) | `mekanismgenerators-e2e/build-game-advanced-solar.log` |
| in-game | `PASS` + `EXIT:0` | `mekanismgenerators-e2e/e2e-advanced-solar-default.log` |
| fail-capable | `SELFTEST=advanced-solar` → `FAIL` + `EXIT:1` | `mekanismgenerators-e2e/e2e-advanced-solar-selftest.log` |

**Package:** `mekanismgenerators.hmod` **83,996 B**, SHA-256
`9e99ddfc9997c0c83d8cc1078268dc07f1d7eef95016b5a40e5f5735e1e77b61`
(a copy with its hash is in `ports/_shared/evidence/mekanismgenerators/`).
Changed from 0.2.6 (`28e9e851…`): the advanced block, its content, its
tick and the version.

### The in-game check (quoted from `e2e-advanced-solar-default.log`)

```
  advanced at noon: mekanismgenerators:advanced_solar_generator at 20,100,8: 11088/200000 FE, producing 264 FE/t, sees_sun true, cells 9/9, peak 0.880000, day 6043, facing north, t=2512
  jar production for day 6043 at average peak 0.880000: 264 FE/t
  advanced state at noon: mekanismgenerators:advanced_solar_generator[active=true,facing=north,open=false]
  roofed advanced at noon: mekanismgenerators:advanced_solar_generator at 20,100,12: 0/200000 FE, producing 0 FE/t, sees_sun false, cells 0/9, peak 0.880000, day 6441, facing north, t=2522
  advanced at night: mekanismgenerators:advanced_solar_generator at 20,100,8: 0/200000 FE, producing 0 FE/t, sees_sun false, cells 0/9, peak 0.880000, day 18001, facing north, t=2580
  derived emit rate: 2 * trunc(300 * average peak 0.880000) = 528 FE/t; expected gain over ~100 ticks = 52800 FE, accepted range [42240, 68640] (80%-130%)
  cube below: 15312 -> 76032 FE (gain 60720 over ~100 ticks, expected ~52800 FE in [42240, 68640])
  cube above: 0 -> 0 FE
  exact accounting (below): buffer 116832 -> 44496 FE over t=2640 -> 2777 (137 ticks, produced 0 then 0 FE/t), moved 72336 FE = 528 FE/t x 137 ticks = 72336 FE
  cube in front: 11088 -> 72336 FE (gain 61248 over ~100 ticks, expected ~52800 FE in [42240, 68640])
  cube above: 0 -> 0 FE
  exact accounting (front): buffer 116832 -> 43968 FE over t=2798 -> 2936 (138 ticks, produced 0 then 0 FE/t), moved 72864 FE = 528 FE/t x 138 ticks = 72864 FE
```

What it proves:

- **day/clear, no fuel**: `producing 264 FE/t` — recomputed in the
  harness from the parsed `day 6043` and average `peak 0.880000`
  through the jar formula (`trunc(300 × brightness × peak)`), not
  merely `> 0` — with `cells 9/9`, `sees_sun true`, the buffer charging
  (11,088 FE), and `active=true` parsed from `ctl block`.
- **roofed twin**: a stone layer over all nine of its y+2 cells reads
  `producing 0`, `sees_sun false`, `cells 0/9`, 0 FE, `active=false`
  at the same noon.
- **night**: after `time set 18000`, `producing 0` / `cells 0/9` /
  `active=false` with the buffer emptied first.
- **emit-down**: with the buffer preloaded to 120,000 FE and the nine
  cells roofed (production 0 at both bracket infos), the cube below
  gained 60,720 FE in the stated window and the buffer fall is
  **72,336 FE = 528 × 137 ticks exactly** (`t=2640 → 2777`) — the jar's
  `2 * trunc(300 * average peak)` with the parsed average peak.
- **emit-front**: the same exact proof on the `facing` (north) side —
  **72,864 FE = 528 × 138 ticks exactly** — with the cube below removed,
  while the cube above stayed at 0 FE in both legs.
- The control leg (unmodified game) asserts the advanced id is unknown
  there, and every heat, solar and wind leg stays green in the same
  run. Headless parsed assertions only — no screenshot was taken or
  claimed.

Counterfactual (`e2e-advanced-solar-selftest.log`):
`SELFTEST=advanced-solar` — both emit legs pass their exact proofs
(below cube +60,720 FE, front cube +60,720 FE), then
`FAIL: SELFTEST=advanced-solar flipped: …` + `EXIT:1`, as required.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat generator (fuel→lava, capacitor, buffer, front emission, tank capability, active/comparator/menu) | `tested` | slices 1–4 legs, still green in this run |
| solar generator (sun rule, 96,000 buffer, bottom emit, active) | `tested` | slices 5+7 legs, still green in this run |
| wind generator (altitude, 200,000 buffer, active) | `tested` | slice 6 leg, still green in this run |
| **advanced solar generator** (9-cell average, 300 peak, 200,000 buffer, front+bottom emit, active) | `tested` | this leg: noon exact 264 FE/t + cells 9/9 + active, roofed twin 0, night 0, below exact 528×137 and front exact 528×138, cube above 0, `SELFTEST=advanced-solar` invert |
| advanced recipe (`advanced_solar.json`) | `blocked(no mekanism:alloys/infused or c:ingots/iron provider in this build)` | carried from the jar; not claimed as craftable |
| heat/solar/wind recipes | `blocked(no c:ingots/osmium etc. providers)` | unchanged |
| custom GUI screens, `active` model/light/particles, custom shapes, side configuration, comparator/menu/energy-drain slot on solar/wind/advanced, bounding two-block shape of the advanced | `not ported` | gaps below |
| bio/gas generators, reactors, turbine, suit modules | `not ported` | §"Deviations and gaps" 11 |

No upstream defect was found in this family: the nine-cell average,
the >4 seeing threshold, the front+bottom sides and the doubled
average-peak rate all match the tag read. The missing light-block read
and the absent per-cell recheck caching are pin limits (below), not
upstream defects.

### Gaps after slice 8

1. **The fluid-above clause is approximated**:
   `blocked(LevelRef::getLightBlock)` — the pin has no read of a
   block's light opacity (`getLightBlock`), so when a check cell holds
   fluid the port asks for open sky and an empty fluid state at the
   cell above instead of upstream's `!liquid && getLightBlock <= 0`
   test on the block above. A transparent solid above a flooded cell
   would read differently; the arena cells are air, where the jar's
   first branch applies verbatim.
2. **The per-cell 10–30 tick recheck cache is not reproduced**:
   upstream `AdvancedSolarCheck` re-reads `canSeeSun` only every
   random 10–30 ticks per cell; this port recomputes every tick. The
   settled values are identical (the wind slice's 20-tick note, same
   shape); only a sky/fluid change inside a cache window reads sooner.
3. **Declared extract rate is static** (600 FE/t), as slice 5 gap 2:
   a cable pulling through the capability sees that rate in every
   biome, while the generator's own pushes use the doubled average
   peak (528 FE/t in the plains).
4. **Emit is offered per side** (front, then bottom, each up to the
   doubled average peak — the wind generator's coded shape). The two
   legs here prove each side alone at exactly that rate; with
   acceptors on both sides at once the combined drain could reach
   twice the rate where upstream's shared `CableUtils.emit` pool is
   not distinguished by these legs.
5. **No energy drain slot** (upstream's `EnergyInventorySlot`), **no
   comparator or menu** on the advanced generator; every face still
   extracts, as with heat/solar/wind.
6. **Shape**: upstream's model spans beyond one block (the jar model
   is carried, so it renders tall), but the collision/selection shape
   is the barrel template's full cube and there is no bounding second
   block (`IBoundingBlock`); the biome temperature is the base value,
   as slice 5 gap 1.
7. Everything else from §"Deviations and gaps (slice 1)" is unchanged
   (custom screens/models/shapes, break-state carry-over, the other
   generators, reactors, turbine).

## Next slice

The **heat-generator remainder** (slice 4's gaps, noted behind this
slice in slice 7's `## Next slice`): the custom GUI screen drawing the
lava gauge and energy slot, the `active` model/light 13/particles/sound,
and break-state carry-over — breaking a charged generator drops an item
that carries its FE/lava/heat and restores them on placement. It fits
the tier as the same machines feature (Parts, menu and capability
exist; the screen and the drop/place carry-over are the missing
halves) on the same three-mod launcher build. The in-game assertion:
fuel a heat generator to a known buffer/lava, break it, and assert the
dropped/placed item reads back the same energy/lava through the parsed
`/mekanismgenerators info` line (with the GUI leg asserting the opened
screen's slots/gauge state through `ctl screen`), with a
`SELFTEST=heat-remainder` inverting the restore. Behind it: the bio
and gas-burning generators.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
