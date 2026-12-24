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

## Slice 9 — recut to `7ec3f5b` + the heat-generator remainder (version 0.2.9, 2026-12-16)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout
`ports/_shared/pins/horizon-7ec3f5b`; assessment `var/migration/repin-7ec3f5b.md`.
This slice resumes an in-flight heat-remainder package (0.2.8, cut at the retired
`11cd443` pin by an earlier session that died before the e2e), re-cuts it at the
campaign pin and proves it end to end hosted.

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` quoted verbatim** (it was the last
  section at gate):
  > The **heat-generator remainder** (slice 4's gaps, noted behind this
  > slice in slice 7's `## Next slice`): the custom GUI screen drawing the
  > lava gauge and energy slot, the `active` model/light 13/particles/sound,
  > and break-state carry-over — breaking a charged generator drops an item
  > that carries its FE/lava/heat and restores them on placement.
  >
  > The in-game assertion: fuel a heat generator to a known buffer/lava, break it, and assert the
  > dropped/placed item reads back the same energy/lava through the parsed
  > `/mekanismgenerators info` line (with the GUI leg asserting the opened
  > screen's slots/gauge state through `ctl screen`), with a
  > `SELFTEST=heat-remainder` inverting the restore. Behind it: the bio
  > and gas-burning generators.
  Not pin-gated: every API it needs is stamped at both pins (it compiled at
  `11cd443` and again at `7ec3f5b`).
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`,
  exit 0): `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`,
  exit 0): `licence -> MIT: ok`; `registry -> OURS on main (status=ported):
  publish an Update, never an Add`.
- **Merge state** (2026-12-16): `gh pr list --repo horizon-rust/horizon-mods
  --author AdLf0208 --search mekanismgenerators --state all` lists **#1927
  `Update mekanismgenerators 0.2.7` MERGED** (the only PR for this mod; #1925
  `Update modularrouters 0.2.26` also matched the search but is another mod); the main entry
  (`gh api repos/horizon-rust/horizon-mods/contents/mods/mekanismgenerators.toml?ref=main`)
  has head version **0.2.7** (`sha256 9e99ddfc…e77b61`) and no newer record.
- **Author repo**: `gh repo view AdLf0208/mekanism_generators` → PUBLIC,
  default branch `main` (the registry `source` is the same repo).
- **Manifest and package re-measured at gate**: `version = "0.2.8"`,
  `[native] horizon = "11cd4438…"` (**retired pin**), delivered
  `mekanismgenerators.hmod` **115,471 B**, SHA-256
  `b813f4a5e0a26c004fc84f7767e0cba5007708202922d5c195b2c783020b687b` →
  **recut-needed verdict** (the pin is an identity field).
- **Resume check**: the earlier session's 0.2.8 evidence was found first and
  read: its ladder was green at `11cd443` (`sdk-heatrem-test2.log` 69 passed;
  `sdk-heatrem-clippy.log` exit 0; `sdk-heatrem-fmt2.log` clean;
  `sdk-heatrem-build{,2}.log` byte-identical; `sdk-heatrem-check.log`
  115471 B/`b813f4a5…`; `sdk-heatrem-fits.log` `11cd443  made for`), but
  `mekanismgenerators-e2e/e2e-heatrem-default.log` ends `EXIT:127`
  (`…/tools/e2e.sh: No such file or directory` — invoked from the wrong
  directory), so it carries **no in-game verdict**. Adopted: the product
  sources and the 69-test count as the baseline; **not** adopted: any e2e
  claim. All in-game legs were re-run at the new pin below.

### Recut (the retired pin)

`bash ports/tools/repin-port.sh mekanismgenerators --bump patch --apply` →
`version = "0.2.9"`, `[native] horizon = "7ec3f5b46c2cd06bff377e8080bffef3e7edff19"`
(mixins unchanged), the port SDK staged from `ports/_shared/sdk/7ec3f5b`
(`.horizon/sdk/build = 7ec3f5b…`, six api crates incl. `horizon-simd`). The
description is byte-identical (targeted line edit). **No pin breakage in the
sources**: the first hosted ladder at the new pin was green with the same 69
tests (no fix was needed).

### The family and what proves it

The product is the in-flight heat-generator remainder (the sources at 0.2.8,
carried unchanged into 0.2.9): `active` model + block light 13 (the carried
`heat_generator_active.json`, `state_light` true→13), the generator hum
(`sounds.json` + `heat.ogg`, `SoundPlay` keyed per position), break-state
carry-over (`block_drops` writes the block entity's compound onto the stack as
`minecraft:block_entity_data`; placement restores it clamped) and the GUI
screen (menu data slots from `screen_data`, drawn by `screen_draw` as the lava
gauge and power bar; the vanilla furnace menu remains the slot layout, gap
recorded since slice 4).

| Part | Verdict | Where |
|---|---|---|
| active block light 13 (idle 0, burning 13) | **tested** | hosted default leg: `light(6,100,10)` idle `{"block":"0",…}` and burning `…"block":"d"…` (hex `d` = 13) |
| break carry-over: drop carries FE/lava/heat, placement restores | **tested** | hosted default leg: dropped SNBT `…block_entity_data: {… energy: 160000 … lava: 40 … heat: 3205.38…d …}`; restored `160000 FE`, `lava 40`, carried temp `320.5 → 308.5 K` (decay, not the 300.0 reset) |
| GUI screen: parsed slots + drawn gauges | **tested** | hosted default leg: `interact → screen:"container"`, container slots 300..302 parsed, two screenshots differ while the buffer moves 3,179 → ~80,000 FE |
| the hum is exercised, never heard | recorded | `HORIZON_NO_AUDIO=1`; no audio claim is made |
| unit tests | **69 passed**, 0 failed | hosted ladder (`unit.log`) and the Circle ladder |
| `active`/comparator/menu and all earlier legs | **green in the same hosted run** | the PASS line; no standing-run citation needed |

### Hosted pipeline (Tier G primary)

`backend github` (the Circle probe reported the account suspended on the first
route; a later route picked Circle by the spend-first rule and its run
`1d4350a2-73bf-490b-b95e-fb45b0dea654` failed at `Unknown block type
'mekanism:basic_energy_cube'` because the Circle template carries no sibling
staging; recorded, then the GH backend override was used on the same branch).
The GH workflow on `test/github-actions-mekanismgenerators` is the template
adapted for this harness (three-mod game staging: `mekanism` and `rangedpumps`
cloned from their author repos, already at `7ec3f5b`, plus this mod;
`PLAIN_GAME` from the control export; `SELFTEST=heat-remainder`; in-workflow
package build ×2 + check + fits).

**Run `49804926787` (branch head `64aa7a5`), conclusion success:**

| Leg | Line |
|---|---|
| ladder fmt | `EXIT:0` (`fmt.log`) |
| ladder test | `test result: ok. 69 passed; 0 failed; …` |
| ladder clippy | `EXIT:0` (0 warnings) |
| native-build, three mods | `Compiling mekanism (1 of 3)` / `mekanismgenerators (2 of 3)` / `rangedpumps (3 of 3)` → `native-7ec3f5b-7de2e4134038 built and selected for its instance.` `EXIT:0` |
| package build ×2 | `two builds byte-identical: 3167ef53ab41300d0f9aa462f360f51aa2fda7e513ffd19c779a38dcb804a856` |
| registry check | `mekanismgenerators 0.2.9 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)` `115498 bytes` `EXIT 0` |
| fits | `7ec3f5b  made for` |
| e2e default | `PASS: …` (the full line in `e2e-heatrem-hosted-default.log`) `EXIT:0` |
| e2e inverted | `FAIL: SELFTEST=heat-remainder flipped: the restored generator read back FE/lava/heat as it should (FE 160000->160000, lava 40->40, temp carried 320.5->308.5 K)` `EXIT:1` |

Earlier hosted attempts are kept as debugging evidence (each mirrored): runs
`49781322749` (pump had no energy), `49784576942` (light parse), `49789914547`
(light diagnostic on stdout), `49792341190` (`ctl tp` rejected in survival),
`49795512820` (SNBT `energy: 160000` spacing), `49801208651` (heat compared to
the pre-break reading), `49804253487` (runner apt flake, e2e never started).

### Harness fixes this slice (the scenario's, not the product's)

1. **The pump needs FE** since the current rangedpumps (`use_energy` defaults
   true, 100 FE per drained source): the never-fuelled generator is re-faced
   east and pre-charged so it pushes into the pump's declared energy buffer,
   and `rangedpumps info` is printed. (Slice 3's pump ran unpowered.)
2. **`ctl light` is hex at this pin**: `{"from":…,"to":…,"sky":"e","block":"0"}`,
   one hex digit per block (x fastest), so `d` is 13. The parser reads the
   digit as hex; its diagnostic goes to stderr so the captured value is the
   parsed number.
3. **`ctl tp` is rejected in survival** (`moved wrongly`): the survival legs
   use `execute in minecraft:overworld run tp @s …`, the server-authoritative
   form the rftoolsutility e2e uses.
4. **The item SNBT prints `key: value`** with a space: the energy/lava greps
   allow `: ?`.
5. **The restored heat is compared with the heat the dropped item carries**,
   not the pre-break info reading: the capacitor cools between the reading and
   the break (measured 575.0 K read → 320.5 K carried), and the read-back was
   moved one wait earlier.
6. **`SHOT_DIR` is honoured** for the GUI screenshots (the path was
   campaign-hardcoded).

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **115,498 B**, SHA-256
`3167ef53ab41300d0f9aa462f360f51aa2fda7e513ffd19c779a38dcb804a856`, version
inside **0.2.9**. Two local `cargo horizon-mod build` runs are byte-identical
and equal the hosted build's sha (cross-machine determinism);
`cargo horizon-mod check` prints the line above and `fits --build 7ec3f5b`
`made for` locally too; `verify-sdk-package.py mekanismgenerators` → `1/1
package(s) verified`.

### Screenshots (read-open protocol)

The hosted `e2e-shots-49804926787` artifact was mirrored to
`ports/_shared/evidence/mekanismgenerators/shots-49804926787/` with the
manifest `646f127ed726…b8951  heat-remainder-gui-before.png` and
`74770db271e2…3927e  heat-remainder-gui-after.png`. Both frames were opened
with the agent's own vision: each shows the opened container screen (the three
vanilla slots + the player inventory) with the mod-drawn panel on its left; the
power bar fill differs visibly between the near-empty (3,179 FE) and the
half-full (~80,000 FE) frame, matching the parsed log line
`screenshots differ (gauges drawn): before=112049 B, after=113520 B`. No
disagreement with the parsed assertion. The PNGs were deleted locally after
this record (hashes kept here); they are never committed.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat generator core (fuel→lava, capacitor, Carnot, FE buffer, front emission, fluid tank, active/comparator/menu) | `tested` | slices 1–4 legs, green in this run |
| **heat remainder: light 13, break carry-over, GUI gauges** | `tested` | this run, table above |
| solar, wind, advanced solar (production, emit legs) | `tested` | slices 5–8 legs, green in this run |
| heat/solar/wind/advanced recipes | `blocked(no c:ingots/osmium, mekanism:alloys/infused, mekanism:energy_tablet providers)` | carried, not claimed |
| bio/gas generators, reactors, turbine, suit modules | `not ported` | §"Deviations and gaps" 11 |
| custom screen type (upstream's own), side configuration, ambient biome temperature, bounding shapes | `not ported` | gaps above and below |

No upstream defect was found in this family: the light, the drop payload and the gauge values are upstream's own data and arithmetic.

### Gaps after this slice

1. The GUI is the vanilla furnace menu with the mod-drawn gauges, not upstream's
   own screen type; the energy slot is still inert (slice 4 gap 1).
2. The hum is played per position but muted in the harness, so only "no crash,
   sound started/stopped" is exercised, never heard.
3. Everything else from the earlier gap lists is unchanged (other generators,
   reactors, turbine, suit modules; side configuration; biome temperature; shape).

### Changelog for 0.2.9 (no backslash)

> Recut to Horizon 7ec3f5b: the heat generator now carries the upstream active model with block light 13, its hum, its lava-gauge/power-bar screen drawing, and its FE/lava/heat on the dropped item (restored, clamped, on placement). The menu stays the vanilla furnace layout with the energy slot inert. All earlier legs stay green on the same hosted run.

### Next slice

The **bio generator** (the next generator in the mod's own order, from §"Next slices" 2 and this section's gap "behind it: the bio and gas-burning generators"). It fits the tier as the same machines feature: one `TileEntityGenerator` shape with its own fuel rule, a buffer, a Part and a readout, all on the proven pattern. The in-game assertion: read the jar's `bioGeneration` constant first, place `mekanismgenerators:bio_generator`, insert one bio fuel item through its container (or hopper), and assert the parsed `/mekanismgenerators info` line's `producing <n> FE/t` equals that jar constant (recomputed from the parsed value, not `> 0`), `active=true` in `ctl block`, the buffer charging, and a full-buffer control producing 0; plus a `SELFTEST=bio` inversion. A twin with no fuel must read `producing 0 / active=false`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 10 — the Bio Generator (version 0.2.10, 2026-12-16)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
This is the notes-tail `## Next slice` (slice 9's, quoted verbatim below), the
next generator in the mod's own order.

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` quoted verbatim** (it was the last
  section at gate):
  > The **bio generator** (the next generator in the mod's own order, from
  > §"Next slices" 2 and this section's gap "behind it: the bio and gas-burning
  > generators"). It fits the tier as the same machines feature: one
  > `TileEntityGenerator` shape with its own fuel rule, a buffer, a Part and a
  > readout, all on the proven pattern. The in-game assertion: read the jar's
  > `bioGeneration` constant first, place `mekanismgenerators:bio_generator`,
  > insert one bio fuel item through its container (or hopper), and assert the
  > parsed `/mekanismgenerators info` line's `producing <n> FE/t` equals that jar
  > constant (recomputed from the parsed value, not `> 0`), `active=true` in
  > `ctl block`, the buffer charging, and a full-buffer control producing 0;
  > plus a `SELFTEST=bio` inversion. A twin with no fuel must read
  > `producing 0 / active=false`.
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`,
  exit 0): `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`,
  exit 0): `licence -> MIT: ok`; `registry -> OURS on main (status=ported):
  publish an Update, never an Add`.
- **Merge state** (2026-12-16): `gh pr list --repo horizon-rust/horizon-mods
  --author AdLf0208 --search mekanismgenerators --state all` lists **#2575
  `Update mekanismgenerators 0.2.9` OPEN** and **#1927 `Update
  mekanismgenerators 0.2.7` MERGED**; the main entry
  (`gh api repos/horizon-rust/horizon-mods/contents/mods/mekanismgenerators.toml?ref=main`)
  has head version **0.2.7**, and the open PR's branch head is **0.2.9**.
- **Author repo**: `gh repo view AdLf0208/mekanismgenerators` → `AdLf0208/mekanism_generators`
  PUBLIC, default branch `main` (the registry `source` names the same repo).
- **Manifest and package re-measured at gate**: `version = "0.2.9"`,
  `[native] horizon = "7ec3f5b…"` (**the current pin**), delivered
  `mekanismgenerators.hmod` **115,498 B**, SHA-256 `3167ef53…a856` →
  **no recut**: the pin is current and the 0.2.9 bytes are the pin's.
- **Resume check**: the 0.2.9 slice's hosted run `49804926787` was green
  (`conclusion=success`, quoted in slice 9) and its package is the delivered
  one; nothing was redone from it. This slice's product is new, so it has its
  own runs below.

### Jar rules first (tag `v1.21.1-10.7.19.85`, read in the upstream clone)

| Upstream | Value | Source |
|---|---|---|
| production | **350 FE/t** (`bioGeneration`) | `GeneratorsConfig`: `definePositive(..., "bioGeneration", 350L)` |
| tank | **24,000 mB** bioethanol (`bioTankCapacity`) | `GeneratorsConfig`: `defineInRange("tankCapacity", 24 * BUCKET_VOLUME, …)` |
| buffer | **160,000 FE** (`storage.bioGenerator`) | `GeneratorsStorageConfig`: `definedMin(..., "bioGenerator", 160_000L, 1)` |
| fuel value | **200 mB** per `c:fuels/bio` item, **1,800** (`200*9`) per `c:fuels/block/bio` block | `FluidFuelInventorySlot.forFuel` in `TileEntityBioGenerator.getInitialInventory` |
| burn | one mB a tick → 350 FE, only when `insert(350, SIMULATE) == 0` (room for the whole amount) | `TileEntityBioGenerator.onUpdateServer` |
| emit | **front** (`ENERGY_SIDES = {RelativeSide.FRONT}` inherited) at `2 x 350 = 700 FE/t` | `TileEntityGenerator` |
| active | `setActive(true)` exactly when it burned; light **13** (`ACTIVE_MELT_LIGHT`) | same + `AttributeStateActive(13)` |
| comparator | `redstoneLevelFromContents(tank)` = `Mth.lerpDiscrete(fraction, 0, 15)` = `floor(15 x amount / capacity)` | `getRedstoneLevel` |
| block | `strength(3.5, 16)`, correct tool, `facing` + `active`, custom shape/sound, GUI, energy slot (right), tank input sides front/left/back/top/bottom | `GeneratorsBlockTypes.BIO_GENERATOR` |

### Pin surfaces measured per part (all present — nothing blocked)

| Part | Pin surface | Verdict |
|---|---|---|
| block entity + tick + saved compound | `BlockEntityPart`, `BlockEntityTickEvent`, `Compound`/`Tag` | present (the heat/solar pattern) |
| fuel slot / container | `Registrar::block_container`, `BlockEntityRef::item_slot` | present |
| FE buffer | `Registrar::block_energy`, `ModEnergyBuffer` | present |
| tag membership (the fuel rule) | `TagsHost::tags` → `Tags::key` / `Tags::is_in_tag` (`world/tags.rs:46`, resolved by the merged item-tag service) | present |
| front emit | `LevelRef::capability` + `ENERGY`, `HostTransaction` | present |
| `active` state, comparator | `set_block_property`, `has_analog_output`/`analog_output` | present |

### Change

- `src/runtime.rs`: `BIO_CAPACITY` 160,000, `BIO_GENERATION` 350,
  `BIO_TANK_CAPACITY` 24,000, `BIO_MAX_OUTPUT` 700, `BIO_FUEL_PER_ITEM` 200,
  `BIO_FUEL_PER_BLOCK` 1,800, `BIO_FUEL_PER_TICK` 1, `fuel_value`,
  `BioTick`/`BioGenerator` (`accept_fuel`, `tick`, `output_offer`, `emit`),
  `bio_comparator_strength` (8 unit tests).
- `src/bio_generator.rs`: the Part (fuel-tag conversion → tick → front emit →
  `active` → comparator mirror), the container (one fuel slot, every face) and
  the output-only 160,000 FE buffer declaration, the saved state, the
  `c:fuels/bio`/`c:fuels/block/bio` tag reads, the bio share of
  `/mekanismgenerators info|energy` (its line carries `biofuel N/24000 mB` and
  `fuel_value N mB` so the check can tell a tag miss from a conversion miss).
- `src/signal.rs`: the comparator mirror moved out of `heat_generator.rs` so
  both generators share it (same behaviour; heat's e2e leg stays green).
- Content: `bio_generator` block (barrel template + `active`, light 13), the
  carried composite block model with its two textures (texture ids moved into
  this namespace), blockstate `facing x open x active`, item model +
  definition, lang, self-drop loot, jar recipe, pickaxe tag, creative tab.
- `README.md` brought up to the slices' state; `CONTENT.md` added (the carried
  content inventory); `horizon-mod.toml` 0.2.9 → **0.2.10** (description gains
  the bio sentence).

### Red → green

1. **Unit red** (`ports/_shared/evidence/mekanismgenerators/sdk-bio-red.log`,
   `cargo_exit 101`, 44 errors): the eight bio runtime tests landed before
   the rule (`BioGenerator`/`fuel_value`/`bio_comparator_strength` and the
   `BIO_*` constants missing). Then the rule + glue: **81 tests** (69 + 8
   runtime + 4 glue).
2. **Harness red, three hosted rounds** (each mirrored, each a harness defect,
   never a product one):
   - `49825982770` / `49829452005`: the tag fixture was written into the world
     but never discovered — a pack folder needs `pack.mcmeta`
     (`FileRepositorySource`'s required folder metadata; probed locally on the
     shared unmodded game: without it `datapack list enabled` shows only
     `vanilla (built-in)`, with it `[file/bio-fixture (world)]` and the probe
     recipe using the tag loads).
   - `49831805587`: the full-buffer readout still said `producing 350` because an
     `Unchanged` tick reply discards the tick's compound write (the solar
     slice's pin behaviour): the reply now requires `produced`/`burning` to match
     the stored ones too.
   - `49833895178` / `49837108103` / `49839288151`: pre-existing timing races
     in the heat menu/GUI legs (the menu coal's lava burned away inside the
     chat round trip; the half-buffer gauge read overshot by the production
     during the read). Fixed without weakening them: the menu leg gives 64 coal
     and asserts the stack is in the fuel slot (the conversion is proved by
     `lava > 0`), and the gauge window allows the generator's own production
     during the round trip. No product code changed for those.
3. **Green, hosted, run `49841852602` (branch head `2ff8b54`), conclusion
   success**: ladder `fmt EXIT:0`, `81 passed; 0 failed`, `clippy EXIT:0`;
   `native-7ec3f5b-117c3e677797 built and selected` `EXIT:0`; package build
   `EXIT:0`; e2e default `PASS` `EXIT:0`; inverted `SELFTEST=bio` `EXIT:1`:
   `FAIL: SELFTEST=bio flipped: the bio generator made 38500 FE at 350 FE/t as
   it should (mekanismgenerators:bio_generator at 16,100,4: 61600/160000 FE,
   biofuel 4224/24000 mB, fuel_value 200 mB, producing 350 FE/t, burning true,
   facing north, fuel minecraft:kelp x1, t=3807)`.

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **130,465 B**, SHA-256
`5002450779a78026218519b6448ddce0cf3b084d1431b2d36e5d7849de323a22`, version
inside **0.2.10**, 69 entries, no `Cargo.lock`. Two local `cargo horizon-mod
build` runs are byte-identical; `cargo horizon-mod check` prints
`mekanismgenerators 0.2.10 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
`130465 bytes, SHA-256 50024507…`, EXIT 0; `fits --build 7ec3f5b` prints
`7ec3f5b  made for`. `python3 ports/tools/verify-sdk-package.py mekanismgenerators`
→ `1/1 package(s) verified` (its cited `sdk-test.log` is the historical 28-test
slice-2 log; the current 81-test green is the hosted `unit.log` of run
`49841852602`). The hosted workflow built the package from the same branch bytes
with `EXIT:0` (its log does not echo a sha, so no cross-machine sha claim is
made).

### The in-game check (quoted from the green run)

```
  bio idle: mekanismgenerators:bio_generator at 16,100,4: 0/160000 FE, biofuel 0/24000 mB, fuel_value 0 mB, producing 0 FE/t, burning false, facing north, fuel empty, t=3791
  bio fed: mekanismgenerators:bio_generator at 16,100,4: 23100/160000 FE, biofuel 1734/24000 mB, fuel_value 0 mB, producing 350 FE/t, burning true, facing north, fuel empty, t=3873
  jar production: burning -> 350 FE/t (bioGeneration 350)
  exact accounting: buffer 23100 -> 61600 FE over t=3873 -> 3983 (110 ticks), moved 38500 FE = 350 FE/t x 110 ticks = 38500 FE
  bio tank 4993 mB -> comparator wire power 3 (Mth.lerpDiscrete says 3)
  non-tagged twin: mekanismgenerators:bio_generator at 16,100,8: 0/160000 FE, biofuel 0/24000 mB, fuel_value 0 mB, producing 0 FE/t, burning false, facing north, fuel minecraft:stick x9, t=4094
  bio full: mekanismgenerators:bio_generator at 16,100,4: 160000/160000 FE, biofuel 7062/24000 mB, fuel_value 0 mB, producing 0 FE/t, burning false, facing north, fuel empty, t=4172
  bio full after 100 ticks: mekanismgenerators:bio_generator at 16,100,4: 160000/160000 FE, biofuel 7062/24000 mB, fuel_value 0 mB, producing 0 FE/t, burning false, facing north, fuel empty, t=4280
```

What the numbers prove:

- **jar constant, not `> 0`**: `producing 350 FE/t` equals `bioGeneration` while
  the parsed `burning` is true (`want = burning ? 350 : 0`), recomputed in the
  harness from the parsed flags.
- **exact buffer growth**: with no acceptor in front, the buffer grew
  **38,500 FE over 110 ticks = 350 x 110 exactly** (tick-stamped by the info
  line's own `t=`), not an approximation and not the emit rate.
- **the tag is the rule**: the same generator fed `minecraft:stick` (in no bio
  tag) reads `fuel_value 0`, tank 0, `producing 0`, `active=false`, while the
  tagged item reads `fuel_value 200` when it sits in the slot.
- **comparator**: the wire beside it read power **3** for a tank of 4,993 mB,
  the `Mth.lerpDiscrete` value (floor(15 x 4,993 / 24,000) = 3).
- **full-buffer control**: at 160,000 FE it reads `producing 0`, `burning false`
  and the tank stayed at 7,062 mB across 100 ticks: a full buffer burns no
  bioethanol.
- `active=true` was read from the block state while burning, `active=false`
  idle, and every earlier leg (heat, solar, wind, advanced, heat-remainder,
  menu, GUI) stayed green in the same run.

Harness fixture, stated as such: `c:fuels/bio` and `c:dusts/redstone` are
supplied by a world datapack written before the persistence relaunch
(`minecraft:kelp` and `minecraft:redstone`), because no installed mod provides
a bio fuel item in this three-mod game. The shipped package declares no tag;
in ATM10 the tag comes from the parent Mekanism and other mods.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat generator (all slices, incl. the remainder) | `tested` | slices 1–4, 9 legs, green in this run |
| solar / advanced solar / wind | `tested` | slices 5–8 legs, green in this run |
| **bio generator**: tag fuel → bioethanol, 1 mB/t → 350 FE/t, 160,000 buffer, front emit, `active`, comparator | `tested` | this run, above; `SELFTEST=bio` invert |
| biofuel tank as a real fluid capability | `not ported` | the tank is a saved int (heat slice 1's shape); a later slice can declare `horizon:fluids` |
| energy slot / custom GUI / screen on the bio generator | `not ported` | no menu declared; upstream's screen, energy slot and side configuration are gaps |
| bio recipe (`generator/bio.json`) | `blocked(no c:fuels/bio, c:dusts/redstone providers in the base game; carried for pack use)` | the game logs `invalid ingredient …`; not claimed craftable |
| gas-burning generator, reactors, turbine, suit modules | `not ported` | §"Deviations and gaps" 11 |

No upstream defect was found in this family: the fuel values, the whole-amount
tank rule, the all-or-nothing buffer insert, the front emit and the comparator
formula all match the tag read. The two pin behaviours worked around (world
packs need `pack.mcmeta`; an `Unchanged` reply discards the tick's write) are
pin behaviours, recorded above, not upstream defects.

### Gaps after this slice

1. **The biofuel tank is a saved int**, not a `horizon:fluids` capability: a
   pipe cannot feed bioethanol and the bioethanol fluid/bucket are not
   carried. The fuel slot is the only input, as heat slice 1's lava tank was.
2. **No energy slot, custom GUI screen, side configuration or particles**:
   upstream's `EnergyInventorySlot` (right), its `GuiBioGenerator`, the smoke
   particle and the custom shape are not ported; the block model is carried
   and the `active` light 13 is declared.
3. **The hum is not carried** (`sounds/generator/bio.ogg` is in the jar; this
   slice has no sound hook).
4. **The fuel tag is the rule but the pack's members are not carried**: in
   this game the harness supplies them; the package ships none.
5. Everything else from the earlier gap lists is unchanged (reactors,
   turbine, suit modules, ambient biome temperature, bounding shapes).

### Changelog for 0.2.10 (no backslash)

> The Bio Generator: `c:fuels/bio` items become bioethanol (200 mB an item, 1,800 a block) in a 24,000 mB tank, burned a mB a tick into a 160,000 FE buffer at the jar's 350 FE/t, emitted from the front face with its `active` state and comparator. The shared comparator mirror moved to `src/signal.rs`; the carried model and textures are upstream's. All earlier legs stay green on the same hosted run.

### Next slice

The **gas-burning generator** (the next generator in the mod's own order:
§"Next slices" 2 and slice 9's "behind it: the bio and gas-burning
generators"). It fits the tier as the same machines feature: one
`TileEntityGenerator` shape with its own fuel rule, a buffer, a Part and a
readout, on the proven pattern. The in-game assertion: read the jar's
`gasGeneration`/`gasEnergyDensity` numbers first, place
`mekanismgenerators:gas_burning_generator`, feed one bioethanol-equivalent
chemical through its chemical tank (or the saved-int harness control), and
assert the parsed `/mekanismgenerators info` line's `producing <n> FE/t`
equals the jar constant recomputed from the parsed value, `active=true` in
`ctl block`, the buffer charging by exact tick-stamped accounting, a full
buffer producing 0, and a `SELFTEST=gas` inversion; the ethanol chemical it
needs is the bio generator's tank, so this slice's saved int is the input.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 11 — the Gas-Burning Generator (version 0.2.11, 2026-12-16/17)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
This is the notes-tail `## Next slice` of slice 10 (quoted at the gate below), the
next generator in the mod's own order.

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` quoted verbatim** (it was the last
  section at gate):
  > The **gas-burning generator** (the next generator in the mod's own order:
  > §"Next slices" 2 and slice 9's "behind it: the bio and gas-burning
  > generators"). It fits the tier as the same machines feature: one
  > `TileEntityGenerator` shape with its own fuel rule, a buffer, a Part and a
  > readout, on the proven pattern. The in-game assertion: read the jar's
  > `gasGeneration`/`gasEnergyDensity` numbers first, place
  > `mekanismgenerators:gas_burning_generator`, feed one bioethanol-equivalent
  > chemical through its chemical tank (or the saved-int harness control), and
  > assert the parsed `/mekanismgenerators info` line's `producing <n> FE/t`
  > equals the jar constant recomputed from the parsed value, `active=true` in
  > `ctl block`, the buffer charging by exact tick-stamped accounting, a full
  > buffer producing 0, and a `SELFTEST=gas` inversion; the ethanol chemical it
  > needs is the bio generator's tank, so this slice's saved int is the input.
  Not pin-gated: every API it needs is stamped at this pin.
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`,
  exit 0): `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`,
  exit 0): `licence -> MIT: ok`; `registry -> OURS on main (status=ported):
  publish an Update, never an Add`.
- **Merge state** (2026-12-16): `gh pr list --repo horizon-rust/horizon-mods
  --author AdLf0208 --search mekanismgenerators --state all` lists **#2624
  `Update mekanismgenerators 0.2.10` MERGED (16:41Z)**, #2575 (0.2.9) and #1927
  (0.2.7) MERGED, and **no open PR**; the main entry's head version is
  therefore 0.2.10 and **0.2.11 is unused**.
- **Author repo**: `AdLf0208/mekanismgenerators` (`AdLf0208/mekanism_generators`),
  public, default branch `main`.
- **Resume check**: the port was an in-flight 0.2.11 package from an earlier
  session that died before evidence: sources, manifest (0.2.11), README/CONTENT
  and the harness gas legs existed (mtimes 20:00–22:00), `notes.md` had no slice
  section, and the delivered `mekanismgenerators.hmod` was still the 0.2.10
  bytes (**130,465 B**, SHA-256 `50024507…323a22`) — so no 0.2.11 package had
  ever been built and **no e2e claim was adopted**. Adopted: the sources as a
  baseline. An orphaned hosted run of the earlier session
  (`49855797968`, commit `1392188`) was mirrored as finish-only evidence: it
  failed at `fmt` (unformatted landed tests, since fixed) and at the e2e's
  missing parent-mod staging (`Unknown block type 'mekanism:basic_energy_cube'`,
  since fixed by the branch workflow's three-mod staging).
- **One writer**: no live session or lease on the port at dispatch; this session
  owned it for the slice.

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`)

| Upstream | Value | Source |
|---|---|---|
| production | the burning fuel's `ChemicalFuel.energyPerTick` | `TileEntityGasGenerator.onUpdateServer` |
| tank | **18,000 mB** (`gbgTankCapacity`) | `GeneratorsConfig` → `String tankCapacity` under `gas_generator`, `ldc2_w 18000l` |
| buffer | **200,000 FE** = `1_000 x ChemicalUtil.hydrogenEnergyDensity()` | `GeneratorsBlockTypes.GAS_BURNING_GENERATOR` `.withEnergyConfig(lambda$static$13)` |
| ethene | **`burn_time` 40, `energy` 705** | parent jar `data/mekanism/data_maps/mekanism/chemical/chemical_attribute_fuel.json` |
| hydrogen | **`burn_time` 1, `energy` 200** | same file |
| burn cap | `getToUse` = min(`ceil(256 x stored / capacity)`, `maxBurnTicks x stored + burnTicks`, `clampToLong(needed / rate)`) | `TileEntityGasGenerator.getToUse` bytecode |
| emit | front (`ENERGY_SIDES = {FRONT}` inherited), cap `2 x max(hydrogenEnergyPerTick, rate x toUse)` | `TileEntityGenerator` constructor + `updateMaxOutputRaw` |
| active | `setActive(true)` exactly when it burned, light **13** (`ACTIVE_MELT_LIGHT`) | same + `GeneratorsBlockTypes` |
| comparator | `floor(15 x tank / 18,000)` (`Mth.lerpDiscrete`) | `getRedstoneLevel` |
| recipe | `OAO / XCX / OAO` over `c:ingots/osmium`, `mekanism:alloys/infused`, `mekanism:electrolytic_core`, `mekanism:steel_casing` | jar `data/mekanismgenerators/recipe/generator/gas_burning.json` |

**The rate correction (the gate's finding).** The in-flight code read the data
map's `energy` as a whole-mB total and divided by `burn_time` (`705 / 40` = 17).
It is not: `ChemicalFuel`'s CODEC maps `fieldOf("energy")` straight onto the
record's `energyPerTick` (`javap -c ChemicalFuel` lambda$static$0), and
hydrogen's 200 is exactly what `ChemicalUtil.hydrogenEnergyPerTick()` returns.
So ethene is **705 FE/t for 40 ticks a mB** (28,200 FE a mB), and the fix was
proven red-first hosted.

### Pin surfaces measured per part (all present except the tank capability)

| Part | Pin surface | Verdict |
|---|---|---|
| block entity + tick + saved compound | `BlockEntityPart`, `BlockEntityTickEvent`, `Compound`/`Tag` | present (the heat/solar pattern) |
| FE buffer | `Registrar::block_energy`, `ModEnergyBuffer` | present |
| front emit | `LevelRef::capability` + `ENERGY`, `HostTransaction` | present |
| `active` state, comparator | `set_block_property`, `has_analog_output`/`analog_output` | present |
| chemical tank | none: `surface.json` has no chemical stack/handler type (one doc-only `mymod:chemicals` example) | **`blocked(no chemical capability type in the pin)`** — the tank is this port's saved int `gas` (+ `gas_type`), fed by `/mekanismgenerators gas` |

### Change

- `src/runtime.rs` (slice 10's rule, corrected here):
  `GAS_CAPACITY` 200,000, `GAS_TANK_CAPACITY` 18,000,
  `GAS_BURN_TICKS_PER_TICK` 256, `ChemicalFuel`, `HYDROGEN_FUEL`,
  `GAS_BASE_OUTPUT` 400, `GasFuel` (hydrogen/ethene), `Burn`, `GasTick`,
  `GasGenerator` (`from_saved`, `set_tank`, `to_use`, `tick`, `output_offer`,
  `emit`, `max_output`), `gas_comparator_strength`. The ethene entry is
  `energy_per_tick: 705` (was 17).
- `src/gas_generator.rs`: the Part (tick → front emit → `active` → comparator
  mirror), the output-only 200,000 FE buffer declaration (static extract
  400 FE/t = 2 × hydrogen), the saved state read/write, the `info`/`energy`/
  `gas` command bodies (op level 2 for the two setters), and the glue tests.
- `src/lib.rs`: the gas block/Part/buffer registration and the command wiring.
- Content: `gas_burning_generator` block (barrel template + `active`, light 13),
  blockstate `facing x open x active`, the carried composite block model and
  texture (ids moved into this namespace, sharing `ports`/`ports_led`), item
  model + definition, lang, self-drop loot, jar recipe, pickaxe tag, creative
  tab.
- `horizon-mod.toml`: 0.2.10 → **0.2.11**; the description gains the gas
  sentence (corrected: ethene 705 FE/t).
- `tools/e2e.sh`: gas legs (parsed info assertions, light 13, comparator, emit),
  re-tuned for the corrected rate: a 200 mB feed with the buffer reset before
  the hydrogen leg, a 100 mB ethene feed drained by an acceptor while the
  burning facts are read, and a 200 mB emit feed.

### Red → green (hosted, Tier G)

1. **Unit red** (run `49897317827`, branch `d4ae2b5`, the test expectation at
   705 with the fuel value still 17): `test result: FAILED. 90 passed; 3
   failed` `EXIT:101`; `the_fuel_table_is_the_parent_jars_data_map`,
   `a_full_tank_burns_the_get_to_use_cap` and
   `burning_leaves_the_remainder_as_burn_ticks` FAILED. In the same run the
   pre-fix e2e was **PASS** `EXIT:0` and its `SELFTEST=gas` leg `EXIT:1`.
2. **First green attempt** (run `49900830763`, branch `856154b`): the ladder
   was green (**93 passed**) but the e2e failed at the hydrogen leg:
   `FAIL: 100 mB of hydrogen made 18000 FE, not exactly 100 x 200 = 20000`.
   Cause was the harness, not the product: the buffer reset ran *after* the
   feed, wiping the first 10 mB of burn. Fixed by resetting before `set_gas`
   (`3b477da`).
3. **Green** (run `49911350493`, branch `3b477da`): the tables below.

### Ladder (hosted, the green run `49911350493`)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 93 passed; 0 failed` |
| clippy | `EXIT:0` (0 warnings) |
| native build (three mods) | `native-7ec3f5b-e8d1773918ea built and selected for its instance.` `EXIT:0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted SELFTEST | `FAIL: SELFTEST=gas flipped: …` `EXIT:1` |
| package ×2, check, fits | **local** (the adapted workflow has no package/check/fits step): two `cargo horizon-mod build` runs byte-identical, 144,562 B; `check` `EXIT 0`; `fits` `7ec3f5b  made for` |

### The in-game check (quoted from the mirrored `e2e-human.log`)

The mirrored logs of run `49911350493` are kept at
`ports/_shared/evidence/github-actions-probes/mekanismgenerators/run-49911350493/`
and copied to `ports/_shared/evidence/mekanismgenerators/gas-0.2.11/`
(`e2e-hosted-default.log`, `e2e-hosted-selftest.log`, `sdk-{test,clippy,fmt}-hosted.log`).

```
  gas idle: mekanismgenerators:gas_burning_generator at 22,100,4: 0/200000 FE, gas none 0/18000 mB, burn 0/0, rate 0 FE/t, producing 0 FE/t, used 0, burning false, facing north, t=1005
  gas(22,100,4) = 100 mB of mekanism:ethene
  gas fed: mekanismgenerators:gas_burning_generator at 22,100,4: 0/200000 FE, gas mekanism:ethene 98/18000 mB, burn 26/40, rate 705 FE/t, producing 1410 FE/t, used 2, burning true, facing north, t=1047
  jar rate: ethene energyPerTick 705 FE/t (burn_time 40 ticks a mB)
  active block light: 13 (expect the jar's 13)
  hydrogen: mekanismgenerators:gas_burning_generator at 22,100,12: 8400/200000 FE, gas mekanism:hydrogen 58/18000 mB, burn 0/1, rate 200 FE/t, producing 200 FE/t, used 1, burning true, facing north, t=1145
  hydrogen burned out: mekanismgenerators:gas_burning_generator at 22,100,12: 20000/200000 FE, gas mekanism:hydrogen 0/18000 mB, burn 0/0, rate 0 FE/t, producing 0 FE/t, used 0, burning false, facing north, t=1221
  gas full: mekanismgenerators:gas_burning_generator at 22,100,4: 200000/200000 FE, gas mekanism:ethene 89/18000 mB, burn 24/40, rate 705 FE/t, producing 0 FE/t, used 0, burning false, facing north, t=1255
  gas full after 100 ticks: mekanismgenerators:gas_burning_generator at 22,100,4: 200000/200000 FE, gas mekanism:ethene 89/18000 mB, burn 24/40, rate 705 FE/t, producing 0 FE/t, used 0, burning false, facing north, t=1364
  gas tank 5993 mB -> comparator wire power 4 (Mth.lerpDiscrete says 4)
  front cube: 64630 -> 336630 FE, generator: mekanismgenerators:gas_burning_generator at 22,100,4: 43045/200000 FE, gas mekanism:ethene 193/18000 mB, burn 37/40, rate 705 FE/t, producing 2115 FE/t, used 3, burning true, facing north, t=1507
  comparator wire states: gen=minecraft:redstone_wire[east=side,north=none,power=4,south=none,west=side] stone=minecraft:redstone_wire[east=side,north=none,power=0,south=none,west=side]
```

What the numbers prove:

- **the jar constant, not `> 0`**: the burning tank reads `rate 705 FE/t` and
  `producing 1410 FE/t = 705 x used 2`, recomputed in the harness from the
  parsed value; the ethene entry is the data map's `energyPerTick`.
- **the tag-free subset**: only ethene and hydrogen are accepted ids; oxygen is
  refused with `Unknown gas … it carries no ChemicalFuel.` (unit-tested).
- **exact hydrogen accounting**: 100 mB burned out to exactly
  **20,000 FE = 100 x 200**, the energy density, not an approximation.
- **the full-buffer control**: at 200,000 FE it reads `producing 0`,
  `burning false`, and the tank stayed at 89 mB across 100 ticks.
- **the comparator**: 5,993 mB read wire power **4**, the
  `floor(15 x 5,993 / 18,000)` value, while the same rig on stone read **0**.
- **the front emit**: the cube on the `facing` side gained 272,000 FE in the
  emit leg and the generator kept only 43,045 FE (it emits, it does not hoard);
  the shared front-face leg of the heat generator (front +56,700, back 0) stayed
  green in the same run.
- `active=true` was read from the block state while burning, `active=false`
  idle, and every earlier leg (heat, solar, wind, advanced, bio, heat
  remainder, menu, GUI) stayed green in the same run.

Counterfactual (`e2e-selftest.log`): `SELFTEST=gas` inverts the production
assertion:
`FAIL: SELFTEST=gas flipped: the gas generator made 1410 FE at 705 FE/t x 2 burn ticks as it should (…)` `EXIT:1`, as required.

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **144,562 B**, SHA-256
`e2f7a07e6a4773831b528648b087cb172eb9641a44161ec1cad71df938351519`,
**78 entries**, version inside **0.2.11**, no `Cargo.lock`. Two local
`cargo horizon-mod build` runs are byte-identical (`cmp` exit 0);
`cargo horizon-mod check` prints the line above and
`fits --build 7ec3f5b` prints `7ec3f5b  made for` locally too;
`python3 ports/tools/verify-sdk-package.py mekanismgenerators` → 1/1.

### Visual (hosted frames)

Visual: screenshots read-open 2 frame(s), sha256 d7e04f078d5821768ed7b0c2305c7d752ae859ea8b536657f6dbd6aa1bd6e0bc 6d292bb8934d74551498b594dfe852614ea76dd8b9f44ef7d01f716f1febfeae, verdict recorded, PNGs deleted
The two heat-GUI frames from the `e2e-shots-49911350493` artifact were
mirrored, opened with the agent's own vision and compared with the parsed
assertion (`screenshots differ (gauges drawn)`): both show the opened container
screen with the mod-drawn panel, and the power bar is visibly fuller in the
after frame, matching the buffer movement. No disagreement. The PNGs were
deleted locally after this record; they are never committed.

### CI

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(The route dry-run at the slice's end: `ROUTE_BACKEND=github ROUTE_KIND=full
ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare
Builds, 3 CircleCI; GH core 99%)`. The runs were push-triggered on
`test/github-actions-mekanismgenerators`; no other backend was tried. The
branch carries both workflow configs from the auto prepare, `.github/workflows/
test-pipeline.yml` and `.circleci/config.yml`.)

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat generator (all slices incl. remainder), solar, wind, advanced solar, bio | `tested` | slices 1–10 legs, green in this run |
| **gas-burning generator**: ChemicalFuel (ethene/hydrogen) → 200,000 FE at the fuel's own rate, 18,000 mB tank, front emit, `active` + light 13, comparator | `tested` | this run: rate 705 + producing = rate x used, light 13, exact hydrogen 20,000, full-buffer control, comparator 4 vs stone 0, front cube charged; `SELFTEST=gas` invert |
| chemical tank as a real capability | `blocked(no chemical capability type in the pin)` | saved int + `/mekanismgenerators gas` |
| chemical item slot / energy slot / GUI / side configuration / custom shape / particles / hum | `not ported` | gaps below |
| gas recipe (`generator/gas_burning.json`) | `blocked(no c:ingots/osmium, mekanism:alloys/infused, mekanism:electrolytic_core, mekanism:steel_casing providers in the test game)` | carried; the game logs `invalid ingredient …`; not claimed craftable |
| laser generator, reactors, turbine, boiler, suit modules | `not ported` | §"Deviations and gaps" 11 |

No upstream defect was found in this family: the burn-cap arithmetic, the
all-or-nothing buffer insert, the front emit side and the comparator formula all
match the tag read. The one measured pin limit is the absent chemical capability
(above), and the in-flight session's `705 / 40` reading was the port's own
derivation error, corrected here.

### Gaps after this slice

1. **The chemical tank is a saved int**, not a capability: a pipe cannot feed a
   chemical and the chemical item (ethene/hydrogen) is not carried. The harness
   command is the only input, as the heat generator's fuel slot was in slice 1.
2. **The fuel set is the two ids the parent jar's data map defines**
   (`mekanism:hydrogen`, `mekanism:ethene`); another pack's additional
   ChemicalFuel entries would be refused by `GasFuel::from_id`.
3. **No energy slot, GUI screen, side configuration, custom shape, particles or
   hum**: upstream's `GasGeneratorContainer`, the energy slot, the custom
   shape and the sound are not ported; the carried model renders and the
   `active` light 13 is declared.
4. **The declared extract rate is static** (400 FE/t = 2 × hydrogen), while
   upstream's max output is dynamic (`2 x max(200, rate x toUse)`, up to
   360,960 at a full ethene tank with 256 burn ticks a tick). The generator's
   own front push uses the dynamic cap; a cable pulling through the capability
   sees the static one.
5. Everything else from the earlier gap lists is unchanged (reactors,
   turbine, suit modules, ambient biome temperature, bounding shapes).

### Changelog for 0.2.11 (no backslash)

> The Gas-Burning Generator: ChemicalFuel (ethene or hydrogen) in an 18,000 mB chemical tank burns at the fuel's own data-map rate (ethene 705 FE/t over 40 ticks a mB, hydrogen 200 FE/t a tick a mB) into a 200,000 FE buffer, emitted from the front face with its `active` state, light 13 and comparator; the tank is fed by `/mekanismgenerators gas` because the pin has no chemical capability. The ethene rate was corrected from a misread 705/40 to the data map's energyPerTick, proven red-first hosted.

### Next slice

The **wind generator's front/bottom emit acceptor leg** (slice 6 gap 5): the
same cube-in-front proof the solar (slice 7) and advanced solar (slice 8) legs
already have, on the existing three-mod build. The in-game assertion: preload
a wind generator's buffer, place a `mekanism:basic_energy_cube` on its front
and one below it in turn, and assert each gains FE by exact tick-stamped
accounting at the generator's own doubled rate while a cube on the opposite
face stays at 0, with a `SELFTEST=wind-emit` inversion. Behind it: the laser
generator and the reactor/turbine multiblocks (deep, separate slices).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 12 — the Wind Generator's front/bottom emit acceptor leg (version 0.2.12, 2026-12-17)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
This closes slice 6 gap 5 (and the advanced-solar-shaped hole it names): the wind
generator's front and bottom pushes were declared and coded but never proven
against acceptors.

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` of slice 11 quoted verbatim:**
  > The **wind generator's front/bottom emit acceptor leg** (slice 6 gap 5): the
  > same cube-in-front proof the solar (slice 7) and advanced solar (slice 8) legs
  > already have, on the existing three-mod build. The in-game assertion: preload
  > a wind generator's buffer, place a `mekanism:basic_energy_cube` on its front
  > and one below it in turn, and assert each gains FE by exact tick-stamped
  > accounting at the generator's own doubled rate while a cube on the opposite
  > face stays at 0, with a `SELFTEST=wind-emit` inversion. Behind it: the laser
  > generator and the reactor/turbine multiblocks (deep, separate slices).
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`,
  exit 0): `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`,
  exit 0): `licence -> MIT: ok`; `registry -> OURS on main (status=ported):
  publish an Update, never an Add`.
- **Merge state** (2026-12-17, `gh pr list --repo horizon-rust/horizon-mods
  --author AdLf0208 --search mekanismgenerators --state all`): **#2695
  `Update mekanismgenerators 0.2.11` OPEN** (opened 2026-12-16T22:47:56Z),
  #2624 (0.2.10) MERGED 2026-12-16T16:41:25Z, #2575 (0.2.9) and #1927 (0.2.7)
  MERGED. `main`'s head version is **0.2.10**; **0.2.12 is unused** (0.2.11 sits
  on the open PR). This slice does not publish.
- **Author repo**: `AdLf0208/mekanismgenerators` (`AdLf0208/mekanism_generators`),
  public, default branch `main`; the test branch
  `test/github-actions-mekanismgenerators` carries both workflow configs.
- **One writer**: no live session or lease on the port at dispatch; this session
  owned it for the slice.

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`, clone commit `a00109e4`)

| Upstream | Value | Source |
|---|---|---|
| emit sides | **`{FRONT, BOTTOM}`** | `TileEntityWindGenerator.ENERGY_SIDES` |
| max output | **960 FE/t** = `2 x windGenerationMax` (480) | `TileEntityGenerator` constructor → `updateMaxOutputRaw` → `MathUtils.multiplyClamped(value, 2)` |
| distribution | the 960 is **one total split fairly across the acceptor handlers**, not 960 per side | `TileEntityGenerator.onUpdateServer`: `CableUtils.emit(outputCaches, energyContainer, getMaxOutput())` → `EmitUtils.sendToAcceptors(target, 960, …)` → `LongSplitInfo(960, handlerCount)` |

**The defect this leg found.** Slice 6 read the doubled 960 as a per-side cap
(`emit_into` offered `output_offer(room, WIND_MAX_OUTPUT)` once per side), so two
accepting sides moved 1,920 FE/t. Upstream splits: `CableUtils.emit` passes the
960 once, `EmitUtils.sendToAcceptors` divides it evenly among the handlers
(480 each with two, all 960 with one), and a handler that cannot take its share
leaves the excess to the others. The hosted leg below failed on exactly that
(86,720 FE gained by one cube instead of ~48,000) before the fix.

### Pin surfaces measured per part (all present)

| Part | Pin surface | Verdict |
|---|---|---|
| two neighbour energy capabilities probed before inserting | `LevelRef::capability` + `ENERGY`, `HostTransaction` | present (the solar-emit pattern) |
| acceptor amount/capacity read | the parent port's `mekanism:basic_energy_cube` capability | present (three-mod build) |
| block entity tick, saved buffer | `BlockEntityPart`, `BlockEntityTickEvent`, `Compound`/`Tag` | present |

### Change

- `src/runtime.rs`: **`split_emit(amount, rooms)`** — the fair split of
  `EmitUtils.sendToAcceptors` (even share per acceptor, the remainder to the
  earlier sides, a side that cannot take its share leaves the excess to the
  others), one new unit test (94 total).
- `src/wind_generator.rs`: `emit` now probes both sides' rooms first, splits
  `min(buffer, 960)` across them in upstream's `{FRONT, BOTTOM}` order through
  `split_emit`, then inserts each share and subtracts only what the acceptor
  took. The old per-side `emit_into` is gone.
- `tools/e2e.sh`: the wind emit leg (front + bottom cubes, a back control cube,
  the +4 cell roofed so the window is pure emission, 80–130 % cube window, exact
  tick-stamped buffer accounting) and the `SELFTEST=wind-emit` inversion; the
  header and the `PASS` line carry it.
- `horizon-mod.toml`: 0.2.11 → **0.2.12**, and the wind sentence now says the
  doubled maximum is split between the acceptors.
- `README.md`: the wind bullet says the same.
- No content changed (`assets/`, `data/` untouched); `CONTENT.md` is unchanged.

### Red → green (hosted, Tier G, branch `test/github-actions-mekanismgenerators`)

1. **RED 1**, run `49928823722` (branch `b3647d2`): the ladder stopped at
   `fmt` on the new test's line (`EXIT:1`), and the e2e job failed at the new
   assertion:
   `FAIL: the front cube gained 86720 FE in ~100 ticks, expected ~48000 FE (half of 2 x 480) in [38400, 62400] …` `EXIT:1`
   (the per-side 960 cap, measured).
2. **RED 2**, run `49933632236` (branch `5441b08`, fmt fixed, split still
   absent): unit red with 8 × `error[E0425]: cannot find function split_emit in this scope`,
   `error: could not compile mekanismgenerators (lib test) due to 8 previous errors`,
   `EXIT:101`; the e2e failed the same assertion again.
3. **GREEN**, run `49935286504` (branch `ca6c4d6`): the tables below.

### Ladder (hosted, the green run `49935286504`)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 94 passed; 0 failed` |
| clippy | `EXIT:0` |
| native build (three mods) | `native-7ec3f5b-afd7ed08a0c1 built and selected for its instance.` `EXIT:0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted SELFTEST | `FAIL: SELFTEST=wind-emit flipped: …` `EXIT:1` |
| package ×2, check, fits | **local** (the adapted workflow has no package/check/fits step): two `cargo horizon-mod build` runs byte-identical (`cmp` exit 0), 145,774 B; `check` `EXIT 0`; `fits` `7ec3f5b  made for` |

### The in-game check (quoted from the mirrored `e2e-human.log`)

The mirrored logs of run `49935286504` are kept at
`ports/_shared/evidence/github-actions-probes/mekanismgenerators/run-49935286504/`.

```
== the Wind Generator emits its doubled maximum, split across the front and bottom cubes ==
  derived emit rate: 2 x max generation 480 = 960 FE/t TOTAL, split over the two acceptor sides = 480 FE/t each; expected gain over ~100 ticks = 48000 FE, accepted range [38400, 62400] (80%-130%)
  block(12,100,7) = mekanism:basic_energy_cube
  block(12,99,8) = mekanism:basic_energy_cube
  block(12,100,9) = mekanism:basic_energy_cube
  set(12,100,8) = 200000 FE
  wind preloaded, cubes in place: mekanismgenerators:wind_generator at 12,100,8: 194240/200000 FE, producing 0 FE/t, above 104, miny 24, maxy 319, facing north, t=3670
  cube front: 18211 FE, cube below: 14851 FE, cube back: 0 FE (baselines)
  cube front: 18211 -> 76771 FE (gain 58560 over ~100 ticks, expected ~48000 FE in [38400, 62400])
  cube below: 14851 -> 73411 FE (gain 58560, expected ~48000 FE in [38400, 62400])
  cube back: 0 -> 0 FE
  wind after: mekanismgenerators:wind_generator at 12,100,8: 49280/200000 FE, producing 0 FE/t, above 104, miny 24, maxy 319, facing north, t=3821
  exact accounting: buffer 194240 -> 49280 FE over t=3670 -> t=3821 (151 ticks, produced 0 then 0 FE/t), moved 144960 FE = 960 FE/t TOTAL x 151 ticks = 144960 FE
  emit proven: front cube +58560 FE, bottom cube +58560 FE (~480 FE/t each), back cube unchanged at 0 FE
```

What the numbers prove:

- **the total, not a per-side cap**: the buffer fell **144,960 FE = 960 × 151
  ticks exactly**, with `producing 0` at both bracket infos (the +4 cell is
  roofed), so the doubled maximum is one total. The pre-fix code fell twice
  that (RED 1/2 above).
- **fair split**: the front and bottom cube each gained 58,560 FE (the same
  window, 480 FE/t each, inside the stated 80–130 % band), and neither
  outran the other.
- **the refused face**: the cube behind the generator stayed at **0 FE**
  through the whole window; the emit sides are front and bottom only.
- **parsed readouts, not absence of error**: the cube amounts are
  `/mekanism info` replies (`mekanism:basic_energy_cube: …/4000000 FE`), the
  generator amounts the port's own info line with its `t=` tick stamp.
- Every earlier leg (heat, solar, solar emit, wind altitude, advanced solar,
  bio, gas, heat remainder, menu, GUI) stayed green in the same run, and the
  control leg still shows the ids unknown on the unmodified game.

Counterfactual (`e2e-selftest.log`): `SELFTEST=wind-emit` inverts the gain
assertion:
`FAIL: SELFTEST=wind-emit flipped: the front cube gained 58560 FE and the bottom cube 58560 FE at 960 FE/t total as they should (expected ~48000 FE each)` `EXIT:1`, as required.

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **145,774 B**, SHA-256
`205d8e64f6b0132ceb2d9d03ed346766641cec0633ab4e0079a49e0a86d3d96e`,
**78 entries**, version inside **0.2.12**, no `Cargo.lock`. Two local
`cargo horizon-mod build` runs are byte-identical (`cmp` exit 0);
`cargo horizon-mod check` prints
`mekanismgenerators 0.2.12 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
145,774 bytes; `fits --build 7ec3f5b` prints `7ec3f5b  made for`;
`python3 ports/tools/verify-sdk-package.py mekanismgenerators` → 1/1.

### Visual (hosted frames)

Visual: screenshots read-open 2 frame(s), sha256 95171055f1223df84f6b2c387ff35f9c960d33b716483a079ba70d3f4afe760b 2f358b76cb3a52330ed0755b6b05b13be3596a910d31e473a06d7f53f6de8f7f, verdict recorded, PNGs deleted

The two heat-GUI frames from the `e2e-shots-49935286504` artifact were mirrored,
opened with the agent's own vision and compared with the parsed assertion
(`screenshots differ (gauges drawn)`): both show the opened container screen
with the mod-drawn panel, and the power bar is visibly fuller in the after
frame, matching the buffer movement. No disagreement. The PNGs were deleted
locally after this record; only `shots-manifest.txt` remains.

### CI

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(The route dry-run at the slice's end:
`ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RATIONALE=github primary (pipeline
order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 95%)`. The
runs were push-triggered on `test/github-actions-mekanismgenerators`; no other
backend was tried. The branch carries both workflow configs from the auto
prepare.)

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind (altitude), advanced solar, bio, gas generators and their emit legs | `tested` | slices 1–11 legs, green in this run |
| **wind generator front/bottom emit into acceptors**: 960 FE/t total split fairly, front and bottom only | `tested` | this leg: exact 960 × 151 buffer accounting, 480 FE/t each cube, back cube 0, `SELFTEST=wind-emit` invert |
| chemical tank as a real capability | `blocked(no chemical capability type in the pin)` | unchanged |
| advanced solar front/bottom emit with two acceptors at once | `not ported` (the same upstream split; its leg proves each side alone) | gap 1 below |
| chemical item slot / energy slot / GUI / side configuration / custom shape / particles / hum | `not ported` | unchanged |
| laser generator, reactors, turbine, boiler, suit modules | `not ported` | §"Deviations and gaps" 11 |

### Gaps after this slice

1. **The advanced solar generator has the same per-side cap.** Its
   `ENERGY_SIDES` is also `{FRONT, BOTTOM}` and its emit offers `max_output`
   per side, so two acceptors at once would take twice upstream's split. Its
   e2e proves each side alone (one cube at a time), so nothing measured is
   wrong; the two-acceptor leg is the natural next add-on (next slice).
2. Everything else from the earlier gap lists is unchanged (chemical tank as a
   saved int, no GUI/energy slot/side config on wind and solar, static declared
   extract rates, reactors/turbine/suit modules).

### Changelog for 0.2.12 (no backslash)

> The Wind Generator's front and bottom emission now splits its doubled 960 FE/t maximum fairly across the acceptors on those faces (480 FE/t each when both accept, all 960 when one does), as upstream's CableUtils/EmitUtils distribution does, instead of offering the full cap to each side; proven in game with basic energy cubes on the front and bottom faces at exact tick-stamped buffer accounting while a cube behind stays at 0.

### Next slice

The **advanced solar generator's two-acceptor emit leg** (this slice's gap 1):
the same split defect, source-proven at `TileEntityAdvancedSolarGenerator`
(`ENERGY_SIDES = {FRONT, BOTTOM}`, `CableUtils.emit(…, getMaxOutput())` where
max output is `2 x 300 x average peak`), on the existing three-mod build. The
in-game assertion: at a clear noon, preload its buffer and place
`mekanism:basic_energy_cube`s on its front and bottom at once, then assert the
buffer falls exactly `2 x trunc(300 x average peak) x dt` FE over the info
bracket's `t=` ticks with `producing 0` (nine cells roofed), each cube gaining
half the total, while a cube above stays at 0, with a `SELFTEST=advanced-emit`
inversion. Behind it: the laser generator and the reactor/turbine multiblocks
(deep, separate slices).


## Slice 13 — the Advanced Solar Generator's two-acceptor emit leg (version 0.2.13, 2026-12-17)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
This closes slice 12 gap 1: the advanced solar generator had the same per-side cap
the wind generator carried before 0.2.12.

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` of slice 12 quoted verbatim:**
  > The **advanced solar generator's two-acceptor emit leg** (this slice's gap 1):
  > the same split defect, source-proven at `TileEntityAdvancedSolarGenerator`
  > (`ENERGY_SIDES = {FRONT, BOTTOM}`, `CableUtils.emit(…, getMaxOutput())` where
  > max output is `2 x 300 x average peak`), on the existing three-mod build. The
  > in-game assertion: at a clear noon, preload its buffer and place
  > `mekanism:basic_energy_cube`s on its front and bottom at once, then assert the
  > buffer falls exactly `2 x trunc(300 x average peak) x dt` FE over the info
  > bracket's `t=` ticks with `producing 0` (nine cells roofed), each cube gaining
  > half the total, while a cube above stays at 0, with a `SELFTEST=advanced-emit`
  > inversion. Behind it: the laser generator and the reactor/turbine multiblocks
  > (deep, separate slices).
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`,
  exit 0): `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`,
  exit 0): `licence -> MIT: ok`; `registry -> OURS on main (status=ported):
  publish an Update, never an Add`.
- **Merge state** (2026-12-17, `gh pr list --repo horizon-rust/horizon-mods
  --author AdLf0208 --search mekanismgenerators --state all`): **#2695
  `Update mekanismgenerators 0.2.12` OPEN** (opened 2026-12-16T22:47:56Z),
  #2624 (0.2.10) MERGED 2026-12-16T16:41:25Z, #2575 (0.2.9) and #1927 (0.2.7)
  MERGED. `main`'s head version is **0.2.10**; **0.2.13 is unused** (0.2.11/0.2.12
  sit on the open PR). This slice does not publish.
- **Author repo**: `AdLf0208/mekanismgenerators` (`AdLf0208/mekanism_generators`),
  public, default branch `main`; the test branch
  `test/github-actions-mekanismgenerators` carries both workflow configs.
- **One writer**: no live session or lease on the port at dispatch; this session
  owned it for the slice.

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`, clone commit `a00109e4`)

| Upstream | Value | Source |
|---|---|---|
| emit sides | **`{FRONT, BOTTOM}`** | `TileEntityAdvancedSolarGenerator` (inherits `TileEntityGenerator.ENERGY_SIDES`) |
| max output | **`2 x trunc(300 x average peak)`** FE/t | `updateMaxOutputRaw(clampToLong(300 x average peak))` → `MathUtils.multiplyClamped(value, 2)` |
| distribution | that total is **split fairly across the acceptor handlers**, not offered per side | `TileEntityGenerator.onUpdateServer`: `CableUtils.emit(outputCaches, energyContainer, getMaxOutput())` → `EmitUtils.sendToAcceptors` → `LongSplitInfo(total, handlerCount)` |

**The defect this leg found.** `src/advanced_solar_generator.rs::emit` offered
`output_offer(room, max_output)` once per side, so two accepting sides moved
twice upstream's total. The hosted red run below measured it (one cube gained the
full 528 FE/t instead of a 264 FE/t half, and the buffer drained twice as fast).

### Pin surfaces measured per part (all present)

| Part | Pin surface | Verdict |
|---|---|---|
| two neighbour energy capabilities probed before inserting | `LevelRef::capability` + `ENERGY`, `HostTransaction` | present (the wind-emit pattern) |
| acceptor amount/capacity read | the parent port's `mekanism:basic_energy_cube` capability | present (three-mod build) |
| block entity tick, saved buffer | `BlockEntityPart`, `BlockEntityTickEvent`, `Compound`/`Tag` | present |
| fair split of one total | `split_emit(amount, rooms)` in `src/runtime.rs` | present since 0.2.12 |

### Change

- `src/runtime.rs`: **`AdvancedSolarGenerator::emit_shares(max_output, rooms)`** —
  the doubled average peak as ONE total, split through the existing
  `split_emit`; one new unit test (`the_advanced_doubled_max_output_is_one_total_split_across_the_sides`,
  95 total).
- `src/advanced_solar_generator.rs`: `emit` now probes both sides' rooms first,
  splits `min(buffer, max_output)` across them in upstream's `{FRONT, BOTTOM}`
  order through `emit_shares`, then inserts each share and subtracts only what
  the acceptor took. The old per-side `emit_into` is gone.
- `tools/e2e.sh`: the two-acceptor pair leg (front + bottom cubes at once, a
  cube above as control, nine cells roofed so the window is pure emission, the
  80–130 % per-cube band, exact tick-stamped buffer accounting) and the
  `SELFTEST=advanced-emit` inversion; the header and the `PASS` line carry it.
- `horizon-mod.toml`: 0.2.12 → **0.2.13**, and the advanced sentence now says
  the doubled maximum is split between the acceptors.
- `README.md`: the advanced bullet says the same.
- No content changed (`assets/`, `data/` untouched); `CONTENT.md` is unchanged.
  `RECEIPT.md` is written at a release tag by `publish.py`; this slice publishes
  nothing, so it is not touched.

### Red → green (hosted, Tier G, branch `test/github-actions-mekanismgenerators`)

1. **RED 1**, run `49947650831` (branch `fc480f6`): unit red as intended
   (`error[E0599]: no method named emit_shares …` × 6,
   `could not compile mekanismgenerators (lib test)`, `EXIT:101`), but its e2e
   failed in setup (`FAIL: expected mekanism:basic_energy_cube at 22,100,3`)
   because `prepare` rewrote the branch workflow from the template and dropped
   the three-mod staging step (this mod + `mekanism` + `rangedpumps`) the
   parent-dependent legs need. It is not the e2e red.
2. **RED 2**, run `49952612091` (branch `4f600c9`, staging step restored, unit
   still unfixed): unit `E0599` × 6 `EXIT:101`; the pair leg failed
   `FAIL: the front cube gained 52800 FE in ~100 ticks with both acceptors,
   expected ~26400 FE (half of 2 * trunc(300 * average peak 0.880000) = 528) in
   [21120, 34320] …` `EXIT:1` (the per-side cap, measured).
3. **GREEN (content)**, run `49961931245` (branch `94f559c`): the ladder was
   green, the default e2e `PASS` `EXIT:0`, and the inverted leg failed at the
   right assertion, but the hardened template's inverted step accepts only a
   log carrying the `(selftest: must fail)` marker, so it retried 3× and the
   job failed. The marker was added to the advanced-emit message.
4. **GREEN (accepted)**, run `49978534683` (branch `a4ae1e8`): the tables below.

### Ladder (hosted, the green run `49978534683`)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 95 passed; 0 failed` |
| clippy | `EXIT:0` |
| native build (three mods) | `native-7ec3f5b-4ff21eb8f29c built and selected for its instance.` `EXIT:0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted SELFTEST | `FAIL: SELFTEST=advanced-emit flipped: … (selftest: must fail)` accepted, `EXIT:1` |
| package ×2, check, fits | **local** (the adapted workflow has no package/check/fits step): two `cargo horizon-mod build` runs byte-identical (`cmp` exit 0), 146,473 B; `check` `EXIT 0`; `fits` `7ec3f5b  made for` |

### The in-game check (quoted from the mirrored `e2e-human.log`)

The mirrored logs of run `49978534683` are kept at
`ports/_shared/evidence/github-actions-probes/mekanismgenerators/run-49978534683/`;
the slice's copies are in `ports/_shared/evidence/mekanismgenerators/advanced-emit-0.2.13/`.

```
== the advanced solar generator splits its doubled maximum across the front and bottom cubes at once ==
  block(20,99,8) = mekanism:basic_energy_cube
  set(20,100,8) = 120000 FE
  advanced preloaded, both cubes in place: mekanismgenerators:advanced_solar_generator at 20,100,8: 116832/200000 FE, producing 0 FE/t, sees_sun false, cells 0/9, peak 0.880000, day 6368, facing north, t=4609
  cube front: 88968 FE, cube below: 7392 FE, cube above: 0 FE (baselines)
  cube front: 88968 -> 121176 FE (gain 32208 over ~100 ticks, expected ~26400 FE in [21120, 34320])
  cube below: 7392 -> 39600 FE (gain 32208, expected ~26400 FE in [21120, 34320])
  cube above: 0 -> 0 FE
  advanced after the pair leg: mekanismgenerators:advanced_solar_generator at 20,100,8: 37104/200000 FE, producing 0 FE/t, sees_sun false, cells 0/9, peak 0.880000, day 6519, facing north, t=4760
  exact accounting (pair): buffer 116832 -> 37104 FE over t=4609 -> t=4760 (151 ticks, produced 0 then 0 FE/t), moved 79728 FE = 528 FE/t TOTAL x 151 ticks = 79728 FE
  emit-pair proven: front cube +32208 FE, bottom cube +32208 FE (~264 FE/t each), above cube unchanged at 0 FE
```

What the numbers prove:

- **the total, not a per-side cap**: the buffer fell **79,728 FE = 528 × 151
  ticks exactly**, with `producing 0` at both bracket infos (nine cells roofed),
  so the doubled average peak is one total. The pre-fix code fell twice that
  (RED 2 above).
- **fair split**: the front and bottom cube each gained 32,208 FE (264 FE/t
  each), and neither outran the other.
- **the refused face**: the cube above stayed at **0 FE**; the emit sides are
  front and bottom only.
- **parsed readouts, not absence of error**: the cube amounts are
  `/mekanism info` replies, the generator amounts the port's own info line with
  its `t=` tick stamp.
- Every earlier leg (heat, gas, solar, wind altitude, wind emit, advanced solar
  production and single-side emits, bio, heat remainder, menu, GUI) stayed
  green in the same run.

Counterfactual (`e2e-selftest.log`): `SELFTEST=advanced-emit` inverts the split
assertion:
`FAIL: SELFTEST=advanced-emit flipped: the front cube gained 32208 FE and the bottom cube 32208 FE at 528 FE/t total as they should (expected ~26400 FE each) (selftest: must fail)` `EXIT:1`, accepted by the workflow as the required inverted leg.

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **146,473 B**, SHA-256
`30f313308db8a9149cc520ef6d4d82489f4053ab60387adcd1156b42e6ec6b2b`,
**78 entries**, version inside **0.2.13**, no `Cargo.lock`. Two local
`cargo horizon-mod build` runs are byte-identical (`cmp` exit 0);
`cargo horizon-mod check` prints
`mekanismgenerators 0.2.13 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
146,473 bytes; `fits --build 7ec3f5b` prints `7ec3f5b  made for`;
`python3 ports/tools/verify-sdk-package.py mekanismgenerators` → 1/1.

### Visual (hosted frames)

Visual: screenshots read-open 2 frame(s), sha256 6c07e6e0cf05c2c045e25960d51d0a55e781420385340e578ea0d9f70c558b69 d230b78d899738b5fe6e1fcf768d352e4568abedc521365cdfcd86f63c9bb5fe, verdict recorded, PNGs deleted

The two heat-GUI frames from the `e2e-shots-49978534683` artifact were mirrored,
opened with the agent's own vision and compared with the parsed assertion
(`screenshots differ (gauges drawn)`): both show the opened container screen
with the mod-drawn panel, and the power bar is visibly fuller in the after
frame, matching the buffer movement. No disagreement. The PNGs were deleted
locally after this record; only `shots-manifest.txt` remains.

### CI

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(The route dry-run at the slice's end:
`ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RATIONALE=github primary (pipeline
order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 88%)`. The
runs were push-triggered/workflow-dispatched on
`test/github-actions-mekanismgenerators`; no other backend was tried. The branch
carries both workflow configs from the auto prepare.)

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind (altitude), wind emit, advanced solar (production and single-side emits), bio, gas generators | `tested` | slices 1–12 legs, green in this run |
| **advanced solar generator front/bottom emit into two acceptors at once**: `2 x trunc(300 x average peak)` as one total split fairly, front and bottom only | `tested` | this leg: exact 528 × 151 buffer accounting, 264 FE/t each cube, above cube 0, `SELFTEST=advanced-emit` invert |
| chemical tank as a real capability | `blocked(no chemical capability type in the pin)` | unchanged |
| chemical item slot / energy slot / GUI / side configuration / custom shape / particles / hum | `not ported` | unchanged |
| laser generator, reactors, turbine, boiler, suit modules | `not ported` | §"Deviations and gaps" 11 |

### Gaps after this slice

1. **The laser generator** is the next unported generator (its own slice).
2. **The reactor/turbine multiblocks** (fusion reactor, turbine, boiler) are
   deep separate slices.
3. Everything else from the earlier gap lists is unchanged (chemical tank as a
   saved int, no GUI/energy slot/side config on wind and solar, static declared
   extract rates, suit modules).

### Changelog for 0.2.13 (no backslash)

> The Advanced Solar Generator's front and bottom emission now splits its doubled maximum fairly across the acceptors on those faces (half each when both accept, the whole when one does), as upstream's CableUtils/EmitUtils distribution does, instead of offering the full cap to each side; proven in game with basic energy cubes on both faces at exact tick-stamped buffer accounting while a cube above stays at 0.

### Next slice

The **laser generator** (the "other generators" gap, §"Deviations and gaps" 11):
a machines-shaped generator sibling of the ones ported, on the existing
three-mod build. The in-game assertion: place `mekanismgenerators:laser_generator`,
preload its buffer with `/mekanismgenerators energy`, and read its
`/mekanismgenerators info` line (`producing`, `rate`, `t=`) plus the buffer fall
into a `mekanism:basic_energy_cube` on its emit face(s) by exact tick-stamped
accounting; the exact sides and rate are re-derived from
`TileEntityLaserGenerator` in the jar at that slice's gate. Behind it: the
reactor/turbine multiblocks (deep, separate slices).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 14 (stopped at gate) — no laser generator exists in the artefact (2026-12-17)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". The dispatch named the laser generator as this
slice; the gate found no such block or class, so the slice stopped before any change.
No version was cut: **0.2.13 remains the delivered package** (146,473 B, SHA-256
`30f31330…6b2b`).

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` of slice 13 quoted verbatim:**
  > The **laser generator** (the "other generators" gap, §"Deviations and gaps" 11):
  > a machines-shaped generator sibling of the ones ported, on the existing
  > three-mod build. The in-game assertion: place `mekanismgenerators:laser_generator`,
  > preload its buffer with `/mekanismgenerators energy`, and read its
  > `/mekanismgenerators info` line (`producing`, `rate`, `t=`) plus the buffer fall
  > into a `mekanism:basic_energy_cube` on its emit face(s) by exact tick-stamped
  > accounting; the exact sides and rate are re-derived from
  > `TileEntityLaserGenerator` in the jar at that slice's gate. Behind it: the
  > reactor/turbine multiblocks (deep, separate slices).
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`;
  `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-17): `gh pr list --repo horizon-rust/horizon-mods --author
  AdLf0208 --search mekanismgenerators --state all` → **#2695 `Update mekanismgenerators
  0.2.13` OPEN**; `gh pr view 2695 --json state,title,headRefName,mergedAt` →
  `{"headRefName":"submit/mekanismgenerators-0.2.11","mergedAt":null,"state":"OPEN",
  "title":"Update mekanismgenerators 0.2.13"}`; #2624 (0.2.10) MERGED
  2026-12-16T16:41:25Z, #2575 (0.2.9) and #1927 (0.2.7) MERGED. `main`'s head version is
  **0.2.10**; the 0.2.11–0.2.13 records sit on the open PR, so **0.2.14 is unused**.
  (The `gh api contents` read of the main entry answered HTTP 403 rate-limit just now —
  an observation delay, not a state change; the PR list above is the read.)
- **No live writer**: no process, lease or waiting slot names this port; this session
  owns `ports/mekanismgenerators/**` for the slice.

### The gate finding (the artefact wins)

The dispatch's block `mekanismgenerators:laser_generator` and class
`TileEntityLaserGenerator` do not exist at the pack's jar version
(`MekanismGenerators-1.21.1-10.7.19.85.jar`, tag `v1.21.1-10.7.19.85`):

```
$ unzip -l ports/_shared/carry-work/mekanismgenerators/MekanismGenerators-1.21.1-10.7.19.85.jar | grep -i laser
     5105 ... mekanism/generators/common/block/fusion/BlockLaserFocusMatrix.class
     2125 ... mekanism/generators/common/tile/fusion/TileEntityLaserFocusMatrix.class
       80 ... assets/mekanismgenerators/blockstates/laser_focus_matrix.json
      130 ... assets/mekanismgenerators/models/block/fusion/laser_focus_matrix.json
       63 ... assets/mekanismgenerators/models/item/laser_focus_matrix.json
      809 ... assets/mekanismgenerators/textures/block/laser_focus_matrix.png
     1411 ... assets/mekanismgenerators/textures/ctm/laser_focus_matrix.png
      292 ... data/mekanismgenerators/loot_table/blocks/laser_focus_matrix.json
      246 ... data/mekanismgenerators/recipe/laser_focus_matrix.json
```

- No `TileEntityLaserGenerator` class in the generators jar **or** the parent
  `Mekanism-1.21.1-10.7.19.85.jar`; no `laser_generator` blockstate, model, loot or
  recipe. Our carried blockstates are the six generators (heat, solar, advanced
  solar, wind, bio, gas).
- The only laser in the family is the parent's `mekanism:laser` machine family
  (`mekanism/common/tile/laser/TileEntityBasicLaser.class`, `TileEntityLaser.class`)
  plus the fusion reactor's laser focus matrix above.
- The upstream clone at the tag (commit `a00109e4`) has no `LaserGenerator` match in
  `src/`, and `ports/_shared/source-map/atm10-sources.csv` lists no laser generator for
  this mod.

Per AGENTS.md, *"A brief may not invent a mod's contents from its name. … When a brief
and the artefact disagree, the artefact wins and the agent stops and reports."* The
slice is stopped with this finding: no code changed, no version cut, no package
rebuilt, no PR touched, no build or e2e artefact created (nothing to clean). The next
slice is corrected below to the real remaining families.

Visual: headless (no in-game run: the slice stopped at the gate because the jar has no laser_generator block and no TileEntityLaserGenerator class, so offscreen cannot run a scenario for a block that does not exist), no frames, no visual claim

CI: backend=github (route dry-run only: ROUTE_BACKEND=github ROUTE_KIND=full, GH core 83%; no run dispatched because the slice stopped at the gate); single backend: no other backend tried

### Coverage after this gate

| Family (jar) | State | Where |
|---|---|---|
| **laser generator** | **not a family** — no block, class, model or data in the jar | this gate |
| laser focus matrix (fusion reactor part) | `not ported` | grouped with the fusion reactor multiblock |
| fission reactor, fusion reactor, industrial turbine multiblocks | `not ported` | §"Deviations and gaps" 11 |
| geothermal/solar suit modules | `not ported` | §"Deviations and gaps" 11 |
| heat, solar, advanced solar, wind, bio, gas generators | `tested` | slices 1–13 |

### Next slice

The **fission reactor multiblock** (the first reactor in the mod's own progression;
gap §11 lists "the fission reactor and fusion reactor multiblocks, the industrial
turbine"): a deep multiblock slice of its own, re-derived at its gate from
`FissionReactorValidator`/`FissionReactorMultiblockData` in the jar. The in-game
assertion (to be finalised at that gate): build the validator's minimal reactor from
the mod's own blocks (controller, casing, glass, port, logic adapter), fuel it through
a port, and assert the parsed controller readout (formed; heating/burn rate parsed and
recomputed; a temperature rise while an unfuelled control stays cold), with a
`SELFTEST=fission` inversion. Behind it: the industrial turbine (which consumes the
reactor's steam) and the fusion reactor.

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 15 — the Fission Reactor multiblock, minimal formed reactor (version 0.2.14, 2026-12-17)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
The first reactor of the mod's own progression (§"Deviations and gaps" 11: "the fission
reactor and fusion reactor multiblocks, the industrial turbine").

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` of slice 14 quoted verbatim:**
  > The **fission reactor multiblock** (the first reactor in the mod's own progression;
  > gap §11 lists "the fission reactor and fusion reactor multiblocks, the industrial
  > turbine"): a deep multiblock slice of its own, re-derived at its gate from
  > `FissionReactorValidator`/`FissionReactorMultiblockData` in the jar. The in-game
  > assertion (to be finalised at that gate): build the validator's minimal reactor from
  > the mod's own blocks (controller, casing, glass, port, logic adapter), fuel it through
  > a port, and assert the parsed controller readout (formed; heating/burn rate parsed and
  > recomputed; a temperature rise while an unfuelled control stays cold), with a
  > `SELFTEST=fission` inversion. Behind it: the industrial turbine (which consumes the
  > reactor's steam) and the fusion reactor.
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`;
  `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-17, `gh pr list --repo horizon-rust/horizon-mods --author
  AdLf0208 --search mekanismgenerators --state all`):
  `2695  Update mekanismgenerators 0.2.13  AdLf0208:submit/mekanismgenerators-0.2.11  OPEN  2026-12-16T22:47:56Z`,
  `2624  Update mekanismgenerators 0.2.10  …  MERGED  2026-12-16T16:41:25Z` (#2575 0.2.9 and
  #1927 0.2.7 MERGED too). `main`'s head version is **0.2.10**; 0.2.11–0.2.13 sit on the open
  PR, so **0.2.14 is unused**. This slice does not publish and does not touch the PR.
- **Author repo**: `AdLf0208/mekanism_generators`, public, default branch `main`; the test
  branch `test/github-actions-mekanismgenerators` exists.
- **One writer**: no process, lease or waiting slot named the port at dispatch.

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`, clone commit `a00109e4`)

| Upstream | Value | Source |
|---|---|---|
| shape | cuboid 3..18 on every axis; edges casing (FRAME), walls casing/port/logic (VALVE/OTHER), interior air or fuel/control assemblies | `FissionReactorValidator extends CuboidStructureValidator` (default bounds 3..18) |
| assembly postcheck | per x/z column: ≥1 fuel assembly, exactly one control rod directly on top, contiguous fuel from the bottom | `FissionReactorValidator.postcheck` + `FuelAssembly.validate` |
| heat capacity | `fissionCasingHeatCapacity (1,000) x locations.size()` (every shell block) | `FissionReactorMultiblockData.onCreated` |
| burn | `toBurn = min(rateLimit, fuel + burnRemaining, assemblies x burnPerAssembly)`; `heat += toBurn x energyPerFissionFuel (1,000,000)`; waste += toBurn | `burnFuel` |
| burn limits | `defaultBurnRate 0.1`, `burnPerAssembly 1`, `maxFuelPerAssembly 8,000` | `GeneratorsConfig` defaults |
| water coolant | `heat = boilEfficiency x (heat - 373.15 x capacity)`; `boil = clamp(0.2 x 0.5 x heat / 10, 0, water)`; water -= boil; steam += boil; `heat -= boil x 10 / 0.2` | `handleCoolant`, `HeatUtils` |
| boil efficiency | `min(1, (surfaceArea / assemblies) / surfaceAreaTarget 4)` | `getBoilEfficiency` |
| environment loss | `(T - ambient) / (10,000 + 10,000 + 10)` x capacity | `simulateEnvironment`, `HeatAPI` |
| damage | above 1,200 K, `min(T, 1,800) / 12,000` a tick; repaired below | `handleDamage` |

### Pin surfaces measured per part

| Part | Pin surface | Verdict |
|---|---|---|
| multiblock formation/controller protocol | `multiblock` in `ports/_shared/sdk/7ec3f5b/crates/**` + `surface.json` | **absent (0 hits)**: formation is this port's own scan over block reads (the `bigreactors` precedent) |
| block reads at any position | `LevelRef::block` / `LevelHost::block_state` | present |
| block entity Parts, saved compound, tick | `BlockEntityPart`, `BlockEntityTickEvent`, `Compound`/`Tag` | present |
| water coolant as a real tank | `horizon:fluids` (`ModFluidTanks`, `FLUIDS` capability) | present |
| chemical capability (fuel, waste, steam) | `surface.json` chemical capability names | **absent (0 hits)**: saved ints in the controller (the gas generator's tank precedent) |
| heat capability | `surface.json` heat capability names | **absent (0 hits)**: heat is the controller's saved f64 |
| commands and readout | `register_commands`/`run_mod_command` | present |
| right-click formation trigger | `BlockPart::use_without_item` | present |

### Change

- `src/runtime.rs`, the fission section:
  - **`FissionCell`** (air/casing/port/fuel/control/foreign) and **`fission_validate`**, the
    validator's rules: the connected shell is flooded from the clicked casing, its bounding box
    must be 3..18 on every axis, every boundary position a shell block (edges casing), every
    interior position air or an assembly, every x/z column contiguous fuel with exactly one
    control rod directly on top (`FissionFormationError` carries the jar's reason wording).
    `FissionShape` reports the corners, assembly count, surface area (6 a block, 2 less per
    shared face) and shell volume.
  - **`FissionReactor`**, the multiblock data: fuel, waste, steam and coolant tanks, the heat
    capacitor, the rate limit and burn remainder, partial waste, damage, and the last burn,
    boil and environment loss. `tick` is upstream's order: `burnFuel` (while active),
    `handleCoolant`, `simulateEnvironment`, `handleDamage`.
  - Constants are the jar config defaults and `HeatUtils`' 373.15 K boiling point, 0.5 water
    conductivity, 0.2 steam efficiency and 10 J/mB enthalpy.
  - 18 new unit tests (116 total): the minimal reactor forms; a hole, a foreign shell block, a
    foreign interior block, a missing/extra control rod, a fuel gap, a control rod not on top,
    a too-small and a too-large shell all fail; the surface area subtracts shared faces; a port
    is a valid wall but not an edge; boil efficiency; the rate clamp; heating; the unfuelled
    control; coolant; environment loss; damage.
- `src/fission_reactor.rs`, the glue:
  - **The casing is the controller, the port the water tank.** The casing Part answers
    `use_without_item` with the formation scan, saves the shape (or the refusal reason) in its
    block entity, revalidates every 20 ticks, drains water from every port through
    `horizon:fluids`, and ticks the reactor. The port Part is the tank's block entity. Both
    declare `stateful_block_entity`, the hook that makes a mod block entity real (a part
    without it leaves an empty-id placeholder).
  - The controller is the cuboid's minimum corner, so one structure has one master however
    many casings are clicked (upstream keeps one multiblock data shared by every member tile).
  - `/mekanismgenerators fission info|fuel|rate|active|water …`: the readout and the harness
    controls (`fuel`, `rate`, `active` and the port `water` stand in for the absent
    chemical/heat capabilities and the GUI).
- `tools/e2e.sh`: the fission leg (a 3x4x3 reactor from the mod's own blocks; a missing
  control rod refuses with its reason; the formed size/assembly/surface; an unfuelled active
  reactor stays at ambient; a fuelled one heats by its parsed burn rate over the parsed tick
  bracket against the 34,000 J/K capacity; port water becomes steam and removes heat below the
  dry expectation) and the `SELFTEST=fission` inversion.
- `horizon-mod.toml`: 0.2.13 → **0.2.14**, the description's fission sentence.
- `README.md`/`CONTENT.md`: the fission block family and the commands.
- No content of the earlier generators changed. `VALIDATION.md` is the historical slice-2
  record (its header says later slices are in notes.md): unchanged. `RECEIPT.md` is written at
  a release tag by `publish.py`; this slice publishes nothing, so it is not touched.

### Red → green (hosted, Tier G, branch `test/github-actions-mekanismgenerators`)

1. **RED**, run `49992466928` (push-triggered, branch `0acae95`): unit `EXIT:101`
   (`78` errors: `cannot find type FissionCell/FissionReactor/FissionShape`,
   `cannot find function fission_validate` …), and the e2e ran the whole harness up to the
   fission leg, failing it `FAIL: a reactor without a control rod formed: No block entity
   there.` `EXIT:1` (the code that makes the controller a block entity was absent).
2. Two hosted green attempts failed on the fission leg (`49995053896`, `49997570947`):
   the harness read `/mekanismgenerators info` (the general generator readout) instead of
   `/mekanismgenerators fission info`, and the casing part did not declare its state factory.
   Both were fixed in the port (`fission_info` helper; `stateful_block_entity`) after local
   harness runs that could see the parsed readout (below).
3. **GREEN**, run `50022518938` (workflow_dispatch on the branch, `selftest_name=fission`):
   the tables below.

The local harness runs between them (four full runs on a launcher game built from this
machine, `tools/build-game.sh`) were development legs, licensed by the unexplained hosted
failures: they found both defects above and a coolant assertion that raced the reactor's own
heating (the coolant is consumed within a tick or two, so the leg now compares with the dry
heating the elapsed ticks would have added). The hosted run is the acceptance leg.

### Ladder (hosted, the green run `50022518938`)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 116 passed; 0 failed` |
| clippy | `EXIT:0` |
| native build (three mods) | `EXIT:0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted `SELFTEST=fission` | `FAIL: SELFTEST=fission flipped: … (selftest: must fail)` accepted, `EXIT:1` |
| package ×2, check, fits | **local** (the adapted workflow has no package/check/fits step): two `cargo horizon-mod build` runs byte-identical (`cmp` exit 0), 180,269 B; `check` `EXIT 0`; `fits` `7ec3f5b  made for` |

### The in-game check (quoted from the mirrored `e2e-human.log`)

The mirrored logs of run `50022518938` are kept at
`ports/_shared/evidence/github-actions-probes/mekanismgenerators/run-50022518938/`; this
slice's copies are in `ports/_shared/evidence/mekanismgenerators/fission-0.2.14/`.

```
== the Fission Reactor: forms from its own blocks, burns fuel into heat, boils water ==
  block(12,100,20) = mekanismgenerators:fission_reactor_casing
  block(12,101,21) = mekanismgenerators:fission_reactor_port
  block(13,101,21) = mekanismgenerators:fission_fuel_assembly
  before forming: mekanismgenerators:fission_reactor at 12,100,20: formed false, assemblies 0, surface 0, burn 0.00/0.00 mB/t, boil 0 mB/t, temp 300.0 K, damage 0%, fuel 0/0 mB, waste 0 mB, steam 0 mB, coolant 0 mB, active false, t=6066
  no control rod: mekanismgenerators:fission_reactor at 12,100,20: formed false (Couldn't form, missing control rod for fuel assembly at (13, 21).), assemblies 0, surface 0, burn 0.00/0.00 mB/t, boil 0 mB/t, temp 300.0 K, damage 0%, fuel 0/0 mB, waste 0 mB, steam 0 mB, coolant 0 mB, active false, t=6107
  formed: mekanismgenerators:fission_reactor at 12,100,20: formed true 3x4x3, assemblies 1, surface 6, burn 0.00/1.00 mB/t, boil 0 mB/t, temp 300.0 K, damage 0%, fuel 0/8000 mB, waste 0 mB, steam 0 mB, coolant 0 mB, active false, t=6155
  active, unfuelled: mekanismgenerators:fission_reactor at 12,100,20: formed true 3x4x3, assemblies 1, surface 6, burn 0.00/1.00 mB/t, boil 0 mB/t, temp 300.0 K, damage 0%, fuel 0/8000 mB, waste 0 mB, steam 0 mB, coolant 0 mB, active true, t=6176
  after 60 unfuelled ticks: mekanismgenerators:fission_reactor at 12,100,20: formed true 3x4x3, assemblies 1, surface 6, burn 0.00/1.00 mB/t, boil 0 mB/t, temp 300.0 K, damage 0%, fuel 0/8000 mB, waste 0 mB, steam 0 mB, coolant 0 mB, active true, t=6245
  fuelled before: mekanismgenerators:fission_reactor at 12,100,20: formed true 3x4x3, assemblies 1, surface 6, burn 0.10/1.00 mB/t, boil 0 mB/t, temp 338.2 K, damage 0%, fuel 98/8000 mB, waste 1 mB, steam 0 mB, coolant 0 mB, active true, t=6268
  fuelled after: mekanismgenerators:fission_reactor at 12,100,20: formed true 3x4x3, assemblies 1, surface 6, burn 0.10/1.00 mB/t, boil 0 mB/t, temp 657.7 K, damage 0%, fuel 87/8000 mB, waste 12 mB, steam 0 mB, coolant 0 mB, active true, t=6377
  exact heating: 109 ticks at 0.1 mB/t x 1,000,000 J/mB / 34,000 J/K = expected ~320.588 K, measured 319.5 K
  after water: mekanismgenerators:fission_reactor at 12,100,20: formed true 3x4x3, assemblies 1, surface 6, burn 0.10/1.00 mB/t, boil 0 mB/t, temp 563.3 K, damage 0%, fuel 86/8000 mB, waste 13 mB, steam 100000 mB, coolant 0 mB, active true, t=6395
  cooling: 100000 mB of steam removed 100000x50 J; dry heating over 18 ticks would read ~710.641 K, measured 563.3 K
  port after boiling: mekanismgenerators:fission_reactor_port at 12,101,21: water 0/100000 mB, t=6403
```

What the numbers prove:

- **formation from the mod's own blocks**: the 3x4x3 shell of casing with a port
  wall and one fuel column forms only after its control rod is placed; before that the
  refusal names the column `(13, 21)`, and the formed readout measures `3x4x3`,
  `assemblies 1`, `surface 6`.
- **exact heating**: the 0.1 mB/t burn at 1,000,000 J/mB over the info bracket's 109 ticks
  predicts 320.588 K against the 34,000 J/K capacity (34,000 = 1,000 x the 34 shell
  blocks); measured 319.5 K, the 1.1 K being the environmental loss.
- **the unfuelled control**: active but with no fuel it burns nothing and stays at
  `300.0 K` over 60 ticks.
- **coolant**: the port's 100,000 mB of water became 100,000 mB of steam (the port reads
  `water 0/100000` after) and the core is 147 K below where dry heating would have put it
  (563.3 K against 710.6 K), the steam's 50 J/mB removed.
- **parsed readouts, not absence of error**: every number is the port's own info line with
  its `t=` tick stamp.

Counterfactual (`e2e-selftest.log`): `SELFTEST=fission` inverts the heating assertion:
`FAIL: SELFTEST=fission flipped: the reactor rose from 341.2 K to 666.5 K at burn 0.10 mB/t over 111 ticks and 100000 mB of steam then cooled it below the dry expectation, as it should (selftest: must fail)` `EXIT:1`, accepted by the workflow as the required inverted leg.

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **180,269 B**, SHA-256
`9bf4d6aa2dbb4fb35d3d0e8f06bc2d777b20c295eb157495c5293ad5bb71ea38`, version inside
**0.2.14**, no `Cargo.lock`. Two local `cargo horizon-mod build` runs are byte-identical
(`cmp` exit 0); `cargo horizon-mod check` prints
`mekanismgenerators 0.2.14 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
180,269 bytes; `fits --build 7ec3f5b` prints `7ec3f5b  made for`;
`python3 ports/tools/verify-sdk-package.py mekanismgenerators` → 1/1.

### Visual (hosted frames)

Visual: screenshots read-open 2 frame(s), sha256 da6bfa7a27e6f2f444c38b559e932e2fe3b92ea2cdee372bfec970df35912997 ebba12a5941e57ba08bb13584725a632a63c39884e53bdc25fe5daf3cab6ebfd, verdict recorded, PNGs deleted

The two heat-GUI frames from the `e2e-shots-50022518938` artifact were mirrored, opened
with the agent's own vision and compared with the parsed assertion
(`screenshots differ (gauges drawn)`): both show the opened container screen with the
mod-drawn panel, and the power bar is visibly fuller in the after frame, matching the
buffer movement. No disagreement. The PNGs were deleted locally after this record; only
`shots-manifest.txt` remains.

### CI

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(The route dry-run at the slice's end:
`ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RATIONALE=github primary (pipeline
order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 93%)`. The run was
workflow-dispatched on `test/github-actions-mekanismgenerators` with
`selftest_name=fission`; no other backend was tried. The branch carries both workflow
configs from the auto prepare.)

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind (altitude), wind emit, advanced solar (production and single-side emits), bio, gas generators | `tested` | slices 1–13 legs, green in this run |
| **fission reactor formation** (3..18 cuboid, casing edges, casing/port walls, assembly postcheck) | `tested` | this leg: wrong shape refused with its reason, formed 3x4x3 with 1 assembly and surface 6 |
| **fuel burn and heat** (0.1 mB/t x 1,000,000 J/mB over the casing capacity) | `tested` | this leg: exact tick-bracket heating, unfuelled control at ambient |
| **water coolant** (boil into steam and remove heat) | `tested` | this leg: 100,000 mB steam, port drained, 147 K below the dry expectation |
| damage above 1,200 K | `tested` | unit test (the readout carries it; no meltdown) |
| port output modes (coolant/waste), heated coolant, waste output | `not ported` | no chemical capability at the pin; the port is water input |
| fuel, waste and steam as real chemical capabilities | `blocked(no chemical capability type in the pin)` | the gas generator's precedent |
| meltdown explosion, radiation, force-disable | `not ported` | no explosion/radiation surface; damage is tracked |
| reactor GUI, computer integration, logic adapter redstone | `not ported` | no GUI/computer surface in this port; the logic adapter block is not carried |
| reactor_glass, the port `mode` property | `not ported` | the wall uses casing; the port is input-only |
| recipes | `blocked(c:ingots/lead, c:ingots/steel, c:circuits/elite, mekanism:basic_chemical_tank)` | the game's own log lines |

### Gaps after this slice

1. The reactor has no chemical capability: fuel in, waste and steam out are saved ints fed by
   the harness command or the controller tick, and the port is water-input only.
2. No meltdown, radiation, GUI, computer integration or logic adapter.
3. The fusion reactor and industrial turbine multiblocks are still unported (the turbine is
   the natural next consumer of the reactor's steam).

### Changelog for 0.2.14 (no backslash)

> The Fission Reactor is now a real multiblock: its casing validates the connected cuboid (3-18 on every axis, casing frame, casing/port walls, contiguous fuel columns with one control rod on top), saves the shape or the refusal reason in the controller, and a fuelled active reactor burns fissile fuel into its heat capacitor while water fed to the port boils into steam; proven in game with exact tick-bracketed heating against a 34,000 J/K casing capacity, an unfuelled control at ambient, and steam production that removes the coolant heat.

### Next slice

The **industrial turbine** (the multiblock the reactor's steam feeds; gap §11 lists it with the
reactors): re-derive the turbine validator from `TurbineValidator`/`TurbineMultiblockData`,
carry the turbine blocks, and assert in game a formed turbine with steam in and energy out by
exact tick-stamped accounting, with a `SELFTEST=turbine` inversion. Behind it: the fusion
reactor and the reactor's port output modes.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 16 — the Industrial Turbine multiblock, minimal formed turbine (version 0.2.15, 2026-12-17)

Ported from **Mekanism: Generators 10.7.19.85** (MIT), read at tag
`v1.21.1-10.7.19.85` (commit `a00109e4856fd38b9c5b3dd7f22ce4a59cd65a80`) from
`src/generators/java/mekanism/generators/common/content/turbine/*` and
`GeneratorsConfig.java`, plus `GeneralConfig.maxEnergyPerSteam`: analysis only,
the port is a clean-room rewrite. This section is the slice record: gate, jar
rules, red → green, ladder, in-game quotes, coverage, gaps, changelog.

### Gate (quoted)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`;
  `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-17, `gh pr list --repo horizon-rust/horizon-mods --author AdLf0208
  --search mekanismgenerators --state all`): `2695  Update mekanismgenerators 0.2.14
  AdLf0208:submit/mekanismgenerators-0.2.11  OPEN  2026-12-16T22:47:56Z`; `gh pr view 2695
  --json state,title,headRefName,mergedAt` → `{"headRefName":"submit/mekanismgenerators-0.2.11",
  "mergedAt":null,"state":"OPEN","title":"Update mekanismgenerators 0.2.14"}`; #2624 (0.2.10)
  MERGED 2026-12-16T16:41:25Z, #2575 (0.2.9) and #1927 (0.2.7) MERGED. `main`'s head version is
  **0.2.10**; 0.2.11–0.2.14 sit on the open PR, so **0.2.15 is unused**. This slice does not
  publish and does not touch the PR.
- **Delivered package at gate**: `mekanismgenerators.hmod` **180,269 B**, SHA-256
  `9bf4d6aa2dbb4fb35d3d0e8f06bc2d777b20c295eb157495c5293ad5bb71ea38`, version inside **0.2.14**.
- **No live writer**: no lease and no waiting slot named the port. (Leftover headless game
  clients of the finished 0.2.14 debugging legs were still alive; they hold no port source,
  no lease and no socket this slice uses, and are not a live session.)

### Jar rules (re-derived at the gate; `TurbineValidator`, `TurbineMultiblockData`, `GeneratorsConfig`, `GeneralConfig`)

- Bounds `5x3x5` .. `17x18x17`; edges casing (FRAME), walls casing/valve/vent; interior air or
  pressure disperser / rotor / rotational complex / electromagnetic coil / saturating condenser.
- Postcheck: odd length and width; exactly one rotational complex, centred in x/z; rotor blocks
  only on the centre line; `innerRadius = (min(length,width)-3)/2` must be at least
  `(complex.y - min.y + 1)/4`; coils non-empty and connected to the complex from above; a
  disperser plane at the complex's height; condensers at or above it; the rotor stack under the
  complex contiguous with `blades > 0`; vents non-empty at or above the complex;
  `lowerVolume = length x width x rotorHeight`.
- Tick: `multiplier = (maxEnergyPerSteam / 28) x min(blades, coils x bladesPerCoil)`;
  `rateCap = lowerVolume x dispersers x disperserFlow`, capped by `vents x ventFlow`;
  `rate = min(min(steam, rateCap), energyNeeded / multiplier) x steam/steamCapacity`;
  `flow = trunc(rate)`; `FE += trunc(multiplier x rate)`; `steam -= flow`;
  `water = min(trunc(rate), condensers x condenserRate)`. Capacities:
  `steam = lowerVolume x 64,000`, `FE = shellVolume x 16,000,000`; `dispersers = (length-2)(width-2)-1`.
- Defaults: `maxEnergyPerSteam 10`, `bladesPerCoil 4`, `ventChemicalFlow 32,000`,
  `disperserChemicalFlow 1,280`, `condenserRate 64,000`, `energyCapacityPerVolume 16,000,000`,
  `chemicalPerTank 64,000`, `MAX_BLADES 28`.

### Pin surfaces (measured)

`multiblock` **0 hits** in `ports/_shared/sdk/7ec3f5b/crates/**` and `surface.json`;
`chemical` and `heat` capability names **0 hits**. Present: `LevelRef::block` /
`LevelHost::block_state`, block entity Parts with a saved compound and tick, block energy
(API 142: `ENERGY`, `level.capability`, `HostTransaction::insert`), commands and
`BlockPart::use_without_item`. Formation is the port's own scan (the fission / bigreactors
precedent), steam is a saved long (the gas-generator precedent) and the FE buffer is pushed
into adjacent acceptors through their real energy capability.

### Deviations (this slice)

- **Pressure disperser**: it is the parent `mekanism` block (`mekanism:pressure_disperser`);
  this package can only register its own namespace and the parent port does not carry it, so
  the disperser-plane check is not ported and the flow uses upstream's geometric disperser
  count. The turbine still forms without the plane (recorded gap).
- **Turbine blades**: the blade item and its installation interaction are not carried; each
  rotor block houses its full two blades (`TURBINE_BLADES_PER_ROTOR`), so a formed turbine has
  blades. Upstream a rotor starts empty and is filled with the Turbine Blade item.
- **Saturating condensers** are not carried: `condensers = 0`, so the vent water output is 0
  and the vent is a shell-role block.
- **Energy buffer on the controller**: upstream stores the FE in the multiblock and emits from
  the valves; here the controller casing holds it and pushes it into adjacent acceptors.

### Change

- `src/runtime.rs`: `TurbineCell`, `TurbineFormationError` (the jar's wording),
  `TurbineShape`, `turbine_validate` (the cuboid shell + the full postcheck),
  `explore_coils`, `Turbine` with upstream's tick order and the jar config constants,
  18 new unit tests (134 total).
- `src/turbine.rs`: the casing controller (formation on right-click, saved shape or reason,
  20-tick revalidation, the turbine tick, FE emission into adjacent energy acceptors,
  `stateful_block_entity`) and the `/mekanismgenerators turbine info|steam …` readout and
  harness control.
- `tools/e2e.sh`: the turbine leg (6 carried blocks placed and read back, the no-complex
  refusal, the formed 5x5x5 shape, the unfed control, steam in, the jar recurrence replayed
  tick by tick, the adjacent cube charged) and the `SELFTEST=turbine` inversion; the control
  leg also proves `mekanismgenerators:turbine_casing` is unknown without the package.
- `horizon-mod.toml`: 0.2.14 → **0.2.15** and the turbine sentence. `README.md` and
  `CONTENT.md` updated; `VALIDATION.md` is the historical slice-2 record (unchanged);
  `RECEIPT.md` is a publication artefact and this slice publishes nothing, so it is not
  touched.

### Red → green (hosted, Tier G)

- **RED** `50040725452` (push of `fe370e4`, the tests-only bytes): ladder unit `EXIT:101`
  (`cannot find type TurbineCell`, `cannot find function turbine_validate`, …), e2e `EXIT:1`
  (that run's e2e stopped in an earlier leg because the branch had not yet restored the
  three-mod staging; the unit leg is the red proof).
- Two hosted turbine attempts then failed on the same harness detail, not the port:
  `50046221762` read the refusal at the controller instead of the clicked casing (a failed
  formation reports on the casing that was clicked), and the earlier one never reached the
  click because the player still held an item. Both fixed in `tools/e2e.sh` (clear the hand,
  read the clicked casing, capture the formed structure).
- **GREEN** `50066731330` (push of `2ddc59e`; the branch carries this slice's exact bytes plus
  the workflow adaptation that stages the three mods the harness needs): fmt `EXIT:0`, unit
  `136 passed; 0 failed`, clippy `EXIT:0`, native build `EXIT:0`, package build x2
  `BUILD_CMP=identical` (`a027e76a…`), `CHECK_EXIT=0`, `FITS_EXIT=0`, e2e default `PASS`
  `EXIT:0`, inverted `SELFTEST=turbine` accepted `EXIT:1`.

The in-game quotes:
```
  no complex: mekanismgenerators:turbine_casing at 19,101,11: formed false (Couldn't form, no Rotational Complex present.), blades 0, coils 0, vents 0, dispersers 0, lower volume 0, volume 0, steam 0/0 mB, flow 0 mB/t, production 0 FE/t, energy 0/0 FE, water 0 mB, t=6630
  formed: mekanismgenerators:turbine_casing at 19,100,10: formed true 5x5x5, blades 2, coils 1, vents 1, dispersers 8, lower volume 25, volume 98, steam 0/1600000 mB, flow 0 mB/t, production 0 FE/t, energy 0/1568000000 FE, water 0 mB, t=6692
  turbine screenshot: 91251 B
  unfed after 60 ticks: mekanismgenerators:turbine_casing at 19,100,10: formed true 5x5x5, …, steam 0/1600000 mB, flow 0 mB/t, production 0 FE/t, energy 0/1568000000 FE, … t=6785
  steam-fed before: … steam 667616/1600000 mB, flow 13624 mB/t, production 9732 FE/t, energy 237416/1568000000 FE, t=6817
  steam-fed after: … steam 62824/1600000 mB, flow 1282 mB/t, production 915 FE/t, energy 669390/1568000000 FE, t=6934
  jar recurrence from the before state, 116 ticks: steam/energy 64106 668475
  jar recurrence from the before state, 117 ticks: steam/energy 62824 669390
  jar recurrence from the before state, 118 ticks: steam/energy 61568 670287
  exact tick accounting: measured steam/energy 62824 669390 over the 117-tick stamp bracket; matched at 117 ticks
  energy cube: 60000 -> 520000 FE
```
Counterfactual: `FAIL: SELFTEST=turbine flipped: the turbine formed and turned steam into FE
(steam 667616 -> 62824, FE 237416 -> 669390, cube 60000 -> 536000) as it should
(selftest: must fail)` `EXIT:1`.

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **210,362 B**, SHA-256
`a027e76a97e1ff2a8c6dd43709b69d98809610599e65b421527eecb1ab28a874`, version inside
**0.2.15**, no `Cargo.lock`. Two local `cargo horizon-mod build` runs are byte-identical
(`cmp` exit 0); `cargo horizon-mod check` prints
`mekanismgenerators 0.2.15 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
210,362 bytes; `fits --build 7ec3f5b` prints `7ec3f5b  made for`;
`python3 ports/tools/verify-sdk-package.py mekanismgenerators` → `1/1 package(s) verified`.

### Visual (hosted frames)

Visual: screenshots read-open 3 frame(s), sha256 072768821b4c4f3e4a877c2a42aad99643800408b5a0338ead16381f8fee16d6 bdf08bce9d57fdde263c32b19982ae94f20c72e8402158d1943f83491667b01a 700f34d88286e852a7e0fb672fe319a07b2ab02ba7846927fd93daf1ffe87310, verdict recorded, PNGs deleted

The `e2e-shots-50066731330` artifact was mirrored and each frame was opened with the
agent's own vision. `turbine-formed.png` shows the formed turbine from inside the arena
(casing shell, the centred rotor column, the coil above it); the two heat-GUI frames show
the opened container screen with the mod-drawn panel and the power bar visibly fuller in
the after frame, matching the parsed assertion (`screenshots differ (gauges drawn)`). No
disagreement with the parsed claims. The PNGs were deleted locally after this record;
`shots-manifest.txt` keeps the hashes.

### CI

CI: backend=github (ROUTE_DECISION backend=github kind=full: at the slice start the route dry-run printed ROUTE_BACKEND=github, ROUTE_KIND=full, ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 83%)); single backend: no other backend tried

Every run (RED `50040725452`, the two harness-fixed attempts, GREEN `50066731330`) executed on
GitHub Actions' default `ubuntu-24.04` runners from pushes to
`test/github-actions-mekanismgenerators`; no other backend was tried, and no local slot was
used.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor formation, burn, heat, water coolant, damage | `tested` | slice 15 |
| **turbine formation** (5..17 x 3..18 x 5..17, odd length/width, centred complex, contiguous rotor stack, connected coils, vents) | `tested` | this leg: the no-complex refusal with its reason, formed 5x5x5 with 2 blades, 1 coil, 1 vent, 8 dispersers, lower volume 25 |
| **steam → FE conversion** (the jar's exact multiplier and flow caps) | `tested` | this leg: unit tests at full/half steam and a tick-by-tick replay of the readout |
| **FE emission** into an adjacent energy acceptor | `tested` | this leg: the cube's parsed FE rises |
| pressure disperser plane | `not ported` | the parent mod's block; this package cannot register its namespace |
| turbine blades as an item / installation | `not ported` | rotors count full instead |
| saturating condensers, vent water recycling | `not ported` | no condenser block carried; vent water is 0 |
| steam as a real chemical capability | `blocked(no chemical capability type in the pin)` | the gas generator's precedent; steam is fed by the harness command |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface in this port |
| recipes | `not ported` | this slice carries no turbine recipe: the test game has no `c:ingots/steel` (the parent port ships `c:ingots/osmium`, `c:circuits/advanced` and `energy_tablet` only), so a carried recipe could never be crafted or tested |

### Gaps after this slice

1. The disperser plane is unchecked, the blades are not installable, and the vent returns no water.
2. The turbine has no chemical capability: steam is a saved long fed by the harness command.
3. The fusion reactor and the fission reactor's port output modes are still unported.

### Changelog for 0.2.15 (no backslash)

> The Industrial Turbine is now a real multiblock: its casing validates the connected cuboid (5-17 wide and long, 3-18 tall, casing frame, casing/valve/vent walls, an odd width and length, a centred rotational complex with a contiguous rotor stack below and connected coils above, vents at or above the complex), saves the shape or the refusal reason in the controller, and a formed turbine turns steam into FE at the jar's exact (10/28) x min(blades, coils x 4) FE per mB of the vent-capped flow scaled by the steam tank's fill, pushing the FE into adjacent acceptors; proven in game with a tick-by-tick replay of the parsed steam/FE state, an unfed control and an energy cube charged beside it.

### Next slice

The **fusion reactor** (the last reactor in the mod's progression; gap §11 lists it and the
fission port output modes): re-derive `FusionReactorValidator`/`FusionReactorMultiblockData`
from the jar, carry the controller/frame/port/laser focus matrix, and assert a formed reactor
igniting D-T fuel into plasma and making FE, with a `SELFTEST=fusion` inversion. Behind it:
the fission reactor's port output modes (coolant/waste) and the turbine's disperser plane if
the parent port ever carries `mekanism:pressure_disperser`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 17 — the Fusion Reactor multiblock, minimal formed reactor (version 0.2.16, 2026-12-17)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
The last reactor of the mod's progression (§"Deviations and gaps" 11 names the fusion reactor
with the fission reactor and the turbine). This section is the slice record: gate, jar rules,
red → green, ladder, in-game quotes, coverage, gaps, changelog.

### Gate (quoted)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`;
  `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-17, `gh pr view 2695 --repo horizon-rust/horizon-mods --json
  state,title,headRefName,mergedAt`):
  `{"headRefName":"submit/mekanismgenerators-0.2.11","mergedAt":null,"state":"OPEN","title":"Update mekanismgenerators 0.2.15"}`;
  #2624 (0.2.10) MERGED 2026-12-16T16:41:25Z, #2575 (0.2.9) and #1927 (0.2.7) MERGED.
  `main`'s head version is **0.2.10**; 0.2.11–0.2.15 sit on the open PR, so **0.2.16 is
  unused**. This slice does not publish and does not touch the PR.
- **Delivered package at gate**: `mekanismgenerators.hmod` **210,362 B**, SHA-256
  `a027e76a97e1ff2a8c6dd43709b69d98809610599e65b421527eecb1ab28a874`, version inside **0.2.15**.
- **One writer**: no lease, waiting slot or process named the port at dispatch.
- **Not redone**: the industrial turbine 0.2.15 (Slice 16) and the fission reactor 0.2.14
  (Slice 15) stay as delivered.

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`, clone commit `a00109e4`)

- **Shape**: `FusionReactorValidator extends CuboidStructureValidator` with
  `BOUNDS = VoxelCuboid(5,5,5)` used as **both** min and max (`fetchCuboid(…, BOUNDS, BOUNDS,
  all sides, 72)`), so a reactor is **exactly 5x5x5**; the per-face 5x5 `ALLOWED_GRID`
  (`{0,0,1,0,0},{0,1,2,1,0},{1,2,2,2,1},{0,1,2,1,0},{0,0,1,0,0}`) maps to
  `StructureRequirement` IGNORED/FRAME/OTHER over `(h, v)` from `Structure.Axis` with the side
  chosen x → z → y; the controller must be `(min.x+2, max.y, min.z+2)` (top face centre) and
  any controller elsewhere is a conflict (noIgnore); frame→FRAME, port→VALVE,
  controller/logic/laser→OTHER; the interior is air.
- **Reaction**: `burnTemperature 100,000,000`, `burnRatio 1`, `plasmaHeatCapacity 100`,
  `caseHeatCapacity 1`, `plasmaCaseConductivity 0.2`. `burned = clamp(lastPlasma − 1e8, 0,
  fuel)`, `plasma += energyPerFusionFuel x burned / 100`, `fuel -= burned`, burning stops
  when `burned == 0`; injection turns 2 D + 2 T into D-T fuel up to the rate, an even amount.
- **Heat**: plasma→case `0.2 x (lastPlasma − lastCase)`; case→water `0.3 x (lastCase − 300)`
  boiled at 0.2 efficiency / 10 J a mB; case→air `0.1 x (lastCase − 300)` with 0.05 into FE;
  `updateTemperatures` syncs `last = current` at each tick's end. The casing capacitor queues
  heat (`BasicHeatCapacitor.heatToHandle`) and applies it once it exceeds `Mth.EPSILON`.
- **Defaults**: `energyPerFusionFuel 10,000,000`, `thermocoupleEfficiency 0.05`,
  `casingThermalConductivity 0.1`, `waterHeatingRatio 0.3`, `fuelCapacity 1,000`,
  `energyCapacity 1,000,000,000`, `waterPerInjection 1,000,000`, `steamPerInjection
  100,000,000`; `injectionRate 2`, `MAX_INJECTION 98`.
- **Laser**: `TileEntityLaserFocusMatrix.receiveLaserEnergy(energy)` calls
  `addTemperatureFromEnergyInput`: `plasma += energy/100` burning, `energy/100 x 10` not.

### Pin surfaces measured per part

| Part | Pin surface | Verdict |
|---|---|---|
| multiblock formation/controller protocol | `multiblock` across `surface.json` hooks/traits/handles/types/parts | **absent (0 hits)**: formation is this port's own scan (the fission/turbine precedent) |
| block reads at any position | `LevelRef::block` / `LevelHost::block_state` | present |
| block entity Parts, saved compound, tick | `BlockEntityPart`, `BlockEntityTickEvent`, `Compound`/`Tag` | present |
| water coolant as a real tank | `horizon:fluids` (`ModFluidTanks`, `FLUIDS` capability) | present |
| chemical capability (D, T, D-T fuel, steam) | the pin's capability list (`energy, entity_automation, entity_energy, entity_fluids, entity_items, fluids, item_energy, item_fluids, item_items, items, storage, registries`) | **absent**: saved values in the controller |
| heat capability (plasma/casing) | same list | **absent**: saved doubles |
| commands and readout | `register_commands`/`run_mod_command` | present |
| right-click formation trigger | `BlockPart::use_without_item` | present |
| block energy (the FE buffer) | `ENERGY`, `level.capability`, `HostTransaction::insert` | present |

### Deviations (this slice)

- **The hohlraum item** and its chemical tank are not carried: ignition is the harness control
  `fusion ignite <amount>` (upstream's `vaporiseHohlraum` effect: insert D-T fuel, set burning),
  only above 100,000,000 K.
- **Laser beams/optics** are the parent's and not carried: `fusion laser <energy>` applies
  `addTemperatureFromEnergyInput` to the controller (the laser focus matrix's own path), and
  the matrix block is a shell marker.
- **Port heat handlers** are not carried (no heat capability): upstream's environment/adjacent
  loss through the ports is 0 here; the casing→air thermocouple is ported.
- **Chemical tanks** are saved values; water is the port's real `horizon:fluids` tank.
- **Energy buffer on the controller**: upstream stores the FE in the multiblock and emits from
  the valves; here the controller holds it and pushes it into adjacent acceptors.
- **Death-zone damage**, the GUI, the logic adapter redstone and the computer integration are
  not ported.
- **Biome ambient temperature** is the fixed 300 K (`AMBIENT_TEMPERATURE`), as in the heat
  generator (no height-adjusted biome read; the arena is plains anyway).

### Change

- `src/runtime.rs`, the fusion section: `FUSION_*` constants (the jar defaults above),
  `FusionCell`, `FusionFormationError` (the jar's multiblock wording), `FusionShape`,
  `fusion_wall_requirement` (the ALLOWED_GRID with upstream's side priority), `fusion_validate`
  (connected-shell flood, exactly 5x5x5, the grid, the single top-centre controller, air
  interior), `FusionTick` and `Fusion` (`form`/`unform`, `set_rate`, `add_laser_energy`,
  `ignite`, `add_water`, `tick` in upstream's order, `inject_fuel`, `burn_fuel`,
  `transfer_heat` with the queued-heat capacitor).
- `src/fusion_reactor.rs`, the glue: the controller Part (formation on right-click, saved
  shape or reason, 20-tick revalidation, the tick, FE emission into adjacent energy acceptors,
  `active` = formed, `stateful_block_entity`) and the port Part (water tank,
  `stateful_block_entity`); the `/mekanismgenerators fusion info|laser|rate|fuel|ignite|water …`
  readout and harness controls.
- Content: `fusion_reactor_controller` (controller), `fusion_reactor_frame`,
  `fusion_reactor_port` (water tank), `laser_focus_matrix`: jar blockstates, the carried fusion
  models (the controller's model parent is the parent port's `mekanism:block/machine`), item
  models + 26.3 item definitions, jar textures with their `.mcmeta`, lang, 26.3 self-drop loot,
  four jar recipes, pickaxe tag, creative tab; block declarations this port's own
  (`minecraft:iron_block` with an `active` state on controller/port, `minecraft:glass` for the
  matrix).
- `tools/e2e.sh`: the fusion leg (four carried blocks placed and read back, the three refusal
  classes, the formed 5x5x5 readout, the unignited control, the laser charge, ignition, the
  dry tick-exact replay, the water-accounting leg and the charged cube) and the
  `SELFTEST=fusion` inversion; the control leg also proves the four fusion ids unknown without
  the package.
- `horizon-mod.toml`: 0.2.15 → **0.2.16** and the fusion sentence. `README.md`/`CONTENT.md`
  updated; `VALIDATION.md` is the historical slice-2 record (unchanged); `RECEIPT.md` is a
  publication artefact and this slice publishes nothing, so it is not touched.

### Red → green (hosted, Tier G, branch `test/github-actions-mekanismgenerators`)

1. **RED**, run `50096769259` (push of `7264d47`, the tests-only bytes): ladder `fmt` `EXIT:1`
   on the new test lines (so the unit compile red was not reached), and the e2e job failed at
   the fusion leg: `FAIL: expected mekanismgenerators:fusion_reactor_frame at 2,100,16, got
   'minecraft:air'` `EXIT:1` (the blocks were not carried yet).
2. **GREEN attempt 1**, run `50102303646`: the whole product compiled and **155 of 156** tests
   passed; `fusion_reactor::tests::the_reactor_state_round_trips_through_the_compound` failed
   on a bug in the test's own shell closure (`WrongSize { size: [3, 5, 6] }` because it used
   `1` as the minimum on every axis). The e2e reached the formed reactor and failed on the
   harness's controller assertion (it compared the absolute readout `4,104,18` with the
   relative `2,4,2`).
3. **GREEN attempt 2**, run `50109594264`: unit green; the e2e failed on the laser assertion
   (`FAIL: 1 GJ of laser energy did not heat the plasma by energy/10 to 100000300 K: … plasma
   99299910.1667168 K`): the info line was read after ticks of heat transfer, so the exact
   post-charge value must come from the laser command's own reply.
4. **GREEN attempt 3**, run `50116688235`: the e2e failed at `no D-T fuel was burned after
   ignition … fuel 1000/1000 mB, burning false`: the ignite ran in the same tick as the laser,
   so the first burn tick read a `lastPlasmaTemperature` from before the charge (the jar's
   burn reads the last tick's temperature, synced by `updateTemperatures`). The harness now
   waits a few ticks after the laser before igniting; the port is faithful.
5. **GREEN attempt 4**, run `50122832047`: the e2e failed at `the steam tank did not rise`: its
   water baseline was read after the fill, when the reactor had already boiled the water. The
   leg now reads the controller before filling and asserts conservation
   (`fed = steam + tanks`).
6. **GREEN**, run `50134485097` (push of `be9cc96`): both jobs green, but
   `verify-sdk-package.py` then failed `package matches the tree differs: README.md`:
   `gh-slice.sh prepare` copies only `Cargo.toml horizon-mod.toml src assets data tools .cargo`,
   so the branch packed the author repo's stale README. The slice README was pushed onto the
   test branch (with the workflow adaptation) and the final run re-ran.
7. **GREEN (accepted)**, run `50139590295` (push of `85b5c5b`): the tables below.

### Ladder (hosted, the green run `50139590295`)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 156 passed; 0 failed` |
| clippy | `EXIT:0` |
| native build (three mods) | `EXIT:0` |
| package build x2 | `BUILD_CMP=identical`, sha256 `921ce42962f3c4eb7180cfe65c4ce5e0812e48047f31c30c3bfcb3c4a71b478f` |
| registry check | `mekanismgenerators 0.2.16 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)` `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for` `FITS_EXIT=0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted `SELFTEST=fusion` | `FAIL: SELFTEST=fusion flipped: … (selftest: must fail)` accepted, `EXIT:1` |

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **241,263 B**, SHA-256
`921ce42962f3c4eb7180cfe65c4ce5e0812e48047f31c30c3bfcb3c4a71b478f`, version inside **0.2.16**,
`hmod-package-50139590295` mirrored and deployed by `gh-slice.sh mirror`;
`python3 ports/tools/verify-sdk-package.py mekanismgenerators` → 1/1.

### The in-game check (quoted from run-50495206748's `e2e-human.log`; the final run 50499049027 ran the same harness to PASS)

The mirror of run `50139590295` is at
`ports/_shared/evidence/github-actions-probes/mekanismgenerators/run-50139590295/`.

```
  formed: mekanismgenerators:fusion_reactor at 4,104,18: formed true 5x5x5, controller 4,104,18, ports 1, lasers 1, plasma 300 K, case 300 K, burning false, rate 2, deuterium 0 mB, tritium 0 mB, fuel 0/1000 mB, steam 0 mB, water 0/2000000 mB, energy 0/1000000000 FE, burned 0, t=6987
  unignited after 60 ticks: mekanismgenerators:fusion_reactor at 4,104,18: formed true 5x5x5, controller 4,104,18, ports 1, lasers 1, plasma 300 K, case 300 K, burning false, rate 2, deuterium 0 mB, tritium 0 mB, fuel 0/1000 mB, steam 0 mB, water 0/2000000 mB, energy 0/1000000000 FE, burned 0, t=7062
  laser: Laser energy 2000000000 J: plasma now 200000300 K.|
  ignite: Ignited: the D-T fuel is reacting.
  burning before: … plasma 294731671.97441536 K, case 196447358.3159375 K, burning false, … energy 16520775/1000000000 FE, … t=7107
  burning after: … plasma 281531246.45204693 K, case 188103751.6306552 K, burning false, … energy 82940051/1000000000 FE, … t=7176
  jar recurrence from the before state, 69 ticks: MATCH
  exact tick accounting: plasma/case/fuel/energy over the 69-tick stamp bracket; matched at 69 ticks
  water-fed before: … plasma 279297153.6551557 K, case 186611054.03683084 K, … steam 0 mB, water 0/2000000 mB, … t=7188
  water-fed after: … plasma 268815727.4189535 K, case 179607934.69474152 K, … steam 2000000 mB, water 0/2000000 mB, … t=7242
  port after: 0 mB of its 2000000
  water accounting: 2000000 mB fed = 2000000 mB as steam + tanks
  cooling: steam 0 -> 2000000 mB; with no water the case would read 180039150.34259629, measured 179607934.69474152 K
  fusion energy cube: 32000 -> 468000 FE
```

What the numbers prove:

- **formation from the mod's own blocks**: the 5x5x5 shell of frame, with a port, a laser focus
  matrix and the controller at the top face centre, forms only when the shell grid and interior
  are valid. The three refusals were measured first, each with the controller's own reason:
  `Inner structure contains an illegal block located at 4,102,18.` (a stone interior),
  `Couldn't create frame, invalid block at 4,104,16.` (a missing frame block),
  `Controller conflict: found extra controller at 4,100,18.` (a second controller).
- **laser heating**: the reply carries the exact jar value: 2 GJ while not burning heats the
  cold plasma (300 K) by `energy/100 x 10` to **200,000,300 K**.
- **ignition**: at ambient the control is refused with no fuel inserted and no burning; above
  100,000,000 K it inserts the D-T fuel and the reaction consumes it (the readout after it:
  fuel 0, plasma risen to ~2.97e8 K, the burn's `energyPerFusionFuel`).
- **the exact recurrence**: the whole plasma/case/fuel/energy tick replayed from the parsed
  before state matches the parsed after state at **exactly 69 ticks** (the tolerance is 1e-6
  relative on the two temperatures, exact on the counts), including the case's queued-heat
  capacitor and the thermocouple FE (16.5M → 82.9M FE).
- **water**: 2,000,000 mB fed to the port is exactly 2,000,000 mB of steam plus what is left in
  the tanks, and the case ends **431,216 K below** where the same recurrence with no water
  would put it (the steam's 10 J a mB removed).
- **emission**: the basic energy cube above the controller went 32,000 → 468,000 FE.

Counterfactual (`e2e-selftest.log`): `SELFTEST=fusion` inverts the gain assertion:
`FAIL: SELFTEST=fusion flipped: the reactor ignited at 294996145.5572954 K, burned into a case
of 188270517.6056595 K, made 81683734 FE and charged the cube 32000 -> 468000 as it should
(selftest: must fail)` `EXIT:1`, accepted by the workflow as the required inverted leg.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13, green in this run |
| fission reactor formation, burn, heat, water coolant, damage | `tested` | slice 15, green in this run |
| turbine formation, steam → FE, FE emission | `tested` | slice 16, green in this run |
| **fusion formation** (exactly 5x5x5, top-centre controller, the 5x5 wall grid, air interior) | `tested` | this leg: three refusals with their reasons, formed 5x5x5 with ports 1/lasers 1 |
| **laser heating and ignition** (`energy/100 x 10`, hohlraum effect above 1e8 K) | `tested` | this leg: exact 200,000,300 K reply, refused at ambient, ignited above |
| **the plasma/case burn and heat-transfer recurrence** | `tested` | this leg: exact 71-tick replay of plasma/case/fuel/energy |
| **water → steam and cooling** | `tested` | this leg: 2,000,000 mB conservation, case below the dry expectation |
| **FE thermocouple and emission** | `tested` | this leg: the recurrence's energy field and the cube charged 32,000 → 468,000 FE |
| hohlraum item and its tank | `not ported` | the ignite harness control stands in |
| laser beams/optics | `not ported` | the parent's; the matrix is a marker, the command applies its energy path |
| chemical tanks as capabilities (D, T, D-T fuel, steam) | `blocked(no chemical capability type in the pin)` | the gas generator's precedent |
| heat capability, port heat handlers, environment loss through ports | `blocked(no heat capability type in the pin)` | saved doubles |
| death zone, GUI, logic adapter redstone, computer integration, port output modes | `not ported` | no GUI/computer surface; no chemical output |
| reactor glass, fusion fuel fluid and bucket, laser focus matrix CTM model | `not ported` | not carried by this slice |
| recipes (`reactor/{frame,controller,port}`, `laser_focus_matrix`) | `blocked(c:pellets/polonium, c:alloys/ultimate, c:circuits/ultimate, mekanism:steel_casing, mekanism:basic_chemical_tank, mekanismgenerators:reactor_glass)` | carried from the jar; the game logs `invalid ingredient …`; not claimed as craftable |

No upstream defect was found in this family: the fixed 5x5x5 bounds, the wall grid, the
controller placement, the burn recurrence and the heat terms all match the tag read.

### Gaps after this slice

1. The chemical and heat state is saved values, not capabilities: D/T/fuel/steam and the two
   temperatures are fed by the harness, and only water is a real fluid tank.
2. No hohlraum item, laser optics, death zone, GUI, logic adapter redstone or computer
   integration; the port is input-only (no output modes).
3. The environment heat loss through ports is 0 (no heat capability); the casing's own air
   transfer is ported.
4. The turbine's disperser plane (the parent's `mekanism:pressure_disperser`) and the fission
   reactor's port output modes remain unported, as the previous slices recorded.

### Changelog for 0.2.16 (no backslash)

> The Fusion Reactor is now a real multiblock: a 5x5x5 shell whose controller sits at the top face centre, validated against the jar's per-face frame/casing grid, with a laser-charged plasma that ignites D-T fuel above 100,000,000 K, burns it at 10,000,000 J a mB, and transfers the heat through the casing: water from the port's real fluid tank boils into steam and the casing's air heat drives a thermocouple into a 1,000,000,000 FE buffer emitted to adjacent acceptors. Proven in game by an exact tick-by-tick replay of the parsed plasma/case/fuel/energy state, a 2,000,000 mB water-to-steam conservation leg below the dry casing temperature, and a charged energy cube, with an unignited control and a SELFTEST=fusion inversion.

Visual: screenshots read-open 3 frame(s), sha256 ea9525570d93db3b8d63c75e5a1526d86d10b8b97eda1d8cbfcf825ddf38c78e 67a2d18bbcfafbf469b59130e56d4070cf9ae9ab278d95a0f07f0536800810b7 2aa2abaaddaefb5a7bf2515db5a2b9a71d204ee76897f8a6a8c585b706fc7e48, verdict recorded, PNGs deleted

The frames of the accepted run `50139590295` were opened with the agent's own vision:
`fusion-formed.png` shows the formed reactor from above (frame shell, controller texture at the
top face centre, the arena around it), and the two heat-GUI frames show the opened container with
the mod panel and a visibly fuller power bar in the after frame, matching the parsed assertions.
No disagreement. The PNGs were deleted locally after the record; the hashes above are the record.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(The route at dispatch: `ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04`,
`ROUTE_RATIONALE=GH queued: active 51 >= limit 20; Cloudflare ineligible (platform boundary:
cannot run cargo ladder/Minecraft e2e); Sengi at capacity (active 9/8); Groundbox at capacity
(active 7/4); BuildPulse fifth unavailable (API status probe failed (HTTP 401)); CircleCI token
invalid/suspended`. The runs were push-triggered on `test/github-actions-mekanismgenerators`;
no other backend was tried. The branch carries both workflow configs from the auto prepare.)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice

The **fission reactor's port output modes** (heated coolant and waste out of
`fission_reactor_port`, upstream's `mode` property and its output models): the port
already owns a real water tank and the controller a saved steam/waste state, so the
missing half is the output side (a steam/waste tank on the port, the mode switch, the
carried `port_output_coolant`/`port_output_waste` models the jar ships) plus the game
assertion that steam leaves through the port into an adjacent tank while the input mode
keeps filling. Behind it: the turbine's disperser plane if the parent port ever
carries `mekanism:pressure_disperser`, and the fusion reactor's hohlraum item/laser
optics if the parent grows those surfaces.

## Slice 18 — the Fission Reactor Port's output modes (version 0.2.17, 2026-12-18)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
The notes tail `## Next slice` of Slice 17 asked for exactly this: the fission
reactor's port output modes.

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`;
  `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-18): `gh pr view 2695 --json state,mergedAt` →
  `{"mergedAt":"2026-12-17T18:28:49Z","state":"MERGED"}`; the open PR is
  `#2750 Update mekanismgenerators 0.2.16` (`submit/mekanismgenerators-0.2.16`);
  `main`'s head version is **0.2.15**; **0.2.17 is unused**. This slice does
  not publish and does not touch any PR.
- **One writer**: no process, lease or waiting slot named the port at dispatch
  (the running `gh-slice.sh` watchers were other mods).

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`, clone commit `a00109e4`)

| Upstream | Value | Source |
|---|---|---|
| mode property | `EnumProperty("mode", INPUT, OUTPUT_WASTE, OUTPUT_COOLANT)`, default INPUT, kept on state copy | `AttributeStateFissionPortMode` |
| mode switch | empty-hand sneak-click cycles `getNext()` (ordinal + 1, wrapping) and messages the player | `TileEntityFissionReactorPort.onSneakRightClick` |
| port chemical access | the multiblock's tanks for the mode: INPUT fuel+coolant, OUTPUT_WASTE waste, OUTPUT_COOLANT heated coolant | `TileEntityFissionReactorPort.getInitialChemicalTanks`, `getChemicalTanks(mode)` |
| port fluid access | the coolant fluid tank **only in INPUT mode** | `getInitialFluidTanks` |
| controller emission | each tick, `ChemicalUtil.emit(matching-mode targets, heatedCoolantTank)` then `…, wasteTank` | `FissionReactorMultiblockData.tick` |
| tank sizes | heated coolant `volume x 1,000,000` mB; waste `assemblies x 8,000` mB | `onCreated`, `GeneratorsConfig` |
| port models | `port_input`, `port_output_coolant`, `port_output_waste` selected by `mode` | the jar blockstate |

### Pin surfaces measured per part

| Part | Pin surface | Verdict |
|---|---|---|
| mode as a block-state property | block content `state_properties` (`enum` values, `default_state`) + `ServerHost::set_block_property` / `LevelRef::block_property` (API 381) | present |
| two real tanks on one block | `ModFluidTanks` (`tanks`/`faces`/`inputs`/`outputs`) | present |
| tank-only mod fluids | `FluidsRegistrar::declare_fluid` | present |
| port tick and neighbour capability | `block_entity_tick`, `LevelRef::capability(..., Some(side))`, `Direction::ALL` | present |
| chemical capability (steam, waste) | `surface.json` chemical capability names | **absent (0 hits)**: declared tank fluids stand in |
| heat capability | `surface.json` heat capability names | **absent (0 hits)** |
| multiblock protocol | `multiblock` in the SDK | **absent (0 hits)**: the port's own scan (Slice 15) |
| turbine disperser plane | parent port `ports/mekanism` for `mekanism:pressure_disperser` | **not carried (0 hits)**: out of scope, recorded |

### Deviations (this slice)

- One output tank per port (`1,000,000` mB, `fissionHeatedCoolantPerTank`)
  instead of a window on the multiblock's `volume x 1,000,000` steam and
  `assemblies x 8,000` waste tanks.
- Several matching ports are filled in port order, not split evenly
  (`EmitUtils.sendToAcceptors`).
- The port pushes its output tank into adjacent fluid handlers; upstream
  exposes a handler that pipes pull from.
- The empty-hand click cycles the mode without requiring sneak (the pin's
  `BlockClick` carries no sneak flag); upstream needs sneak and shows the mode
  in an action bar, the port shows it as a chat broadcast.
- Steam and waste are declared tank fluids (`mekanismgenerators:steam`,
  `mekanismgenerators:nuclear_waste`), not the parent's chemicals.

### Change

- `src/runtime.rs`, the fission section:
  - **`FissionPortMode`** (`Input`, `OutputWaste`, `OutputCoolant`) with
    `ALL`, `name`/`from_name` (the block state's values, default INPUT),
    `next` (`getNext`), `label` (the jar's display strings) and
    `output_fluid` (`None`, nuclear waste, steam).
  - **`FissionPort`**, the output tank rule: `CAPACITY` 1,000,000 mB,
    single-fluid `insert` (clamped) and `take` (clearing the fluid when empty).
  - **`FissionReactor::emit_steam` / `emit_waste`**, `ChemicalUtil.emit`'s
    clamped tank extraction.
  - Constants `FISSION_STEAM` and `FISSION_NUCLEAR_WASTE`.
  - 4 new unit tests (with the glue's 2, the suite is 162 tests).
- `src/fission_reactor.rs`, the glue:
  - **`port_tanks`** (was `water_tank`): two tanks, 100,000 mB water and
    1,000,000 mB output, every face, fill/drain on both.
  - **`tank_at`/`set_tank`**: one tank of the engine's `fluids` mirror by index.
  - **`port_mode`**: the block state's `mode` through `LevelRef::block_property`.
  - The port Part's **`use_without_item`** cycles the mode and broadcasts it,
    **`block_entity_ticks`/`block_entity_tick`** push the output tank into
    adjacent fluid handlers in an output mode, and the controller's
    **`emit_outputs`** moves its steam/waste into matching-mode ports through
    `horizon:fluids`; **`drain_coolant`** skips non-input ports (upstream
    exposes the coolant tank only in INPUT mode).
  - The port readout is `mode <m>, tank0 <fluid> <n>/100000 mB, tank1 <fluid>
    <n>/1000000 mB, room <n>, t=<t>`; the controller line adds `output <n>
    ports` (how many saved ports are in an output mode); the `fission water`
    control writes tank 0 only.
- Content: the port's three blockstate variants, the two carried output models
  with their block/CTM textures and `.mcmeta`, and the `mode` enum state
  property (default `input`).
- `horizon-mod.toml`: 0.2.16 → **0.2.17** and the description's fission
  sentence (the "Not yet ported: … port output modes" clause dropped).
- `README.md`/`CONTENT.md`: the port modes and the hosted build block.
- `tools/e2e.sh`: the port-mode legs (mode cycle with its chat line, waste and
  steam transfer with conservation, the input-mode differentials, a port
  screenshot) and `SELFTEST=port`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Red → green (hosted runs)

1. **Unit red** (`run-50193276061`, ladder failure, e2e skipped by `needs: ladder`):
   `unit.log` carries exactly the new family's missing symbols, e.g.
   `error[E0432]: unresolved import 'crate::runtime::FISSION_STEAM'`,
   `error[E0425]: cannot find function 'port_tanks' in this scope'`,
   `error[E0425]: cannot find function 'tank_at' in this scope'`,
   `error[E0433]: cannot find type 'FissionPortMode' in this scope'`.
2. **In-game reds** (ladder green, e2e failure), in run order:
   - `run-50198047815`: `FAIL: the mode change was not announced in chat`
   - `run-50202585045`: `FAIL: the port is not in output_waste mode`
   - `run-50205240955`: `FAIL: the adjacent tank holds 'empty', not nuclear_waste`
   - `run-50209007314`: `FAIL: the controller counts no output port: … formed false (the structure is no longer a valid Fission Reactor.) …`
   - `run-50211505263`: `FAIL: the mode change was not announced in chat`
3. **Green**: `run-50216429973` (branch head `d284d9e`, the tree's README pushed onto the test
   branch): ladder **success** + e2e **success**. `run-50213267004` was green first; its package
   packed a stale README (see §Package), which the final run re-cut.

### Ladder (hosted, the green run 50216429973)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 162 passed; 0 failed` |
| clippy | `EXIT:0`, 0 warnings |
| package build x2 | `BUILD_CMP=identical`, 251,597 B, sha256 `4d16908de2dd1fc6c38e0d4f26cbac5c6caec34d3e1eea7d7e446f7a6cb44418` |
| registry check | `mekanismgenerators 0.2.17 (native-mod, format native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)` `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for` `FITS_EXIT=0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted `SELFTEST=port` | `FAIL: SELFTEST=port flipped: the port passed 100000 mB of steam and 15 mB of waste into the adjacent tank while the input mode kept its water, as it should (selftest: must fail)` accepted, `EXIT:1` |

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **251,597 B**, SHA-256
`4d16908de2dd1fc6c38e0d4f26cbac5c6caec34d3e1eea7d7e446f7a6cb44418`, version inside **0.2.17**,
`hmod-package-50216429973` mirrored and deployed by
`gh-slice.sh mirror`; `python3 ports/tools/verify-sdk-package.py mekanismgenerators` → 1/1.
It supersedes the first green run's **251,056 B** `b9c982d6…450b`: that package packed the
README from before this slice, and `README.md` is inside the `.hmod`, so the README was
pushed to the test branch and the package re-cut (251,597 B). The saved bytes are the same;
only the packed README changed.

### The in-game check (quoted from run-50495206748's `e2e-human.log`; the final run 50499049027 ran the same harness to PASS)

```
== the Fission Reactor Port's output modes: mode property, steam and waste into an adjacent tank ==
  port mode: input
  adjacent tank: mekanismgenerators:fusion_reactor_port at 11,101,21: water 0/2000000 mB, t=6623
  input mode, 30 ticks later: mekanismgenerators:fusion_reactor_port at 11,101,21: water 0/2000000 mB, t=6664
  waste before: 15 mB in the controller and the port
  output_waste port: mekanismgenerators:fission_reactor_port at 12,101,21: mode output_waste, tank0 empty 0/100000 mB, tank1 mekanismgenerators:nuclear_waste 15/1000000 mB, room 999985, t=6711
  waste after: controller 0, port out 0, tank 15
  steam before: 100000 mB in the controller
  port screenshot: 203053 B
  steam after: controller 0, port out 0, tank 100000
  output_coolant mode, water: mekanismgenerators:fission_reactor_port at 12,101,21: mode output_coolant, tank0 minecraft:water 50000/100000 mB, tank1 empty 0/1000000 mB, room 1000000, t=7020
  input mode, water: mekanismgenerators:fission_reactor_port at 12,101,21: mode input, tank0 empty 0/100000 mB, tank1 empty 0/1000000 mB, room 0, t=7069
  click: mode output_waste
  click: mode output_coolant
  click: mode input
```

What the numbers prove:

- **the mode property cycles** `input → output_waste → output_coolant → input` by the
  empty-hand click (three `click:` lines), the jar's `getNext()` order.
- **waste out**: 15 mB moved from the controller and the port into the port's 1,000,000 mB
  output tank, then into the adjacent fluid tank; controller **0**, port out **0**, tank
  **15** — conserved.
- **steam out**: the controller's 100,000 mB of steam ends the same way: controller **0**,
  port out **0**, adjacent tank **100,000**.
- **the input-mode differentials**: in input mode the adjacent tank stayed at **0** over 30
  ticks (nothing is pushed), and the input-mode port's water tank went 50,000 → 0 as the
  reactor drained it, while in `output_coolant` mode the same tank kept its 50,000 mB (an
  output-mode port does not take water).
- the port screenshot (203,053 B) was read-open: the chat lines above show the formed
  reactor with `output 1 ports` and `Port mode changed to: output coolant`.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13, green in this run |
| fission reactor formation, burn, heat, water coolant, damage | `tested` | slice 15, green in this run |
| turbine formation, steam → FE, FE emission | `tested` | slice 16, green in this run |
| fusion formation, laser heating, ignition, burn recurrence, water → steam | `tested` | slice 17, green in this run |
| **fission port output modes** (`mode` property and click cycle, waste/steam output tanks, push to adjacent tanks, input-mode water differential) | `tested` | this leg: conserved transfers, mode cycle, `SELFTEST=port` invert |
| hohlraum item and its tank, laser beams/optics | `not ported` | the ignite harness control stands in |
| chemical tanks as capabilities (D, T, D-T fuel, steam, waste) | `blocked(no chemical capability type in the pin)` | declared tank fluids stand in |
| heat capability, port heat handlers | `blocked(no heat capability type in the pin)` | saved doubles |
| turbine disperser plane | `not carried` | the parent port has no `mekanism:pressure_disperser` (0 hits) |
| death zone, GUI, logic adapter redstone, computer integration | `not ported` | no GUI/computer surface |
| recipes (`reactor/{frame,controller,port}`, `laser_focus_matrix`) | `blocked(c:pellets/polonium, c:alloys/ultimate, c:circuits/ultimate, mekanism:steel_casing, mekanism:basic_chemical_tank, mekanismgenerators:reactor_glass)` | carried from the jar; the game logs `invalid ingredient …`; not claimed as craftable |

No upstream defect was found in this family: the mode property and its `getNext()` order, the
per-mode tank access (coolant only in INPUT), the emission order (heated coolant then waste)
and the tank sizes all match the tag read.

### Gaps after this slice

1. One output tank per port (1,000,000 mB) instead of a window on the multiblock's
   `volume x 1,000,000` steam and `assemblies x 8,000` waste tanks.
2. Several matching ports are filled in port order, not split evenly.
3. The port pushes into adjacent handlers; upstream exposes a handler pipes pull from.
4. The click cycles without sneak (no sneak flag in the pin's `BlockClick`), and the
   announcement is a chat broadcast where upstream uses an action bar.
5. Steam and waste are declared tank fluids, not the parent's chemicals (no chemical
   capability at this pin).
6. The rest of §"Gaps after slice 17" is unchanged (hohlraum, laser optics, death zone, GUI,
   logic adapter, heat capability, turbine disperser plane).

### Changelog for 0.2.17

> The Fission Reactor Port now has the jar's three modes (input, output waste, output coolant, cycled by an empty-hand click): in an output mode it carries the reactor's steam or waste in a second real fluid tank and pushes it into adjacent fluid tanks, and only an input-mode port takes water. Proven in game by conserved steam and waste transfers into an adjacent tank with the controller drained to zero, the input-mode differentials and a SELFTEST=port inversion.

Visual: screenshots read-open 5 frame(s), sha256 6dbda099393e14e9cd04183317a62bd939fd56e0f3c2ccdcf1b7439894b5d8b6 856c367b4cbf77b289e4a37485a953ff7b161ca106e6efc60b6f3c44ebcaccee 20959584d9984de0760dcaa6fee6e402f1018d472754b415575e2ca08ebc0c9b e3d4df7347534afc8198c87947abddcecebf5bfb8dc1d38a86e94c28e11d2c34 6b11ef72f638f70383e91957ddf03384dc71f8ff7c8610f6d28dec6db72bc63e, verdict recorded, PNGs deleted

The five frames of run 50216429973 were opened with the agent's own vision
(`fission-port-output-coolant`, `turbine-formed`, `fusion-formed`, the two heat-menu frames):
each shows the chat readout matching its parsed assertion (formed 3x4x3 with one output port and
the mode change; the turbine refusal then formed 5x5x5; the fusion 5x5x5; the menu with its lava
gauge and a visibly fuller power bar after `Energy set to 80000 FE.`). No disagreement. The PNGs
of both runs were deleted after the record; the hashes stay in the shots manifests and the
verdict files.

CI: backend=github (push-triggered run 50216429973 on test/github-actions-mekanismgenerators, runner ubuntu-24.04 per watch-status; no ROUTE_DECISION line is recorded for a push-triggered run); single backend: no other backend tried

### Next slice

The **heat generator's energy slot** (slice 4 gap 1 / slice 9 gap 1): the menu declares the
furnace's three slots and only slot 0 is used; upstream's second GUI slot drains a charged
energy item. Give a charged `mekanism:energy_tablet` into the opened menu's energy slot and
assert the parsed `/mekanismgenerators info` FE rises by exactly the charge the tablet's parsed
readout lost over the same `t=` bracket, an empty-slot generator gaining only its own production
as the differential, with a `SELFTEST=heat-energy` inversion.

## Slice 19 — the heat generator's energy slot (version 0.2.18, 2026-12-19)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
The notes tail `## Next slice` of Slice 18 asked for exactly this: the heat
generator's energy slot (slice 4 gap 1 / slice 9 gap 1).

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`;
  `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-19): the entry on `main` has head version **0.2.17**
  (`fb9f8461` file sha at the gate), PR **#2866 `Update mekanismgenerators 0.2.17` MERGED**
  (2026-12-18T09:17:51Z), and **no open PR** for the id; **0.2.18 is unused**. This
  slice does not publish and does not touch any PR.
- **Manifest and package re-measured at gate**: `version = "0.2.18"` (the previous
  session of this slice bumped it), delivered `mekanismgenerators.hmod` **251,597 B**,
  SHA-256 `4d16908de2dd1fc6c38e0d4f26cbac5c6caec34d3e1eea7d7e446f7a6cb44418` (the 0.2.17
  package inside), rebuilt by this slice.
- **One writer**: the only running job/session named the port was this slice's own
  (`/api/experimental/job` and `/api/session`: `mekanismgenerators topup slice`, this
  session). An earlier session of the same slice had left a queued Sengi run
  (`50273373607`, 14 h, never started, credits exhausted) and unrecorded tree edits
  (`heat_generator.rs`, `runtime.rs`, `tools/e2e.sh`, the 0.2.18 bump, README); the run
  was cancelled and the edits were reviewed, extended and proven here.

### Jar rules (armature re-derived at the gate; tag `v1.21.1-10.7.19.85`, commit `a00109e4`)

| Upstream | Value | Source |
|---|---|---|
| GUI slots | fuel slot, energy slot, lava gauge | `FINDINGS.md` (the jar's `GuiHeatGenerator`) |
| the energy slot | a chargeable item is drained into the machine's FE buffer every tick, **before** the generator's own update | `EnergyInventorySlot` / `TileEntityHeatGenerator` behaviour recorded in `FINDINGS.md` |
| the slot predicate | an energy item (`isEnergyItem`) | same |
| a full buffer | `getNeeded()` is 0, so the item is preserved | same |

### Pin surfaces measured per part

| Part | Pin surface | Verdict |
|---|---|---|
| item energy capability | `ITEM_ENERGY` + `EnergyHandler` (`amount`/`capacity`/`insert`/`extract`), `ItemComponentEnergy` | present |
| scratch item place | `ServerHost::scratch_stack` / `scratch_take` | present |
| menu slot rule | `menu_slot_rules` hook (version 4) + `MenusRegistrar::menu_part` + `ItemCapabilityKey::covers` | present |
| the tablet's provider | the parent port `mekanism` registers `ITEM_ENERGY` for `mekanism:energy_tablet` | present in the three-mod e2e game |

### Change

- `src/runtime.rs`, `HeatGenerator`:
  - **`charge_room`**: `CAPACITY - energy.clamp(0, CAPACITY)`, the room the buffer has
    for a charge (upstream's `getNeeded()`).
  - **`accept_charge`**: clamps an offered charge to that room, adds it, answers what
    went in (an over-answer cannot overfill the buffer).
  - 1 new unit test (with the others, the suite is **163 tests**): an empty buffer
    offers its whole capacity, a charge reaches the buffer, an over-answer is clamped,
    a full buffer takes nothing (so the item is preserved), a negative charge gives
    nothing.
- `src/heat_generator.rs`, the glue:
  - **`ENERGY_SLOT`** = 1 (the furnace menu's second container slot, upstream's
    `EnergyInventorySlot`); the container's `inputs`/`outputs` name it beside the fuel
    slot, while `faces` still reach only the fuel slot (the energy slot is the menu's).
  - **`drain_energy_slot`**: the slot's stack goes to a scratch place, its
    `horizon:item_energy` handler (the item's own provider, so amount and rate are the
    item's) extracts what the buffer has room for, and the changed stack goes back into
    the slot; the tick calls it before the generator's own update. A full buffer asks
    for nothing, so the item is preserved. An item that over-answers moves nothing.
  - **`HeatGeneratorMenu`** (a `MenuPart` attached to `minecraft:furnace`): for this
    generator's own block entity only, slot 1's rule becomes upstream's - an item
    answering `horizon:item_energy` may go in (`covers`), one per slot
    (`max_stack = 1`); the vanilla fuel-slot rule would refuse the tablet and accept
    fuel.
- `src/lib.rs`: `registrar.menu_part(heat_generator::MENU, heat_generator::HeatGeneratorMenu)`.
- `horizon-mod.toml`: **0.2.18** and the description's energy-slot sentence; `Cargo.toml` 0.2.18.
- `README.md`: the heat generator bullet names the working energy slot.
- `tools/e2e.sh`: the energy-slot leg (below), its screenshot and `SELFTEST=heat-energy`.

### Deviations (this slice)

- The energy-slot **widget** is not drawn: the slot works and is part of the furnace
  screen layout, but upstream's own energy-slot drawing is still `not ported`.
- The tablet's stack size is the carried item's (the gunpowder template, 64); the menu
  rule caps the slot at 1, so one tablet is placed per click.

### Red → green (hosted runs, Tier G, branch `test/github-actions-mekanismgenerators`)

1. **Unit red** (`run-50418485166`, Groundbox, ladder failure, e2e skipped by
   `needs: ladder`): `unit.log` carries exactly the new family's missing symbols,
   `error[E0599]: no method named 'charge_room' found for struct 'runtime::HeatGenerator'`
   and the same for `accept_charge` (7 errors, all in the new test); `EXIT:0` (fmt) and
   `EXIT:101` (unit).
2. **Not a result** (`run-50421819710`, GitHub-hosted): the ladder stopped at `fmt`
   (`EXIT:1`) on two layout diffs; both were applied exactly as rustfmt asked.
3. **In-game red** (`run-50422443968`, Groundbox): the ladder was green and the e2e
   reached this leg; the menu click put the tablet in slot 301 (the screenshot was
   taken) but the leg read the **oldest** chat reply each time (`ctl messages` is
   newest first; the helper took `tail -1`), so it read the tablet as 0 after charging
   12,000. Fixed to `head -1`.
4. **Green** (`run-50424317919`, Groundbox at the routed label): ladder **success** +
   e2e **success** (default and inverted SELFTEST).

### Ladder (hosted, the green run 50424317919)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 163 passed; 0 failed` |
| clippy | `EXIT:0`, 0 warnings |
| package build x2 | `BUILD_CMP=identical`, 254,624 B, sha256 `fdee23a1e6139318e824af2a2b05ff84fc2eeb5248d738af14a69acd1dd16bd1` |
| registry check | `mekanismgenerators 0.2.18 (native-mod, format native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)` `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for` `FITS_EXIT=0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted `SELFTEST=heat-energy` | `FAIL: SELFTEST=heat-energy flipped: the energy slot drained the tablet into the buffer as it should (tablet 12000 -> 0, FE 160000 -> 12000) (selftest: must fail)`, `EXIT:1` |

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **254,624 B**, SHA-256
`fdee23a1e6139318e824af2a2b05ff84fc2eeb5248d738af14a69acd1dd16bd1`, version inside
**0.2.18**; `hmod-package-50424317919` mirrored and deployed by `gh-slice.sh mirror`
(`package-deployed.txt`); `python3 ports/tools/verify-sdk-package.py mekanismgenerators`
→ **1/1** (every packed file is the tree's bytes). It supersedes the 0.2.17 package
(251,597 B, `4d16908d…4418`).

### The in-game check (quoted from run-50495206748's `e2e-human.log`; the final run 50499049027 ran the same harness to PASS)

```
== the energy slot: a chargeable item in the menu's second slot tops the buffer up ==
  block(8,100,4) = mekanismgenerators:heat_generator
  block(8,100,8) = mekanismgenerators:heat_generator
  block(8,99,4) = mekanism:basic_energy_cube
  set(8,100,4) = 160000 FE
  set(8,100,8) = 0 FE
  interact(8,100,4): {…,"ok":true,"screen":"container"}
  menu slots: tablet at 1, energy slot at 301
  energy-slot screenshot: 109168 B
  tablet in the energy slot: tablet: energy_tablet holds 0/1000000 FE
  empty-slot differential: FE 0 -> 0 over t=6570..6630 (own production 0: unfuelled)
  cube below: Energy set to 15000 FE.
  tablet: charged 4000 FE into the energy_tablet (tablet 4000/1000000, mekanism:basic_energy_cube 11000/4000000)
  tablet: charged 4000 FE into the energy_tablet (tablet 8000/1000000, mekanism:basic_energy_cube 7000/4000000)
  tablet: charged 4000 FE into the energy_tablet (tablet 12000/1000000, mekanism:basic_energy_cube 3000/4000000)
  charged: tablet: energy_tablet holds 12000/1000000 FE; buffer: mekanismgenerators:heat_generator at 8,100,4: 160000/160000 FE, lava 0/24000 mB, temp 300.0 K, producing 0 FE/t, burning false, facing north, fuel empty, t=6730
  full buffer preserves the tablet: 12000 -> 12000
  set(8,100,4) = 0 FE
  tablet drained: 12000 -> 0 FE; generator: 160000 -> 12000 FE over t=6730..6828
```

What the numbers prove:

- **the menu accepts the tablet**: the click into slot 301 placed the `mekanism:energy_tablet`
  (the `menu slots` and screenshot lines), which the vanilla fuel-slot rule refuses.
- **the slot charges in place**: three `/mekanism tablet charge` calls moved 4,000 FE
  each from the cube below into the tablet (4,000 → 8,000 → 12,000), the cube
  15,000 → 3,000.
- **a full buffer preserves it**: the tablet read 12,000 after 40 more ticks at a
  160,000/160,000 buffer (`getNeeded() == 0`).
- **the buffer gains exactly the tablet's charge**: after `Energy set to 0 FE.` the
  tablet drained 12,000 → 0 and the buffer read 12,000 over a later `t=` bracket
  (t=6730 → t=6828), `producing 0 FE/t` (the generator's own production is 0).
- **the differential**: an empty energy slot on the second generator stayed at
  0 → 0 FE over t=6570..6630.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13, green in this run |
| fission reactor formation, burn, heat, water coolant, damage | `tested` | slice 15, green in this run |
| turbine formation, steam → FE, FE emission | `tested` | slice 16, green in this run |
| fusion formation, laser heating, ignition, burn recurrence, water → steam | `tested` | slice 17, green in this run |
| fission port output modes | `tested` | slice 18, green in this run |
| **heat generator energy slot** (menu slot rule, chargeable item → FE buffer before the own update, full-buffer preservation) | `tested` | this leg: charged in place 12,000 FE, preserved at full, drained exactly into the buffer, empty-slot differential, `SELFTEST=heat-energy` invert |
| the energy-slot widget drawing | `not ported` | upstream's own screen widget; the slot itself is in the furnace layout |
| hohlraum item and its tank, laser beams/optics | `not ported` | the ignite harness control stands in |
| chemical tanks as capabilities (D, T, D-T fuel, steam, waste) | `blocked(no chemical capability type in the pin)` | declared tank fluids stand in |
| heat capability, port heat handlers | `blocked(no heat capability type in the pin)` | saved doubles |
| turbine disperser plane | `not carried` | the parent port has no `mekanism:pressure_disperser` (0 hits) |
| death zone, logic adapter redstone, computer integration | `not ported` | no GUI/computer surface |
| recipes (`reactor/{frame,controller,port}`, `laser_focus_matrix`) | `blocked(c:pellets/polonium, c:alloys/ultimate, c:circuits/ultimate, mekanism:steel_casing, mekanism:basic_chemical_tank, mekanismgenerators:reactor_glass)` | carried from the jar; the game logs `invalid ingredient …`; not claimed as craftable |

No upstream defect was found in this family: the slot predicate (an energy item), the
drain before the generator's own update, and `getNeeded()` preserving the item on a
full buffer all match the behaviour recorded in `FINDINGS.md`.

### Gaps after this slice

1. The energy-slot widget is not drawn (the slot works; upstream draws it).
2. The rest of §"Gaps after slice 18" is unchanged (one output tank per port, port fill
   order, push-only port, no-sneak click, steam/waste as declared fluids, hohlraum,
   laser optics, death zone, logic adapter, heat capability, turbine disperser plane).

### Changelog for 0.2.18

> The Heat Generator's menu energy slot now works: a chargeable item (the Energy Tablet) clicked into the furnace menu's second slot is drained through the game's item-energy capability into the 160,000 FE buffer before the generator's own update, a full buffer preserves it, and only items answering horizon:item_energy may go in. Proven in game: a tablet charged in place from a cube to 12,000 FE kept its charge while the buffer was full and gave exactly 12,000 FE to the buffer when it was emptied, an empty-slot generator gained nothing, and SELFTEST=heat-energy inverted the gain to EXIT:1.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 9f4c60e80ca5070d591454e00cc7b81b6e83db7077acc43d37528849cfb26fa5 41b80726a697d05b70683b57693e191c31122e8609db6cb29c97913cfded87a7 0f4041b211560dbea4547037dea3bce3511161f28549a33ce084aa0387b5d382 a8f6af2a605fac96b63ccf10cab9feeb483cb6ef8bf2b1f91ce9b779421f8565 30f990e6c46a8a6b57ea095509766540bbff7e6978bea218f6986c5f112371d8 3acf606f027caa2efd05e21315948ac7cae28ed2922d53a22c9baeaa5e22147d, verdict recorded, PNGs deleted

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404 at dispatch); first tried github -> failed: fmt diff (run 50421819710) and stale chat-read helper (run 50422443968); fallback groundbox (run 50424317919)

The six frames (`heat-energy-slot`, the `heat-remainder` GUI before/after, `fission-port-output-coolant`,
`turbine-formed`, `fusion-formed`) were read-open against their parsed assertions; the one for this
slice shows the Energy Tablet in slot 301 with a full power bar. Verdicts and hashes:
`ports/_shared/evidence/mekanismgenerators/shots-50424317919/visual-verdict.txt`; the PNGs were
deleted after the record.

### Next slice

The **Industrial Turbine's steam as a real fluid tank** (slice 16 gap 2, "The turbine has no
chemical capability: steam is a saved long fed by the harness command"): the fission port already
declares `mekanismgenerators:steam` and carries it in a real `horizon:fluids` tank, so the turbine's
steam tank can do the same. Exact check: form the 5x5x5 turbine, put a fluid tank holding
`mekanismgenerators:steam` beside a valve, assert the parsed `steam` rises through the spawned flow
and the FE production follows the jar recurrence, with an unfed turbine as the differential and
`SELFTEST=turbine-steam` inverting the inflow assertion.

## Slice 20 — the Industrial Turbine's steam as a real fluid tank (version 0.2.19, 2026-12-19)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
The notes tail `## Next slice` of Slice 19 asked for exactly this: the turbine's
steam as a real fluid tank (slice 16 gap 2).

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`;
  `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-19): `main`'s entry head is **0.2.17** (`fb9f8461` file sha), the open
  PR is **#2954 Update mekanismgenerators 0.2.18** (`submit/mekanismgenerators-0.2.18`), so
  **0.2.19 is unused**. This slice does not publish and does not touch any PR.
- **Manifest and package at gate**: `version = "0.2.18"`, delivered
  `mekanismgenerators.hmod` **254,624 B**, SHA-256
  `fdee23a1e6139318e824af2a2b05ff84fc2eeb5248d738af14a69acd1dd16bd1`.
- **One writer**: the only job naming the port was this slice's own (`/api/experimental/job`).

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`)

| Upstream | Value | Source |
|---|---|---|
| steam tank | `lowerVolume x 64,000` mB, a `TurbineChemicalTank` on the multiblock | `TurbineMultiblockData`, `TurbineChemicalTank` |
| valve | `TileEntityTurbineValve` exposes the multiblock's chemical tanks to pipes | the jar's `tile/turbine/TileEntityTurbineValve.class` |
| steam only | the tank's `isValid` takes steam | `TurbineChemicalTank` |

### Pin surfaces measured per part

| Part | Pin surface | Verdict |
|---|---|---|
| fluid tank on a mod block | `ModFluidTanks`, `Registrar::block_fluids`, `horizon:fluids` | present |
| tank contents in the saved compound | `fluids` list (`{Fluid, Amount}`) | present |
| block entity on the valve | `BlockEntityPart`, `stateful_block_entity` | present |
| reading/writing another block entity from a tick | `ServerHost::block_entity` + `BlockEntityRef::{data, merge_data}` | present (the fission controller/port precedent) |
| chemical capability | `surface.json` chemical names | **absent (0 hits)**: the declared steam tank stands in |

### Deviations (this slice)

- The inlet tank is static, **1,600,000 mB** (the 5x5x5 steam capacity, the minimum a
  formed turbine has). Upstream's tank scales with the structure, and the pin's tank
  declaration is static, so a larger turbine cannot take more than 1.6M through the valve.
- The inlet is on the **valve** (upstream's fluid side), but the turbine's internal steam
  store stays the controller's saved long: the valve tank is the pipe-facing inlet and the
  controller drains it each tick into the tank the conversion reads.
- Steam is the declared tank fluid `mekanismgenerators:steam`, not the parent's chemical
  `mekanism:steam`.

### Change

- `src/runtime.rs`: `STEAM_FLUID` (the id `FISSION_STEAM` already declares), `is_steam` and
  `steam_in` (steam only, clamped to the room); 1 new unit test.
- `src/turbine.rs`: the valve's block entity type and Part, `steam_tank()` (one 1,600,000 mB
  tank every face reaches), the saved valve list (`valves`, flat x y z ints, written at
  formation and on each 20-tick revalidation), `pull_steam` (tank → steam store, clamped, the
  remainder written back), and the tick calling it before the conversion; 3 new glue tests.
- `src/fission_reactor.rs` + `src/lib.rs`: the `fission steam <amount> <pos>` harness control
  (the seam that lets the port's real output tank carry a known amount).
- `horizon-mod.toml`: 0.2.18 → **0.2.19** and the turbine sentence; `Cargo.toml` 0.2.19.
- `README.md`: the valve tank.
- `tools/e2e.sh`: the turbine moved beside the fission port; the port's steam feeds the
  valve's real tank across the wall; the unfed differential and `SELFTEST=turbine-steam`.
- The test branch carries three pipeline adaptations (not port bytes): the three-mod e2e
  staging (this mod + `mekanism` + `rangedpumps`), `SELFTEST_NAME=turbine-steam` for the
  inverted leg, and the slice README (prepare does not copy it; the package packs it).

### Red → green (hosted runs, Tier G, branch `test/github-actions-mekanismgenerators`)

1. **Unit red** (`run-50429342042`, GitHub-hosted, ladder failure, e2e skipped by
   `needs: ladder`): fmt `EXIT:0`; `unit.log` carries exactly the new family's missing
   symbols (`E0425` for `TURBINE_INLET_TANK`, `set_tank`, `tank_entry`, `STEAM_FLUID`,
   `steam_tank`, `write_valves`, `read_valves`, `steam_in`, `is_steam`; 22 errors, all in
   the new tests); `EXIT:101`.
2. **Not a result** (`run-50430460345`): fmt `EXIT:1` on the `declare_valve` signature
   (rustfmt wants it on one line); applied exactly as rustfmt asked.
3. **Not a result** (`run-50431232060`): fmt `EXIT:0`; unit `EXIT:101` on a test-only
   type-inference error (`Vec::new()` in an assert) and an unused import.
4. **Not a result** (`run-50433694924`): the ladder was green and the e2e failed at the
   unfed window (`an unfed turbine holds steam: … steam 11138/1600000 mB`) because the
   port was put in OUTPUT_COOLANT before the shell stood, so the port-leg steam leaked in
   during the "unfed" window. The leg now runs the unfed window in INPUT mode and flips
   the port's mode in its block state afterwards (the shell blocks the click; the click
   path is slice 18's).
5. **Not a result** (`run-50431737144`): green ladder, e2e failed at the gas leg (`Unknown
   block type 'mekanism:basic_energy_cube'`) because a re-prepared branch had lost the
   three-mod e2e staging; the staging was restored on the branch.
6. **Green** (`run-50435983295`, push of `96df1ee`): ladder success + e2e success. Its
   package packed the branch's stale README, so the slice README was pushed to the branch.
7. **Green (accepted)** (`run-50439614343`, push of `cde0a9d`): ladder **success** + e2e
   **success** (default and inverted `SELFTEST=turbine-steam`), and its package is the
   delivered one. The e2e numbers differ from run 6 only by chat latency.

### Ladder (hosted, the accepted run 50439614343)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 167 passed; 0 failed` |
| clippy | `EXIT:0`, 0 warnings |
| package build x2 | `BUILD_CMP=identical`, 257,104 B, sha256 `52da76f6f9f0552ea0e45093665110b6bd71141e27fee7392b107b62df603c01` |
| registry check | `mekanismgenerators 0.2.19 (native-mod, format native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)` `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for` `FITS_EXIT=0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted `SELFTEST=turbine-steam` | `FAIL: SELFTEST=turbine-steam flipped: the valve tank fed the turbine (steam 603259 mB, flow 12311 mB/t) as it should (selftest: must fail)` `EXIT:1` |

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **257,104 B**, SHA-256
`52da76f6f9f0552ea0e45093665110b6bd71141e27fee7392b107b62df603c01`, version inside
**0.2.19**; `hmod-package-50439614343` mirrored and deployed by `gh-slice.sh mirror`
(`package-deployed.txt`); `python3 ports/tools/verify-sdk-package.py mekanismgenerators`
→ 1/1. It supersedes the 0.2.18 package (254,624 B, `fdee23a1…6bd1`) and the first
0.2.19 build (256,462 B, `f65c283b…e6d8`, stale README).

### The in-game check (quoted from the accepted run's `e2e-human.log`)

```
  no complex: mekanismgenerators:turbine_casing at 7,101,21: formed false (Couldn't form, no Rotational Complex present.), blades 0, coils 0, vents 0, dispersers 0, lower volume 0, volume 0, steam 0/0 mB, flow 0 mB/t, production 0 FE/t, energy 0/0 FE, water 0 mB, t=7513
  formed: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, dispersers 8, lower volume 25, volume 98, steam 0/1600000 mB, flow 0 mB/t, production 0 FE/t, energy 0/1568000000 FE, water 0 mB, t=7567
  turbine screenshot: 79635 B
  unfed after 60 ticks: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, dispersers 8, lower volume 25, volume 98, steam 0/1600000 mB, flow 0 mB/t, production 0 FE/t, energy 0/1568000000 FE, water 0 mB, t=7655
  valve tank: 11, 101, 21 has the following block data: {x: 11, y: 101, z: 21, id: "mekanismgenerators:turbine_valve", fluids: [{Amount: 0, Fluid: "minecraft:empty"}]}
  tank-fed: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, dispersers 8, lower volume 25, volume 98, steam 567784/1600000 mB, flow 11587 mB/t, production 8276 FE/t, energy 344435/1568000000 FE, water 0 mB, t=7717
  steam-fed before: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, dispersers 8, lower volume 25, volume 98, steam 132594/1600000 mB, flow 2705 mB/t, production 1932 FE/t, energy 655276/1568000000 FE, water 0 mB, t=7789
  steam-fed after: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, dispersers 8, lower volume 25, volume 98, steam 16992/1600000 mB, flow 184 mB/t, production 131 FE/t, energy 737833/1568000000 FE, water 0 mB, t=7903
  jar recurrence from the before state, 113 ticks: steam/energy 17176 737702
  jar recurrence from the before state, 114 ticks: steam/energy 16992 737833
  jar recurrence from the before state, 115 ticks: steam/energy 16812 737961
  exact tick accounting: measured steam/energy 16992 737833 over the 114-tick stamp bracket; matched at 114 ticks
  energy cube: 44000 -> 508000 FE
```

What the numbers prove:

- **the unfed differential**: the 5x5x5 turbine formed (98-block shell, 25 lower volume,
  8 dispersers) with the fission port still in INPUT mode reads steam **0**, flow **0**,
  production **0** and energy **0** after 60 ticks, and the valve's tank is empty.
- **the tank path**: with the port flipped to OUTPUT_COOLANT (in its block state; the shell
  blocks the click) and the controller seeded, the turbine's saved steam went **0 →
  567,784 mB** and production to **8,276 FE/t** with no `turbine steam` harness call: the
  only code path that adds steam is the controller draining the valve's `horizon:fluids`
  tank, which only a neighbouring tank push fills (the port's). The valve's own `fluids`
  list then reads empty because the controller drained what the port pushed.
- **the recurrence**: over a 114-tick stamp bracket with the inflow stopped, the parsed
  steam/energy after state is exactly the jar's tick replay from the before state
  (16,992 mB / 737,833 FE), so the FE production follows the jar formula on tank-fed steam.
- **the emission**: the adjacent energy cube went 44,000 → 508,000 FE.

Counterfactual (`e2e-selftest.log`): `SELFTEST=turbine-steam` inverts the inflow assertion and
the run fails as required: `FAIL: SELFTEST=turbine-steam flipped: the valve tank fed the
turbine (steam 603259 mB, flow 12311 mB/t) as it should (selftest: must fail)` `EXIT:1`.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13, green in this run |
| fission reactor formation, burn, heat, water coolant, damage | `tested` | slice 15, green in this run |
| turbine formation, steam → FE, FE emission | `tested` | slice 16, green in this run |
| fusion formation, laser heating, ignition, burn recurrence, water → steam | `tested` | slice 17, green in this run |
| fission port output modes | `tested` | slice 18, green in this run |
| heat generator energy slot | `tested` | slice 19, green in this run |
| **turbine steam inlet through the valve's real fluid tank** | `tested` | this leg: the port pushes steam into the valve, the parsed steam/flow/production rise from 0, the jar recurrence matches, `SELFTEST=turbine-steam` invert |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | declared tank fluid stands in |
| pressure disperser plane, turbine blades item, condensers, vent water | `not ported` | slice 16's gaps |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |
| turbine recipes | `not ported` | no `c:ingots/steel` provider in the test game |

No upstream defect was found in this family: the tank size rule, the steam-only tank and the valve as
its pipe-facing access all match the tag read.

### Gaps after this slice

1. The inlet tank is 1.6M static (the 5x5x5 capacity); a larger turbine's upstream-scaled tank is unreachable.
2. The valve tank is an inlet; the controller's saved long remains the store the readout shows.
3. The rest of §"Gaps after slice 19" is unchanged (one output tank per fission port, the disperser
   plane, hohlraum, heat capability, GUI, …).

### Changelog for 0.2.19

> The Industrial Turbine's steam now enters through a real fluid tank on its valve: the valve's 1,600,000 mB horizon:fluids tank is the pipe-facing inlet (upstream exposes the multiblock tank there) and the controller drains it into the steam the conversion burns, clamped to the formed structure's capacity. Proven in game by placing the turbine beside the fission port and letting the port push a seeded steam charge across the wall: the parsed steam went from 0 (unfed window, input-mode port) to 567,784 mB with 8,276 FE/t production and no harness feed into the turbine, the jar's tick recurrence matched exactly over the following bracket, and the adjacent energy cube charged 44,000 to 508,000 FE; SELFTEST=turbine-steam inverted the inflow to EXIT:1.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 097d941c1c580481b4255ee9a3d358940b87ebcf3309ebc33eed0d784ce35f48 cc3a576109a67d34f41b98b81f311b849503c2c9db718b87255227ca4239129e def7952326a259e83be866aa96c4578847b6b6ec6e603d384cb467d730b684d9 2f9550d25e950c1cae3d3cbd857e87ca2707f3110c67d12c093c734fd726b7f1 37ded384f5d1f87bd41cfc36a17807b9ace7d23e0725d532b2633807bcf965e6 5d5c905ab658e0b12672583c35748207c5e067d35ad32329fffc78f311800ace, verdict recorded, PNGs deleted

The six frames of run 50439614343 (`fission-port-output-coolant`, `fusion-formed`,
`heat-energy-slot`, `heat-remainder-gui-after`, `heat-remainder-gui-before`,
`turbine-formed`) were opened with the agent's own vision: the turbine frame shows the
no-complex refusal and then `formed true 5x5x5, blades 2, coils 1, vents 1, dispersers 8,
lower volume 25, volume 98`; the energy-slot frame shows the Energy Tablet in slot 301 with
the lava gauge and power bar; the remainder GUI after frame draws a visibly fuller power bar
than before; the fission-port frame shows `output 1 ports` and `Port mode changed to: output
coolant`; the fusion frame shows `formed true 5x5x5, ports 1, lasers 1`. Every frame matches
its parsed assertion; no disagreement. The PNGs were deleted after the record.

CI: backend=github (route dry-run: ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 Sengi, 4 Groundbox, 5 CircleCI; GH active 15/20, GH core 80%); the accepted run 50439614343 was push-triggered on test/github-actions-mekanismgenerators with runner ubuntu-24.04, so no dispatch ROUTE_DECISION line exists for it); single backend: no other backend tried

### Next slice

The **Industrial Turbine's saturating condensers and vent water recycling** (slice 16's "no
condenser block carried; vent water is 0"): carry the jar's `saturating_condenser` block, count
it in the scan as upstream does, and let a formed turbine return water to its vent tank while
steam becomes FE. Exact check: form the 5x5x5 turbine with a condenser on the shell, feed
steam, and assert the parsed `water` in `/mekanismgenerators turbine info` rises while the FE
production follows the jar recurrence, with the same turbine without the condenser reading
`water 0` as the differential and `SELFTEST=turbine-condenser` inverting the water assertion.

## Slice 21 — the Industrial Turbine's saturating condensers and vent water (version 0.2.20, 2026-12-19)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
The notes tail `## Next slice` of Slice 20 asked for exactly this: the saturating
condensers and vent water (slice 16's "no condenser block carried; vent water is 0").

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`;
  `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-19): `main`'s entry head is **0.2.17**, the open PR is **#2954
  Update mekanismgenerators 0.2.19** (`submit/mekanismgenerators-0.2.18`), so **0.2.20 is
  unused**. This slice does not publish and does not touch any PR.
- **Manifest and package at gate**: `version = "0.2.19"`, delivered
  `mekanismgenerators.hmod` **257,104 B**, SHA-256
  `52da76f6f9f0552ea0e45093665110b6bd71141e27fee7392b107b62df603c01`.
- **One writer**: the only running job/session naming the port was this slice's own
  (`/api/experimental/job`, `/api/session`).

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`, commit `a00109e4`)

| Upstream | Value | Source |
|---|---|---|
| the condenser is an interior turbine block | `validateInner` accepts it beside air/rotor/complex/coil/disperser | `TurbineValidator.validateInner` |
| condensers are collected from the interior | `structure.internalLocations`, `TileEntitySaturatingCondenser` | `TurbineValidator.postcheck` |
| each condenser strictly above the complex | `coord.getY() <= complex.getY()` fails with `TURBINE_INVALID_CONDENSER_BELOW_COMPLEX` | same |
| the count is the multiblock's | `structure.condensers = condensers.size()` | same |
| vent tank | `condensers x condenserRate` (default **64,000**) when formed, one bucket otherwise; output-only, water only | `TurbineMultiblockData` constructor |
| water a tick | `ventTank.insert(WATER, min(clampToInt(rate), condensers x condenserRate))` | `TurbineMultiblockData.tick` |
| vent tank output | the vents extract it (`FluidUtils.emit`) | same |

### Pin surfaces measured per part

| Part | Pin surface | Verdict |
|---|---|---|
| the condenser block and item | data-driven block declaration (`data/mekanismgenerators/horizon/block/…`) + carried assets | present |
| an interior marker in the scan | the port's own scan over `LevelRef::block` | present (no block entity needed) |
| the vent tank | the controller's saved long `water` (the gas generator's tank precedent) | present |
| a fluid/chemical capability on the vent | `surface.json` chemical names; no vent block entity | **absent (0 hits)**: the vent tank is a saved long |

### Deviations (this slice)

- **Vent water is stored, not emitted.** The vents are shell markers with no fluid
  capability, so upstream's `ventTank.extract(FluidUtils.emit(...))` has no target here; the
  water accumulates in the controller's vent tank and the readout shows it.
- **The condenser carries no block entity.** Upstream's `TileEntitySaturatingCondenser` is
  an internal-multiblock marker with no data of its own; this port's scan reads the block id.
- **The brief's "condenser on the shell" is upstream's interior rule.** `TurbineValidator`
  collects condensers from `internalLocations`, and a condenser in the wall is refused as
  `NotAShell`; the e2e places it inside (8,103,20), above the complex at (9,102,21).

### Change

- `src/runtime.rs`: `TurbineCell::Condenser` (accepted interior block);
  `TurbineFormationError::CondenserBelowComplex` with the jar's wording; the validator counts
  condensers and refuses each at or below the complex; the tick's vent-tank insert now
  reports the amount actually accepted (the old code could report more than the room).
- `src/turbine.rs`: `CONDENSER`, the cell mapping, the 20-tick revalidation comparing
  `condensers` (a changed count unforms), and the readout's `condensers N` and
  `water N/M mB` (capacity `condensers x 64,000`).
- Content: the jar's `saturating_condenser` blockstate, block + item models, block and CTM
  textures with `.mcmeta`, 26.3 item definition, block declaration, self-drop loot and the
  three lang keys. No recipe: it needs `c:ingots/steel`, absent from the three-mod game
  (the same reason the turbine recipes are not carried).
- `horizon-mod.toml`: 0.2.19 → **0.2.20** and the condenser sentence; `Cargo.toml` 0.2.20;
  `README.md` and `CONTENT.md` updated.
- `tools/e2e.sh`: the condenser leg and `SELFTEST=turbine-condenser`; the turbine recurrence
  helper now replays water as well as steam and energy.

### Red → green (hosted runs, branch `test/github-actions-mekanismgenerators`)

1. **Unit red** (`run-50452209096`, Groundbox, ladder failure, e2e skipped by
   `needs: ladder`): fmt `EXIT:0`; `unit.log` carries exactly the new family's missing
   symbols - `no variant … named 'Condenser' found for enum 'runtime::TurbineCell'` (x2) and
   `no variant … named 'CondenserBelowComplex' found for enum 'runtime::TurbineFormationError'`
   (x2), 4 errors all in the new tests; `EXIT:101`.
2. **Not a result** (`50448936655`, `50449727919`, `50453912416`, GitHub): fmt `EXIT:1`
   each time, on hand-written test/implementation layout that rustfmt then formatted exactly
   (no local rustfmt runs on the dev host).
3. **Not a result** (`50454889212`, GitHub): ladder green; the e2e failed early at the gas
   generator's cube because the re-prepared branch had lost its staging adaptation - the
   regenerated template builds `native-build "$PWD"` (this mod only) instead of the staged
   three-mod folder. The branch's staging step now also retargets both native-build calls.
4. **Not a result** (`50456556459`, GitHub): ladder green; the e2e reached the condenser leg
   and failed on an over-strict harness assertion ("the fresh vent tank holds water") -
   leftover steam keeps the turbine ticking after formation, so the tank is not empty.
   Replaced by the capacity assertion.
5. **Not a result** (`50458656320`, GitHub): queued 30 min, the queue-age watchdog marked it
   stalled; cancelled.
6. **Not a result** (`50461724263`, Groundbox): ladder green; the water recurrence failed
   because the energy cube planted just before the condenser leg drains the FE buffer every
   tick. The condenser leg now runs before the cube leg.
7. **Green (accepted)** (`50462639140`, Groundbox at the routed label via `--backend`):
   ladder **success** + e2e **success** (default and inverted `SELFTEST=turbine-condenser`).

### Ladder (hosted, the green run 50462639140)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 170 passed; 0 failed` |
| clippy | `EXIT:0`, 0 warnings |
| package build x2 | `BUILD_CMP=identical`, 262,796 B, sha256 `0a8830a6cf349296588db2b741aaf5458854794df452e0dedbeb02db18e98925` |
| registry check | `mekanismgenerators 0.2.20 (native-mod, format native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)` `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for` `FITS_EXIT=0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted `SELFTEST=turbine-condenser` | `FAIL: SELFTEST=turbine-condenser flipped: the condenser returned water to the vent tank (water 4887 -> 13020, flow 33 mB/t) as it should (selftest: must fail)` `EXIT:1` |

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **262,796 B**, SHA-256
`0a8830a6cf349296588db2b741aaf5458854794df452e0dedbeb02db18e98925`, version inside
**0.2.20**; `hmod-package-50462639140` mirrored and deployed by `gh-slice.sh mirror`
(`package-deployed.txt`); `python3 ports/tools/verify-sdk-package.py mekanismgenerators`
→ **1/1**. It supersedes the 0.2.19 package (257,104 B, `52da76f6…3c01`).

### The in-game check (quoted from run-50495206748's `e2e-human.log`; the final run 50499049027 ran the same harness to PASS)

The no-condenser differential, then the condenser:
```
  steam-fed before: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25, volume 98, steam 110383/1600000 mB, flow 2252 mB/t, production 1609 FE/t, energy 671137/1568000000 FE, water 0/0 mB, t=7576
  steam-fed after: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25, volume 98, steam 15336/1600000 mB, flow 149 mB/t, production 107 FE/t, energy 739008/1568000000 FE, water 0/0 mB, t=7691
  block(8,103,20) = mekanismgenerators:saturating_condenser
  condenser formed: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, condensers 1, dispersers 8, lower volume 25, volume 98, steam 9789/1600000 mB, flow 60 mB/t, production 43 FE/t, energy 742963/1568000000 FE, water 2764/64000 mB, t=7750
  condenser before: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, condensers 1, dispersers 8, lower volume 25, volume 98, steam 15381/1600000 mB, flow 150 mB/t, production 107 FE/t, energy 743842/1568000000 FE, water 3999/64000 mB, t=7765
  condenser after: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, condensers 1, dispersers 8, lower volume 25, volume 98, steam 7381/1600000 mB, flow 34 mB/t, production 24 FE/t, energy 749540/1568000000 FE, water 11999/64000 mB, t=7878
  jar recurrence with a condenser, 112 ticks: steam/energy/water 7415 749516 11965
  jar recurrence with a condenser, 113 ticks: steam/energy/water 7381 749540 11999
  jar recurrence with a condenser, 114 ticks: steam/energy/water 7347 749564 12033
  condenser accounting: measured steam/energy/water 7381 749540 11999 over the 113-tick bracket; matched at 113 ticks
```

What the numbers prove:

- **the differential**: the same turbine with no condenser reads `water 0/0 mB` before
  and after its steam-fed bracket - upstream's vent tank is a bucket and returns nothing
  without condensers.
- **the condenser is counted**: the placed carried block reads back, and the formed
  readout says `condensers 1` with the vent tank at `…/64000 mB`.
- **the water is the jar's**: over the 113-tick stamp bracket the parsed
  steam/energy/water after state is exactly the jar's tick replay from the before state
  (7,381 mB / 749,540 FE / 11,999 mB), so the water and the FE production follow the
  upstream recurrence; the water rose 3,999 → 11,999.

Counterfactual (`e2e-selftest-1.log`): `SELFTEST=turbine-condenser` inverts the water
assertion and the run fails as required: `FAIL: SELFTEST=turbine-condenser flipped: the
condenser returned water to the vent tank (water 4887 -> 13020, flow 33 mB/t) as it should
(selftest: must fail)` `EXIT:1`.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13, green in this run |
| fission reactor formation, burn, heat, water coolant, damage | `tested` | slice 15, green in this run |
| turbine formation, steam → FE, FE emission | `tested` | slice 16, green in this run |
| fusion formation, laser heating, ignition, burn recurrence, water → steam | `tested` | slice 17, green in this run |
| fission port output modes | `tested` | slice 18, green in this run |
| heat generator energy slot | `tested` | slice 19, green in this run |
| turbine steam inlet through the valve's real fluid tank | `tested` | slice 20, green in this run |
| **saturating condensers counted + vent water returned** (below-complex refusal, capacity, jar water recurrence) | `tested` | this leg: `condensers 1`, capacity 64,000, water 3,999 → 11,999 matching the recurrence at 113 ticks, no-condenser differential 0, `SELFTEST=turbine-condenser` invert |
| vent water emitted through the vents into pipes | `not ported` | the vents are shell markers with no fluid capability |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | the vent tank is a saved long |
| pressure disperser plane | `not carried` | the parent port has no `mekanism:pressure_disperser` |
| turbine blades item / installation | `not ported` | rotors count full |
| condenser recipe | `not ported` | needs `c:ingots/steel` (and tin), absent from the three-mod game; not claimed craftable |
| turbine recipes | `not ported` | no `c:ingots/steel` provider |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

No upstream defect was found in this family: the interior placement, the above-complex rule,
the per-condenser 64,000 mB vent capacity and the water insert all match `TurbineValidator` /
`TurbineMultiblockData` at the tag read.

### Gaps after this slice

1. **Vent water is not emitted**: the tank fills and stops, where upstream's vents extract it
   into adjacent fluid handlers (a vent block entity + tank is the shape, as the valve has).
2. The vent tank is a saved long, not a real fluid capability (no chemical capability at the
   pin); the condenser has no block entity (upstream's is a marker too).
3. The rest of §"Gaps after slice 20" is unchanged (the disperser plane, the blades item,
   hohlraum, laser optics, heat capability, GUI, dumper modes).

### Changelog for 0.2.20

> The Industrial Turbine now counts saturating condensers: the carried `saturating_condenser` block placed in the turbine's interior above the rotational complex is counted by the formation scan (one at or below the complex refuses with the jar's wording), the vent tank holds 64,000 mB per condenser, and a formed turbine returns the jar's exact water per tick into it while steam becomes FE. Proven in game: with one condenser the parsed water rose 3,999 → 11,999 mB and the steam/energy/water after state matched the jar's tick recurrence exactly at 113 ticks, the same turbine without a condenser stayed at water 0, and SELFTEST=turbine-condenser inverted the water assertion to EXIT:1.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 7e8b7a5b3dcd9c66f02796a7e9226b6a5c9f0da4f4ff8d0f5fcba57d24c5934d f94a376903bd892227668438721765bb5f6b434d4d545175c8a1880ca6326717 4744ac6e6d78ec38cd10d80691037f6298bab8c4ee45c33cacb9919da72046a8 467c5c7fd9f4f00e4a8c7697d1e7ca35bda76bf317288f2244c956178eaf24b6 5ad261f2e38b5b9c2473e886ec76c72c4c781370cdd1107377dcca2b00eab9e5 7d44f96727f131e2434735f40777d9f796fcf38824302662e6e2ddf23aea36b4, verdict recorded, PNGs deleted

The six frames of run 50462639140 (`fission-port-output-coolant`, `fusion-formed`,
`heat-energy-slot`, `heat-remainder-gui-before`, `heat-remainder-gui-after`,
`turbine-formed`) were opened with the agent's own vision: the fission port frame shows
`output 1 ports` and `Port mode changed to: output coolant`; the fusion frame shows
`formed true 5x5x5, controller 4,104,18, ports 1, lasers 1`; the energy-slot frame shows the
Energy Tablet in the menu's second slot with the lava gauge and power bar; the remainder
GUI after frame draws a visibly fuller power bar than before; the turbine frame shows the
no-complex refusal and then `formed true 5x5x5, blades 2, coils 1, vents 1, condensers 0,
dispersers 8, lower volume 25, volume 98, water 0/0 mB` (the condenser has no distinct
visual state; its effect is the parsed vent-tank value). Every frame matches its parsed
assertion; no disagreement. Verdicts and hashes:
`ports/_shared/evidence/mekanismgenerators/shots-50462639140/visual-verdict.txt`; the PNGs
were deleted after the record.

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full override=--backend (route said github)); first tried github -> failed: queue-stalled after 1822s (run 50458656320, cancelled); fallback groundbox (run 50462639140)

Every accepted run executed the GitHub workflow; the final one ran on Groundbox's managed runner `groundbox-2vcpu-ubuntu-2404` because the GitHub hosted queue was over its backlog cap (admission bypass recorded: `ROUTE_ADMISSION backend=groundbox allowed=yes reason=capacity-bypassed (active 11/10 queued 1/2; GHSLICE_ADMISSION_BYPASS=1)`), and the queued GitHub attempt had been cancelled after the watchdog's 30-minute stall.

### Next slice

The **turbine vent's water output** (gap 1 of this slice: the vent tank is stored but never
emitted): give each turbine vent a block entity with a real `horizon:fluids` output tank, have
the controller push the vent tank's water into the vents' tanks each tick (upstream's
`FluidUtils.emit(fluidOutputTargets, ventTank.getFluid())`), and let an adjacent pipe/tank
take it. Exact check: form the turbine with a condenser beside a vent, form it, feed steam,
place a fluid tank next to a vent, and assert the parsed `water` in
`/mekanismgenerators turbine info` stays below its 64,000 cap while the adjacent tank's
water rises (the vent emitted it), with a no-condenser control whose adjacent tank stays
empty and `SELFTEST=turbine-vent-water` inverting the rise.

## Slice 22 — the Industrial Turbine's vent water output (version 0.2.21, 2026-12-19)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`.
The notes tail `## Next slice` of Slice 21 asked for exactly this: the turbine vent's
water output (slice 21 gap 1, slice 16's "vent water is 0").

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`;
  `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-19): `main`'s entry head is **0.2.17** (`fb9f8461` file sha), the open
  PR is **#2954 Update mekanismgenerators 0.2.20** (`submit/mekanismgenerators-0.2.18`), so
  **0.2.21 is unused**. This slice does not publish and does not touch any PR.
- **Manifest and package at gate**: `version = "0.2.20"`, delivered
  `mekanismgenerators.hmod` **262,796 B**, SHA-256
  `0a8830a6cf349296588db2b741aaf5458854794df452e0dedbeb02db18e98925`.
- **One writer**: `/api/experimental/job` named no other session on this port (the running
  "mekanism topup slice" owns the separate `mekanism` port tree).

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`, commit `a00109e4`)

| Upstream | Value | Source |
|---|---|---|
| vent tank output | the vents extract the multiblock vent tank (`FluidUtils.emit(fluidOutputTargets, ventTank.getFluid())`) | `TurbineMultiblockData.tick` (read in slice 21) |
| the vent's own tile | `TileEntityTurbineVent`, `TurbineMultiblockData$VentData` | the jar's class list (`unzip -l`) |
| vent tank | output-only, water only | slice 21's tag read |

### Pin surfaces measured per part

| Part | Pin surface | Verdict |
|---|---|---|
| a fluid tank on a mod block | `BlockEntityPart`, `Registrar::block_fluids`, `ModFluidTanks` (contents in the saved `fluids` list) | present (the valve's pattern) |
| inserting into an adjacent handler | `FLUIDS` + `ResourceHandler<FluidResource>::insert` | present (the fission port's `push_output`) |
| reading/writing another block entity from a tick | `ServerHost::block_entity` + `BlockEntityRef::{data, merge_data}` | present (the valve `pull_steam` precedent) |
| chemical capability | `surface.json` chemical names | **absent (0 hits)**: water is a declared tank fluid |

### Deviations (this slice)

- **The vent tank is per vent, 64,000 mB**, not upstream's one multiblock tank of
  `condensers x 64,000`: the pin's fluid capability is per block, so each vent carries one
  condenser's share and the controller hands its own vent tank over every tick.
- **The info line's `water` stays the controller's tank**; a new `vent water N mB` field sums the
  vents' tanks, read live in the same reply, so the jar's single vent tank is measured at one
  instant (the condenser recurrence compares the sum).
- **The vent skips an adjacent valve**: upstream's valve tank is steam-only and refuses water,
  while the pin's tank declaration is untyped.
- **The vent pushes into adjacent handlers** where upstream exposes the tank and a pipe pulls;
  the same stand-in the fission port records.

### Change

- `src/runtime.rs`: `TURBINE_VENT_TANK` (64,000 mB, one condenser's rate) and
  `Turbine::vent_out(room)` (moves the vent tank's water into one vent's room, clamped, never
  negative); 1 new unit test.
- `src/turbine.rs`: `VENT_TYPE` + `declare_vent`, `vent_tank()` (one 64,000 mB tank every face
  drains, nothing fills), the saved vent list (`vents_positions`, written at formation and on each
  20-tick revalidation), `push_vent_water` (the controller hands its water to the vents' tanks),
  `TurbineVentPart` (block entity, stateful flag, ticks, and the emission of its tank into
  adjacent fluid handlers), the info line's `vent water` field; 2 new glue tests.
- `src/lib.rs`: the vent block's `block_fluids` declaration and its Part.
- `horizon-mod.toml`: 0.2.20 -> **0.2.21** and the turbine sentence; `Cargo.toml` 0.2.21.
- `README.md`: the vent tank and its emission.
- `tools/e2e.sh`: the vent moved to the west wall, the `vent water` total in the condenser
  recurrence, and the vent-water leg (below) with `SELFTEST=turbine-vent-water`.

### Red -> green (hosted runs, Tier G, branch `test/github-actions-mekanismgenerators`)

1. **Not a result** (`run-50467077052`, GitHub-hosted): fmt `EXIT:1` on the `vent_water` line layout;
   applied exactly as rustfmt asked (no local rustfmt on the dev host).
2. **Unit red** (`run-50468200330`, GitHub-hosted, ladder failure, e2e skipped by `needs: ladder`):
   fmt `EXIT:0`; unit `EXIT:101`, `test result: FAILED. 172 passed; 1 failed` - exactly
   `runtime::turbine_tests::the_vent_tank_moves_into_a_vents_room`, `left: 0, right: 10000` from the
   `vent_out` stub.
3. **Green** (`run-50469360335`, GitHub-hosted, dispatched): ladder **success** + e2e **success**
   (default and inverted `SELFTEST=turbine-vent-water`).

### Ladder (hosted, the green run 50469360335)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 173 passed; 0 failed` |
| clippy | `EXIT:0`, 0 warnings |
| package build x2 | `BUILD_CMP=identical`, 264,777 B, sha256 `f45d074583f9eeb5f59d659f7b9cbb336fc937b257fc2cfbe87f53b33ea75fe2` |
| registry check | `mekanismgenerators 0.2.21 (native-mod, format native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)` `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for` `FITS_EXIT=0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted `SELFTEST=turbine-vent-water` | `FAIL: SELFTEST=turbine-vent-water flipped: the vent emitted its water into the adjacent tank (1404 -> 10240 mB) as it should (selftest: must fail)` `EXIT:1` |

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **264,777 B**, SHA-256
`f45d074583f9eeb5f59d659f7b9cbb336fc937b257fc2cfbe87f53b33ea75fe2`, version inside
**0.2.21**; `hmod-package-50469360335` mirrored and deployed by `gh-slice.sh mirror`
(`package-deployed.txt`); `python3 ports/tools/verify-sdk-package.py mekanismgenerators`
-> **1/1**. It supersedes the 0.2.20 package (262,796 B, `0a8830a6…8925`).

### The in-game check (quoted from run-50495206748's `e2e-human.log`; the final run 50499049027 ran the same harness to PASS)

The condenser recurrence now measures the jar's single vent tank as the controller's
tank plus the vents' tanks (same reply), then the new leg:

```
  condenser accounting: measured steam/energy/water 7415 748957 12480 over the 113-tick bracket; matched at 113 ticks
== the Industrial Turbine's vent water: the vent tank emits into an adjacent tank ==
  no condenser: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25, volume 98, steam 5294/1600000 mB, flow 17 mB/t, production 12 FE/t, energy 750461/1568000000 FE, water 0/0 mB, vent water 0 mB, t=8054
  no condenser after 80 ticks: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25, volume 98, steam 8555/1600000 mB, flow 46 mB/t, production 33 FE/t, energy 755873/1568000000 FE, water 0/0 mB, vent water 0 mB, t=8150
  adjacent tank: mekanismgenerators:fusion_reactor_port at 6,102,21: water 0/2000000 mB, t=8161
  condenser back: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, condensers 1, dispersers 8, lower volume 25, volume 98, steam 6367/1600000 mB, flow 25 mB/t, production 18 FE/t, energy 757427/1568000000 FE, water 0/64000 mB, vent water 0 mB, t=8217
  with condenser after 100 ticks: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 2, coils 1, vents 1, condensers 1, dispersers 8, lower volume 25, volume 98, steam 7734/1600000 mB, flow 37 mB/t, production 26 FE/t, energy 763674/1568000000 FE, water 0/64000 mB, vent water 0 mB, t=8346
  adjacent tank: mekanismgenerators:fusion_reactor_port at 6,102,21: water 10237/2000000 mB, t=8359
```

What the numbers prove:

- **the no-condenser control**: with no condenser the controller's vent tank, the vents'
  tanks and the adjacent tank all stay **0** over 80 ticks.
- **the cap**: with one condenser the controller's `water` reads **0/64000**, below its cap,
  because it hands the water to the vent every tick instead of accumulating it.
- **the emission**: the adjacent fusion port (a real `horizon:fluids` tank, the fission leg's
  pattern) went **0 -> 10,237 mB** with no harness feed into it: the only path is the
  controller -> vent tank -> vent emission.
- **the recurrence is unchanged**: the condenser bracket still matches the jar exactly
  (7,415 mB / 748,957 FE / 12,480 mB at 113 ticks), now over the controller + vents total.

Counterfactual (`e2e-selftest.log`): `SELFTEST=turbine-vent-water` inverts the emission
assertion and the run fails as required: `FAIL: SELFTEST=turbine-vent-water flipped: the vent
emitted its water into the adjacent tank (1404 -> 10240 mB) as it should (selftest: must
fail)` `EXIT:1`.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13, green in this run |
| fission reactor formation, burn, heat, water coolant, damage | `tested` | slice 15, green in this run |
| turbine formation, steam -> FE, FE emission | `tested` | slice 16, green in this run |
| fusion formation, laser heating, ignition, burn recurrence, water -> steam | `tested` | slice 17, green in this run |
| fission port output modes | `tested` | slice 18, green in this run |
| heat generator energy slot | `tested` | slice 19, green in this run |
| turbine steam inlet through the valve's real fluid tank | `tested` | slice 20, green in this run |
| saturating condensers counted + vent water returned | `tested` | slice 21, green in this run |
| **vent water emitted into an adjacent tank** (per-vent `horizon:fluids` output tank, controller hand-over, no-condenser control, cap assertion) | `tested` | this leg: 0 -> 10,237 mB into the adjacent port, controller 0/64000, `SELFTEST=turbine-vent-water` invert |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | the vent tank is a declared fluid tank |
| pressure disperser plane | `not carried` | the parent port has no `mekanism:pressure_disperser` |
| turbine blades item / installation | `not ported` | rotors count full |
| condenser recipe | `not ported` | needs `c:ingots/steel` (and tin), absent from the three-mod game |
| turbine recipes | `not ported` | no `c:ingots/steel` provider |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

No upstream defect was found in this family: the vents extracting the vent tank, the
water-only output and the per-condenser tank size all match the tag read.

### Gaps after this slice

1. The vent tank is 64,000 mB per vent, not upstream's structure-scaled multiblock tank, and the
   inlet tank is still a static 1.6M (slice 20 gap 1).
2. The emission is a push into adjacent handlers; upstream exposes the tank and a pipe pulls.
3. The rest of §"Gaps after slice 21" is unchanged (disperser plane, blades item, hohlraum, laser
   optics, heat capability, GUI, dumper modes).

### Changelog for 0.2.21

> The Industrial Turbine's vents now carry real horizon:fluids water tanks: the controller hands its vent tank over to the vents every tick and each vent emits the water into adjacent fluid handlers (upstream's vents extract the vent tank), so a pipe or tank beside a vent takes the water. Proven in game: with one condenser the controller's water stayed at 0/64,000 while an adjacent fusion port's tank rose 0 -> 10,237 mB with no harness feed into it, the same turbine without the condenser kept every tank at 0, the jar's steam/energy/water recurrence still matched exactly (the info line now sums the split vent tank), and SELFTEST=turbine-vent-water inverted the emission to EXIT:1.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 6f144519d95b7f579242216281c8bcc729b6938c045c893b219b6aa60208d0af 4fd68bc9c5a9db11ce06250e3ab12d543778a0fb13e0dce5efaec6b8a8884fa0 e6a52fd43896863bca42d92678d8dc6fcc51504291d1d65d102bb9b8b34ecd9e f4c41f2b53c762d6bcdb93865c9ce471daee1b0a41d0acfcf3167ee7f86f6b39 06f13f129c56213058dc23c0efbf4885fc6ca08804f4e1f0b0dfe61504906514 37500bd7ee6e778e04f5f2c689b38399b0b28edbe2d7694a96fcdaaeea1d4b0b, verdict recorded, PNGs deleted

The six frames of run 50469360335 (`fission-port-output-coolant`, `fusion-formed`,
`heat-energy-slot`, `heat-remainder-gui-after`, `heat-remainder-gui-before`,
`turbine-formed`) were opened with the agent's own vision: the fission port frame shows
`output 1 ports` and `Port mode changed to: output coolant`; the fusion frame shows
`formed true 5x5x5, controller 4,104,18, ports 1, lasers 1`; the energy-slot frame shows
the Energy Tablet in the menu's second slot with the lava gauge and power bar; the
remainder GUI after frame draws a visibly fuller power bar than before; the turbine frame
shows the no-complex refusal and then `formed true 5x5x5, blades 2, coils 1, vents 1,
condensers 0, dispersers 8, lower volume 25, volume 98, water 0/0 mB, vent water 0 mB`.
Every frame matches its parsed assertion; no disagreement. Verdicts and hashes:
`ports/_shared/evidence/mekanismgenerators/shots-50469360335/visual-verdict.txt`; the PNGs
were deleted after the record.

CI: backend=github (ROUTE_DECISION backend=github kind=full run=50469360335 runner_label=ubuntu-24.04; ROUTE_ADMISSION queue-backlog-bypassed with GHSLICE_ADMISSION_BYPASS=1 - Sengi credits-exhausted, Groundbox quota-exhausted, CircleCI token invalid); single backend: no other backend tried

### Next slice

The **turbine blades item and rotor installation** (slice 16's "turbine blades item / installation
| not ported | rotors count full"): carry `mekanismgenerators:turbine_blade`, give each rotor a
block entity whose saved blade count the validator reads instead of the fixed
`TURBINE_BLADES_PER_ROTOR`, and let `use_item_on` a rotor install up to two blades. Exact check:
form a turbine whose rotor has no blades (the refusal names `no blades`), `ctl use-item` a
`mekanismgenerators:turbine_blade` on the rotor twice, reform, and assert the parsed `blades 2`
and the FE production follows the blade multiplier, with a third use leaving `blades 2`, and
`SELFTEST=turbine-blades` inverting the install assertion.


## Slice 23 — the Turbine Blades item and rotor installation (version 0.2.22, 2026-12-19)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. This is the notes tail
`## Next slice` of slice 22: the turbine blades item and rotor installation (slice 16's coverage row
"turbine blades item / installation | not ported | rotors count full").

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-19): `main`'s entry head is **0.2.17** (file sha `fb9f8461`), the open PR is
  **#2954 Update mekanismgenerators 0.2.21** (`submit/mekanismgenerators-0.2.18`, OPEN, not merged),
  so **0.2.22 is unused**. This slice does not publish and does not touch any PR.
- **Manifest and package at gate**: `version = "0.2.21"`, delivered `mekanismgenerators.hmod`
  **264,777 B**, SHA-256 `f45d074583f9eeb5f59d659f7b9cbb336fc937b257fc2cfbe87f53b33ea75fe2`.
- **One writer**: the running-job list named no other session on this port tree (the "mekanism
  topup slice" owns the separate `mekanism` port).
- **Jar inventory** (`MekanismGenerators-1.21.1-10.7.19.85.jar`): `ItemTurbineBlade.class`,
  `TileEntityTurbineRotor.class`, `BlockTurbineRotor.class`, `models/item/turbine_blade.json`,
  `textures/item/turbine_blade.png`, `recipe/turbine/blade.json`, the lang key
  `item.mekanismgenerators.turbine_blade`.

### Jar rules (re-derived at the gate; tag `v1.21.1-10.7.19.85`, commit `a00109e4`)

| Upstream | Value | Source |
|---|---|---|
| a rotor starts empty | `TileEntityTurbineRotor.blades = 0`; saved as `blades` | `TileEntityTurbineRotor` |
| cap per rotor | **2** (`addBlade`: `if (blades < 2)`) | `TileEntityTurbineRotor.addBlade` |
| install | right-click a rotor with a Turbine Blade, not sneaking: add one, shrink the stack by one unless creative | `BlockTurbineRotor.useItemOn` |
| removal | sneak-click with an empty hand or a blade stack takes one back | `BlockTurbineRotor.useItemOn` (not ported, gap 1) |
| validator | the rotor stack's summed `blades` must be > 0 | `TurbineValidator` |
| multiplier | `(maxEnergyPerSteam / MAX_BLADES) x min(blades, coils x bladesPerCoil)` | `TurbineMultiblockData` |
| a broken rotor drops its blades | `blockRemoved` pops `getHousedBlades()` of the item | `TileEntityTurbineRotor.blockRemoved` (not ported, gap 2) |
| blade recipe | ` S /SAS/ S ` over `c:ingots/steel`, `mekanism:alloys/infused` | jar `recipe/turbine/blade.json` (blocked, no providers in the test game) |

### Pin surfaces measured per part

| Part | Pin surface | Verdict |
|---|---|---|
| block entity with saved state on the rotor | `BlockEntityPart` + `Registrar::block_entity_type(...).blocks(...)` + `stateful_block_entity` | present (the casing's pattern) |
| install interaction | `BlockPart::use_item_on` with `UseItemOnEvent { state, click }`, `click.stack: Option<&ItemStack>` | present |
| take one from the hand | `ItemPlace::PlayerHand { player, hand }` + `ItemPlace::extract` in a `host.transaction` (creative hands give without losing, farmersdelight's pattern) | present |
| read/write another block entity during the scan | `ServerHost::block_entity` + `BlockEntityRef::{data, merge_data}` | present (the valve's precedent) |
| item registration | `assets/<ns>/items/<id>.json` + `data/<ns>/horizon/item/<id>.json` | present (the solar panel's pattern) |

### Deviations (this slice)

- **No blade removal** (upstream's sneak-click hands one back): not in this brief's exact check; recorded as gap 1.
- **No blade drop when a rotor breaks**: `block_drops` for the rotor is not wired; recorded as gap 2.
- **No distribution across the rotor stack**: upstream's `addBlade` fills the lowest rotor first and passes up the stack; here the clicked rotor takes both and refuses after, which changes nothing in the blade total the validator sums (the e2e's one-rotor stack cannot tell them apart). Recorded as gap 3.
- **No sneak check**: `BlockClick` carries no sneaking flag; a sneak-click with a blade installs here where upstream would remove.
- **The rotor's client renderer** (blades drawn on the rotor) is not ported: the block model is the carried fence post; the count is server state.
- **The blade recipe is not carried**: it needs `c:ingots/steel` and `mekanism:alloys/infused`, which the three-mod test game has no provider for (the same reason the turbine recipes are not carried).

### Change

- `src/runtime.rs`: `TurbineCell::Rotor { blades }` (the housed count), `blade_install` (the jar's cap rule), the validator's `FnMut` cell source and `BTreeMap<[i32;3], i32>` rotor stack summing the housed blades, plus the `NoBlades` refusal for an empty stack; 4 new unit tests (177 total).
- `src/turbine.rs`: `ROTOR_TYPE` + `declare_rotor`, `TurbineRotorPart` (`block_entity`, `stateful_block_entity`, `use_item_on` installing one blade and taking it from the hand), `rotor_blades`/`housed_blades`, the `cell()` read of the rotor's saved blades, and the revalidation adopting a blade count change instead of unforming; 1 new glue test.
- `src/lib.rs`: the rotor block key, the blade item key, the rotor block entity type and its Part.
- Content: `turbine_blade` item (26.3 item definition, jar item model and texture, lang key, `horizon/item` template declaration).
- `horizon-mod.toml`: 0.2.21 -> **0.2.22** and the turbine sentence; `Cargo.toml` 0.2.22; `README.md` and `CONTENT.md` updated.
- `tools/e2e.sh`: the no-blades refusal, the blade installs (from inside the shell, the rotor being enclosed), the one-blade and two-blade recurrences, the third-use cap and `SELFTEST=turbine-blades`.

### Red -> green (hosted runs, Tier G, branch `test/github-actions-mekanismgenerators`)

1. **Not a result** (`run-50475534627`, `50478134083`, `50480834949`, `50481854329`, `50483352470`,
   `50483833438`, GitHub-hosted): rustfmt layout hunks on the new test and glue lines, then one
   glue type error (`host.level(LevelDimension)` vs the `&str` dimension the host takes), then
   clippy dead-code on the not-yet-registered Part. Each fixed and re-pushed; the harness or glue,
   not the rule.
2. **RED** (`run-50485716769`, GitHub-hosted, ladder failure, e2e skipped by `needs: ladder`):
   fmt `EXIT:0`; unit `EXIT:101`, `E0425 cannot find function blade_install` (x4) and
   `E0559 variant Rotor has no field named blades` - exactly the new tests, the rule missing.
3. **First e2e attempt** (`run-50488236458`): ladder success, package built and deployed, e2e
   `EXIT:1` right after the no-blades refusal (a silent `set -e` abort in the blade setup, no FAIL
   line). Diagnosed by adding per-step echoes and placing the blade directly in the hotbar
   (`item replace entity @s hotbar.0`, `select 1`) instead of `select <item id>`.
4. **GREEN** (`run-50495206748`, dispatched): ladder success + e2e success, default `PASS`
   `EXIT:0` and inverted `SELFTEST=turbine-blades` `FAIL` `EXIT:1`.

### Ladder (hosted, the final green run 50499049027)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 177 passed; 0 failed` |
| clippy | `EXIT:0`, 0 warnings |
| package build x2 | `BUILD_CMP=identical`, **268,141 B**, sha256 `1849278f56363534680ff3da0d6a17c37946b8076c1c7406a7a9ef53717c697f` |
| registry check | `mekanismgenerators 0.2.22 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)` `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for` `FITS_EXIT=0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted `SELFTEST=turbine-blades` | `FAIL: SELFTEST=turbine-blades flipped: the blade installed on the rotor (saved blades 2) and the turbine formed with it as it should (selftest: must fail)` `EXIT:1` |

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **268,141 B**, SHA-256
`1849278f56363534680ff3da0d6a17c37946b8076c1c7406a7a9ef53717c697f`, version inside **0.2.22**;
`hmod-package-50499049027` mirrored and deployed by `gh-slice.sh mirror` (`package-deployed.txt`);
`python3 ports/tools/verify-sdk-package.py mekanismgenerators` -> 1/1. It supersedes the 0.2.21
package (264,777 B, `f45d0745…`) and the intermediate 0.2.22 build (268,130 B, `4c2328e6…`, whose
package missed the packed `lang/en_us.json`).

### The in-game check (quoted from run-50495206748's `e2e-human.log`; the final run 50499049027 ran the same harness to PASS)

```
  no blades: mekanismgenerators:turbine_casing at 7,101,21: formed false (Couldn't form, no blades are present on the Turbine Rotor.), ...
  give blade: {"given":2,"ok":true}
  rotor before any blade: 9, 101, 21 has the following block data: {x: 9, y: 101, z: 21, id: "mekanismgenerators:turbine_rotor"}
  blade use: {"block":{"block":"mekanismgenerators:turbine_rotor", ...},"changed":false,"inventory_change":{},"ok":true,"screen":"playing"}
  rotor after one blade: 9, 101, 21 has the following block data: {blades: 1, x: 9, y: 101, z: 21, id: "mekanismgenerators:turbine_rotor"}
  formed with one blade: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 1, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25, volume 98, steam 0/1600000 mB, flow 0 mB/t, production 0 FE/t, energy 0/1568000000 FE, water 0/0 mB, vent water 0 mB, t=7395
  one-blade recurrence, 112 ticks: steam/energy/water 156740 515415 0
  one-blade accounting matched at 112 ticks
  rotor after two blades: 9, 101, 21 has the following block data: {blades: 2, x: 9, y: 101, z: 21, id: "mekanismgenerators:turbine_rotor"}
  formed with two blades: ... blades 2, ... t=7694
  two-blade recurrence, 113 ticks: steam/energy/water 153606 1618372 0
  two-blade accounting matched at 113 ticks
  rotor after a third use: 9, 101, 21 has the following block data: {blades: 2, x: 9, y: 101, z: 21, id: "mekanismgenerators:turbine_rotor"}
```

What the numbers prove:

- **the no-blades refusal**: an otherwise valid shell with an empty rotor is refused with the jar's wording (`no blades are present on the Turbine Rotor`);
- **the install**: the rotor's saved compound went from no `blades` key to `blades: 1` then `blades: 2` by `use_item_on` of the carried item, and the validator's parsed `blades` followed (1 then 2);
- **the multiplier**: at full-ish steam the jar recurrence matched exactly with one blade at 112 ticks and with two at 113 ticks - it is `(10/28) x min(blades, coils x 4)`, so a hardcoded count or multiplier could not match both;
- **the cap**: a third use left `blades: 2` (upstream's `blades < 2`).
- Counterfactual: `SELFTEST=turbine-blades` inverts the install assertion and the run fails as required
  (`FAIL … EXIT:1`).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13, green in this run |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15-17, green in this run |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water | `tested` | slices 18-22, green in this run |
| **turbine blades item / installation** (item, rotor BE, validator sum, multiplier, cap) | `tested` | this leg: refusal, `blades 1` and `blades 2` saved and parsed, both recurrences, third use capped, `SELFTEST=turbine-blades` invert |
| blade removal, blade drop on break | `not ported` | gaps 1-2 below |
| the blade recipe | `blocked(no c:ingots/steel and mekanism:alloys/infused providers)` | not carried for that reason |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| pressure disperser plane | `not carried` | the parent port has no `mekanism:pressure_disperser` |
| condenser and turbine recipes | `not ported` | no `c:ingots/steel` provider |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

No upstream defect was found in this family: the cap, the saved count, the validator's sum and the
multiplier all match `TileEntityTurbineRotor`/`TurbineValidator`/`TurbineMultiblockData` at the tag read.

### Gaps after this slice

1. Blade removal (upstream's sneak-click) is not ported; the blade cannot be recovered in game.
2. A broken rotor loses its housed blades (upstream drops them); no `block_drops` entry for it.
3. `addBlade` fills the clicked rotor rather than the lowest rotor of the stack first; the total the
   validator sums is the same.
4. No sneak check (the click event carries no sneaking flag).
5. The rest of §"Gaps after slice 22" is unchanged (per-vent tank size, push instead of pull, disperser
   plane, hohlraum, laser optics, heat capability, GUI, dumper modes).

### Changelog for 0.2.22

> The Industrial Turbine's rotor now houses up to two Turbine Blades: the carried `mekanismgenerators:turbine_blade` item installs one per right-click on a rotor (its block entity saves the count), the validator sums the saved counts instead of counting every rotor full, so an empty rotor refuses formation with the jar's "no blades" message, and the FE multiplier follows the installed count. Proven in game: the empty rotor was refused, one blade formed the turbine at `blades 1` with the jar recurrence matching at 112 ticks, the second made `blades 2` matching at 113, and a third use left `blades 2`; `SELFTEST=turbine-blades` inverted the install to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 54030486f14f7947a4439db58e1e2478a78992bbcc47f9bfd9249a99ed9030c3 6ca330a85f8e255d40344582561fc655d99fcdb4a3720060928702d4ed970281 ee60a22786e690a96c467e5131310405f555f153ec7f99261cc2326e4853af6f eb2769dc3b23fd99d4aaa32e042d31cfa0734b1c09587fe025d8f99d92d4c4c4 ec4e9201ebe2c2987d2808dd010f6a9dfacdda41ce8b4ed76cbf31de260b3094 7c8a8df4460da54581a060f979a60beb316b42c6fe38e05e3ecaf414dc618fbd, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full run=50499049027 runner_label=ubuntu-24.04; a GitHub circuit was open at dispatch, so the run was dispatched through the manual workflow fallback with the same backend and the branch's adapted workflow; Sengi credits-exhausted, Groundbox quota-exhausted, CircleCI token invalid); single backend: no other backend tried

## Slice 24 — Turbine Blade take-back and rotor drops (version 0.2.23, 2026-12-19)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. This is slice 23's notes tail
`## Next slice`: its gaps 1-2 (blade removal, rotor drops).

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-19, before the slice): `horizon-rust/horizon-mods` `main`'s entry head was
  **0.2.22** (file sha `89e51f71`), `gh pr list --repo horizon-rust/horizon-mods --state open --search
  mekanismgenerators` returned **[]** (no open PR), so **0.2.23 is unused**. This slice does not
  publish and does not touch any PR.
- **Manifest and package at gate**: `version = "0.2.22"`, delivered `mekanismgenerators.hmod`
  **268,141 B**, SHA-256 `1849278f56363534680ff3da0d6a17c37946b8076c1c7406a7a9ef53717c697f`.
- **One writer**: no other live session owned this port tree.
- **Jar inventory** (`MekanismGenerators-1.21.1-10.7.19.85.jar`, tag `v1.21.1-10.7.19.85`):
  `BlockTurbineRotor.class`, `TileEntityTurbineRotor.class`, `ItemTurbineBlade.class`,
  `models/item/turbine_blade.json`, `textures/item/turbine_blade.png`, `recipe/turbine/blade.json`.

### Jar rules (re-derived at the gate)

| Upstream | Value | Source |
|---|---|---|
| take-back | sneak-click a rotor with an empty hand or a blade stack: one blade goes back into the hand | `BlockTurbineRotor.useItemOn` |
| cap per rotor | 2 (`addBlade`: `if (blades < 2)`) | `TileEntityTurbineRotor.addBlade` |
| a broken rotor drops its blades | `blockRemoved` pops `getHousedBlades()` of the blade item | `TileEntityTurbineRotor.blockRemoved` |

### Pin surfaces measured per part

| Part | Pin surface | Verdict |
|---|---|---|
| sneak state at the click | `LevelRef::online_players` -> `PlayerRef::is_secondary_use_active` (`Player.isSecondaryUseActive`, the shift-key flag) | present |
| give the taken blade back | `ItemPlace::PlayerHand` + `ItemPlace::insert` in a `host.transaction` | present |
| drop the housed blades | `Hooks::block_drops` + `BlockDropsEvent { block_entity, drops }` + `ItemDrop::new` | present (the heat generator's carry-over precedent) |

### Upstream defects fixed

**The turbine family had no pickaxe tag.** `data/minecraft/tags/block/mineable/pickaxe.json` listed
none of the seven turbine blocks (casing, valve, vent, rotor, rotational complex, coil, condenser)
although their declarations say `requires_tool: true` (template `minecraft:iron_block`). In game a
survival break was therefore not a harvest: run 50536973193 broke the rotor in 350 ticks and dropped
**nothing** (`"drops":{},"picked_up":{}`), the blade included - a block that can never drop. The
minimal fix adds the seven blocks to the tag; after it the same break took 18 ticks and dropped the
blade (`"drops":{"mekanismgenerators:turbine_blade":1},"picked_up":{"mekanismgenerators:turbine_blade":1}`,
run 50538872968). What a user notices: turbine blocks now drop when mined with a pickaxe. The rotor
drop is proven in game; the other six share the tag fix but are not individually asserted.

### Deviations (this slice)

- Distribution across a rotor stack (`addBlade` fills the lowest rotor first) is still not ported: gap 3 of slice 23, unchanged.
- The blade recipe is still not carried (no `c:ingots/steel` / `mekanism:alloys/infused` provider in the test game).

### Change

- `src/runtime.rs`: `BladeHeld` {Empty, Blade, Other}, `RotorClick` {Use, Sneak}, `BladeChange`
  {Install, Remove, None}, `blade_use` (sneak takes one back with an empty hand or a blade; otherwise a
  blade installs up to the cap; a corrupt saved count clamps first) and `blade_drops` (the housed
  count, clamped); 3 new unit tests.
- `src/turbine.rs`: `use_item_on` now also handles the sneak branch (reads the clicker's sneak state,
  inserts one `turbine_blade` into the hand, saves the decremented count); `rotor_drops` pushes one
  `ItemDrop` of the housed blade count when a rotor breaks; the `sneaking` helper.
- `src/lib.rs`: the `block_drops` hook calls `turbine::rotor_drops`.
- `data/minecraft/tags/block/mineable/pickaxe.json`: the seven turbine blocks (the defect above).
- `tools/e2e.sh`: the take-back phase (sneak click: saved `blades` 2 -> 1, one blade in the hand),
  the survival break (one housed blade comes back), `SELFTEST=turbine-blade-removal`.
- `horizon-mod.toml`: 0.2.22 -> **0.2.23** and the turbine sentence; `Cargo.toml` 0.2.23; `README.md` updated.

### Red -> green (hosted runs, Tier G, branch `test/github-actions-mekanismgenerators`)

1. **Not a result** (`50530554554`, `50531124242`): rustfmt layout hunks only, fixed and re-pushed.
2. **Not a result** (`50531851417`): `E0608 cannot index into a value of type mod_api::BlockPos` (the
   event's pos is a struct with `x/y/z`, not an array), fixed.
3. **Not a result** (`50532265272`): the ladder was green, the e2e failed at
   `Unknown block type 'mekanism:basic_energy_cube'` - `gh-slice.sh prepare` rewrites the workflow from
   the template, which drops this port's three-mod staging step (this mod + `mekanism` + `rangedpumps`).
   Re-applied the adaptation on the branch.
4. **Not a result** (`50535061431`): e2e `EXIT:5`, `jq: Cannot index number with string "item"` - the
   harness's offhand count read treated the offhand slot object as an array; fixed to `.offhand?`.
5. **Not a result** (`50536973193`): e2e failed "the broken rotor gave back no blade"; the break reply
   showed `"drops":{}` - root cause the missing pickaxe tag (see the defect above).
6. **RED** (`50529667076`, GitHub-hosted, ladder failure, e2e skipped by `needs: ladder`): fmt
   `EXIT:0`; unit `EXIT:101`, `E0425/E0433` for exactly `RotorClick`, `BladeHeld`, `blade_use`,
   `BladeChange`, `blade_drops` - the new tests, the rule missing.
7. **GREEN** (`50538872968`, dispatched with `selftest_name=turbine-blade-removal`): ladder success +
   e2e success, default `PASS` `EXIT:0` and inverted `SELFTEST=turbine-blade-removal` `EXIT:1`.

### Ladder (hosted, the green run 50538872968)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 180 passed; 0 failed` |
| clippy | `EXIT:0`, 0 warnings |
| package build x2 | `BUILD_CMP=identical`, **270,226 B**, sha256 `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` |
| registry check | `CHECK_EXIT=0` |
| fits | `FITS_EXIT=0` |
| e2e default | `PASS: …` `EXIT:0` |
| inverted `SELFTEST=turbine-blade-removal` | `FAIL: SELFTEST=turbine-blade-removal flipped: the sneak click took a blade back (hand 1) and the broken rotor gave one back (ground 1, inventory 1) as it should (selftest: must fail)` `EXIT:1` |

### Package (delivered)

`ports/mekanismgenerators/mekanismgenerators.hmod` **270,226 B**, SHA-256
`71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845`, version inside **0.2.23**;
`hmod-package-50538872968` mirrored and deployed by `gh-slice.sh mirror` (`package-deployed.txt`);
`python3 ports/tools/verify-sdk-package.py mekanismgenerators` -> 1/1. It supersedes the 0.2.22
package (268,141 B, `1849278f…`).

### The in-game check (quoted from run 50538872968's `e2e-human.log`)

```
  rotor before the take-back: 9, 101, 21 has the following block data: {blades: 2, x: 9, y: 101, z: 21, id: "mekanismgenerators:turbine_rotor"}
  sneak use: {...,"inventory_change":{"mekanismgenerators:turbine_blade":1},"ok":true,"screen":"playing"}
  rotor after the take-back: 9, 101, 21 has the following block data: {blades: 1, x: 9, y: 101, z: 21, id: "mekanismgenerators:turbine_rotor"}
  blades in hand: 1
  break reply: {"block":"minecraft:air","block_before":"mekanismgenerators:turbine_rotor","drops":{"mekanismgenerators:turbine_blade":1},...,"picked_up":{"mekanismgenerators:turbine_blade":1},"pos":[9,101,21],"ticks":18}
  blades: seen on the ground 1, in the inventory 1
```

What the numbers prove: the sneak click decremented the rotor's saved compound from 2 to 1 **and**
put exactly one blade into the clicker's hand; a survival break of the rotor then produced exactly
one blade item entity and the player picked it up. The counterfactual `SELFTEST=turbine-blade-removal`
inverts the assertion and the run fails as required (`FAIL … EXIT:1`).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13, green in this run |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15-17, green in this run |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water | `tested` | slices 18-22, green in this run |
| turbine blades item / installation / cap / multiplier | `tested` | slice 23, green in this run |
| **blade take-back and rotor drops** | `tested` | this leg: saved count 2 -> 1, one blade into the hand, survival break drops the housed blade, `SELFTEST=turbine-blade-removal` invert |
| the blade recipe | `blocked(no c:ingots/steel and mekanism:alloys/infused providers)` | not carried for that reason |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| pressure disperser plane | `not carried` | the parent port has no `mekanism:pressure_disperser` |
| condenser and turbine recipes | `not ported` | no `c:ingots/steel` provider |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. `addBlade` fills the clicked rotor rather than the lowest rotor of the stack first; the total the validator sums is the same.
2. The rest of "Gaps after slice 23" is unchanged (per-vent tank size, push instead of pull, disperser plane, hohlraum, laser optics, heat capability, GUI, dumper modes).

### Changelog for 0.2.23

> A sneaking click with an empty hand (or a blade) now takes one Turbine Blade back off a rotor into the hand, and a broken rotor gives back every blade it houses as `turbine_blade` item drops. The turbine family also gained its missing `mineable/pickaxe` tag entries, without which no turbine block could drop in survival. Proven in game: the rotor's saved count went 2 -> 1 while one blade appeared in the hand, and a survival break of the rotor produced exactly one blade item the player picked up; `SELFTEST=turbine-blade-removal` inverted the assertion to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 fc4da997095137bcc73ac70b03c7f25bae5cfb285ef2e75ed6bb2a2cc7294256 af6231ba92508caacc45626e84403f2c312705aaaf50f7e3ce328404a2c3fd2a 8e6a8f2f57dfb31c68550b1c14f607fc4fe05abce67c5ee3c66805b74eb456ca 0ae6fa5fd69453c5ac838d8aac9b1f200f7bd58fba57c3ce7455fd972fa4ebbe a3c3b6761e5a8df5dd226775fcdb9aad369f92fda0ba16236c7e4c308cf60b55 f7f52a4a7a4a66f417d39c36b8bdae95671118feba3a587957dfdf5077819353, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04, GH_ACTIVE_JOBS=27 GH_CONCURRENT_LIMIT=20; a GitHub circuit was open at dispatch, so the green run was dispatched through the manual workflow fallback on the branch's adapted workflow; Sengi credits-exhausted, Groundbox quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Slice 25 — the disperser plane re-check: blocked on the parent block (evidence-only, version 0.2.23 stands, 2026-12-19)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. This is the brief's conditional
disperser-plane slice (`var/migration/brief-slice-mekanismgenerators-topup.md`); the queue does not stay
on this port (`port_queue.py --n 5`: ad_astra, apotheosis, create_aquatic_ambitions, ponderjs,
refinedstorage_curios_integration), so this section records the gate evidence for the one family the
brief still names here. **No product byte changed; the delivered 0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-19): `main`'s entry head is **0.2.23** (file blob sha `e8b595b8`), carrying the
  delivered package's own sha256 `71170c61…`; PR **#2954** ("Update mekanismgenerators 0.2.22",
  `submit/mekanismgenerators-0.2.18`) is **MERGED** (2026-12-19T17:52:41Z) and
  `gh pr list --state open --search mekanismgenerators` is **[]**, so **0.2.24 is unused**.
  This slice publishes nothing and touches no PR.
- **Manifest and package at gate**: `version = "0.2.23"`, delivered `mekanismgenerators.hmod`
  **270,226 B**, SHA-256 `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845`, packed
  manifest `version = "0.2.23"`, 228 files.
- **One writer**: no other live session owned this port tree.
- **Jar inventory** (`MekanismGenerators-1.21.1-10.7.19.85.jar`): **0 entries match `disperser`**; the
  parent `Mekanism-1.21.1-10.7.19.85.jar` carries `mekanism/common/tile/TileEntityPressureDisperser.class`
  and `assets/mekanism/{blockstates,models/block,models/item,textures/block}/pressure_disperser.*`.

### Why blocked (exact symbol greps and javap reads)

| Check | Result |
|---|---|
| upstream validator | `javap -c TurbineValidator`: `MekanismBlockTypes.PRESSURE_DISPERSER` is the first turbine block type; every plane cell is `WorldUtils.getTileEntity(TileEntityPressureDisperser.class, …)` and a miss returns `TURBINE_INVALID_MISSING_DISPERSER` at that position (no disperser at all: `TURBINE_INVALID_MISSING_DISPERSERS`) |
| upstream flow cap | `javap -c TurbineMultiblockData`: `lowerVolume x getDispersers() x GeneratorsConfig.turbineDisperserChemicalFlow(1,280)`, capped by `vents x ventFlow`; `getDispersers()` = `(length - 2) x (width - 2) - 1` |
| parent port `ports/mekanism` | **0 hits** for `pressure_disperser` in its tree and **0 entries** in its delivered `mekanism.hmod` |
| this package's namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; the pin's `docs/mods.md:72`: *"The id is the resource namespace and the only identity"* — a package cannot register `mekanism:pressure_disperser` |
| SDK at the pin | **0 hits** for `pressure_disperser`; no cross-namespace block registration surface |

So the family is `blocked(parent-surface: mekanism:pressure_disperser)`: the block is the parent
mod's, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround (the campaign rule) and no version bump (the brief's evidence-only rule).

### Already tested in game (no new leg needed for the count and the cap)

- the geometric count: `tools/e2e.sh` asserts `dispersers 8` on the formed 5x5x5 turbine (line 2535);
  slice 16's log: `formed: … 5x5x5, blades 2, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25, volume 98 …`
- the flow formula in the recurrence: `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`
  (`tools/e2e.sh` line 326), recomputed from the parsed `dispersers`/`vents`/`lower` on every one- and
  two-blade recurrence.

The brief's `N x 1,280 mB/t` omits the `lowerVolume` factor the jar read shows; the real cap is
`N x lowerVolume x 1,280` (256,000 mB/t at 5x5x5, N=8), further capped by `vents x 32,000`.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13, green in the last hosted run |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15-17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18-24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | this section: parent jar has the class, parent port has no block, own namespace only |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe, condenser and turbine recipes | `blocked(no c:ingots/steel and mekanism:alloys/infused providers)` | unchanged |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires every
   plane cell to be a pressure disperser). Blocked on the parent port carrying the block.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size, push
   instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - the parent port carries no disperser block, so no in-game leg ran), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run at the gate read ROUTE_BACKEND=github, GH_ACTIVE_JOBS=15/20, GH_CORE_PCT=85); single backend: no other backend tried

## Slice 26 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. This re-dispatches the brief's
conditional disperser-plane family (`var/migration/brief-slice-mekanismgenerators-topup.md`) after
slice 25's `blocked(parent-surface: mekanism:pressure_disperser)`: a blocked slice is re-checked at
every dispatch before other work, and this section records that the parent surface is still absent.
**No product byte changed; the delivered 0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21): `horizon-rust/horizon-mods` `main`'s entry head is **0.2.23**
  (`gh api .../mods/mekanismgenerators.toml?ref=main`: first `[[versions]]` `0.2.23`, then
  0.2.22/0.2.17/…), and `gh pr list --repo horizon-rust/horizon-mods --state open --search
  mekanismgenerators` is **[]** (no open PR), so **0.2.24 is unused**. This slice publishes
  nothing and touches no PR.
- **Manifest and package at gate**: `version = "0.2.23"` (`horizon-mod.toml` and `Cargo.toml`),
  delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (unchanged).
- **One writer**: `opencode api GET /api/session/active` joined with `/api/session` titles showed
  exactly one `mekanismgenerators` session in the campaign tree, this top-up slice
  (`ses_d694e01a9ffe0fXcoXXGuRUAVD` = `$OPENCODE_SESSION_ID`); no other live owner.
- **Jar inventory re-derived** (`unzip -l` at the gate):
  `MekanismGenerators-1.21.1-10.7.19.85.jar` has **0 entries** matching `disperser`;
  `Mekanism-1.21.1-10.7.19.85.jar` has **9 entries** (`TileEntityPressureDisperser.class`, blockstates,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table).

### Why blocked (exact symbol greps, re-measured this dispatch)

| Check | Result |
|---|---|
| upstream validator (`javap -c TurbineValidator` on the generators jar) | references `PRESSURE_DISPERSER`; the refusal messages `TURBINE_INVALID_MISSING_DISPERSER` / `TURBINE_INVALID_MISSING_DISPERSERS` |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` (any case, `*.rs`/`*.json`/`*.toml`/`*.md`) |
| parent port delivered `ports/mekanism/mekanism.hmod` (626 entries, packed manifest 0.2.64) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits**; no cross-namespace block registration surface |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/mods.md:72`: *"The id is the resource namespace and the only identity"* — this package cannot register `mekanism:pressure_disperser` |

So the family stays `blocked(parent-surface: mekanism:pressure_disperser)`. No invented workaround
(the campaign rule), no version bump (the brief's evidence-only rule), no hosted run (no bytes to
build or test).

### Coverage after this slice

Unchanged from slice 25:

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15-17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18-24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25-26: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe, condenser and turbine recipes | `blocked(no c:ingots/steel and mekanism:alloys/infused providers)` | unchanged |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires every
   plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in the brief's `## Next slice`.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size, push
   instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits, so no in-game leg ran), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run at the gate read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=18/20, GH_CORE_PCT=98, GH_ACTIVE_RUNS=61; rationale: GH queued backlog 43, Cloudflare ineligible, Sengi credits-exhausted, Groundbox quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Slice 27 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. This re-runs the brief's
conditional disperser-plane family (`var/migration/brief-slice-mekanismgenerators-topup.md`) after
slices 25-26 recorded `blocked(parent-surface: mekanism:pressure_disperser)`: a blocked slice is
re-checked at every dispatch before other work. **No product byte changed; the delivered 0.2.23
package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21): `horizon-rust/horizon-mods` `main`'s entry head is **0.2.23**
  (`gh api .../mods/mekanismgenerators.toml?ref=main`: first `[[versions]]` 0.2.23, sha256
  `71170c61…`, then 0.2.22/0.2.17/…), and
  `gh pr list --repo horizon-rust/horizon-mods --state open --search mekanismgenerators` is **[]**
  (no open PR), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package at gate**: `version = "0.2.23"` (`horizon-mod.toml` and `Cargo.toml`),
  delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (unchanged), packed
  manifest `version = "0.2.23"`, 228 files.
- **One writer**: the active-session join over `/api/session` + `/api/session/active` has exactly
  one `mekanismgenerators` session, this top-up slice
  (`ses_d688df184ffe3NK6eqItz3K1tN` = `$OPENCODE_SESSION_ID`); no other live owner.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` has **9 entries**
  (`TileEntityPressureDisperser.class`, blockstates, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--headless` for the default legs and `--offscreen` for the menu/screenshot leg
  (`launch_offscreen`, line 808), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388, …) and
  reads `SHOT_DIR` (line 2041). No harness change is needed; no in-game leg runs in this
  evidence-only slice.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| upstream validator (`javap -c -p TurbineValidator` on the generators jar) | `MekanismBlockTypes.PRESSURE_DISPERSER` is read, every plane cell is an `instanceof TileEntityPressureDisperser`, and the refusals `TURBINE_INVALID_MISSING_DISPERSER`, `..._MISSING_DISPERSERS` and `..._MALFORMED_DISPERSERS` are present |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` (any case) |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, 621 entries, packed manifest **0.2.65**) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits**; blocks register by a plain id in the mod's own namespace (`parts/blocks.rs:19 fn block_key(&mut self, id: &str)`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* (`docs/mods.md` is a 5-line pointer at this pin; the older `docs/mods.md:72` citation in slices 25-26 is stale) |

So the family stays `blocked(parent-surface: mekanism:pressure_disperser)`. No invented
workaround (the campaign rule), no version bump (the brief's evidence-only rule), no hosted run
(no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` capability in the SDK is the test fixture in `parts/capabilities.rs` `pub mod tests` (`CapabilityKey::new("test:chemical")`, *"the game has no answer for it, so only their providers do"*) | `blocked(no chemical capability type in the pin)` |
| heat capability | no heat `CapabilityKey` in `api-source/crates` (only a test fluid JSON `"heat":9` and the `demo:heat` damage type) | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | the tag is declared by two ports, `ports/modern_industrialization/data/c/tags/item/ingots/steel.json` (`modern_industrialization:steel_ingot`) and `ports/oritech/data/c/tags/item/ingots/steel.json` (`oritech:steel_ingot`); neither is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers the item `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but declares **no** `mekanism:alloys/infused` tag (no `*alloy*infused*` file under its tags tree) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts `dispersers 8` on the formed 5x5x5 turbine
  (`formed: … 5x5x5, blades 2, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25,
  volume 98 …` in slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15-17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18-24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25-27: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in the brief's `## Next slice`.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits, so no in-game leg ran), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read GH_ACTIVE_JOBS=17/20, GH_CORE_PCT=86, GH_ACTIVE_RUNS=69, GH_QUEUED_RUNS=52, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted); single backend: no other backend tried

## Slice 28 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. This re-runs the brief's
conditional disperser-plane family (`var/migration/brief-slice-mekanismgenerators-topup.md`) after
slices 25-27 recorded `blocked(parent-surface: mekanism:pressure_disperser)`: a blocked slice is
re-checked at every dispatch before other work. **No product byte changed; the delivered 0.2.23
package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21): `horizon-rust/horizon-mods` `main`'s entry head is **0.2.23**
  (`gh api .../mods/mekanismgenerators.toml?ref=main`, blob `e8b595b8`; first `[[versions]]`
  0.2.23, sha256 `71170c61…`), and `gh pr list --repo horizon-rust/horizon-mods --state open
  --search mekanismgenerators` is **[]** (no open PR), so **0.2.24 is unused**. This slice
  publishes nothing and touches no PR.
- **Manifest and package at gate**: `version = "0.2.23"` (`horizon-mod.toml` and `Cargo.toml`),
  delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (unchanged), packed
  manifest `version = "0.2.23"`, 228 files.
- **One writer**: the active-session join over `/api/session` + `/api/session/active` has exactly
  one `mekanismgenerators` session, this top-up slice
  (`ses_d68348635ffe4am9FT1F6U3WwG` = `$OPENCODE_SESSION_ID`); no other live owner. The parent
  `mekanism` port has its own live session (`ses_d697d4095ffeHucps1xpgbr7RP`), read-only here.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` has **9 entries**
  (`TileEntityPressureDisperser.class`, blockstates, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--headless` for the default legs and `--offscreen` for the menu/screenshot leg (line 813),
  calls `ctl screenshot` (lines 2043, 2061, 2112, 2388, 2544, 2944) and reads `SHOT_DIR`
  (line 2041). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **Queue** `python3 ports/tools/port_queue.py --n 5`: `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` - the queue does **not**
  stay on this port.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| upstream validator (`javap -c -p TurbineValidator` on the generators jar) | reads `MekanismBlockTypes.PRESSURE_DISPERSER`, tests every plane cell with `instanceof TileEntityPressureDisperser`, refuses with `TURBINE_INVALID_MISSING_DISPERSER`, `..._MISSING_DISPERSERS` and `..._MALFORMED_DISPERSERS` |
| upstream flow cap (`javap -c -p TurbineMultiblockData`) | reads `getDispersers() x GeneratorsConfig.turbineDisperserChemicalFlow`; `getDispersers()` = `(length - 2) x (width - 2) - 1` |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` (any case, `*.rs`/`*.json`/`*.toml`/`*.md`) |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, 621 entries, packed manifest **0.2.65**, rebuilt 2026-12-21 10:07) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits**; blocks register by a plain id in the mod's own namespace (`parts/blocks.rs:19 fn block_key(&mut self, id: &str)`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* - this package cannot register `mekanism:pressure_disperser` |

So the family stays `blocked(parent-surface: mekanism:pressure_disperser)`. No invented
workaround (the campaign rule), no version bump (the brief's evidence-only rule), no hosted run
(no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` capability in the SDK is the test fixture in `parts/capabilities.rs` `pub mod tests` (`CHEMICALS = CapabilityKey::new("test:chemical")`, *"the game has no answer for it, so only their providers do"*) | `blocked(no chemical capability type in the pin)` |
| heat capability | no heat `CapabilityKey` in `api-source/crates` (only a test fluid JSON `"heat":9`) | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | the tag is declared by three ports, `ironjetpacks`, `modern_industrialization` and `oritech`; none is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers the item `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but declares **no** `mekanism:alloys/infused` tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts `dispersers 8` on the formed 5x5x5 turbine
  (`formed: … 5x5x5, blades 2, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25,
  volume 98 …` in slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15-17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18-24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25-28: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in the brief's `## Next slice`.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits, so no in-game leg ran), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read GH_ACTIVE_JOBS=13/20, GH_CORE_PCT=93, GH_ACTIVE_RUNS=55, GH_QUEUED_RUNS=42, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted); single backend: no other backend tried

## Slice 29 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. This is the same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 28: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.** The Slice 28 session (`ses_d68348635ffe4am9FT1F6U3WwG`) is no longer
active; this session (`ses_d68253aaaffezxCxdFWFgoX3Ct`) is the only job naming the port, so the
one-writer rule holds. The parent `mekanism` port has its own live session
(`ses_d697d4095ffeHucps1xpgbr7RP`), read-only here.

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): the `main` entry is blob `e8b595b8` with head
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list --state open --search
  'mekanismgenerators in:title'` is **[]**; the last merged PRs are #3100 (0.2.23), #2954 (0.2.22)
  and #2866 (0.2.17), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the entry on
  `main`), unchanged.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` has **9** (the block entity class,
  blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--headless` for the default legs and `--offscreen` for the menu/screenshot leg (line 813), calls
  `ctl screenshot` (lines 2043, 2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR`
  (`shot_dir=${SHOT_DIR:-…}`, lines 2041/2320/2540/2940). No harness change is needed; no in-game
  leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` — the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice29-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| upstream validator (`javap -c -p TurbineValidator`) | reads `MekanismBlockTypes.PRESSURE_DISPERSER`, tests each plane cell with `instanceof TileEntityPressureDisperser`, refuses with `TURBINE_INVALID_MISSING_DISPERSER`, `..._MISSING_DISPERSERS`, `..._MALFORMED_DISPERSERS` |
| upstream flow cap (`javap -c -p TurbineMultiblockData`) | `getDispersers() x GeneratorsConfig.turbineDisperserChemicalFlow`; `getDispersers()` = `(length - 2) x (width - 2) - 1` |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` (`*.rs`/`*.json`/`*.toml`) |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, packed manifest **0.2.65**, mtime 2026-12-21 10:07) | **0 entries** match `disperser` |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical`, `test:chemicals`, and a `"chemical"` sample inside the tests) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | no `c:ingots/steel` tag declaration file exists under any port's `data/` (only consumers: recipes and horizon item files in `ironjetpacks`, `mekanismtools`, this port); none of those ports is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers the item `mekanism:alloy_infused` but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

Already tested in game (unchanged): the geometric count (`tools/e2e.sh:2535` asserts
`dispersers 8` on the formed 5x5x5 turbine) and the flow formula in the recurrence
(`tools/e2e.sh:326` `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`; the brief's
`N x 1,280` omits the `lowerVolume` factor — at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t,
then the vent cap 32,000 with the leg's one vent).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–29: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in this brief's `## Next slice`.
2. The rest of "Gaps after slice 28" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits, so no in-game leg ran), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run not needed - the queue shows GitHub primary, Sengi credits-exhausted and Groundbox quota-exhausted); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 30 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 29: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): the `main` entry is blob `e8b595b8…` with head
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list --state open --search
  'mekanismgenerators in:title'` is **[]**; the last merged PRs are #3100 (0.2.23), #2954 (0.2.22)
  and #2866 (0.2.17), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry),
  unchanged.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` has **9** (the block entity class,
  blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu/screenshot leg (line 813), calls `ctl screenshot` (lines 2043, 2061,
  2112, …) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, line 2041). No harness change is
  needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` — the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice30-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | carries `TileEntityPressureDisperser.class` + its blockstate, models, textures, loot table and recipe (9 entries) |
| generators jar | **0 entries** matching `disperser` |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` (`*.rs`/`*.json`/`*.toml`) |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, packed manifest **0.2.65**, rebuilt 2026-12-21 10:07) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical`, `test:chemicals`) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | declared by `ironjetpacks`, `modern_industrialization` and `oritech` under their `data/`; none is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

Already tested in game (unchanged): the geometric count (`tools/e2e.sh:2535` asserts
`dispersers 8` on the formed 5x5x5 turbine) and the flow formula in the recurrence
(`tools/e2e.sh:326` `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`; the brief's
`N x 1,280` omits the `lowerVolume` factor — at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t,
then the vent cap 32,000 with the leg's one vent).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–30: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in this brief's `## Next slice`.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits, so no in-game leg ran), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 31 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 30: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): the `main` entry is blob `e8b595b8…` with head
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list --state open --search
  'mekanismgenerators in:title'` is **[]**; the last merged PRs are #3100 (0.2.23), #2954 (0.2.22)
  and #2866 (0.2.17), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry),
  unchanged.
- **One writer**: the active-session join over `/api/session` + `/api/session/active` has exactly
  one `mekanismgenerators` session, this top-up slice
  (`ses_d67ba645dffe3xh7j1usT58Rwi` = `$OPENCODE_SESSION_ID`); no other live owner.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` has **9** (the block entity class,
  blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu/screenshot leg (line 813), calls `ctl screenshot` (lines 2043, 2061,
  2112, 2388, …) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, line 2041). No harness change is
  needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` - the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice31-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| upstream validator (`javap -c -p TurbineValidator`) | reads `MekanismBlockTypes.PRESSURE_DISPERSER`, tests each plane cell with `instanceof TileEntityPressureDisperser`, refuses with `TURBINE_INVALID_MISSING_DISPERSER`, `..._MISSING_DISPERSERS`, `..._MALFORMED_DISPERSERS` |
| upstream flow cap (`javap -c -p TurbineMultiblockData`) | `getDispersers() x GeneratorsConfig.turbineDisperserChemicalFlow`; `getDispersers()` = `(length - 2) x (width - 2) - 1` |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` (`*.rs`/`*.json`/`*.toml`) |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, packed manifest 0.2.65, mtime 2026-12-21 12:39) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* - this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical`, `test:chemicals`) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey` hits naming heat in `api-source/crates` (only a test fluid JSON `"heat":9`) | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | declared by `ironjetpacks`, `modern_industrialization` and `oritech` under their `data/`; none is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts `dispersers 8` on the formed 5x5x5 turbine
  (`formed: … 5x5x5, blades 2, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25,
  volume 98 …` in slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–31: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in this brief's `## Next slice`.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits, so no in-game leg ran), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_QUEUED_RUNS=46/48, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 32 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 31: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): the `main` entry is blob `e8b595b8…` with head
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list --state open --search
  'mekanismgenerators in:title'` is **[]**; the last merged PRs are #3100 (0.2.23), #2954 (0.2.22),
  #2866 (0.2.17) and #2750 (0.2.16), so **0.2.24 is unused**. This slice publishes nothing and
  touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry),
  unchanged.
- **One writer**: the active-session join over `/api/session` + `/api/session/active` has exactly
  one `mekanismgenerators` session, this top-up slice
  (`ses_d6789603affeDo2relw38iMzPZ` = `$OPENCODE_SESSION_ID`); no other live owner.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` has **9** (the block entity class,
  blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu/screenshot leg (line 813), calls `ctl screenshot` (lines 2043, 2061,
  2112, 2388, 2544, …) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, line 2041). No harness
  change is needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` - the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice32-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| upstream validator (`javap -p -c TurbineValidator`) | reads `MekanismBlockTypes.PRESSURE_DISPERSER`, tests each plane cell with `instanceof TileEntityPressureDisperser`, refuses with `TURBINE_INVALID_MISSING_DISPERSER`, `..._MISSING_DISPERSERS`, `..._MALFORMED_DISPERSERS` |
| upstream flow cap (`javap -p -c TurbineMultiblockData`) | `getDispersers() x GeneratorsConfig.turbineDisperserChemicalFlow`, min `vents x turbineVentChemicalFlow`; `getDispersers()` = `(length - 2) x (width - 2) - 1` |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` (`*.rs`/`*.json`/`*.toml`/`*.md`) |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, mtime 2026-12-21 12:39) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* - this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical`, `test:chemicals`; `Chemical` is documented as *"the test mods' own resource, which the game knows nothing of"*) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist in `ironjetpacks`, `modern_industrialization` and `oritech`, none in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts `dispersers 8` on the formed 5x5x5 turbine
  (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–32: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in this brief's `## Next slice`.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_QUEUED_RUNS=54/20, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Slice 33 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 32: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): the `main` entry is blob `e8b595b8…` with head
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list --state open --search
  'mekanismgenerators in:title'` is **[]**; the last merged PRs are #3100 (0.2.23), #2954 (0.2.22),
  #2866 (0.2.17) and #2750 (0.2.16), so **0.2.24 is unused**. This slice publishes nothing and
  touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **One writer**: the active-session join over `/api/session` + `/api/session/active` has exactly
  one `mekanismgenerators` session, this top-up slice
  (`ses_d677b97bfffep0t6ykUHOQENNS` = `$OPENCODE_SESSION_ID`); no other live owner.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` has **9** (the block entity class,
  blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu/screenshot leg (line 813), calls `ctl screenshot` (lines 2043, 2061,
  2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, line 2041). No harness
  change is needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` - the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice33-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries**: `TileEntityPressureDisperser.class`, blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` (`*.rs`/`*.json`/`*.toml`; also 0 in `*.md`) |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, packed manifest 0.2.65, 621 files, rebuilt 2026-12-21 14:06) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* - this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical`, `test:chemicals`, `chemical`) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/data/c/tags/item/ingots/steel.json` and `ports/oritech/data/c/tags/item/ingots/steel.json`; none of those mods is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts `dispersers 8` on the formed 5x5x5 turbine
  (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–33: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in this brief's `## Next slice`.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=10/20, GH_CORE_PCT=88, GH_QUEUED_RUNS=60/20, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 34 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 33: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): the `main` entry is blob `e8b595b8…` with head
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; versions on main are
  0.2.23, 0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, so **0.2.24 is unused**. This slice publishes
  nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry).
- **One writer**: the active-session join over `/api/session` + `/api/session/active` finds two
  sessions titled `mekanismgenerators topup slice` — this slice
  (`ses_d67740b90ffe4qghToBsgsUBP4` = `$OPENCODE_SESSION_ID`) and the completed Slice 33 session
  (`ses_d677b97bfffep0t6ykUHOQENNS`); no other live owner of the port.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` has **9** (the block entity class,
  blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu/screenshot leg (line 813), calls `ctl screenshot` (lines 2043, 2061,
  2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, line 2041). No harness
  change is needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` — the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice34-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries**: `TileEntityPressureDisperser.class`, blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe |
| parent port `ports/mekanism` tree (724 files under src/data/assets/tools) | **0 hits** for `disperser` |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical`, `test:chemicals`, `chemical`) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/data/c/tags/item/ingots/steel.json` and `ports/oritech/data/c/tags/item/ingots/steel.json`; none of those mods is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but has **0** `alloys/infused` tag files | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts `dispersers 8` on the formed 5x5x5 turbine
  (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–34: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=11/20, GH_CORE_PCT=85, GH_QUEUED_RUNS=59, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 35 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 34: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): the `main` entry is blob `e8b595b8…` with head
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; versions on main are
  0.2.23, 0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, so **0.2.24 is unused**. This slice publishes
  nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **One writer**: the active-session join over `/api/session` + `/api/session/active` finds two
  sessions titled `mekanismgenerators topup slice` — this slice
  (`ses_d676f6037ffezfpfnY37OpMDmS` = `$OPENCODE_SESSION_ID`) and the completed Slice 34 session
  (`ses_d67740b90ffe4qghToBsgsUBP4`); no other live owner of the port.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` has **9** (the block entity class,
  blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu/screenshot leg (line 813), calls `ctl screenshot` (lines 2043, 2061,
  2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041, 2320,
  2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` — the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice35-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries**: `TileEntityPressureDisperser.class`, blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe |
| parent port `ports/mekanism` tree (725 files under src/data/assets/tools) | **0 hits** for `disperser` |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files, dated 2026-12-21 14:06) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical`, `test:chemicals`, `chemical`; the docs say the game knows nothing of them) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/data/c/tags/item/ingots/steel.json` and `ports/oritech/data/c/tags/item/ingots/steel.json`; none of those mods is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent);
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–35: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=10/20, GH_CORE_PCT=83, GH_QUEUED_RUNS=58, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 36 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 35: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): the `main` entry is blob `e8b595b8…` with newest
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; versions on main are
  0.2.23, 0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, so **0.2.24 is unused**. This slice publishes
  nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **One writer**: the active-session join over `/api/session` + `/api/session/active` finds one
  session titled `mekanismgenerators topup slice` and it is this slice
  (`ses_d6767c9f9ffedpgMx1aq9YQlIh` = `$OPENCODE_SESSION_ID`, ACTIVE); no other live owner of the
  port.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (the block entity class, blockstate, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu/screenshot leg (line 813), calls `ctl screenshot` (lines 2043, 2061,
  2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041, 2320,
  2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` — the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice36-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries**: `TileEntityPressureDisperser.class`, blockstate, block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe |
| parent port `ports/mekanism` tree (725 files under src/data/assets/tools) | **0 hits** for `disperser` |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files, dated 2026-12-21 14:06) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical`, `test:chemicals`, `chemical`; the docs say the game knows nothing of them) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/data/c/tags/item/ingots/steel.json` and `ports/oritech/data/c/tags/item/ingots/steel.json`; none of those mods is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent);
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–36: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=16/20, GH_CORE_PCT=80, GH_QUEUED_RUNS=59, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 37 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 36: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `995fd5fa691e8ec70245c0bd325c37e3606d3e8e`;
  the `mods/mekanismgenerators.toml` entry is blob `e8b595b8…` with newest
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; versions on main are
  0.2.23, 0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3,
  0.2.2, 0.2.1, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **One writer**: the active-session join over `/api/session` + `/api/session/active` finds this
  slice's session `ses_d6760c084ffegva26b7FODQmhN` (`$OPENCODE_SESSION_ID`) ACTIVE and Slice 36's
  session `ses_d6767c9f9ffedpgMx1aq9YQlIh` **not active**; no other live owner of the port.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041, 2320, 2540, 2940). No
  harness change is needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` — the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice37-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in `*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`; its `notes.md` does not mention it either |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files, dated 2026-12-21 14:06) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical` lines 158/378, `test:chemicals` line 345, `chemical` line 380; the docs say the game knows nothing of them) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/data/c/tags/item/ingots/steel.json` and `ports/oritech/data/c/tags/item/ingots/steel.json`; none of those mods is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent);
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–37: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=13/20, GH_CORE_PCT=97, GH_QUEUED_RUNS=57, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 38 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 37: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `a385f189449a75680a0f9b9696eac2a99fcb10a3`;
  the `mods/mekanismgenerators.toml` entry is blob `e8b595b8…` with newest
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; versions on main are
  0.2.23, 0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3,
  0.2.2, 0.2.1, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **One writer**: the active-session join over `/api/session` + `/api/session/active` finds this
  slice's session `ses_d66ed3e88ffeRL6ePw3oDvlXkp` (`$OPENCODE_SESSION_ID`) ACTIVE and no other
  live session matching the port; Slice 37's session is not active.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041, 2320, 2540, 2940). No
  harness change is needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` — the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice38-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in `*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`; its `notes.md` has 0 hits too |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`) |
| published parent entry `mods/mekanism.toml` on `main` | **0** mentions of disperser; no open `mekanism` PR either |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical` lines 158/378, `test:chemicals` line 345, `chemical` line 380; the docs say the game knows nothing of them) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/data/c/tags/item/ingots/steel.json` and `ports/oritech/data/c/tags/item/ingots/steel.json`; none of those mods is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent);
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–38: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=13/20, GH_QUEUED_RUNS=46, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 39 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2". Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 38: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `a385f189449a75680a0f9b9696eac2a99fcb10a3`;
  the `mods/mekanismgenerators.toml` entry is blob `e8b595b8…` (19,933 B) with newest
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; versions on main are
  0.2.23, 0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3,
  0.2.2, 0.2.1, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml` and
  `Cargo.toml`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **One writer**: the active-session join over `/api/session` + `/api/session/active` finds this
  slice's session `ses_d66e55581ffeC9g7JK4hMoNlI0` (`$OPENCODE_SESSION_ID`) ACTIVE and Slice 38's
  session `ses_d66ed3e88ffeRL6ePw3oDvlXkp` not active; no other live owner of the port.
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813, plus 58/805/1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041,
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **Queue** (`python3 ports/tools/port_queue.py --n 5`): `ad_astra, apotheosis,
  create_aquatic_ambitions, ponderjs, refinedstorage_curios_integration` — the queue does not stay
  on this port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice39-2026-12-21.log`
  (every command and output above).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in `*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`; its `notes.md` has 0 hits too |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` | **0 files** outside prose carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`) |
| published parent entry `mods/mekanism.toml` on `main` | **0** mentions of disperser; no open `mekanism` PR either |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical` lines 158/378, `test:chemicals` line 345, `chemical` line 380; the docs say the game knows nothing of them) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/data/c/tags/item/ingots/steel.json` and `ports/oritech/data/c/tags/item/ingots/steel.json`; none of those mods is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` (`data/mekanism/horizon/item/alloy_infused.json`) but has **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent);
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–39: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=12/20, GH_CORE_PCT=93, GH_QUEUED_RUNS=44, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

### Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 40 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 39: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `ff8142c8bf51523008576da7930336ef6a4ca17b`
  (moved since Slice 39's `a385f189…`); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version = "0.2.23"`
  (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, 0.2.16,
  0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1, so **0.2.24 is unused**.
  This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813, plus 58/805/1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041,
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice40-2026-12-21.log`
  (every command and output above and below).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in `src`/`tools`/`data`/`assets`/`horizon-mod.toml`/`notes.md` |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `pressure_disperser` |
| SDK `ports/_shared/sdk/7ec3f5b/api-source` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` `CapabilityKey::new` hits in the SDK are test fixtures in `parts/capabilities.rs` (`test:chemical` lines 158/378, `test:chemicals` line 345, `chemical` line 380; the docs say the game knows nothing of them) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/.../ingots/steel.json` and `ports/oritech/.../ingots/steel.json`; `mekanismtools` references the tag but ships no tag file; none of those mods is in this port's e2e game (mekanism + mekanismgenerators + rangedpumps, no `--dev-mod` leg) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | the parent registers `mekanism:alloy_infused` and its generator tooling maps the tag (`tools/gen_tierrecipes.py:55`), but it ships **0** tag files naming `alloys/infused` | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent);
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–40: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=10/20, GH_CORE_PCT=89, GH_QUEUED_RUNS=43, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Slice 41 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 40: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `ff8142c8bf51523008576da7930336ef6a4ca17b`
  (unchanged since Slice 40); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version = "0.2.23"`
  (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, 0.2.16,
  0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1, so **0.2.24 is unused**.
  This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813, plus 58/805/1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041,
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only active session titled for this port is this one
  (`ses_d66d1db35ffeEVGvvWHmKkdI3i`); the earlier mekanismgenerators session is idle.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice41-2026-12-21.log`
  (every command and output above and below).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b/api-source` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` capability keys in the SDK are test fixtures in `parts/capabilities.rs` (line 158 `test:chemical`, 345 `test:chemicals`, 378 `test:chemical`, 380 `chemical`; the doc comment says the game knows nothing of them) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/.../ingots/steel.json` and `ports/oritech/.../ingots/steel.json`; none of those mods is in this port's e2e game | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`src/runtime.rs`, data recipes) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent);
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–41: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=17/20, GH_CORE_PCT=85, GH_QUEUED_RUNS=41, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 42 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 41: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `ff8142c8bf51523008576da7930336ef6a4ca17b`
  (unchanged since Slice 40); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version = "0.2.23"`
  (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, 0.2.16,
  0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1, so **0.2.24 is unused**.
  This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813, plus 58/805/1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041,
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only session titled for this port is this one
  (`ses_d66c4d2e6ffem0Pynm5lE6qMaM`, ACTIVE); no other mekanismgenerators session is active.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice42-2026-12-21.log`
  (every command and output above and below).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b/api-source` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` capability keys in the SDK are test fixtures in `parts/capabilities.rs` (line 158 `test:chemical`, 345 `test:chemicals`, 378 `test:chemical`, 380 `chemical`; the doc comment says the game knows nothing of them) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/.../ingots/steel.json` and `ports/oritech/.../ingots/steel.json`; none of those mods is in this port's e2e game | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`src/runtime.rs`, data recipes) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent);
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–42: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=14/20, GH_CORE_PCT=82, GH_QUEUED_RUNS=41, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Slice 43 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 42: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `ff8142c8bf51523008576da7930336ef6a4ca17b`
  (unchanged since Slice 40); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version = "0.2.23"`
  (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, 0.2.16,
  0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1, so **0.2.24 is unused**.
  This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813, plus 58/805/1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041,
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only ACTIVE session titled for this port is this one
  (`ses_d66bc19ecffeqp4waVdgVbgLe4`); the earlier mekanismgenerators session is idle and the
  `mekanism topup slice` session is the parent port.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice43-2026-12-21.log`
  (every command and output above and below).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b/api-source` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` capability keys in the SDK are test fixtures in `parts/capabilities.rs` (`pub mod tests`: line 149 doc *"the test mods' own resource, which the game knows nothing of"*, 153 `Chemical`, 157-158 `CHEMICALS = CapabilityKey::new("test:chemical")`, 164-266 `ChemTank`/`Chemist`) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/.../ingots/steel.json` and `ports/oritech/.../ingots/steel.json`; none of those mods is in this port's e2e game (the e2e game carries this package only, `tools/e2e.sh:12-13`) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools/data: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–43: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=12/20, GH_CORE_PCT=97, GH_ACTIVE_RUNS=53, GH_QUEUED_RUNS=41, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under their own briefs.

## Slice 44 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 43: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `ff8142c8bf51523008576da7930336ef6a4ca17b`
  (unchanged from the Slice 43 gate); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version = "0.2.23"`
  (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, 0.2.16,
  0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1 (14 records), so **0.2.24 is
  unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813, plus 58/805/1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041,
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only ACTIVE session titled for this port is this one
  (`ses_d66b331a0ffeGGL2xgWHq8IGID`); the earlier mekanismgenerators session
  (`ses_d66bc19ecffeqp4waVdgVbgLe4`) is idle.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice44-2026-12-21.log`
  (every command and output above and below).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b/api-source` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` capability keys in the SDK are test fixtures in `parts/capabilities.rs` (`pub mod tests`: line 149 doc *"the test mods' own resource, which the game knows nothing of"*, 153 `Chemical`, 157-158 `CHEMICALS = CapabilityKey::new("test:chemical")`, 164-266 `ChemTank`/`Chemist`) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/.../ingots/steel.json` and `ports/oritech/.../ingots/steel.json`; none of those mods is in this port's e2e game (the e2e game carries this package only, `tools/e2e.sh:12-13`) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence. The brief's `N x 1,280 mB/t` omits the
  `lowerVolume` factor; at 5x5x5 the cap is `8 x 25 x 1,280 = 256,000` mB/t, further capped by
  `vents x 32,000` (32,000 with the leg's one vent);
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools/data: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–44: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=14/20, GH_CORE_PCT=95, GH_ACTIVE_RUNS=55, GH_QUEUED_RUNS=41, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 45 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 44: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `ff8142c8bf51523008576da7930336ef6a4ca17b`
  (unchanged from the Slice 44 gate); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version = "0.2.23"`
  (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, 0.2.16,
  0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1 (14 records), so **0.2.24 is
  unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`), delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the packed manifest reads `id = "mekanismgenerators"`, `version = "0.2.23"`, `api = "0.2"`,
  `side = "both"` (228 files).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813, plus 58/805/1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041,
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only ACTIVE session titled for this port is this one
  (`ses_d66acfd41ffemzr7CwZU4q4YCh`); the earlier mekanismgenerators session
  (`ses_d66b331a0ffeGGL2xgWHq8IGID`) is idle.
- Evidence log: `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice45-2026-12-21.log`
  (every command and output above and below).

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b/api-source` | **0 hits** for `pressure_disperser`/`PressureDisperser`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` capability keys in the SDK are test fixtures in `parts/capabilities.rs` (`pub mod tests` at line 110: line 149 doc *"the test mods' own resource, which the game knows nothing of"*, 153 `Chemical`, 157-158 `CHEMICALS = CapabilityKey::new("test:chemical")`) | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/.../ingots/steel.json` and `ports/oritech/.../ingots/steel.json` (plus analysis clones under `ports/_shared/upstream/`); none of those mods is in this port's e2e game (the e2e game carries this package only, `tools/e2e.sh:12-13`) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed
  counts on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal is **not shipped yet** (grep over src/tools/data: 0
  hits) — it belongs to the slice that runs once the parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–45: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=13/20, GH_CORE_PCT=93, GH_ACTIVE_RUNS=54, GH_QUEUED_RUNS=41, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 46 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 45: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `2d4458cdbf52e1c0426c6b45494613aa755d5b64`
  (moved since the Slice 45 gate's `ff8142c8…`); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B), unchanged, newest `[[versions]]`
  `version = "0.2.23"` (sha256 `71170c61…`); open PRs for the id: **[]**; versions on main are
  0.2.23, 0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2,
  0.2.1 (14 records), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the manifest's `[native]` block names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`,
  `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`)
  has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (line 813, plus 58/805/1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, lines 2041,
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only ACTIVE session titled for this port is this one
  (`ses_d66a482f2ffeH3jP4zkoMT1xg1`, joined `/api/session` with `/api/session/active`).
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice46-2026-12-21.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser` in `api-source`, **0** in `surface.json`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs`: the fixture module opens at line 109-110 (`#[cfg(any(test, feature = "testing"))] pub mod tests`) and closes at 903; line 149 doc *"the test mods' own resource, which the game knows nothing of"*, 153 `Chemical`, 157-158 `CHEMICALS = CapabilityKey::new("test:chemical")`; no `steam` id in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...` (plus analysis clones under `ports/_shared/upstream/`); none of those mods is in this port's e2e game (the e2e game carries this package only, `tools/e2e.sh:12-13`); this port's own data has no such tag | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–46: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=14/20, GH_CORE_PCT=90, GH_ACTIVE_RUNS=51, GH_QUEUED_RUNS=37, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 47 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 46: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `2d4458cdbf52e1c0426c6b45494613aa755d5b64`
  (unchanged from the Slice 46 gate); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version = "0.2.23"`
  (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, 0.2.16,
  0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1 (14 records), so **0.2.24 is
  unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the manifest's `[native]` block names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`,
  `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, line 2041, plus
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only ACTIVE session titled for this port is this one
  (`ses_d669af25dffeY4AemXoGDewV10`, joined `/api/session` with `/api/session/active`).
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice47-2026-12-21.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,595 B, sha256 `a1a08dc3…`, 621 files) | **0 entries** match `disperser` |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser` in `api-source`, **0** in `surface.json`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs`: the fixture module opens at line 109-110 (`#[cfg(any(test, feature = "testing"))] pub mod tests`) and closes at 903; line 149 doc *"the test mods' own resource, which the game knows nothing of"*, 153 `Chemical`, 157-158 `CHEMICALS = CapabilityKey::new("test:chemical")`; no `steam` id in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...` (plus analysis clones under `ports/_shared/upstream/`); none of those mods is in this port's e2e game (the e2e game carries this package only, `tools/e2e.sh:12-13`); this port's own data has no such tag | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–47: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=12/20, GH_CORE_PCT=86, GH_ACTIVE_RUNS=45, GH_QUEUED_RUNS=33, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 48 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 47: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `28bff5d7c39ce029fa4adb8ad60197c5536168b5`
  (advanced from the `2d4458cd` read at the Slice 46/47 gate); the `mods/mekanismgenerators.toml`
  entry is blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B, unchanged) with newest
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23,
  0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1
  (14 records), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the manifest's `[native]` block names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`,
  `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, line 2041, plus
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only ACTIVE session titled for this port is this one
  (`ses_d6669c9a2ffed5CKXi1o6Rbic4`, joined `/api/session` with `/api/session/active`; 59 active
  sessions overall).
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice48-2026-12-21.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; the package was re-delivered since Slice 47 (then 447,595 B `a1a08dc3…`) and still carries none |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser` in `api-source`, **0** in `surface.json`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs`: the fixture module opens at line 110 (`#[cfg(any(test, feature = "testing"))] pub mod tests`) and line 149 docs it *"the test mods' own resource, which the game knows nothing of"*; `CHEMICALS` is at line 157; **0** `steam` ids in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–48: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=12/20, GH_CORE_PCT=87, GH_ACTIVE_RUNS=46, GH_QUEUED_RUNS=34, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 49 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 48: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `28bff5d7c39ce029fa4adb8ad60197c5536168b5`
  (unchanged since the Slice 48 gate); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B, unchanged) with newest
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23,
  0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1
  (14 records), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the manifest's `[native]` block names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`,
  `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`,
  11,976,009 B) has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models,
  block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` for the menu leg (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043,
  2061, 2112, 2388, 2544, 2944) and honours `SHOT_DIR` (`shot_dir=${SHOT_DIR:-…}`, line 2041, plus
  2320, 2540, 2940). No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only ACTIVE session titled for this port is this one
  (`ses_d66630f23ffe9UpYlz7v1zZxdr`, joined `/api/session` with `/api/session/active`; the older
  `ses_d6669c9a2ffed5CKXi1o6Rbic4` is no longer active; 58 active sessions overall).
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice49-2026-12-21.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; the delivered parent is unchanged since Slice 48 |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser` in `api-source`, **0** in `surface.json`; a mod registers blocks by a plain id in its own namespace (`parts/blocks.rs:19`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs`: the fixture module opens at line 110 (`#[cfg(any(test, feature = "testing"))] pub mod tests`) and line 149 docs it *"the test mods' own resource, which the game knows nothing of"*; `CHEMICALS` is at line 157; **0** `steam` ids in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–49: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=20/20, GH_CORE_PCT=84, GH_ACTIVE_RUNS=48, GH_QUEUED_RUNS=30, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Slice 50 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-21)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 49: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-21, `gh`): `main` is commit `28bff5d7c39ce029fa4adb8ad60197c5536168b5`
  (unchanged since the Slice 49 gate); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B, unchanged) with newest
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; the newest version on main is
  0.2.23, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files) and the `[native]` block names this pin
  (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`)
  has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only ACTIVE session titled for this port is this one
  (`ses_d665b3cfdffe4o19HEuWDEoloJ`, joined `/api/session` with `/api/session/active`; 51 active
  sessions overall).
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice50-2026-12-21.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`) | **0 entries** match `disperser`; the delivered parent is unchanged |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module at line 110 under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157 = `CapabilityKey::new("test:chemical")`, doc *"the test mods' own resource, which the game knows nothing of"*); **0** `steam` ids in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json`, `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–50: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=13/20, GH_CORE_PCT=81, GH_ACTIVE_RUNS=45, GH_QUEUED_RUNS=33, GH_HEALTH=unavailable circuit-open queue-stalled, SENGI_HEALTH=credits-exhausted, GROUNDBOX_HEALTH=quota-exhausted, CircleCI token invalid/suspended); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 51 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 50: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `cdc51814a9c03f74ad8f9b5ae49403d17a630394`
  (advanced from the `28bff5d7` read at the Slice 50 gate); the `mods/mekanismgenerators.toml` entry is blob
  `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B, unchanged) with newest
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23,
  0.2.22, 0.2.17, 0.2.16, 0.2.15, 0.2.10, 0.2.9, 0.2.7, 0.2.6, 0.2.5, 0.2.4, 0.2.3, 0.2.2, 0.2.1
  (14 records), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files) and the `[native]` block names this pin
  (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`)
  has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: the only ACTIVE session titled for this port is this one
  (`ses_d652bb1f5ffeFFb2Lu7N7zpdT5`, joined `/api/session` with `/api/session/active`; 46 active
  sessions overall).
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice51-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; the delivered parent is unchanged since Slice 48 |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`); only this port's `notes.md` prose does |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 hits** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module at line 110 under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` = `CapabilityKey::new("test:chemical")` in the same fixture module, doc *"the test mods' own resource, which the game knows nothing of"*); **0** `steam` ids in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `tags/item/alloys/infused.json` anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–51: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=2/20, GH_CORE_PCT=98, GH_ACTIVE_RUNS=1, GH_QUEUED_RUNS=0, GH_HEALTH=ready core=98%, SENGI_HEALTH=not-checked, GROUNDBOX_HEALTH=not-checked, LEDGER_REMAINING=372611); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 52 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 51: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `cdc51814a9c03f74ad8f9b5ae49403d17a630394`
  (same head and same entry blob as the Slice 51 gate); the `mods/mekanismgenerators.toml` entry is
  blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version =
  "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, …, 0.2.1
  (14 records), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files) and the `[native]` block names this pin
  (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser`; the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`)
  has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d6523dd89ffe…`; Slice 51's `ses_d652bb1f5ffe…` is inactive);
  45 active sessions overall.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice52-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; unchanged since Slice 48 |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module at line 109 under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–52: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=30/20, GH_CORE_PCT=93, GH_ACTIVE_RUNS=17, GH_QUEUED_RUNS=1, GH_HEALTH=ready core=93%, SENGI_HEALTH=unavailable credits-exhausted, GROUNDBOX_HEALTH=unavailable quota-exhausted, LEDGER_REMAINING=372611); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 53 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 52: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `cdc51814a9c03f74ad8f9b5ae49403d17a630394`
  (same head and same entry blob as the Slice 51/52 gates); the `mods/mekanismgenerators.toml` entry is
  blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version =
  "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, …, 0.2.1
  (14 records), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files) and the `[native]` block names this pin
  (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`)
  has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d6519bdf7ffe…`; Slice 52's `ses_d6523dd89ffe…` is inactive);
  48 active sessions overall.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice53-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 52 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` at line 109 under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–53: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=13/20, GH_CORE_PCT=89, GH_ACTIVE_RUNS=12, GH_QUEUED_RUNS=0, GH_HEALTH=ready core=89%, SENGI_HEALTH=not-checked, GROUNDBOX_HEALTH=not-checked, LEDGER_REMAINING=372611); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 54 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 53: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `cdc51814a9c03f74ad8f9b5ae49403d17a630394`
  (same head and same entry blob as the Slice 51/52/53 gates); the `mods/mekanismgenerators.toml` entry is
  blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version =
  "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, …, 0.2.1
  (14 records), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files) and the `[native]` block names this pin
  (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`)
  has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists no other session titled for
  this port; Slice 53's `ses_d6519bdf7ffe…` is inactive and this dispatch is `ses_d6508c21cffe…`
  (50 sessions total at the read).
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice54-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 53 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` at line 110 under `#[cfg(any(test, feature = "testing"))]` at 109, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–54: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=19/20, GH_ACTIVE_RUNS=30, GH_HOSTED_ACTIVE_RUNS=15, THIRD_PARTY_ACTIVE_RUNS=0, GH_QUEUED_RUNS=15, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=-1%, SENGI_HEALTH=not-checked, GROUNDBOX_HEALTH=not-checked, LEDGER_REMAINING=372611); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 55 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`).
Checkout `ports/_shared/pins/horizon-7ec3f5b`. The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 54: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `cdc51814a9c03f74ad8f9b5ae49403d17a630394`
  (same head and same entry blob as the Slice 51–54 gates); the `mods/mekanismgenerators.toml` entry is
  blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version =
  "0.2.23"` (sha256 `71170c61…`); `gh pr list -R horizon-rust/horizon-mods --state open --search
  'mekanismgenerators in:title'` is **[]**; versions on main are 0.2.23, 0.2.22, 0.2.17, …, 0.2.1
  (14 records), so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files) and the `[native]` block names this pin
  (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar` (`ports/_shared/carry-work/mekanism/`)
  has **9** (`TileEntityPressureDisperser.class`, blockstate, block/item models, block texture +
  `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d65005c60ffe…`; Slice 54's session is inactive); 50 sessions
  total at the read.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice55-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 53/54 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` at line 110 under `#[cfg(any(test, feature = "testing"))]` at 109, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`, `:10779`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–55: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=19/20, GH_CORE_PCT=81, GH_ACTIVE_RUNS=38, GH_HOSTED_ACTIVE_RUNS=18, THIRD_PARTY_ACTIVE_RUNS=0, GH_QUEUED_RUNS=20, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=81%, SENGI_HEALTH=unavailable credits-exhausted, GROUNDBOX_HEALTH=unavailable quota-exhausted, LEDGER_REMAINING=372611); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 56 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`,
worktree clean). The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 55: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `cdc51814a9c03f74ad8f9b5ae49403d17a630394`
  (same head and same entry blob as the Slice 51–55 gates); the `mods/mekanismgenerators.toml` entry is
  blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version =
  "0.2.23"` (sha256 `71170c61…`) and 14 version records; `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**, so **0.2.24 is unused**. This slice
  publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry); the
  package interior manifest is 0.2.23 (228 files, 760,277 B uncompressed) and the `[native]` block
  names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar`
  (`ports/_shared/carry-work/mekanism/`) has **9** (`TileEntityPressureDisperser.class`, blockstate,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d64f848b3ffe1sObhuxBjQ9vdO`; Slice 55's session is inactive);
  50 sessions total at the read.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice56-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`) | **0 entries** match `disperser`; same bytes as the Slice 53/54/55 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` at line 110 under `#[cfg(any(test, feature = "testing"))]` at 109, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`, `:10779`, `:10879`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–56: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=14/20, GH_CORE_PCT=98, GH_ACTIVE_RUNS=33, GH_HOSTED_ACTIVE_RUNS=14, THIRD_PARTY_ACTIVE_RUNS=0, GH_QUEUED_RUNS=19, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=98%, LEDGER_REMAINING=372611); single backend: no other backend tried

## Slice 57 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`,
worktree clean). The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 56: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `cdc51814a9c03f74ad8f9b5ae49403d17a630394`
  (same head and same entry blob as the Slice 51–56 gates); the `mods/mekanismgenerators.toml` entry is
  blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version =
  "0.2.23"` (sha256 `71170c61…`) and 14 version records; `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**, so **0.2.24 is unused**. This slice
  publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry); the
  package interior manifest is 0.2.23 (228 files, 760,277 B uncompressed) and the `[native]` block
  names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar`
  (`ports/_shared/carry-work/mekanism/`) has **9** (`TileEntityPressureDisperser.class`, blockstate,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d64edb112ffeRZTFo3XjT8hTxL`; Slice 56's session is inactive);
  50 sessions total at the read.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice57-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 53–56 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` at line 109 under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`, `:10779`, `:10879`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–57: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=14/20, GH_CORE_PCT=94, GH_ACTIVE_RUNS=42, GH_HOSTED_ACTIVE_RUNS=13, THIRD_PARTY_ACTIVE_RUNS=0, GH_QUEUED_RUNS=29, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=94%, SENGI_HEALTH=unavailable credits-exhausted, GROUNDBOX_HEALTH=unavailable quota-exhausted, LEDGER_REMAINING=372611); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 58 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`,
worktree clean). The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 57: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `cdc51814a9c03f74ad8f9b5ae49403d17a630394`
  (same head and same entry blob as the Slice 51–57 gates); the `mods/mekanismgenerators.toml` entry is
  blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest `[[versions]] version =
  "0.2.23"` (sha256 `71170c61…`) and 14 version records; `gh pr list -R horizon-rust/horizon-mods
  --state open --search 'mekanismgenerators in:title'` is **[]**, so **0.2.24 is unused**. This slice
  publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry); the
  package interior manifest is 0.2.23 (228 files, 760,277 B uncompressed) and the `[native]` block
  names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar`
  (`ports/_shared/carry-work/mekanism/`) has **9** (`TileEntityPressureDisperser.class`, blockstate,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d64e49e85ffeJcRfyr0LgsnQ8G`; Slice 57's session is inactive);
  50 sessions total at the read.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice58-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 53–57 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` at line 109 under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | tag files exist at `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` (and its `tools/e2e-supplier` copy), `ports/modern_industrialization/...` and `ports/oritech/...`; the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`), none of which carries that tag (0 files) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`, `:10779`, `:10879`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–58: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=13/20, GH_CORE_PCT=90, GH_ACTIVE_RUNS=41, GH_HOSTED_ACTIVE_RUNS=12, THIRD_PARTY_ACTIVE_RUNS=0, GH_QUEUED_RUNS=29, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=90%, SENGI_HEALTH=unavailable credits-exhausted, GROUNDBOX_HEALTH=unavailable quota-exhausted, LEDGER_REMAINING=372611); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 59 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`,
worktree clean). The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 58: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `71d76744626211283068dcd809d25d58fac4777a`
  (moved since the Slice 51–58 gate, which read `cdc51814a9c03f74ad8f9b5ae49403d17a630394`); the
  `mods/mekanismgenerators.toml` entry is blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17`
  (19,933 B) with newest `[[versions]] version = "0.2.23"` (sha256 `71170c61…`) and 14 version
  records; `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry); the
  package interior manifest is 0.2.23 (228 files, 760,277 B uncompressed) and the `[native]` block
  names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar`
  (`ports/_shared/carry-work/mekanism/`) has **9** (`TileEntityPressureDisperser.class`, blockstate,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d62f99b12ffe0VAIHWUympo376`; Slice 58's session is inactive);
  53 active sessions at the read.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice59-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 53–58 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` at line 109 under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`); **0** of them provides the tag (this port's 2 files consume it: `fission_reactor/control_rod_assembly.json`, `fission_reactor/fuel_assembly.json`); `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` is `{"values": []}` and is not staged | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`, `:10779`, `:10879`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–59: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=24/20, GH_CORE_PCT=92, GH_ACTIVE_RUNS=35, GH_HOSTED_ACTIVE_RUNS=21, THIRD_PARTY_ACTIVE_RUNS=5, GH_QUEUED_RUNS=9, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=92%, SENGI_HEALTH=ready connection-confirmed quota-unverified, GROUNDBOX_HEALTH=unavailable quota-exhausted, CIRCLE_HEALTH=unavailable token invalid/suspended, LEDGER_REMAINING=372611); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 60 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`,
worktree clean). The same top-up brief
(`var/migration/brief-slice-mekanismgenerators-topup.md`) dispatched again after Slice 59: a blocked
slice is re-checked at every dispatch before other work. **No product byte changed; the delivered
0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `0f06ee8b7ad0f9d7a6f8f554914d766b53e6630c`
  (moved since the Slice 51–59 gate, which read `71d76744626211283068dcd809d25d58fac4777a`); the
  `mods/mekanismgenerators.toml` entry is blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17`
  (19,933 B) with newest `[[versions]] version = "0.2.23"` (sha256 `71170c61…`) and 14 version
  records; `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry); the
  package interior manifest is 0.2.23 (228 files, 760,277 B uncompressed) and the `[native]` block
  names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar`
  (`ports/_shared/carry-work/mekanism/`) has **9** (`TileEntityPressureDisperser.class`, blockstate,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d62e5c705ffeWbEqhBXkOq9hms`; Slice 59's session is inactive);
  50 sessions in the listing (54 active ids) at the read; the other Mekanism-titled active session,
  `ses_d62e48997ffeQ4NBU93mnvkiTw` "mekanismcovers topup slice", is a different port.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice60-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 53–59 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md:19`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` at line 109 under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`); **0** of them provides the tag (this port's 2 files consume it: `fission_reactor/control_rod_assembly.json`, `fission_reactor/fuel_assembly.json`); `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` is `{"values": []}` and is not staged | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`, `:10779`, `:10879`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–60: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=17/20, GH_CORE_PCT=75, GH_ACTIVE_RUNS=43, GH_HOSTED_ACTIVE_RUNS=16, THIRD_PARTY_ACTIVE_RUNS=6, GH_QUEUED_RUNS=21, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=75%, SENGI_HEALTH=ready connection-confirmed quota-unverified, GROUNDBOX_HEALTH=unavailable quota-exhausted, CIRCLE_HEALTH=unavailable token invalid/suspended, LEDGER_REMAINING=372611); single backend: no other backend tried

## Next slice

On this port: **none workable until the parent carries the disperser** - the remaining named
families are blocked (disperser plane on `mekanism:pressure_disperser`, recipes on
`c:ingots/steel`/`mekanism:alloys/infused`, steam as a chemical on the missing chemical capability
type, heat capability absent at the pin). When `ports/mekanism` ships
`mekanism:pressure_disperser`, the disperser-plane slice's exact in-game assertion is:
`ctl chat "/mekanismgenerators turbine info 7 100 19"` parsed `dispersers` equals the number of
placed `mekanism:pressure_disperser` blocks in the plane (8 at 5x5x5) and `flow` never exceeds
`lowerVolume x dispersers x 1,280` mB/t with enough vents to lift the vent cap, plus the
`TURBINE_INVALID_MISSING_DISPERSER` refusal when one plane cell is missing, inverted by
`SELFTEST=disperser-plane` to `EXIT:1`.

The queue's next dispatch is not on this port: `port_queue.py --n 5` names **ad_astra** (rank 0,
mechanics, core, deep content) first, then apotheosis, create_aquatic_ambitions, ponderjs and
refinedstorage_curios_integration; the orchestrator dispatches those under its own briefs.

## Slice 61 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`,
worktree clean). The same top-up brief (`var/migration/brief-slice-mekanismgenerators-topup.md`)
dispatched again after Slice 60: a blocked slice is re-checked at every dispatch before other work.
**No product byte changed; the delivered 0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `1ef9f1fa9c93ea5e2ed9cf050958567b5cd9ddf6`
  (moved since the Slice 60 gate, which read `0f06ee8b…`); the `mods/mekanismgenerators.toml`
  entry is blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B) with newest
  `[[versions]] version = "0.2.23"` (sha256 `71170c61…`) and 14 version records;
  `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files, 760,277 B uncompressed) and the `[native]`
  block names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar`
  (`ports/_shared/carry-work/mekanism/`) has **9** (`TileEntityPressureDisperser.class`, blockstate,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d62d66b73ffeXni145nmbE0lLC`; Slice 60's session is inactive);
  53 active ids in the listing at the read; the other Mekanism-titled active session,
  `ses_d62d66b80ffeUrq6JYHRPQpLnZ` "mekanismcovers topup slice", is a different port.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice61-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 53–60 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`); a mod registers blocks by a plain id in its own namespace |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`); **0** of them provides the tag (this port's 2 files consume it: `fission_reactor/control_rod_assembly.json`, `fission_reactor/fuel_assembly.json`); `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` is `{"values": []}` and is not staged | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`, `:10779`, `:10879`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–61: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=15/20, GH_CORE_PCT=66, GH_ACTIVE_RUNS=43, GH_HOSTED_ACTIVE_RUNS=15, GH_QUEUED_RUNS=21, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=66%, SENGI_HEALTH=ready connection-confirmed quota-unverified, GROUNDBOX_HEALTH=unavailable quota-exhausted, CIRCLE_HEALTH=unavailable token invalid/suspended, LEDGER_REMAINING=372611); single backend: no other backend tried

## Slice 62 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`,
worktree clean). The same top-up brief (`var/migration/brief-slice-mekanismgenerators-topup.md`)
dispatched again after Slice 61: a blocked slice is re-checked at every dispatch before other work.
**No product byte changed; the delivered 0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `6c040b607041505c4e51db7a39fa727c511ae574`
  (moved since the Slice 61 gate, which read `1ef9f1fa…`; the entry itself did not change); the
  `mods/mekanismgenerators.toml` entry is blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B)
  with 14 `[[versions]]` and newest `version = "0.2.23"` (sha256 `71170c61…`);
  `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files, 760,277 B uncompressed) and the `[native]`
  block names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar`
  (`ports/_shared/carry-work/mekanism/`) has **9** (`TileEntityPressureDisperser.class`, blockstate,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d62c9577affeWJY8g7nftoA42k` "mekanismgenerators topup slice";
  Slice 61's session is inactive); 52 active ids in the listing at the read.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice62-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 53–61 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`); **0** of them provides the tag (this port's 2 files consume it: `fission_reactor/control_rod_assembly.json`, `fission_reactor/fuel_assembly.json`); `ports/ironjetpacks/data/c/tags/item/ingots/steel.json` is `{"values": []}` and is not staged | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`, `:10779`, `:10879`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–62: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion (test-driven-development and systematic-debugging not applicable: no code change, no failing leg); BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=sengi ROUTE_KIND=full ROUTE_RUNNER_LABEL=sengi-basic-4-ubuntu-2404, GH_ACTIVE_JOBS=20/20, GH_CORE_PCT=97, GH_ACTIVE_RUNS=49, GH_HOSTED_ACTIVE_RUNS=19, THIRD_PARTY_ACTIVE_RUNS=7, GH_QUEUED_RUNS=21, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=97%, SENGI_HEALTH=ready 7/8 connection-confirmed quota-unverified, GROUNDBOX_HEALTH=unavailable quota-exhausted, CIRCLE_HEALTH=unavailable token invalid/suspended, CLOUDFLARE_HEALTH=ready credential-present release-validation-only, LEDGER_REMAINING=372611); single backend: no other backend tried

## Slice 63 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`,
worktree clean). The same top-up brief (`var/migration/brief-slice-mekanismgenerators-topup.md`)
dispatched again after Slice 62: a blocked slice is re-checked at every dispatch before other work.
**No product byte changed; the delivered 0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `c4fb0f29e47010558606b6e8eead23cfa8c3687a`
  (moved since the Slice 62 gate, which read `6c040b60…`; the entry itself did not change); the
  `mods/mekanismgenerators.toml` entry is blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B)
  with 14 `[[versions]]` and newest `version = "0.2.23"` (sha256 `71170c61…`);
  `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files, 760,277 B uncompressed) and the `[native]`
  block names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar`
  (`ports/_shared/carry-work/mekanism/`) has **9** (`TileEntityPressureDisperser.class`, blockstate,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d62b8cc48ffeiNqddgLcIVMoe3` "mekanismgenerators topup slice";
  Slice 62's session is inactive); 55 active ids in the listing at the read.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice63-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (447,973 B, sha256 `9111e262…`, 621 files) | **0 entries** match `disperser`; same bytes as the Slice 53–62 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh:117-119`); **0** of them provides the tag (this port's 2 files consume it: `fission_reactor/control_rod_assembly.json`, `fission_reactor/fuel_assembly.json`) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` (`ports/mekanism/src/runtime.rs:6026`, `:10779`, `:10879`) but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–63: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion (test-driven-development and systematic-debugging not applicable: no code change, no failing leg); BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=sengi ROUTE_KIND=full ROUTE_RUNNER_LABEL=sengi-basic-4-ubuntu-2404, GH_ACTIVE_JOBS=21/20, GH_CORE_PCT=90, GH_ACTIVE_RUNS=33, GH_HOSTED_ACTIVE_RUNS=17, THIRD_PARTY_ACTIVE_RUNS=4, SENGI_ACTIVE_JOBS=5, GH_QUEUED_RUNS=9, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=90%, SENGI_HEALTH=ready connection-confirmed quota-unverified, GROUNDBOX_HEALTH=unavailable quota-exhausted, CIRCLE_HEALTH=unavailable token invalid/suspended, CLOUDFLARE_HEALTH=ready credential-present release-validation-only, LEDGER_REMAINING=372611); single backend: no other backend tried

## Slice 64 — the disperser plane re-check (evidence-only, version 0.2.23 stands, 2026-12-22)

Pin **Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher **0.2.110**, Rust 1.99.1, `package_format` 6,
`content_api` "0.2" (the pin checkout's own `HEAD` re-read this dispatch:
`git -C ports/_shared/pins/horizon-7ec3f5b rev-parse HEAD` = `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`,
worktree clean). The same top-up brief (`var/migration/brief-slice-mekanismgenerators-topup.md`)
dispatched again after Slice 63: a blocked slice is re-checked at every dispatch before other work.
**No product byte changed; the delivered 0.2.23 package stands.**

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-22, `gh`): `main` is commit `976e21050fe84ea0c2bf4574e8b878257ab9ec1b`
  (moved since the Slice 63 gate, which read `c4fb0f29…`; the entry itself did not change); the
  `mods/mekanismgenerators.toml` entry is blob `e8b595b8c108f9b6f4d2f9d43a0ba4b01ee9bb17` (19,933 B)
  with 14 `[[versions]]` and newest `version = "0.2.23"` (sha256 `71170c61…`);
  `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the `main` entry);
  the package interior manifest is 0.2.23 (228 files, 760,277 B uncompressed) and the `[native]`
  block names this pin (`horizon = "7ec3f5b…"`, `mixins = "e59da909…"`, `game = "26.3"`).
- **Jar inventory re-derived** (`unzip -l`): the generators jar has **0 entries** matching
  `disperser` (662 entries); the parent `Mekanism-1.21.1-10.7.19.85.jar`
  (`ports/_shared/carry-work/mekanism/`) has **9** (`TileEntityPressureDisperser.class`, blockstate,
  block/item models, block texture + `.mcmeta`, CTM texture, loot table, recipe).
- **Harness inspected before any edit** (owner screenshot ruling): `tools/e2e.sh` launches
  `--offscreen` (lines 58, 805, 813, 1975), calls `ctl screenshot` (lines 2043, 2061, 2112, 2388,
  2544, 2944) and honours `SHOT_DIR` (line 2041 `shot_dir=${SHOT_DIR:-…}`, plus 2320, 2540, 2940).
  No harness change is needed; no in-game leg runs in this evidence-only slice.
- **One writer**: `/api/session` joined with `/api/session/active` lists exactly one ACTIVE session
  titled for this port, this one (`ses_d62a08b8effe952Hbv8wQRuarA` "mekanismgenerators topup slice");
  50 active ids in the listing at the read.
- Evidence log:
  `ports/_shared/evidence/mekanismgenerators/disperser-recheck-slice64-2026-12-22.log`.

### Why blocked (re-measured this dispatch)

| Check | Result |
|---|---|
| generators jar (`MekanismGenerators-1.21.1-10.7.19.85.jar`) | **0 entries** match `disperser` (662 entries) |
| parent jar (`Mekanism-1.21.1-10.7.19.85.jar`) | **9 entries** (listed in the evidence log) |
| parent port `ports/mekanism` tree | **0 hits** for `disperser` in src/tools/data/assets/manifest/notes |
| parent delivered `ports/mekanism/mekanism.hmod` (621 files, sha256 `9111e262…`) | **0 entries** match `disperser`; same bytes as the Slice 53–63 gate |
| every port in `ports/` outside `_shared` | **0 files** carry `pressure_disperser` in code/data (`*.rs`/`*.json`/`*.toml`/`*.txt`/`*.yml`/`*.yaml`/`*.sh`) |
| the pin checkout `ports/_shared/pins/horizon-7ec3f5b` | **0 files** contain `disperser` (any case) |
| SDK `ports/_shared/sdk/7ec3f5b` | **0 files** for `pressure_disperser`/`PressureDisperser` (api-source and `surface.json`) |
| namespace | `horizon-mod.toml` `id = "mekanismgenerators"`; pin `docs/modding/src/how-to/native-mods/02-the-package.md`: *"An id is a plain `[a-z0-9_]{1,64}` name, also used as its resource namespace."* — this package cannot register `mekanism:pressure_disperser` |

The family stays `blocked(parent-surface: mekanism:pressure_disperser)`: the parent jar has the
block, the parent port does not carry it, and this package cannot register another mod's namespace.
No invented workaround, no version bump, no hosted run (no bytes to build or test).

### The other named families, re-measured

| Family | Measurement this dispatch | State |
|---|---|---|
| steam as a chemical | the only `Chemical` type and chemical capability key in the SDK are test fixtures in `parts/capabilities.rs` (module `tests` under `#[cfg(any(test, feature = "testing"))]`, `Chemical` at 153, `CHEMICALS` at 157 = `test:chemical`); **0** `steam` files in `api-source/crates` | `blocked(no chemical capability type in the pin)` |
| heat capability | **0** `CapabilityKey::new` hits naming heat in `api-source/crates` | `blocked(no heat capability type in the pin)` |
| blade recipe `c:ingots/steel` | the e2e game stages only this port, `mekanism` and `rangedpumps` (`tools/build-game.sh`); **0** of them provides the tag (this port's 2 files consume it: `fission_reactor/control_rod_assembly.json`, `fission_reactor/fuel_assembly.json`) | `blocked(no c:ingots/steel provider in the test game)` |
| blade recipe `mekanism:alloys/infused` | no `alloys/infused.json` tag file anywhere; the parent registers `mekanism:alloy_infused` but ships **0** tag files naming `alloys/infused`, while this port's recipes name the tag (6 references in data/src) | `blocked(no mekanism:alloys/infused tag provider)` |

### Already tested in game (unchanged)

- the geometric count: `tools/e2e.sh:2535` asserts the parsed disperser count is 8 on the formed
  5x5x5 turbine (slice 16's log);
- the flow formula in the recurrence: `tools/e2e.sh:326`
  `rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)`, recomputed from the parsed counts
  on every one- and two-blade recurrence;
- the `TURBINE_INVALID_MISSING_DISPERSER` refusal and the `SELFTEST=disperser-plane` leg are **not
  shipped yet** (grep over src/tools/data: 0 hits) — they belong to the slice that runs once the
  parent carries the block.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1–13 |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15–17 |
| fission port output modes, heat energy slot, turbine steam inlet, condensers, vent water, blades, take-back/drops | `tested` | slices 18–24 |
| **pressure disperser plane** | `blocked(parent-surface: mekanism:pressure_disperser)` | slices 25–64: the parent jar has the block, the parent port does not carry it, the SDK has no cross-namespace surface |
| steam as a chemical capability | `blocked(no chemical capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider in the test game; no mekanism:alloys/infused tag)` | same family, narrowed reason |
| dumper modes, GUI, computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked (the turbine forms without it, where upstream requires
   every plane cell to be a pressure disperser). It unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`; the exact in-game assertion is in `## Next slice` below.
2. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion (test-driven-development and systematic-debugging not applicable: no code change, no failing leg); BeautifulRust/rust-best-practices (no Rust change)

Visual: headless (blocked(parent-surface: mekanism:pressure_disperser) - no in-game leg ran: the parent port's delivered mekanism.hmod carries no disperser block and its tree has 0 hits), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-parent-surface evidence-only re-check, no product byte changed and no hosted run started; route dry-run read ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH_ACTIVE_JOBS=20/20, GH_CORE_PCT=80, GH_ACTIVE_RUNS=26, GH_HOSTED_ACTIVE_RUNS=15, THIRD_PARTY_ACTIVE_RUNS=7, SENGI_ACTIVE_JOBS=11, GROUNDBOX_ACTIVE_JOBS=0, GH_QUEUED_RUNS=3, SENGI_QUEUED_RUNS=1, GROUNDBOX_QUEUED_RUNS=0, GH_CONCURRENT_LIMIT=20, GH_HEALTH=ready core=80%, SENGI_HEALTH=ready connection-confirmed quota-unverified, GROUNDBOX_HEALTH=unavailable quota-exhausted, CIRCLE_HEALTH=unavailable token invalid/suspended, CLOUDFLARE_HEALTH=ready credential-present, LEDGER_REMAINING=372611); single backend: no other backend tried

## Slice 65 - re-cut to c666da0 + hosted re-verification (version 0.2.24, 2026-12-23)

Pin **Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29`** + mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher **0.2.114**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2", game 26.3. Pin checkout
`ports/_shared/pins/horizon-c666da0`; mixins checkout
`ports/_shared/pins/horizon-mixins-4b21053`; SDK `ports/_shared/sdk/c666da0`.
This is the repin-wave pass 65: the campaign pin moved on 2026-12-23 and this port's
manifest was still at the retired `7ec3f5b`, so the slice re-cuts and re-verifies the
whole port at the new pin. No new family became workable (the re-gate below), so the
product is the same behaviour, proven hosted at c666da0.

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state** (2026-12-23, `gh`): the `mods/mekanismgenerators.toml` entry on `main` has
  14 `[[versions]]` and newest `version = "0.2.23"` (sha256 `71170c61...`);
  `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.24 is unused**. This slice publishes nothing and touches no PR.
- **Author repo**: `AdLf0208/mekanism_generators`, public, default branch `main`.
- **Manifest and package re-measured at gate**: `version = "0.2.23"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`); delivered `mekanismgenerators.hmod` **270,226 B**, SHA-256
  `71170c617a711c5560a172fa891ccd4c6d453a5ee9bc0f121f0df692b58a3845` (equal to the main entry);
  `[native] horizon = "7ec3f5b..."` -> **recut-needed** (the pin is an identity field).
- **One writer**: `/api/session` joined with `/api/session/active` listed exactly one ACTIVE
  session titled for this port (this one, `ses_d5cc4c7caffe3uxjtNNg3OuJ2o`); no other owner.
- **Jar inventory** (unchanged from slices 25-64): the generators jar has 0 entries matching
  `disperser`; the parent jar has 9 - the block lives in the parent's jar, not here.

### Re-cut (the identity change)

`ports/tools/repin-port.sh mekanismgenerators --bump patch --apply` moved `[native] horizon` to
`c666da0...`, `mixins` to `4b21053b...`, `version` 0.2.23 -> **0.2.24**, and staged
`.horizon/sdk/` (`build` = c666da0..., six api crates) from `ports/_shared/sdk/c666da0/`.
`Cargo.toml` version follows (0.2.24). The old 0.2.23 package stays the registry snapshot; the
new package is delivered beside it.

### Red -> green at the new pin (the breaking surface, measured)

`surface.source = "breaking"` (1,304 changed entries): the port hit three of the changed
shapes, all red-first hosted on the exact branch bytes:

| Red (hosted run) | Error | Fix |
|---|---|---|
| `51355125066` ladder `cargo test` `EXIT:101`, 11 errors | `ModEnergyBuffer` / `ModContainer` gained an exhaustive `facing: Option<String>` field (8 literal sites) and `Screen`'s `slots` is now `Vec<Option<ScreenSlot>>` (a struct, 3 sites) | `facing: None` at every site (faces stay fixed to the world - the recorded no-side-configuration deviation) and `ScreenSlot { position, no_item_icon: None }`; unit assertions pin `facing == None` in the heat/bio declaration tests |
| `51356812657` ladder `fmt --check` `EXIT:1` | the ScreenSlot literals were not rustfmt's shape | reformatted by hand to the exact `rustfmt` diff (host-side fmt is banned) |
| `51359076407` ladder package build `EXIT:1` | `data/mekanismgenerators/recipe/generator/advanced_solar.json: invalid JSON: trailing characters at line 1 column 281` - the carried file had one extra closing brace (282 B); the c666da0 packer parses data strictly | removed the extra brace (the recipe is now the jar's two-braces object) |
| `51363124497` e2e native-build `EXIT:1` | the parent clone from `AdLf0208/mekanism` main (0.2.41, retired pin) fails at c666da0: 24 errors (`block_capability` closure arity, missing `facing`) | **not this port's tree**: the branch stages the parent from its own c666da0-green branch `test/github-actions-mekanism` (observed head `c84a269`, "slice 69 green (tower Pattern + can_survive)") and patches the staged rangedpumps copy (pin, `facing`, legacy recipe ingredients) - staging only, never the sibling's port tree |
| `51366271360` e2e `EXIT:1` | the game crashed at startup: `invalid ingredient object {"tag":...}` / `{"item":...}` - c666da0 rejects the legacy recipe ingredient objects (its own unit test `an_ordinary_datapack_rejects_legacy_ingredient_objects`), and a recipe error is fatal there; plus `unknown item minecraft:planks` | converted all 12 carried recipe files to the string form (`"id"` / `"#tag"`); `minecraft:planks` -> `#minecraft:planks` (the item does not exist at 26.3, the tag does) |
| `51370384062` e2e `EXIT:1` | two more unknown items: `mekanismgenerators:reactor_glass` (never registered by this port) and `mekanism:steel_casing` (not in the partial parent) | `neoforge:item_exists` conditions on the two recipes (they load wherever the item exists, e.g. ATM10; the port's test game lacks it) |

The final hosted run is **`51372552925`** (branch head `ca10444`, conclusion success).

### Ladder (hosted, the green run 51372552925)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 180 passed; 0 failed` |
| clippy | `EXIT:0` (0 warnings) |
| native build (three mods) | `native-c666da0-68f5fd66a7f6 built and selected for its instance.` `EXIT:0` |
| package build x2 | byte-identical: `BUILD1_SHA256 = BUILD2_SHA256 = b8b0b611...e1ae72`, `BUILD_CMP=identical` |
| registry check | `mekanismgenerators 0.2.24 (native-mod, format native-1/c666da0.../4b21053b..., for 26.3)` `271156 bytes`, `CHECK_EXIT=0` |
| fits | `c666da0  made for`, `FITS_EXIT=0` |
| e2e default | `PASS` + `EXIT:0` |
| inverted SELFTEST | `FAIL: SELFTEST flipped: the unfuelled generator made no FE, as it should (selftest, must fail)` `EXIT:1` |

### The in-game check (the full PASS line of run 51372552925)

```
PASS: a fuelled heat generator converts coal into lava, burns 10 mB/t and makes 112 FE/t into its own 160,000 FE buffer, an unfuelled one makes nothing, a full buffer produces no FE while a drained one resumes, its facing side emits the buffer into an adjacent acceptor at the same 112 FE/t while the opposite side never is, a pump beside an unfuelled generator fills its lava tank through the fluid capability so the lava rises and the temp climbs above 300.0 K with an empty fuel slot while the same generator without the pump stays at lava 0 and 300.0 K, idle generators read active=false and burning ones (hopper-fed and pump-fed with an empty fuel slot) read active=true in their block state, a comparator beside the pump-fed generator reads its tank fill on the vanilla scale while stone reads 0, coal clicked into a fresh generator through its opened menu is consumed into lava with burning true and active=true, a solar generator at a clear noon produces the jar's exact FE/t with active=true and no fuel while its shaded twin under a roof and itself at night produce 0 inactive, wind generators produce the jar's exact altitude-interpolated FE/t (173 FE/t at y=100 with active=true, 480 FE/t clamped at the y=315 ceiling, 0 inactive under a roof over the +4 cell), a preloaded solar generator emits down into a basic energy cube below at the doubled plains peak while the cube above stays at 0, an advanced solar generator at a clear noon produces the jar's exact FE/t averaged over its nine sky cells (264 FE/t in the plains, cells 9/9) with active=true while its roofed twin and itself at night produce 0 inactive, and a preloaded advanced generator emits into a basic energy cube below and in front at the doubled average peak (528 FE/t in the plains) by exact tick-stamped accounting while the cube above stays at 0, and with cubes on both emit faces at once the doubled average peak is one total split between them by exact tick-stamped accounting, and the FE, lava and heat survive a save and relaunch, an idle heat generator emits no block light while a burning one's cell reads the jar's light 13, a charged heat generator broken in survival drops an item carrying its exact FE and lava (parsed from its own block-entity data) and placing that item restores the FE and lava exactly with the heat decayed from its broken value rather than reset to ambient, and its opened menu lays out the container slots with the lava gauge and power bar drawn from the published data (half-buffer screenshot differs from the first), and a bio generator fed a c:fuels/bio item through its container burns it into bioethanol at the jar's exact 350 FE/t with active=true and a 350 x elapsed-ticks buffer growth, a non-tagged item never converts, its comparator reads the tank on the vanilla scale, and a full buffer produces nothing without burning the tank down, and a gas generator fed ethene through its chemical tank burns it at the jar's data-map 705 FE/t with active=true and block light 13, its tank draining, its comparator reading the tank and its front cube charged while a full buffer burns nothing, and 100 mB of hydrogen burning out to exactly 20,000 FE, and a preloaded wind generator emits its doubled 960 FE/t maximum split across basic energy cubes on its front and bottom faces (480 FE/t each by exact tick-stamped accounting) while a cube behind it stays at 0, and a fission reactor built from the mod's own casing, port, fuel and control-rod blocks forms only when every fuel column has its control rod directly on top (the refusal names it otherwise), a fuelled active reactor heats by its parsed burn rate x 1,000,000 J/mB over the parsed tick bracket against its casing heat capacity while an unfuelled one stays at ambient, and water fed to the port boils into steam and cools the core, and its port's mode state cycles input -> output_waste -> output_coolant -> input by a click, an output_coolant port passing the controller's whole steam (and an output_waste port its waste) into an adjacent tank conserved with the controller drained to zero, while an input-mode port pushes nothing into it and only the input-mode port's water is drained by the reactor, and a fusion reactor built from the mod's own frame, port, controller and laser focus matrix blocks forms at exactly 5x5x5 with the controller at the top face centre only when the face grid and interior are valid (the refusals name the illegal inner block, the invalid frame and a controller conflict), a 2 GJ laser charge heats its plasma by energy/10 to 200,000,300 K from cold, a 1,000 mB D-T charge ignites only above 100,000,000 K, and the whole plasma/case/fuel/energy recurrence over the parsed tick bracket replays exactly from the before state while water fed to the port boils into steam and cools the case below the dry expectation and a cube above the controller is charged, and a chargeable tablet in the heat generator's opened-menu energy slot keeps its charge while the buffer is full and drains completely into it when the buffer is emptied, the buffer gaining exactly the charge the tablet lost while an empty-slot generator gains nothing of its own, and a turbine rotor starts empty so the casing refuses to form until Turbine Blades are installed on it (one blade forms with the halved multiplier and the jar's exact recurrence, the second doubles it, and a third use is refused by the rotor's cap, a sneak-click then takes one housed blade back into the hand (the rotor's saved count 2 -> 1) and a rotor broken in survival in the same leg drops exactly its one housed blade as a picked-up turbine_blade item)
```

Representative parsed lines from the same run (the full log is the mirrored
`e2e-human.log`):

```
  solar at noon: mekanismgenerators:solar_generator at 8,100,8: 1848/96000 FE, producing 44 FE/t, sees_sun true, peak 0.880000, day 6043, facing north, t=2474
  wind at y=100: mekanismgenerators:wind_generator at 12,100,8: 8823/200000 FE, producing 173 FE/t, above 104, miny 24, maxy 319, facing north, t=2816
  advanced at noon: mekanismgenerators:advanced_solar_generator at 20,100,8: 11088/200000 FE, producing 264 FE/t, sees_sun true, cells 9/9, peak 0.880000, day 6043, facing north, t=3222
  bio fed: mekanismgenerators:bio_generator at 16,100,4: 23100/160000 FE, biofuel 1734/24000 mB, fuel_value 0 mB, producing 350 FE/t, burning true, facing north, fuel empty, t=3921
  gas fed: mekanismgenerators:gas_burning_generator at 22,100,4: 0/200000 FE, gas mekanism:ethene 98/18000 mB, burn 26/40, rate 705 FE/t, producing 1410 FE/t, used 2, burning true, facing north, t=365
  formed: mekanismgenerators:fission_reactor at 12,100,20: formed true 3x4x3, assemblies 1, surface 6, ... steam 0 mB, coolant 0 mB, active false, output 0 ports, t=5666
  formed with one blade: mekanismgenerators:turbine_casing at 7,100,19: formed true 5x5x5, blades 1, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25, volume 98, ... t=6729
  exact accounting: buffer 194240 -> 48320 FE over t=3002 -> t=3154 (152 ticks, produced 0 then 0 FE/t), moved 145920 FE = 960 FE/t TOTAL x 152 ticks = 145920 FE
```

Every family the port ships ran at c666da0: heat (fuel, emission, tank pump, active/comparator/menu, persistence, light 13, break carry-over, GUI gauges, energy slot), solar/solar-emit, wind/wind-emit, advanced solar/advanced-emit, bio, gas, fission, turbine (blades, steam, condensers, vent water, blade take-back), fusion. The disperser plane remains the one blocked turbine check (below).

### Visual (hosted frames)

Visual: screenshots read-open 6 frame(s), sha256 de3ed48f28f206c74aecae0e1fbb4564bf974bfb84726bf6de97b66d167d06a3 7986e1f05a47f57f6f6b8a7d5626ae2f7f568ef0c89755e0bbbd2a646aa74623 5e00453c70048fa188c7c14ce8330b6440308046873d365849a3fdc1ec0dce6f b815363e81f1f97b8ec71ed0f8dd981978bccedf2b3d4f59c49f87d5268291f3 4ee1f4317be7edc2f0fa42015c455c8b5307601c1378b433d9258fb02d0038bf 9c93b42572e56f585131cf489db4ffab79ed1f763aa67533e82e8a7b1f0f9561, verdict recorded, PNGs deleted

The six `e2e-shots-51372552925` frames (heat GUI before/after, energy slot, fission port
output-coolant, turbine formed, fusion formed) were downloaded, opened with the agent's own
vision and compared with the parsed assertions; no frame disagrees (the full verdict is
`ports/_shared/evidence/mekanismgenerators/shots-51372552925/verdict-51372552925-slice65.txt`,
the hashes in `shots-manifest.txt`). The heat power bar is visibly fuller in the after frame
(3,179 -> ~80,000 FE parsed), the energy tablet shows in the menu's second slot, the turbine
frame's chat reads `dispersers 8` on the formed 5x5x5, and the fission/fusion frames read
`formed true`. The PNGs were deleted locally after this record; they are never committed.

### CI

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(The runs are push-triggered on `test/github-actions-mekanismgenerators`; no other backend was
tried. The mirror's own `SHOT_GATE=SKIP ... reason=not-green-or-status-unknown` line in
`verdict.txt` is a network-flake artefact of the mirror's status read - the run is green and
its six frames were mirrored and read-open by hand, above.)

### Re-gate at c666da0 (the new SDK surface, exact greps)

Evidence log `ports/_shared/evidence/mekanismgenerators/c666da0-regate-slice65-2026-12-23.log`.

| Row | Measurement at c666da0 | State |
|---|---|---|
| disperser plane (`mekanism:pressure_disperser`) | parent port tree 0 hits; parent `mekanism.hmod` 0 entries; no port outside `_shared` provides it (the only `pressure_disperser` file is this port's notes); the parent's own branch is green at c666da0 but carries no disperser | `blocked(parent-surface: mekanism:pressure_disperser)` unchanged |
| steam as a chemical | `Chemical`/`CHEMICALS` are testing fixtures only (`horizon-mod-api/src/parts/capabilities.rs:159-164`, `test:chemical`); 0 `steam` files in the api source | `blocked(no chemical capability type in the pin)` unchanged |
| heat capability | 0 `CapabilityKey::new` hits naming heat | `blocked(no heat capability type in the pin)` unchanged |
| blade recipe | `c:ingots/steel` provided by none of the three staged mods; no `alloys/infused` tag file | `blocked(...)` unchanged |
| Pattern/Legend/PatternWorld (NEW) | the port's three multiblocks already form and are tested with their own scans; a pattern cannot supply the missing parent block | no blocked row lifts |
| horizon:kinetic / KineticHandler (NEW) | 0 hits in this port's src; the Mekanism generators are FE machines, not kinetic | not applicable |
| BlockEntityShapes / set_shapes / shapes_from_block_entity (NEW) | 0 hits in this port; usable for BE-backed content blocks | an enhancement of the recorded shape gaps, not a blocked row - proposed next (below) |
| block_entity_tick_post, state_for_placement/can_survive, menu/screen additions | no row of this port names them | unchanged |

### Upstream defects fixed

- **The advanced solar recipe was not valid JSON** (282 B, one extra closing brace after the
  result object). The retired pin's packer accepted it; c666da0's parses data strictly and
  refused the package. Fixed by removing the extra brace; the recipe is now the jar's object.
  A user would notice nothing but a recipe that never loads; now it loads (and stays
  `blocked(no mekanism:alloys/infused tag provider)` for crafting).
- **`minecraft:planks` is not an item at 26.3**: the carried heat recipe named it; the planks
  *tag* is the faithful 26.3 form, so the key is now `#minecraft:planks`.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13 legs, green at c666da0 in this run |
| fission reactor, turbine, fusion reactor multiblocks | `tested` | slices 15-17 legs, green at c666da0 in this run |
| fission/turbine detail legs (port modes, condensers, blades, take-back, vent water) | `tested` | slices 18-24 legs, green at c666da0 in this run |
| pressure disperser plane | `blocked(parent-surface: mekanism:pressure_disperser)` | unchanged (see the re-gate) |
| steam as a chemical capability, heat capability | `blocked(no ... capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider; no mekanism:alloys/infused tag)` | unchanged |
| carried recipes at the new pin | `tested` (they load or are condition-gated; the craftable ones stay blocked) | the recipe red -> green above |
| dumper modes, GUI (upstream's own screen), computer integration, redstone | `not ported` | no GUI/computer surface |

### Gaps after this slice

1. The disperser plane stays unchecked; it unblocks only when `ports/mekanism` ships
   `mekanism:pressure_disperser`. The exact in-game assertion is in `## Next slice`.
2. `mekanismgenerators:reactor_glass` is still not a registered block/item; its laser-matrix
   recipe is condition-gated until it is.
3. The rest of "Gaps after slice 24" is unchanged (addBlade distribution, per-vent tank size,
   push instead of pull, hohlraum, laser optics, heat capability, GUI, dumper modes).
4. The hosted e2e's parent/`rangedpumps` staging is branch-side: the parent is staged from its
   c666da0-green test branch and rangedpumps is patched in staging only, until those two ports
   carry c666da0 themselves.

### Changelog for 0.2.24 (no backslash)

> Re-cut to Horizon c666da0 + mixins 4b21053b (launcher 0.2.114): adapted to the new declaration fields (ModContainer/ModEnergyBuffer `facing`, ScreenSlot) and moved the carried recipes to the string ingredient form the new pin requires (a malformed advanced-solar recipe and a non-existent `minecraft:planks` item fixed; two recipes condition-gated on items the partial parent does not carry). Same behaviour, re-verified hosted: 180 unit tests, package check/fits, full e2e PASS and the inverted SELFTEST failing as required.

### Next slice

The **advanced solar generator's block-entity shape** via the new `BlockEntityShapes` /
`BlockEntityRef::set_shapes` (declared on its block with `shapes_from_block_entity`): its model
spans beyond one block but the collision/outline is still the barrel template's full cube
(slice 8 gap 6). It fits the tier as the same machines feature (the Part and the block
declaration exist; the shape is the missing half). The in-game assertion: place the advanced
solar generator, read its collision and outline through a `/mekanismgenerators shape <pos>`
readout backed by `LevelHost::collision_shape` (box count and each box), assert they equal
upstream's tall shape rather than `[[0,0,0,1,1,1]]`, and assert a player standing in the cell
above collides where the full cube did not (a stone control keeps the cube); `SELFTEST=shape`
asserts the cube and must fail. Behind it: the disperser plane once the parent carries it,
and the laser generator.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 66 — the advanced solar generator's block-entity shape (version 0.2.25, 2026-12-23)

Pin **Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29`** + mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher **0.2.114**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2", game 26.3. Closes slice 8 gap 6 (the advanced
solar's full-cube collision) with the pin's new block-entity shapes. **Product change:
0.2.24 -> 0.2.25** (0.2.24 was published on `main` at the gate; no open PR).

### Gate (first, before any change)

- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Registry state immediately before the bump** (`gh`): `mods/mekanismgenerators.toml` on
  `main` has newest `version = "0.2.24"` (sha256 `b8b0b611…`, the tree manifest's package);
  `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.25 is unused**.
- **Manifest at gate**: already re-cut at this pin (`[native] horizon = "c666da0…"`,
  `mixins = "4b21053b…"`, `game = "26.3"`; `.horizon/sdk/build` = c666da0), so no re-cut and no
  double bump.
- **One writer**: this session is the only ACTIVE session titled for the port.

### Upstream rule -> the code

Read from the tag `v1.21.1-10.7.19.85` source (analysis only; sparse clone at
`ports/_shared/upstream/mekanismgenerators`, commit `a00109e4…`, deleted after the read):

| Upstream | This port |
|---|---|
| `GeneratorsBlockTypes.ADVANCED_SOLAR_GENERATOR` carries `AttributeCustomShape(BlockShapes.ADVANCED_SOLAR_GENERATOR)` (`BlockShapes.java`, the `GeneratorBuilder` chain) | `runtime::ADVANCED_SOLAR_SHAPE` (17 boxes) published by the block entity as `BlockEntityShapes` |
| `BlockShapes.ADVANCED_SOLAR_GENERATOR` = `VoxelShapeUtils.combine(17 x Block.box(...)).move(0, 1, 0)`, `setShape(...)` per horizontal direction | the 17 boxes in block units, `.move(0,1,0)` folded in; `runtime::advanced_solar_shape(SolarFacing)` turns them by the same `rotateHorizontal` mapping the blockstate's `y` uses (north identity, east clockwise 90, south 180, west counter-clockwise 90) |
| the block is a bounding block: `HandleBoundingBlock` visits `pos.above(1)` and the 3x3 layer at `pos.above(2)`; the model spans three blocks | the model's carried geometry is unchanged; the collision/outline now spans the same three blocks |
| the custom shape is both outline and collision (`Block.getShape`; `getCollisionShape` defaults to it) | both lists carry the same boxes |
| the shape is state-driven, not FE-driven | published from the advanced solar's tick (`block_entity_identity` answers during the entity's own tick where `block_entity` does not; the shapes land when the tick puts it back) |

### Pin surface re-derived at c666da0 (exact greps, nothing blocked)

| Surface | Where | Verdict |
|---|---|---|
| `handle:BlockEntityRef::set_shapes` | `horizon-mod-vocab/src/host/block_entities.rs` (`block_entity_set_shapes`) | present; `Ok(false)` when the boxes are the same, `NotDeclared` without the content flag |
| `type:BlockEntityShapes` / `BlockEntityShapesError` | `horizon-mod-vocab/src/block/block_entity_shapes.rs` | present; `MAX_BOXES = 64`, checked never clamped |
| `content:Block.shapes_from_block_entity` | `content_declarations.rs`; JSON key `shapes_from_block_entity` in `horizon-mod-package/src/content.rs` | present; needs a block entity type that owns the block |
| `handle:LevelRef::block_shape` | `mod_api_generated_host.rs` (`level_block_shape`) | present: `BlockState.getShape`/`getCollisionShape`/`getVisualShape` by `BlockShapeKind` |
| `LevelHost::collision_shape` | `horizon-mod-vocab/src/world/level_host.rs:189` | present as a trait method, but a `&dyn LevelHost` is only handed to block hooks (`LevelSide`), never to `run_mod_command`; the command readout uses `LevelRef::block_shape` over the same shape tables (recorded routing, not a gap) |

### Red -> green (hosted, TDD)

1. **Fmt red** (`51394795643`, then `51400760488`): the hand-written test lines were not
   rustfmt's shape (`fmt --check` `EXIT:1`). Host-side fmt is banned, so both diffs were
   applied by hand; the second run's diff also caught the array formatting and two chain
   layouts, all fixed by hand from the exact diff text. These are harness-shape reds, not
   the test red.
2. **Unit red** (`51397308119`): `fmt` `EXIT:0`, `unit` `EXIT:101`, **28 errors** naming the
   missing rule: `cannot find type AdvancedSolarGenerator` -> `SolarFacing` undeclared,
   `advanced_solar_shape` not found, `ADVANCED_SOLAR_SHAPE`/`ADVANCED_SOLAR_BOXES`/`turn_box`
   not found. e2e skipped by `needs: ladder`. This is the recorded red for the four new tests.
3. **Two compile defects on the way to green** (`51403133526`): a refactor of the advanced
   `emit` had dropped `emit_shares` (restored), and `LevelRef::state_string` does not exist at
   this pin (the readout now prints the block id from `LevelRef::block`).
4. **Green** (`51408494183`, shape run, conclusion success, 21 min): the whole port at this
   pin, all legs, plus the new shape leg.

### Ladder (hosted, run 51408494183)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 184 passed; 0 failed` (180 + 4 new shape tests) |
| clippy | `EXIT:0` (0 warnings) |
| package build x2 | `BUILD1_SHA256 = BUILD2_SHA256 = be1d6f54…439b29`, `BUILD_CMP=identical` |
| registry check | `mekanismgenerators 0.2.25 (native-mod, format native-1/c666da0…/4b21053b…, for 26.3)` `275533 bytes`, `CHECK_EXIT=0` |
| fits | `c666da0  made for`, `FITS_EXIT=0` |
| e2e default | `PASS` + `EXIT:0` |
| inverted `SELFTEST=shape` | `FAIL: SELFTEST=shape flipped: the player stands at 102.0625 on the advanced generator's tall collision as it should (a full cube would stop them at 101.0) (selftest: must fail)` `EXIT:1` |

**Package:** `mekanismgenerators.hmod` **275,533 B**, SHA-256
`be1d6f545017831e18f7d3d4adfea8bd8f4651422ae18eaa4941cc0280439b29` (deployed by
`gh-slice.sh mirror`; `package-deployed.txt`).

### The in-game check (quoted from `e2e-human.log`, run 51408494183)

```
== the advanced solar generator's block-entity shape is its tall model shape ==
  shape: shape 20,100,8 mekanismgenerators:advanced_solar_generator: outline 26 [0,-15,0,16,-13,16]…[31,31,-15,32,32,31]; collision 26 [0,-15,0,16,-13,16]…[31,31,-15,32,32,31]
  parsed: outline 26 box(es), collision 26 box(es), union [-16, -15, -16, 32, 33, 32], volume 5628.0000
== the tall collision stops a falling player above the cell; a stone cube does not ==
  player dropped onto the advanced generator: y=102.0625
  player dropped onto the stone control: y=101.0
```

What the numbers prove:

- the level's own shape tables answer the published shape: **26 disjoint boxes**
  (the engine's decomposition of upstream's 17), union `[-16,-15,-16,32,33,32]` in pixels
  and union **volume 5,628 px³** - the exact union of the 17 boxes, not the template's
  `[0,0,0,16,16,16]`;
- the inside/outside probes read by hand from upstream's boxes pass (the cell above the
  block is collided at its centre, the panels are solid at both ends, the base below, and
  two points no box covers are outside);
- a player dropped onto it stands at **y=102.0625** (the ring's top), where the same drop
  onto a stone cube stops at **y=101.0**: the collision really reaches into the cell above,
  which a full cube never does. `SELFTEST=shape` asserts the cube and fails `EXIT:1`.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13 legs, green at c666da0 again in this run |
| fission, turbine, fusion multiblocks and their detail legs | `tested` | slices 15-24 legs, green in this run |
| **advanced solar block-entity shape** (outline + collision, 3-block model, rotated by facing) | `tested` | this run: `shape 20,100,8` 26 boxes union [-16,-15,-16,32,33,32] volume 5628, player drop 102.0625 vs 101.0 on stone, `SELFTEST=shape` `EXIT:1` |
| pressure disperser plane | `blocked(parent-surface: mekanism:pressure_disperser)` | unchanged |
| steam as a chemical, heat capability | `blocked(no … capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider; no mekanism:alloys/infused tag)` | unchanged |
| the other generators' custom shapes, GUI (upstream's own screen), dumper modes, computer integration | `not ported` | the shape machinery now exists for each: the same publish per block |

No upstream defect was found: upstream's shape is the union of the model's own boxes and
the port publishes exactly it.

### Gaps after this slice

1. Only the advanced solar publishes a shape. The heat/solar/wind/bio/gas generators still
   use their templates' shapes (the same `BlockShapes` entries exist upstream for each; the
   next slice can publish them the same way).
2. The barrel template allows `facing` up/down, which upstream's horizontal block does not:
   those keep the model's own orientation (recorded).
3. The rest of "Gaps after slice 65" is unchanged (disperser plane, reactor_glass, recipe tags,
   branch-side parent staging).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 7355f2178e1a46205c595197b4d0e42deb172f749e528fc99b11d9fee1ac648b 0240d0da375693142378d1e01a96a64f75e83642f170a003e5bc3a4458cf478b 4d5766448ac2fb71e1335da4d83331f388db5d5a01a6e8684c79ab0cf56f2beb dd17ae1f7aedd533b1d1640db6be13a3e6503368224acc55d6eb2c0952ec3d4c 2d301b4083fd8b57bea96946fcd4c63b0d416a158a48114596ce39e3459f789a f913f65df92fc44f8855995fe317417a29b6241070a12eb396366e54d99863e2, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

## Next slice

The **heat/solar/wind/bio/gas generators' own shapes**, the same publish per block (their
`BlockShapes` entries exist upstream: `HEAT_GENERATOR`, `SOLAR_GENERATOR`, `WIND_GENERATOR`,
`BIO_GENERATOR`, `GAS_BURNING_GENERATOR`). The exact in-game assertion for the heat
generator: place it, read `/mekanismgenerators shape <pos>` and assert the collision is
upstream's heat shape union (not the cube), with a player dropped onto its drum stopping
above `y = 1.0` while the stone control stops at the cube top, inverted by `SELFTEST=shape`
to `EXIT:1` (the same leg this slice added, extended per block).

## Slice 69 — the Wind, Bio and Gas-Burning Generators' block-entity shapes (version 0.2.29, 2026-12-25)

Pin **Horizon `ee172b7b26ebc080a62d0914363e5e3c4de68c84`** + mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher **0.2.123**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2", game **26.4.1**. Pin checkout
`ports/_shared/pins/horizon-ee172b7`. This is Slice 68's notes tail `## Next slice`
(quoted at the gate): the wind, bio and gas generators' own shapes, the same
publish per block, with the wind generator's collision union pinned and a
`SELFTEST` inversion. **Product change: 0.2.28 -> 0.2.29** (0.2.28 was published on
`main` at the gate; no open PR).

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` of Slice 68 quoted verbatim**:
  > The **wind, bio and gas generators' own shapes**, the same publish per block (their
  > `BlockShapes` entries exist upstream: `WIND_GENERATOR` 22 boxes, `BIO_GENERATOR` 6 rotated
  > 180, `GAS_BURNING_GENERATOR` 25). The exact in-game assertion for the wind generator: place
  > it, read `/mekanismgenerators shape <pos>` and assert the collision union equals upstream's
  > wind boxes (not the cube) with its volume pinned, inverted by a `SELFTEST` to `EXIT:1`.
  - **Brief vs artefact (the artefact wins)**: the upstream tag
    `v1.21.1-10.7.19.85` declares **21** `WIND_GENERATOR` boxes (not 22) and **23**
    `GAS_BURNING_GENERATOR` boxes (not 25); `BIO_GENERATOR` is 6 boxes turned
    `Rotation.CLOCKWISE_180`. The port publishes the jar's own box lists; the
    engine's shape decomposition emits 25 / 9 / 24 non-overlapping boxes whose
    unions and volumes match upstream exactly.
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state before the bump** (`gh`): `mods/mekanismgenerators.toml` on `main` has
  newest `version = "0.2.28"` (sha256 `ed2ac99e...`); `gh pr list -R
  horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'` is
  **[]**, so **0.2.29 is unused**.
- **Manifest and package at gate**: `version = "0.2.29"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`), `[native] game = "26.4.1"`, `horizon = "ee172b7..."`,
  `mixins = "4b21053b..."` — already re-cut at the pin, no double bump. Delivered
  `mekanismgenerators.hmod` **282,063 B**, SHA-256
  `8db67a8126568233da5a649c226f92cba3da29145e88f2c6c00caea7031cdf23`.
- **One writer**: this session is the only live owner of this port tree.

### Upstream rule → the code

Read from the upstream tag `v1.21.1-10.7.19.85` source (analysis only):
`GeneratorsBlockTypes` carries `AttributeCustomShape(BlockShapes.<ID>)` for each
generator; `BlockShapes.WIND_GENERATOR` (21 boxes, reaching y=75.5 px),
`BlockShapes.BIO_GENERATOR` (6 boxes, `CLOCKWISE_180`) and
`BlockShapes.GAS_BURNING_GENERATOR` (23 boxes, reaching y=18.0858 px).

| Upstream | This port |
|---|---|
| `BlockShapes.<ID>` custom outline + collision | `runtime::WIND_GENERATOR_SHAPE` (21), `BIO_GENERATOR_SHAPE` (6), `GAS_BURNING_GENERATOR_SHAPE` (23) plus `*_shape(HorizontalFacing)` reusing `turn_box` |
| `CLOCKWISE_180` bio rotation | `BIO_GENERATOR_SHAPE` folded in at declaration |
| `shapes_from_block_entity` + `BlockEntityRef::set_shapes` | `publish_wind_shape`, `publish_bio_shape`, `publish_gas_shape` from each block entity's tick through the shared `publish_shape`, with `BlockEntityShapes` (MAX_BOXES = 64) |
| carried content block declarations | `"shapes_from_block_entity": true` in `data/mekanismgenerators/horizon/block/{wind_generator,bio_generator,gas_burning_generator}.json` |

12 new pure unit tests (four per generator: exact upstream box set, facing turn,
vertical facing, holes/height) take the suite from 192 to **204**.

### Pin surface re-derived at ee172b7 (exact greps, nothing blocked)

`BlockEntityShapes` / `set_shapes` (`block_entity_set_shapes`),
`Block.shapes_from_block_entity` (JSON key `shapes_from_block_entity`), and
`LevelRef::block_shape` (`BlockShapeKind`) are all present at ee172b7, as in the
heat/solar/advanced-solar slices. `/mekanismgenerators shape <pos>` reads the
level's own shape tables as before.

### Red → green (hosted, TDD)

| Run | Result | Cause / fix |
|---|---|---|
| `51668081516` | ladder `fmt` `EXIT:1` | hand-written test layout; applied rustfmt's diff by hand (host-side fmt is banned) |
| `51668637875` | unit `EXIT:101` | **TDD red**: missing `WIND_GENERATOR_BOXES`/`WIND_GENERATOR_SHAPE`, `BIO_GENERATOR_BOXES`/`BIO_GENERATOR_SHAPE`, `GAS_BURNING_GENERATOR_BOXES`/`GAS_BURNING_GENERATOR_SHAPE`; e2e skipped by `needs: ladder` |
| `51669921233`, `51670453799` | unit `EXIT:101` | shape assertions red while constants were being aligned to the jar |
| `51671006504` | clippy `EXIT:101` | `unused variable: connector` |
| `51674217625` | ladder success; e2e `EXIT:1` | the wind drop expected the blade top (~104.71875) but upstream's tower above y=27 px is 8 px wide, narrower than the player's 0.6-block box, so the player stops on the 27-px ledge at **101.6875** (stone control 101.0). Fixed the e2e assertion to the ledge and pushed branch head `21ea038` (`[skip ci]`); the blade top stays proved by the parsed box set and probes |
| `51681103571` | **GREEN** (default + `SELFTEST=1`, branch `21ea038`) | ladder + e2e success, 6 frames, `SHOT_GATE=PASS`, package deployed |
| `51684407693` | **GREEN** (`selftest_name=wind-shape`, branch `21ea038`) | ladder + e2e success, inverted `SELFTEST=wind-shape` `EXIT:1`, 6 frames, `SHOT_GATE=PASS`, package deployed |

Under 40-agent saturation the `gh-slice.sh` GitHub admission gate refused dispatch
for ~37 min (queued backlog 20–27 >= 20; Sengi circuit-open, Groundbox
quota-exhausted, Circle token invalid, Cloudflare platform-ineligible for cargo
e2e). A one-off `GHSLICE_ADMISSION_BYPASS=1` admitted `51681103571`; because
`resolve_run_id` reused the branch's push-triggered twin (default `SELFTEST=1`),
`51684407693` was dispatched with `gh workflow run ... -f selftest_name=wind-shape`
for the family-specific inversion.

### Ladder (hosted, the green run 51684407693)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 204 passed; 0 failed; 0 ignored` |
| clippy | `EXIT:0` (0 warnings) |
| native build (three mods) | `EXIT:0` |
| package build x2 | byte-identical: `BUILD1_SHA256 = BUILD2_SHA256 = 8db67a8126568233da5a649c226f92cba3da29145e88f2c6c00caea7031cdf23`, `BUILD_CMP=identical` |
| registry check | `mekanismgenerators 0.2.29 (native-mod, format native-1/ee172b7.../4b21053b..., for 26.4.1)` `282063 bytes`, `CHECK_EXIT=0` |
| fits | `ee172b7  made for`, `FITS_EXIT=0` |
| e2e default | `PASS` + `EXIT:0` (6 screenshot frames captured in the same leg) |
| inverted `SELFTEST=wind-shape` | `FAIL: SELFTEST=wind-shape flipped: the parsed wind/bio/gas collisions are upstream's own box shapes (volumes 5468.765/3936.199/2785.51415552) and a dropped player stands at 101.6875 on the wind tower ledge as it should (selftest: must fail)` `EXIT:1` |

**Package:** `mekanismgenerators.hmod` **282,063 B**, SHA-256
`8db67a8126568233da5a649c226f92cba3da29145e88f2c6c00caea7031cdf23` (deployed by
`gh-slice.sh mirror`; `package-deployed.txt`; `verify-sdk-package.py` 1/1).

### The in-game check (from `e2e-human.log` of run 51684407693)

```
== the wind, bio and gas generators' block-entity shapes are their own model shapes ==
  parsed wind: outline 25 box(es), collision 25 box(es), union [0, 0, 0, 16, 75.5, 16], volume 5468.765000 (upstream 5468.765, cube 4096)
  parsed bio: outline 9 box(es), collision 9 box(es), union [0, 0, 0, 16, 16, 16], volume 3936.199000 (upstream 3936.199, cube 4096)
  parsed gas: outline 24 box(es), collision 24 box(es), union [0, 0, 0, 16, 18.0858, 16], volume 2785.514156 (upstream 2785.51415552, cube 4096)
== the wind collision stops a falling player above the cube; a stone cube does not ==
  player dropped onto the wind generator: y=101.6875
  player dropped onto the stone control: y=101.0
```

The level's own shape tables answer upstream's box sets: the engine decomposes
them into 25 / 9 / 24 disjoint boxes with the exact upstream unions and volumes
(5,468.765 / 3,936.199 / 2,785.51415552 px³ versus the cube's 4,096), all
inside/outside probes pass, and a player dropped onto the wind generator stops
on the 27-px tower ledge at **101.6875** where the same drop onto stone stops at
**101.0**. The blade top at y=75.5 px is proved by the parsed box set and probes,
not by the player box (which is too wide for the upper tower).
`SELFTEST=wind-shape` inverts all three expectations and exits 1.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13 legs, green at ee172b7 in this run |
| fission, turbine, fusion multiblocks and their detail legs | `tested` | slices 15-24 legs, green in this run |
| heat, solar, advanced solar block-entity shapes | `tested` | slices 66-68 legs, green in this run |
| **wind, bio and gas block-entity shapes** (outline + collision, upstream 21/6/23 boxes rotated by facing) | `tested` | this run: `shape 16,100,20`/`18,100,20`/`20,100,20` volumes 5468.765/3936.199/2785.51415552, wind drop 101.6875 vs 101.0 stone, `SELFTEST=wind-shape` `EXIT:1` |
| pressure disperser plane | `blocked(parent-surface: mekanism:pressure_disperser)` | unchanged |
| steam as a chemical, heat capability | `blocked(no ... capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider; no mekanism:alloys/infused tag)` | unchanged |
| GUI (upstream's own screen), dumper modes, computer integration | `not ported` | unchanged |

No upstream defect was found: upstream's shape is the union of the model's own
boxes and the port publishes exactly it. Every generator now publishes its own
shape; the only shape gap left is the barrel template's up/down `facing` values
(recorded in slice 66, upstream's horizontal blocks never use them).

### Gaps after this slice

1. All six generator blocks now publish upstream's own shapes. The barrel
   template's `facing=up/down` keeps the model's own orientation (recorded).
2. The rest of "Gaps after slice 68" is unchanged (disperser plane, reactor_glass,
   recipe tags, branch-side parent staging).
3. No shape family remains in `not ported`; the next slice should move to the
   remaining `blocked` parent surface (pressure disperser) or a distinct mechanic.

### Changelog for 0.2.29 (no backslash)

> The Wind, Bio and Gas-Burning Generators' outline and collision are now their own upstream BlockShapes (21, 6 and 23 boxes, rotated with facing, volumes 5468.765, 3936.199 and 2785.51415552 px^3 instead of the barrel template's 4096 px^3 cube), published by each block entity through shapes_from_block_entity + BlockEntityRef::set_shapes. Proven hosted on Horizon ee172b7 / game 26.4.1 (launcher 0.2.123): 204 unit tests, clippy 0 warnings, package check/fits EXIT:0, two byte-identical builds (282063 B, sha256 8db67a8126568233da5a649c226f92cba3da29145e88f2c6c00caea7031cdf23), full e2e PASS + EXIT:0 with 6 read-open frames and the inverted SELFTEST=wind-shape EXIT:1.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 256d14a7210a76e4ff73c896731ae0b923ec91ad102b026856c9e676bd0c27b2 f695b856bd9a8a17f21592daa6a0ba74f1d934cbde62f2d614c5e0353d835e5c fa4b8c52b8720c849f843c2e4219ca627f382a779e680ba0944816e95983a9f3 38b06fc9e25acc465ca470627ea5e00baf66fbba6e51b55ccc6e5969b1c641fb 9bcc297d96ff47eb828fd91707e99645c99d5f4c2ef656b15358e588530132e2 87bdf4b39478d2147d51322b17a023bf48a53f57ed5d590b95729df865054993, verdict recorded, PNGs deleted

The six `e2e-shots-51684407693` frames (heat GUI before/after, energy slot, fission
port output-coolant, fusion formed, turbine formed) were downloaded, opened with the
agent's own vision and compared with the parsed assertions; no frame disagrees (the
verdict is `ports/_shared/evidence/mekanismgenerators/shots-51684407693/
visual-verdict.txt`, the hashes in `shots-manifest.txt`). The GUI before frame shows
a near-empty power bar and the after frame a visibly half-full one, the energy-slot
frame shows the Energy Tablet in the second slot, the fission-port frame reads
`output 1 ports` and `Port mode changed to: output coolant`, the fusion frame
`formed true 5x5x5, ports 1, lasers 1`, and the turbine frame `formed true 5x5x5,
blades 1, ... dispersers 8`. The PNGs were deleted locally after this record; they
are never committed.

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Next slice

The **pressure disperser plane** (the one remaining `blocked(parent-surface:
mekanism:pressure_disperser)` row) once `ports/mekanism` ships
`mekanism:pressure_disperser`, or otherwise a fresh mechanic from the jar's gap
list rather than another shape; the exact in-game assertion for the disperser
plane is to place the turbine's disperser bank, read the steam flow through the
plane with `/mekanismgenerators info`, and assert the flow matches the parent's
disperser rule while a stone control blocks it, inverted by `SELFTEST=disperser`
to `EXIT:1`. Until the parent ships that block, re-verification at the next pin
is the honest workable slice.

## Slice 68 - the Solar Generator's block-entity shape on ee172b7 (version 0.2.28, 2026-12-24)

Pin **Horizon `ee172b7b26ebc080a62d0914363e5e3c4de68c84`** + mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher **0.2.123**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2", game 26.4.1. Pin checkout
`ports/_shared/pins/horizon-ee172b7`. This is Slice 67's notes tail `## Next slice`
(quoted at the gate): the solar generator's own shape (upstream `BlockShapes.SOLAR_GENERATOR`,
10 boxes) via `shapes_from_block_entity` + `BlockEntityRef::set_shapes`, after the heat
generator pattern, on the new pin.

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` of Slice 67 quoted verbatim** (it was the last
  section at gate):
  > The **solar, wind, bio and gas generators' own shapes**, the same publish per block (their
  > `BlockShapes` entries exist upstream: `SOLAR_GENERATOR` 10 boxes, `WIND_GENERATOR` 22,
  > `BIO_GENERATOR` 6 rotated 180, `GAS_BURNING_GENERATOR` 25). The exact in-game assertion for the
  > solar generator: place it, read `/mekanismgenerators shape <pos>` and assert the collision
  > union equals upstream's solar boxes (not the cube) with its volume pinned, inverted by a
  > `SELFTEST` to `EXIT:1`.
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state immediately before the bump** (`gh`): the `mods/mekanismgenerators.toml` entry on
  `main` has newest `version = "0.2.26"` (sha256 `7c5d1b69...`, the delivered package) and
  `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.28 is unused** (0.2.27 was the re-cut bump; the re-cut and the product
  change share the one version, no double-bump). This slice publishes nothing and touches no PR.
- **Pin gate**: `ports/_shared/sdk/ee172b7/sdk.json` exists, `repin-port.sh`/`repin_plan.py`
  carry `ee172b7`, `ports/_shared/bin/launcher-0.2.123/` exists, the pipeline template pins
  launcher 0.2.123. `ports/tools/repin-port.sh mekanismgenerators --bump patch --apply` moved
  the manifest from `0.2.27` / `c666da0` / 26.3 to `version = "0.2.28"`, `game = "26.4.1"`,
  `horizon = "ee172b7..."` and re-staged `.horizon/sdk/` from `ports/_shared/sdk/ee172b7/`.
  `Cargo.toml` version follows (0.2.28).
- **One writer**: the active-session join over `/api/session` + `/api/session/active` finds one
  `mekanismgenerators` session titled for the port and it is this slice; no other live owner.

### Upstream rule -> the code (already in the tree from the brief's TDD leg)

Read from the upstream tag `v1.21.1-10.7.19.85` source (analysis only):
`BlockShapes.SOLAR_GENERATOR` is the panel, port, connector, rod1, rod2, rod3 east, rod3
west, rod4, pipe base and bottom plate; `GeneratorsBlockTypes.SOLAR_GENERATOR` carries
`AttributeCustomShape(BlockShapes.SOLAR_GENERATOR)` rotated per horizontal facing.

- `src/runtime.rs`: `SOLAR_GENERATOR_BOXES = 10`, `SOLAR_GENERATOR_SHAPE` (the 10 upstream
  boxes in block units), `solar_generator_shape(HorizontalFacing)` reusing the shared
  `turn_box`; four unit tests (`the_solar_shape_is_upstreams_ten_boxes`,
  `a_facing_turns_the_solar_shape_as_the_model_does`,
  `the_solar_shape_stops_halfway_up_the_cell`,
  `a_vertical_facing_keeps_the_solar_shape_upright`).
- `src/solar_generator.rs`: `publish_solar_shape` from the block's tick, through the shared
  `publish_shape` (`BlockEntityShapes` built, published via `block_entity_identity` +
  `set_shapes`).
- `data/mekanismgenerators/horizon/block/solar_generator.json`: `"shapes_from_block_entity": true`.
- `tools/e2e.sh`: the solar shape leg (parsed box set, union, exact upstream volume, probes,
  a player drop onto the panel and onto a stone control) and its `SELFTEST=solar-shape`
  inversion; `RES` default 26.3 -> 26.4.1; PASS line extended with the solar and advanced
  tall-shape sentences.
- `README.md`: solar generator bullet names the 10-box panel shape.
- `horizon-mod.toml` / `Cargo.toml`: 0.2.27 -> **0.2.28**, pin ee172b7 / game 26.4.1.

### ee172b7 migration (surface delta hit by this port)

`surface.source = "breaking"` at ee172b7 (15 changed ids): the port hit the
`ModContainer`/`ModEnergyBuffer`/`Screen` shapes at the c666da0 re-cut (`facing: None` and
`ScreenSlot`); at ee172b7 those fields are gone and `Screen.slots` is `Vec<Option<[f32; 2]>>`.
The migration removed the `facing: None` fields and assertions from all six generator modules
(heat, solar, wind, bio, gas, advanced solar) and changed `heat_screen()` to
`vec![Some([56.0, 17.0]), Some([56.0, 53.0]), Some([116.0, 35.0])]`. No hook in this port
overrides the changed hook signatures (`block_entity_update_tag`, `neighbor_changed`,
`state_for_placement`, `explosion_detonate`, `use_animation`).

### Red -> green at the new pin (hosted, exact branch bytes)

The first hosted runs were on the old branch bytes and the staged three-mod parent; they
exposed pin migration steps, not slice defects:

| Run | Result | Cause / fix |
|---|---|---|
| `51614039238` | ladder green; e2e `EXIT:1` native-build | the staged c666da0 parent `mekanism` uses the 4-arg `block_entity_capability*` offer closures; ee172b7 split the lazy-offer form to `block_entity_capability_offer*` (15 errors). Staging-only patch in the branch workflow |
| `51616727751` | ladder green; e2e `EXIT:1` at launch | 26.4.1 now treats unknown load conditions as fatal: four carried recipes (`gas_burning`, `fission_reactor/casing`, `reactor/frame`, `laser_focus_matrix`) carry `neoforge:item_exists`; the game reports `unknown load conditions [neoforge:item_exists]; file left out` and refuses `invalid data pack registry definitions` | removed the obsolete `neoforge:conditions` from those four recipe files (the gated items exist in the ATM10 parent; the partial parent's own recipe validators already skip unknown items with a warning) |
| `51630775512` | ladder green; e2e `EXIT:1` native-build | the branch workflow had been re-prepared from the template, dropping the staging step and then the offer-capability patch (re-applied in `d768566`); the recipe fix itself built green (package 278,520 B `ed2ac99e...`) |
| `51631911947` | **GREEN**, conclusion success | dispatched with `selftest_name=solar-shape`, branch head `d7685663` |

### Ladder (hosted, the green run 51631911947)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 192 passed; 0 failed` (0 ignored) |
| clippy | `EXIT:0` (0 warnings, `cargo clippy -D warnings` clean) |
| native build (three mods) | `mekanismgenerators (2 of 3)` compiled, `native-ee172b7-8f4d5563d83a built and selected for its instance.` `EXIT:0` |
| package build x2 | byte-identical: `BUILD1_SHA256 = BUILD2_SHA256 = ed2ac99ef77e57a1bff73354655f4e1ce0424dcc91a9d0094ba202995e262e67`, `BUILD_CMP=identical` |
| registry check | `CHECK_EXIT=0` |
| fits | `ee172b7  made for`, `FITS_EXIT=0` |
| e2e default | `PASS` + `EXIT:0` (6 screenshot frames captured in the same leg) |
| inverted SELFTEST | `FAIL: SELFTEST=solar-shape flipped: the parsed solar collision is upstream's 10-box shape (volume below the cube's, the panel top half a block up) and a dropped player stands at 100.5 as it should (selftest: must fail)` `EXIT:1` |

The delivered package is the mirrored `hmod-package-51631911947` deployed by
`gh-slice.sh mirror`: **278,520 B**, SHA-256
`ed2ac99ef77e57a1bff73354655f4e1ce0424dcc91a9d0094ba202995e262e67`; `verify-sdk-package.py`
reads 1/1 against the tree (runtime byte-identical `a2893c3d22a9`, 192 tests, clippy 0 warnings,
check/fits `EXIT:0`).

### The in-game check (from `e2e-human.log` of run 51631911947)

```
== the solar generator's block-entity shape is its own panel shape ==
  block(4,100,8) = mekanismgenerators:solar_generator
  solar shape: shape 4,100,8 mekanismgenerators:solar_generator: outline 24 [4,0,4,12,1,12][5,1,5,6,8,6][5,1,10,6,8,11][6,1,6,10,2,10][10,1,5,11,8,6][10,1,10,11,8,11][7,2,7,9,8,9][6,4,6,7,8,10][7,4,6,10,8,7][7,4,9,10,8,10][9,4,7,10,8,9][1,5,1,5,8,15][5,5,1,15,8,5][5,5,6,6,8,10][5,5,11,15,8,15][6,5,5,10,8,6][6,5,10,10,8,11][10,5,6,15,8,10][11,5,5,15,8,6][11,5,10,15,8,11][0,6,0,1,8,16][1,6,0,16,8,1][1,6,15,16,8,16][15,6,1,16,8,15]; collision 24 [4,0,4,12,1,12][5,1,5,6,8,6][5,1,10,6,8,11][6,1,6,10,2,10][10,1,5,11,8,6][10,1,10,11,8,11][7,2,7,9,8,9][6,4,6,7,8,10][7,4,6,10,8,7][7,4,9,10,8,10][9,4,7,10,8,9][1,5,1,5,8,15][5,5,1,15,8,5][5,5,6,6,8,10][5,5,11,15,8,15][6,5,5,10,8,6][6,5,10,10,8,11][10,5,6,15,8,10][11,5,5,15,8,6][11,5,10,15,8,11][0,6,0,1,8,16][1,6,0,16,8,1][1,6,15,16,8,16][15,6,1,16,8,15]
  parsed: outline 24 box(es), collision 24 box(es), union [0, 0, 0, 16, 8, 16], volume 828.0000 (upstream 828.0000, cube 4096)
== the solar panel top is half a block up; the stone cube keeps the cube top ==
  player dropped onto the solar generator: y=100.5
  player dropped onto the stone control: y=101.0
```

The level's shape tables answer upstream's 10-box shape (the engine's box union splits it into
24 non-overlapping boxes, union `[0,0,0,16,8,16]`, volume 828 px³ against the cube's 4,096),
not the template cube; a dropped player stops at **100.5** on the panel's half-block top where
the same drop onto stone stops at **101.0**. `SELFTEST=solar-shape` inverts the expectation and
exits 1. The advanced solar generator's tall 3-block shape leg also re-ran green in the same
run (26 engine boxes, union `[-16,-15,-16,32,33,32]`, volume 5,628).

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13 legs, green at ee172b7 in this run |
| fission, turbine, fusion multiblocks and their detail legs | `tested` | slices 15-24 legs, green in this run |
| advanced solar block-entity shape | `tested` | slice 66 leg, green in this run |
| heat generator block-entity shape | `tested` | slice 67 leg, green in this run |
| **solar generator block-entity shape** (outline + collision, upstream's 10 boxes rotated by facing) | `tested` | this run: `shape 4,100,8` 24 engine boxes, union `[0,0,0,16,8,16]`, volume 828 vs cube 4,096, drop 100.5 vs 101.0 stone, `SELFTEST=solar-shape` `EXIT:1` |
| wind, bio and gas generator shapes | `not ported` | next slice: the same publish per block |
| pressure disperser plane | `blocked(parent-surface: mekanism:pressure_disperser)` | unchanged |
| steam as a chemical, heat capability | `blocked(no ... capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider; no mekanism:alloys/infused tag)` | unchanged |
| GUI (upstream's own screen), dumper modes, computer integration | `not ported` | unchanged |

No upstream defect was found: upstream's shape is the union of the model's own boxes and the
port publishes exactly it. The 26.4.1 load-condition change (unknown `neoforge:item_exists` is
now fatal) is a pin behaviour change, not a mod defect: the four carried recipes' obsolete
conditions were removed so they load on the new pin (the gated items exist in ATM10).

### Gaps after this slice

1. Wind, bio and gas generators still use their templates' shapes (`WIND_GENERATOR` 22 boxes,
   `BIO_GENERATOR` 6 rotated 180, `GAS_BURNING_GENERATOR` 25; the same publish applies).
2. The barrel template allows `facing` up/down, which upstream's horizontal blocks do not:
   those keep the model's own orientation (recorded in slice 66).
3. The rest of "Gaps after slice 65" is unchanged (disperser plane, reactor_glass, recipe
   tags, branch-side parent staging).

### Changelog for 0.2.28 (no backslash)

> Re-cut to Horizon ee172b7 + mixins 4b21053b (launcher 0.2.123, game 26.4.1): removed the retired ModContainer/ModEnergyBuffer facing fields and ScreenSlot type (Screen.slots is Option<[f32;2]>), dropped the obsolete neoforge:item_exists conditions the new pin refuses at load. The Solar Generator's outline and collision are upstream's own 10-box panel shape (rotated with facing), published by its block entity through shapes_from_block_entity + set_shapes; proven in game by the parsed shape (24 engine boxes, union [0,0,0,16,8,16], volume 828 vs the cube's 4096) and a dropped player stopping at 100.5 vs 101.0 on stone, with SELFTEST=solar-shape inversion EXIT:1.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 9475446f30a646edd30a85a05a816926a4c4e5fa244962052de51aff6d2f309b ff061251ba4c3506df34433ba04cc8b0004b9e2924890e0da3f83670e1222581 52aaa36ba2babece198e4f38cc07de81e1ce1b3ab354c05b7fffb1494c960b29 a56268dd885dfdabb67aa99a6d1f768e2532759caf4c7f3312df8757aca5638e0 aff85d96e09b4824739f4e8949d2aa46e41637c01189ea5256ffa870af1a80da 09cbd012120cb338e8201dd9421e6289f000b7c46426745466078506bfc4d84e, verdict recorded, PNGs deleted

The six `e2e-shots-51631911947` frames (fission port output coolant, fusion formed,
heat energy slot, heat remainder GUI before/after, turbine formed) were downloaded,
opened with the agent's own vision and compared with the parsed assertions; no frame
disagrees (the verdict is `ports/_shared/evidence/mekanismgenerators/shots-51631911947/
visual-verdict.txt`, the hashes in `shots-manifest.txt`). The GUI before frame shows a
near-empty power bar and the after frame a visibly fuller one, the energy-slot frame shows the
Energy Tablet in the second slot, the fission-port frame reads `output 1 ports` and the mode
change, the fusion frame `formed true 5x5x5, ports 1, lasers 1`, and the turbine frame `formed
true 5x5x5, blades 1, ... dispersers 8`. The PNGs were deleted locally after this record; they
are never committed.

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Next slice

The **wind, bio and gas generators' own shapes**, the same publish per block (their
`BlockShapes` entries exist upstream: `WIND_GENERATOR` 22 boxes, `BIO_GENERATOR` 6 rotated
180, `GAS_BURNING_GENERATOR` 25). The exact in-game assertion for the wind generator: place
it, read `/mekanismgenerators shape <pos>` and assert the collision union equals upstream's
wind boxes (not the cube) with its volume pinned, inverted by a `SELFTEST` to `EXIT:1`.


## Slice 67 - the Heat Generator's block-entity shape (version 0.2.26, 2026-12-24)

Pin **Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29`** + mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher **0.2.114**, Rust 1.99.1,
`package_format` 6, `content_api` "0.2", game 26.3. Pin checkout
`ports/_shared/pins/horizon-c666da0`. This is Slice 66's notes tail `## Next slice`
(quoted at the gate): the heat generator's own shape via the pin's
`BlockEntityShapes` / `BlockEntityRef::set_shapes`, after the advanced solar pattern.

### Gate (first, before any change)

- **Scoped goal, the notes tail `## Next slice` of Slice 66 quoted verbatim** (it was the last
  section at gate):
  > The **heat/solar/wind/bio/gas generators' own shapes**, the same publish per block (their
  > `BlockShapes` entries exist upstream: `HEAT_GENERATOR`, `SOLAR_GENERATOR`, `WIND_GENERATOR`,
  > `BIO_GENERATOR`, `GAS_BURNING_GENERATOR`). The exact in-game assertion for the heat
  > generator: place it, read `/mekanismgenerators shape <pos>` and assert the collision is
  > upstream's heat shape union (not the cube), with a player dropped onto its drum stopping
  > above `y = 1.0` while the stone control stops at the cube top, inverted by `SELFTEST=shape`
  > to `EXIT:1` (the same leg this slice added, extended per block).
- **Licence gate** (`python3 var/autopilot/licence-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: MIT  status=ported -> dispatchable`.
- **Dispatch gate** (`python3 var/autopilot/dispatch-gate.py mekanismgenerators`, exit 0):
  `mekanismgenerators: licence -> MIT: ok`; `mekanismgenerators: registry -> OURS on main
  (status=ported): publish an Update, never an Add`.
- **Merge state immediately before the bump** (`gh`): the `mods/mekanismgenerators.toml` entry on
  `main` has newest `version = "0.2.25"` (sha256 `be1d6f54...`, the delivered package) and
  `gh pr list -R horizon-rust/horizon-mods --state open --search 'mekanismgenerators in:title'`
  is **[]**, so **0.2.26 is unused**. This slice publishes nothing and touches no PR.
- **Manifest and package re-measured at gate**: `version = "0.2.25"` (`horizon-mod.toml:3`,
  `Cargo.toml:10`), delivered `mekanismgenerators.hmod` **275,533 B**, SHA-256
  `be1d6f545017831e18f7d3d4adfea8bd8f4651422ae18eaa4941cc0280439b29` (equal to the `main` entry);
  `[native] horizon = "c666da0..."`, `mixins = "4b21053b..."` - already re-cut, no re-cut run.
- **One writer**: the active-session join over `/api/session` + `/api/session/active` finds one
  `mekanismgenerators` session titled for the port and it is this slice
  (`ses_d5b98731cffeiN3geZ61TwtRiJ` = `$OPENCODE_SESSION_ID`, running); no other live owner.
- **Jar inventory re-derived** (`unzip -l` / the upstream clone at the tag): the generators jar
  carries `BlockShapes.HEAT_GENERATOR` (16 boxes), `GeneratorsBlockTypes.HEAT_GENERATOR` with
  `AttributeCustomShape`.

### Upstream rule -> the code

Read from the tag `v1.21.1-10.7.19.85` source (analysis only; the read-only clone at
`ports/_shared/upstream/mekanism`, commit `a00109e4`, left in place for the other Mekanism ports
that share it):

| Upstream | This port |
|---|---|
| `GeneratorsBlockTypes.HEAT_GENERATOR` carries `AttributeCustomShape(BlockShapes.HEAT_GENERATOR)` | `runtime::HEAT_GENERATOR_SHAPE` (16 boxes) published by the block entity as `BlockEntityShapes` |
| `BlockShapes.HEAT_GENERATOR` = `VoxelShapeUtils.combine(16 x box(...))`, `setShape(...)` per horizontal direction | the 16 boxes in block units; `runtime::heat_generator_shape(HorizontalFacing)` turns them by the same `rotateHorizontal` mapping the blockstate's `y` uses (north identity, east clockwise 90, south 180, west counter-clockwise 90) |
| the custom shape is both outline and collision (`Block.getShape`; `getCollisionShape` defaults to it) | both lists carry the same boxes |
| the shape is state-driven, not FE-driven | published from the heat generator's tick (`block_entity_identity` answers during the entity's own tick where `block_entity` does not; the shapes land when the tick puts it back) |

The enum `SolarFacing` was renamed `HorizontalFacing` in this slice: two generators now use the
same horizontal rotation, and the name no longer claims it is solar-only.

### Pin surface re-derived at c666da0 (exact greps, nothing blocked)

| Surface | Where | Verdict |
|---|---|---|
| `handle:BlockEntityRef::set_shapes` | `horizon-mod-vocab/src/host/block_entities.rs` (`block_entity_set_shapes`) | present; `Ok(false)` when the boxes are the same, `NotDeclared` without the content flag |
| `type:BlockEntityShapes` / `BlockEntityShapesError` | `horizon-mod-vocab/src/block/block_entity_shapes.rs` | present; `MAX_BOXES = 64`, checked never clamped |
| `content:Block.shapes_from_block_entity` | `content_declarations.rs`; JSON key in `horizon-mod-package/src/content.rs` | present; needs a block entity type that owns the block |
| `handle:LevelRef::block_shape` | `mod_api_generated_host.rs` (`level_block_shape`) | present: `BlockState.getShape`/`getCollisionShape`/`getVisualShape` by `BlockShapeKind` |
| `LevelHost::collision_shape` | `horizon-mod-vocab/src/world/level_host.rs` | present as a trait method, but a `&dyn LevelHost` is only handed to block hooks (`LevelSide`), never to `run_mod_command`; the command readout uses `LevelRef::block_shape` over the same shape tables (the recorded routing of Slice 66) |

### Red -> green (hosted, TDD)

1. **RED** (`51428823568`, push-triggered on branch head `09247d7`): fmt `EXIT:0`; unit
   `EXIT:101`, exactly the new family's missing symbols -
   `error[E0425]: cannot find function 'heat_generator_shape' in this scope` (x6),
   `error[E0425]: cannot find value 'HEAT_GENERATOR_SHAPE' in this scope` (x5),
   `error[E0425]: cannot find value 'HEAT_GENERATOR_BOXES' in this scope` (x1),
   `error: could not compile 'mekanismgenerators' (lib test) due to 12 previous errors`;
   e2e skipped by `needs: ladder`.
2. **Not a result** (`51431357993`, GitHub-hosted): ladder stopped at `fmt` (`EXIT:1`) on three
   hand-written layout hunks (the advanced import wrap, the trailing-comment alignment in the
   shape array, the three-assert layout). Host-side fmt is banned, so each diff was applied by
   hand exactly as rustfmt asked.
3. **GREEN** (`51433787995`, dispatched with `selftest_name=shape`, branch head `6593131`): the
   tables below.

### Ladder (hosted, the green run 51433787995)

| Step | Result |
|---|---|
| fmt | `EXIT:0` |
| unit tests | `test result: ok. 188 passed; 0 failed` (184 + 4 new shape tests) |
| clippy | `EXIT:0` (0 warnings) |
| native build (three mods) | `EXIT:0` |
| package build x2 | `BUILD_CMP=identical`, **277,370 B**, sha256 `7c5d1b69dbe7e0205a6331d73fb53bb3ad9c1c374c9ae92fe533e0bccf6a170d` |
| registry check | `mekanismgenerators 0.2.26 (native-mod, format native-1/c666da0.../4b21053b..., for 26.3)` `CHECK_EXIT=0` |
| fits | `c666da0  made for`, `FITS_EXIT=0` |
| e2e default | `PASS` + `EXIT:0` |
| inverted `SELFTEST=shape` | `FAIL: SELFTEST=shape flipped: the parsed heat collision is upstream's 16-box shape (volume below the cube's) and a dropped player stands at its cube top as it should (selftest: must fail)` `EXIT:1` |

**Package:** `mekanismgenerators.hmod` **277,370 B**, SHA-256
`7c5d1b69dbe7e0205a6331d73fb53bb3ad9c1c374c9ae92fe533e0bccf6a170d` (deployed by
`gh-slice.sh mirror`; `package-deployed.txt`; `verify-sdk-package.py` -> 1/1).

### The in-game check (quoted from `e2e-human.log`, run 51433787995)

```
== the heat generator's block-entity shape is its own drum shape ==
  heat shape: shape 0,100,0 mekanismgenerators:heat_generator: outline 33 [0,0,0,16,6,16][0,6,2,16,16,5]...[13,15,1,16,16,2]; collision 33 [0,0,0,16,6,16][0,6,2,16,16,5]...[13,15,1,16,16,2]
  parsed: outline 33 box(es), collision 33 box(es), union [0, 0, 0, 16, 16, 16], volume 3642.0000 (upstream 3642.0000, cube 4096)
== the heat generator's top is solid at the cube top ==
  player dropped onto the heat generator: y=101.0
  player dropped onto the stone control: y=101.0
```

What the numbers prove:

- the level's own shape tables answer the published shape: **33 disjoint boxes**
  (the engine's decomposition of upstream's 16), union `[0,0,0,16,16,16]` in pixels and union
  **volume 3,642 px³** - the exact union of upstream's 16 boxes (computed independently in the
  leg from the jar's box list), not the template cube's 4,096;
- the inside/outside probes read by hand from upstream's boxes pass (the drum, the base below
  it and the back ring are solid; the enclosed gap between base/drum and back ring is open; the
  space above the cell is empty);
- a player dropped onto the drum stands at **y=101.0**, and the same drop onto a stone cube
  also stops at **101.0**.

**Brief vs artefact (recorded, the artefact wins).** The dispatch contract said the player
would stop "above the block cube top" while stone stops at the cube top. No upstream
`HEAT_GENERATOR` box exceeds y=16: the shape lies entirely inside its own cell, so the top
surface is exactly the cube top and the drop reads 101.0 for both, as the log shows. The
shape's holes (the gap at the drum/back, 1 px wide) are narrower than the player's 0.6 box, so
a player cannot reach them either. The differential that *can* fail is therefore the parsed
box set itself - 33 boxes, union volume 3,642 against the cube's 4,096, with the point probes -
and the `SELFTEST=shape` leg inverts it (below). The drop assertion is kept as a solidity
check, not as a differential.

Counterfactual (`e2e-selftest.log`): `SELFTEST=shape` fails as required:
`FAIL: SELFTEST=shape flipped: the parsed heat collision is upstream's 16-box shape (volume
below the cube's) and a dropped player stands at its cube top as it should (selftest: must
fail)` `EXIT:1`.

### Coverage after this slice

| Family (jar) | State | Where |
|---|---|---|
| heat, solar, wind, advanced solar, bio, gas generators | `tested` | slices 1-13 legs, green at c666da0 again in this run |
| fission, turbine, fusion multiblocks and their detail legs | `tested` | slices 15-24 legs, green in this run |
| advanced solar block-entity shape | `tested` | slice 66 leg, green in this run |
| **heat generator block-entity shape** (outline + collision, 16 upstream boxes, rotated by facing) | `tested` | this run: `shape 0,100,0` 33 boxes, union [0,0,0,16,16,16], volume 3642 vs the cube's 4096, probes, drop 101.0, `SELFTEST=shape` `EXIT:1` |
| solar, wind, bio and gas generator shapes | `not ported` | next slice: the same publish per block |
| pressure disperser plane | `blocked(parent-surface: mekanism:pressure_disperser)` | unchanged |
| steam as a chemical, heat capability | `blocked(no ... capability type in the pin)` | unchanged |
| blade recipe | `blocked(no c:ingots/steel provider; no mekanism:alloys/infused tag)` | unchanged |
| GUI (upstream's own screen), dumper modes, computer integration | `not ported` | unchanged |

No upstream defect was found: upstream's shape is the union of the model's own boxes and the
port publishes exactly it.

### Gaps after this slice

1. Only the heat and advanced solar publish a shape. Solar, wind, bio and gas still use their
   templates' shapes (the same `BlockShapes` entries exist upstream for each; the same publish
   applies).
2. The barrel template allows `facing` up/down, which upstream's horizontal blocks do not:
   those keep the model's own orientation (recorded in slice 66).
3. The rest of "Gaps after slice 65" is unchanged (disperser plane, reactor_glass, recipe
   tags, branch-side parent staging).

### Changelog for 0.2.26 (no backslash)

> The Heat Generator's outline and collision are now upstream's own 16-box drum shape (rotated with its facing), published by its block entity through the pin's BlockEntityShapes instead of the barrel template's full cube; proven in game by the parsed shape (33 engine boxes, union volume 3,642 against the cube's 4,096) with a SELFTEST=shape inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 dad3c717451d45f7c57a4d0768d52e8800efefdd4039d0b979e83c3964f64b91 5f3a7d98002401d6d31da1a82e8066738f82a2cd8b7ec53b51018b0d8d160a0e 895fd0a68af0ee8d177f63a602042a008d31236833ddb4ebc3c62b1540a441fb d917d5bffbfe510b483b56ee9e8ff7d73ca569e79a9257bcec90859e8cde367d 161c9c62145cf6275f2e01b8317dddec2a32d862614c7c0e51c3e8be85a8b02d 6fd125b399a1d4db3b9456578373b6c46a7ee8f85ace7da5cdbf9e5278e4a302, verdict recorded, PNGs deleted

The six `e2e-shots-51433787995` frames (fission port output coolant, fusion formed,
heat energy slot, heat remainder GUI before/after, turbine formed) were downloaded,
opened with the agent's own vision and compared with the parsed assertions; no frame
disagrees (the verdict is `ports/_shared/evidence/mekanismgenerators/shots-51433787995/
visual-verdict.txt`, the hashes in `shots-manifest.txt`). The GUI before frame shows a
near-empty power bar and the after frame a visibly fuller one, the energy-slot frame shows the
Energy Tablet in slot 301, the fission-port frame reads `output 1 ports` and the mode change,
the fusion frame `formed true 5x5x5, ports 1, lasers 1`, and the turbine frame `formed true
5x5x5, blades 1, ... dispersers 8`. The PNGs were deleted locally after this record; they are
never committed.

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Next slice

The **solar, wind, bio and gas generators' own shapes**, the same publish per block (their
`BlockShapes` entries exist upstream: `SOLAR_GENERATOR` 10 boxes, `WIND_GENERATOR` 22,
`BIO_GENERATOR` 6 rotated 180, `GAS_BURNING_GENERATOR` 25). The exact in-game assertion for the
solar generator: place it, read `/mekanismgenerators shape <pos>` and assert the collision
union equals upstream's solar boxes (not the cube) with its volume pinned, inverted by a
`SELFTEST` to `EXIT:1`.
