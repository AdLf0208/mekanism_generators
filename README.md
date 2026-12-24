# Mekanism: Generators for Horizon

A **native Horizon mod** in the flat SDK package (mod API 0.2, `.hmod`) ported from
Mekanism: Generators 10.7.19.85 (MIT): one package carries the blocks, their items,
models, textures, lang, loot tables, recipes and creative tab (`assets/`, `data/`)
**and** the Rust that runs them (`src/`, compiled by the launcher against the
pinned game build).

Ported generators, each with its own FE buffer, `active` state, front-face
emission and `/mekanismgenerators info` readout:

- `mekanismgenerators:heat_generator` — burnable items become lava, the lava
  heats a capacitor, and the Carnot conversion fills its **160,000 FE** buffer
  (112 FE/t on fuel). Its lava tank is a real `horizon:fluids` capability, it
  has a comparator, a menu with a drawn lava gauge and power bar whose second
  slot drains a chargeable energy item into the buffer, and a broken one keeps
  its FE/lava/heat on the dropped item. Its outline and collision are
  upstream's own drum shape (16 boxes, rotated with its `facing`), published
  by its block entity, not the template cube.
- `mekanismgenerators:solar_generator` — the sun, into **96,000 FE**
  (44 FE/t at a plains noon), emitted downward. Its outline and collision are
  upstream's own 10-box panel shape (rotated with its `facing`), published by
  its block entity, not the template cube.
- `mekanismgenerators:wind_generator` — altitude, into **200,000 FE**
  (60–480 FE/t), emitted front and down with the doubled maximum split
  between the acceptors on those faces. Its outline and collision are
  upstream's own 21-box turbine shape (reaching y=75.5 pixels, rotated with
  its `facing`), published by its block entity, not the template cube.
- `mekanismgenerators:advanced_solar_generator` — nine sky cells averaged,
  into **200,000 FE** (264 FE/t at a plains noon), emitted front and down
  with the doubled maximum split between the acceptors on those faces.
- `mekanismgenerators:bio_generator` — `c:fuels/bio` items become bioethanol
  (200 mB an item, 1,800 a block) in a 24,000 mB tank, burned a mB a tick into
  **160,000 FE** at the jar's **350 FE/t**, emitted from the front face. Its
  outline and collision are upstream's own 6-box shape (rotated 180 and with
  its `facing`), published by its block entity, not the template cube.
- `mekanismgenerators:gas_burning_generator` — a `ChemicalFuel` (ethene,
  705 FE/t over 40 ticks a mB; hydrogen, 200 FE/t a tick a mB) from an
  **18,000 mB** chemical tank into **200,000 FE**, emitted from the front face,
  with its `active` state, light 13 and comparator. Its outline and collision
  are upstream's own 23-box shape (rotated with its `facing`), published by
  its block entity, not the template cube. The tank is fed in game by
  `/mekanismgenerators gas` (the chemical item path has no item here).
- `mekanismgenerators:fission_reactor_casing` (+ `fission_reactor_port`,
  `fission_fuel_assembly`, `control_rod_assembly`) — the **Fission Reactor
  multiblock**: the casing is the controller, and right-clicking it scans the
  connected cuboid (3–18 on every axis, casing edges, casing/port walls,
  contiguous fuel columns each with one control rod on top). A fuelled,
  active reactor burns `rate` mB/t of fissile fuel at **1,000,000 J/mB** into
  a heat capacitor of **1,000 J/K per shell block**, and water fed to the
  port's real `horizon:fluids` tank boils into steam and cools it. The pin
  has no chemical or heat capability, so fuel, waste and steam are saved
  ints fed by `/mekanismgenerators fission …`; the port's three jar modes
  (`input`, `output_waste`, `output_coolant`, cycled by an empty-hand click)
  decide which of its two real tanks it handles, and an output-mode port
  pushes the reactor's steam or waste into adjacent fluid tanks.
- `mekanismgenerators:turbine_casing` (+ `turbine_valve`, `turbine_vent`,
  `turbine_rotor`, `rotational_complex`, `electromagnetic_coil`,
  `saturating_condenser`) — the
  **Industrial Turbine multiblock**: the casing is the controller and
  right-clicking it scans the connected cuboid (5–17 wide and long, 3–18
  tall, casing frame, casing/valve/vent walls, a vent at or above the
  rotational complex), a centred rotational complex with a contiguous rotor
  stack below it and connected coils above it. Each rotor houses up to two
  `mekanismgenerators:turbine_blade` items in its block entity (right-click a
  rotor with a blade installs one, a sneak-click with an empty hand or a blade
  takes one back), and the validator sums the saved counts:
  a rotor with no blades refuses formation, and a broken rotor drops the
  blades it houses. A formed turbine turns its
  saved steam into FE at `(10/28) x min(blades, coils x 4)` FE a mB of the
  vent-capped flow, scaled by the steam tank's fill, and pushes the FE into
  adjacent energy acceptors; the valve carries a real `horizon:fluids` steam
  tank (upstream's valve exposes the multiblock's tank), so a pipe or another
  machine's tank fills it and the controller drains it, while
  `/mekanismgenerators turbine steam` remains the harness control. Each
  saturating condenser inside the structure above the rotational complex
  returns up to 64,000 mB/t of water to the vent tank, and the vent carries a
  real `horizon:fluids` water tank: the controller hands the vent tank over to
  the vents every tick and each vent emits it into adjacent fluid handlers
  (upstream's vents extract the vent tank), so a pipe or a tank beside a vent
  takes the water.
- `mekanismgenerators:fusion_reactor_controller` (+ `fusion_reactor_frame`,
  `fusion_reactor_port`, `laser_focus_matrix`) — the **Fusion Reactor
  multiblock**: exactly 5×5×5 with the controller at the top face centre and
  the per-face frame/casing wall grid; right-clicking a block scans it. Laser
  energy raises the plasma (`/mekanismgenerators fusion laser`), a D-T fuel
  charge ignites it above **100,000,000 K**, and the plasma's heat runs
  through the casing: water from the port's real `horizon:fluids` tank boils
  into steam and the casing's air heat drives a thermocouple into the FE
  buffer, pushed into adjacent acceptors. The pin has no chemical or heat
  capability, so the fuel tanks and the heat are saved values fed by
  `/mekanismgenerators fusion …`.

Read [notes.md](notes.md) for the slice boundaries, the deviations and the full
gap list, [FINDINGS.md](FINDINGS.md) for the upstream analysis and
[CONTENT.md](CONTENT.md) for the carried content. The rules live in
`src/runtime.rs` (pure, testable with `cargo test` alone); `src/lib.rs` is the
one `impl Hooks` and `src/<generator>.rs` is each block's Part, declarations and
command bodies. The harness commands `/mekanismgenerators info <x> <y> <z>`,
`/mekanismgenerators energy <amount> <x> <y> <z>`,
`/mekanismgenerators gas <amount> <x> <y> <z> [chemical]` and
`/mekanismgenerators fission info|fuel|rate|active|water|steam … <x> <y> <z>`,
`/mekanismgenerators turbine info|steam … <x> <y> <z>` and
`/mekanismgenerators fusion info|laser|rate|fuel|ignite|water … <x> <y> <z>`
exist because the generators have no ported GUI screens.

```sh
# Hosted only (Tier G primary): the author-repo workflow runs the ladder
# (fmt/test/clippy), the package build x2 with check/fits, and the full e2e
# with the inverted SELFTEST leg; `mirror` deploys the delivered .hmod.
bash ../tools/gh-slice.sh prepare mekanismgenerators
bash ../tools/gh-slice.sh dispatch mekanismgenerators
bash ../tools/gh-slice.sh watch-bg mekanismgenerators <run-id>
bash ../tools/gh-slice.sh await mekanismgenerators <run-id>      # blocks on the local status file
bash ../tools/gh-slice.sh mirror mekanismgenerators <run-id>     # logs + hmod-package-<run-id>
```

The in-game scenario is `tools/e2e.sh`, run hosted through the campaign's
`ports/tools/gh-slice.sh` pipeline; it needs a launcher-built game carrying this
package (plus the parent `mekanism` and `rangedpumps` ports for the legs that
use their blocks) and a matching `horizon-ctl`.

**Local-only** until the maintainer approves publishing (MIT, licence rank 0;
ARCHITECTURE.md §8).
