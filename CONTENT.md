# Mekanism: Generators — content

The content this package carries in `assets/mekanismgenerators/` and
`data/mekanismgenerators/` (plus the `minecraft` block tag), and where each
file came from. Every asset and data file is taken from the ATM10 jar
`MekanismGenerators-1.21.1-10.7.19.85.jar` (MIT; provenance in
`../_shared/carry-work/mekanismgenerators/SOURCE.md`) and re-shaped for 26.3
where the format moved; no texture or model is invented.

| Family | Files | State |
|---|---|---|
| heat generator | blockstate (facing x open x active), idle + active block models, item model + item definition, two own textures and the shared plate textures (`models/ports`, `models/ports_led`, `bottom`), lang, self-drop loot table, jar recipe, pickaxe tag, creative tab | carried; the active model is upstream's |
| solar generator | blockstate, block model, item model + definition, own texture, lang, self-drop loot, jar recipes (`solar.json`, `solar_panel.json`), pickaxe tag, creative tab | carried |
| wind generator | blockstate, placeholder cube model (the jar model is `mekanism:block/nothing`: the rotor is a renderer, not carried), item model + definition, lang, self-drop loot, jar recipe, pickaxe tag, creative tab | carried |
| advanced solar generator | blockstate, block model, item model + definition, own texture, lang, self-drop loot, jar recipe, pickaxe tag, creative tab | carried |
| bio generator | blockstate (facing x open x active, all on the one carried model), carried composite block model (texture ids moved into this namespace), item model + definition, two own textures, lang, self-drop loot, jar recipe, pickaxe tag, creative tab | carried (0.2.10) |
| gas-burning generator | blockstate (facing x open x active), carried composite block model (texture ids moved into this namespace, sharing `models/ports` + `models/ports_led`), item model + definition, own texture, lang, self-drop loot, jar recipe, pickaxe tag, creative tab | carried (0.2.11) |
| fission reactor (0.2.14, port modes 0.2.17) | `fission_reactor_casing` (controller), `fission_reactor_port` (water + output tank), `fission_fuel_assembly`, `control_rod_assembly`: jar blockstates/models (the port's three mode variants `port_input`/`port_output_coolant`/`port_output_waste` selected by the `mode` state since 0.2.17), item models + 26.3 item definitions, jar textures (casing, port input/output-coolant/output-waste, fuel-rod/control-rod model sheets) and their CTM textures with `.mcmeta`, lang, self-drop loot, four jar recipes, pickaxe tag, creative tab; block declarations are this port's own (`minecraft:iron_block` template, the generators' 3.5/16 stone properties) | carried (0.2.14; port modes 0.2.17) |
| industrial turbine (0.2.15) | `turbine_casing` (controller), `turbine_valve`, `turbine_vent`, `turbine_rotor`, `rotational_complex`, `electromagnetic_coil`, `saturating_condenser` (0.2.20): jar blockstates, cube models (the complex's side/top pair), item models + 26.3 item definitions, jar textures with their `.mcmeta`, lang, self-drop loot; block declarations are this port's own (`minecraft:iron_block` template, the generators' 3.5/16 stone properties); the seven blocks' `mineable/pickaxe` entries added in 0.2.23 (they were missing, so no turbine block could drop in survival) | carried (0.2.15; condenser 0.2.20); no turbine or condenser recipe carried (the test game has no `c:ingots/steel`) |
| turbine blade (0.2.22) | `turbine_blade`: jar item model + 26.3 item definition, own texture, lang; item declaration (`horizon/item`, `minecraft:gunpowder` template) | carried; no recipe carried (needs `c:ingots/steel` and `mekanism:alloys/infused`) |
| fusion reactor (0.2.16) | `fusion_reactor_controller` (controller), `fusion_reactor_frame`, `fusion_reactor_port` (water tank), `laser_focus_matrix`: jar blockstates, carried fusion models (the controller's model parent is the parent port's `mekanism:block/machine`), item models + 26.3 item definitions, jar textures with their `.mcmeta`, lang, 26.3 self-drop loot, four jar recipes, pickaxe tag, creative tab; block declarations are this port's own (`minecraft:iron_block` template with an `active` state on the controller and port, `minecraft:glass` for the matrix) | carried (0.2.16) |
| sound | `sounds.json` + `sounds/generator/heat.ogg` (the heat generator's hum) | carried |

The block declarations under `data/mekanismgenerators/horizon/block/` are this
port's own: each names a vanilla template (`minecraft:barrel` for the
single-block generators, `minecraft:iron_block` for the multiblock shell
blocks, `minecraft:glass` for the laser focus matrix) and the upstream numbers
(hardness 3.5, resistance 16, tool required, stone sounds) plus an `active`
boolean state the port adds where upstream's block type has one (the light 13
comes from `state_light`).

The recipes are carried in 26.3 shape but are **not craftable in the base
game**: they need convention tags (`c:ingots/osmium`, `c:fuels/bio`,
`c:circuits/basic`, `mekanism:alloys/infused`, `c:dusts/redstone`, ...) that no
installed mod provides in the test game. They load as invalid ingredients and
are logged as skipped, exactly as vanilla loads a broken recipe file; in the
ATM10 pack the tags exist. `notes.md` records each family's verdict.
