//! Mekanism: Generators for Horizon — slice 1, the Heat Generator.
//!
//! One flat SDK package (mod API 0.2): the carried block, its item, models,
//! textures, lang, loot table, recipe and creative tab are the `assets/` and
//! `data/` here, and the behaviour is the one `impl Hooks` below. The rules
//! themselves live in [`runtime`], byte-identical to the retired `.hnmod`
//! bundle's `runtime.rs`; [`heat_generator`] is the glue.
//!
//! What the retired bundle expressed as seven injected helpers is here three
//! shapes: the block's block entity is a **Part** (`heat_generator::
//! HeatGeneratorPart`, attached to the type declared for the block), its
//! container and its energy buffer are **declarations** on the block key, and
//! the command is the typed `register_commands`/`run_mod_command` pair. Its
//! embedded-content helper has no successor: one `.hmod` carries the content and
//! the code, which is what that helper existed to work around.
use std::sync::OnceLock;

use mod_api::{
    self, BlockDropsEvent, BlockEntityShapes, BlockShapeKind, Command, CommandArgumentValue,
    CommandSource, Flow, Hooks, ItemKey, LevelHost, LevelRef, RegisterCommandsEvent, Registrar,
    RegistrationContext, RunModCommandEvent, ServerHost, Text,
};

mod advanced_solar_generator;
mod bio_generator;
mod fission_reactor;
mod fusion_reactor;
mod gas_generator;
mod heat_generator;
mod signal;
mod solar_generator;
mod turbine;
mod wind_generator;

pub mod runtime;

/// Whether this command source may read the generator at `pos`: an operator
/// (permission ≥ 2), or a player in the same level within
/// [`runtime::INSPECT_RANGE`] of the block.
fn may_read(host: &dyn ServerHost, source: &CommandSource, level: LevelRef, pos: [i32; 3]) -> bool {
    let op = source.permission().level() >= runtime::LEVEL_ADMINS;
    match source {
        CommandSource::Player { player, .. } => {
            let same_level = player.level(host) == Some(level);
            let distance = player
                .entity()
                .position(host)
                .map(|at| {
                    let block = [
                        f64::from(pos[0]) + 0.5,
                        f64::from(pos[1]) + 0.5,
                        f64::from(pos[2]) + 0.5,
                    ];
                    (0..3)
                        .map(|axis| (at[axis] - block[axis]).powi(2))
                        .sum::<f64>()
                        .sqrt()
                })
                .unwrap_or(f64::MAX);
            runtime::may_inspect(op, same_level, distance)
        }
        // The console, a command block and a function carry a permission of
        // their own; none has a body to be near the machine.
        _ => op,
    }
}

/// One box as pixel sixteenths: `[6,-3,6,10,26,10]`. The shape's boxes are
/// multiples of a pixel, so the harness compares them with upstream's own
/// numbers; a value off that grid is printed as it is, never rounded away.
fn format_box(b: [f64; 6]) -> String {
    let px = |v: f64| {
        let p = v * 16.0;
        if (p - p.round()).abs() < 1e-9 {
            format!("{}", p.round() as i64)
        } else {
            format!("{p}")
        }
    };
    format!(
        "[{},{},{},{},{},{}]",
        px(b[0]),
        px(b[1]),
        px(b[2]),
        px(b[3]),
        px(b[4]),
        px(b[5])
    )
}

/// `/mekanismgenerators shape <pos>`: the block state at `pos` and its
/// outline and collision boxes from the level's shape tables, in pixels
/// (one block is 16). `LevelRef::block_shape` is the mod-side surface of
/// `BlockState.getShape`/`getCollisionShape`; a `&dyn LevelHost`, whose
/// `collision_shape` reads the same tables, is only handed to block hooks
/// (`LevelSide`), never to a command body, so the command asks the level
/// handle. A block with a block entity that published shapes answers those
/// (they come first, as the engine's own readers do).
fn shape_readout(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, pos)?;
    let id = level.block(host, pos)?.id(host);
    let list = |kind: BlockShapeKind| {
        let boxes = level
            .block_shape(host, state, pos, kind)
            .unwrap_or_default();
        let text: String = boxes.iter().map(|b| format_box(*b)).collect();
        format!("{} {text}", boxes.len())
    };
    let outline = list(BlockShapeKind::Outline);
    let collision = list(BlockShapeKind::Collision);
    Some(format!(
        "shape {},{},{} {id}: outline {outline}; collision {collision}",
        pos[0], pos[1], pos[2]
    ))
}

/// The level being ticked: the one in place. Sky reads and a block entity's
/// own identity answer only on it, where a plain `host.level(host.dimension())`
/// handle reads `None` during a block-entity tick (the basic solar
/// generator's pattern at this pin).
pub(crate) fn in_place_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
        .or_else(|| host.level(host.dimension()))
}

/// Publish a block's outline and collision from its block entity
/// (`BlockEntityRef::set_shapes`), for a block whose content declares
/// `shapes_from_block_entity`. It runs from the block entity's own tick:
/// `block_entity_identity` answers there where `block_entity` does not, and
/// the shapes land when the tick puts the entity back. The same boxes again
/// change nothing (the pin's contract).
pub(crate) fn publish_shape(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    boxes: &[[f64; 6]],
) {
    let shapes = BlockEntityShapes::new(boxes.to_vec(), boxes.to_vec());
    if let Some(entity) = host.block_entity_identity(level, pos) {
        let _ = entity.set_shapes(host, Some(shapes));
    }
}

/// The heat generator's item, resolved once in `register`: `block_drops`
/// runs with a read-only level host, which cannot name an item, so the one
/// stack it may write the carried state to is resolved here.
static HEAT_ITEM: OnceLock<ItemKey> = OnceLock::new();

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare the generator: one block with a block entity, one fuel slot and an
    /// output-only FE buffer.
    ///
    /// The retired bundle wrote the buffer into the `block_entity_energy` hook's
    /// shared output and had to be careful to leave a foreign block's entry
    /// alone (the PR #674 review's [P1]). A declaration is keyed by the block, so
    /// that hazard cannot recur: another mod's block is another key.
    fn register(&self, registrar: &mut dyn Registrar, context: &RegistrationContext) {
        let heat_item = registrar.item_key(heat_generator::GENERATOR);
        let _ = HEAT_ITEM.set(heat_item);
        let _ = heat_generator::SMOKE_PARTICLE.set(registrar.particle_key("minecraft:smoke"));
        let block = registrar.block_key(heat_generator::GENERATOR);
        registrar.block_container(&block, heat_generator::container());
        registrar.block_energy(&block, heat_generator::battery());
        registrar.block_fluids(&block, heat_generator::lava_tanks());
        let kind = heat_generator::declare(registrar);
        if let Err(error) = registrar.block_entity_part(&kind, heat_generator::HeatGeneratorPart) {
            context.refuse(&error.to_string());
        }
        // The furnace menu's energy slot takes a chargeable item (the vanilla
        // fuel-slot rule would refuse it): the menu rules are attached to the
        // stock menu the container names, and the part rules only this block's.
        registrar.menu_part(heat_generator::MENU, heat_generator::HeatGeneratorMenu);
        let solar = registrar.block_key(solar_generator::GENERATOR);
        registrar.block_energy(&solar, solar_generator::battery());
        let solar_kind = solar_generator::declare(registrar);
        if let Err(error) =
            registrar.block_entity_part(&solar_kind, solar_generator::SolarGeneratorPart)
        {
            context.refuse(&error.to_string());
        }
        let wind = registrar.block_key(wind_generator::GENERATOR);
        registrar.block_energy(&wind, wind_generator::battery());
        let wind_kind = wind_generator::declare(registrar);
        if let Err(error) =
            registrar.block_entity_part(&wind_kind, wind_generator::WindGeneratorPart)
        {
            context.refuse(&error.to_string());
        }
        let advanced_solar = registrar.block_key(advanced_solar_generator::GENERATOR);
        registrar.block_energy(&advanced_solar, advanced_solar_generator::battery());
        let advanced_kind = advanced_solar_generator::declare(registrar);
        if let Err(error) = registrar.block_entity_part(
            &advanced_kind,
            advanced_solar_generator::AdvancedSolarGeneratorPart,
        ) {
            context.refuse(&error.to_string());
        }
        let bio = registrar.block_key(bio_generator::GENERATOR);
        registrar.block_container(&bio, bio_generator::container());
        registrar.block_energy(&bio, bio_generator::battery());
        let bio_kind = bio_generator::declare(registrar);
        if let Err(error) = registrar.block_entity_part(&bio_kind, bio_generator::BioGeneratorPart)
        {
            context.refuse(&error.to_string());
        }
        let gas = registrar.block_key(gas_generator::GENERATOR);
        registrar.block_energy(&gas, gas_generator::battery());
        let gas_kind = gas_generator::declare(registrar);
        if let Err(error) = registrar.block_entity_part(&gas_kind, gas_generator::GasGeneratorPart)
        {
            context.refuse(&error.to_string());
        }
        // The Fission Reactor: the casing is the controller, the port is the
        // water and output tank. The pin has no multiblock protocol, chemical
        // or heat capability: formation is this port's own scan and the
        // reactor's chemical and heat state lives in the casing's saved
        // compound. The port's steam/waste output is a declared tank fluid.
        let _casing = registrar.block_key(fission_reactor::CASING);
        let port = registrar.block_key(fission_reactor::PORT);
        let _ = registrar.declare_fluid("steam");
        let _ = registrar.declare_fluid("nuclear_waste");
        registrar.block_fluids(&port, fission_reactor::port_tanks());
        let casing_kind = fission_reactor::declare(registrar);
        if let Err(error) =
            registrar.block_entity_part(&casing_kind, fission_reactor::FissionCasingPart)
        {
            context.refuse(&error.to_string());
        }
        let port_kind = fission_reactor::declare_port(registrar);
        if let Err(error) =
            registrar.block_entity_part(&port_kind, fission_reactor::FissionPortPart)
        {
            context.refuse(&error.to_string());
        }
        // The Industrial Turbine: the casing is the controller, the valve the
        // steam inlet tank (upstream's valve exposes the multiblock's tank) and
        // the vent the water output tank (upstream's vents extract the vent
        // tank); the rotor, rotational complex and coil are markers the scan
        // reads.
        let _turbine_casing = registrar.block_key(turbine::CASING);
        let turbine_valve = registrar.block_key(turbine::VALVE);
        registrar.block_fluids(&turbine_valve, turbine::steam_tank());
        let turbine_vent = registrar.block_key(turbine::VENT);
        registrar.block_fluids(&turbine_vent, turbine::vent_tank());
        let _turbine_rotor = registrar.block_key(turbine::ROTOR);
        let _ = turbine::BLADE_ITEM.set(registrar.item_key(turbine::BLADE));
        let turbine_kind = turbine::declare(registrar);
        if let Err(error) = registrar.block_entity_part(&turbine_kind, turbine::TurbineCasingPart) {
            context.refuse(&error.to_string());
        }
        let turbine_rotor_kind = turbine::declare_rotor(registrar);
        if let Err(error) =
            registrar.block_entity_part(&turbine_rotor_kind, turbine::TurbineRotorPart)
        {
            context.refuse(&error.to_string());
        }
        let turbine_valve_kind = turbine::declare_valve(registrar);
        if let Err(error) =
            registrar.block_entity_part(&turbine_valve_kind, turbine::TurbineValvePart)
        {
            context.refuse(&error.to_string());
        }
        let turbine_vent_kind = turbine::declare_vent(registrar);
        if let Err(error) =
            registrar.block_entity_part(&turbine_vent_kind, turbine::TurbineVentPart)
        {
            context.refuse(&error.to_string());
        }
        // The Fusion Reactor: the controller is the multiblock master, the
        // port the water tank; the frame and laser focus matrix are markers.
        let _fusion_frame = registrar.block_key(fusion_reactor::FRAME);
        let _fusion_laser = registrar.block_key(fusion_reactor::LASER);
        let fusion_port = registrar.block_key(fusion_reactor::PORT);
        registrar.block_fluids(&fusion_port, fusion_reactor::water_tank());
        let _fusion_controller = registrar.block_key(fusion_reactor::CONTROLLER);
        let fusion_kind = fusion_reactor::declare(registrar);
        if let Err(error) =
            registrar.block_entity_part(&fusion_kind, fusion_reactor::FusionControllerPart)
        {
            context.refuse(&error.to_string());
        }
        let fusion_port_kind = fusion_reactor::declare_port(registrar);
        if let Err(error) =
            registrar.block_entity_part(&fusion_port_kind, fusion_reactor::FusionPortPart)
        {
            context.refuse(&error.to_string());
        }
    }

    /// `BlockDropsEvent`: a broken heat generator's item carries its saved
    /// FE, lava and heat as vanilla's `minecraft:block_entity_data`, so
    /// placing the item restores them (the jar loot's `copy_components`).
    /// A broken turbine rotor gives back the blades it houses.
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        if let Some(item) = HEAT_ITEM.get().copied() {
            heat_generator::carry_drops(level, event, item);
        }
        if let Some(blade) = turbine::BLADE_ITEM.get().copied() {
            turbine::rotor_drops(level, event, blade);
        }
        Flow::Continue
    }

    /// `/mekanismgenerators info|energy`: the harness controls the in-game check
    /// uses, since the slice has no GUI.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event
            .commands
            .push(Command::new("mekanismgenerators info <pos:block_pos>"));
        event
            .commands
            .push(Command::new("mekanismgenerators shape <pos:block_pos>"));
        event.commands.push(Command::op(
            "mekanismgenerators energy <amount:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "mekanismgenerators gas <amount:integer> <pos:block_pos> [chemical:id]",
            2,
        ));
        event.commands.push(Command::new(
            "mekanismgenerators fission info <pos:block_pos>",
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fission fuel <amount:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fission rate <rate:number> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fission active <active:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fission water <amount:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fission steam <amount:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::new(
            "mekanismgenerators turbine info <pos:block_pos>",
        ));
        event.commands.push(Command::op(
            "mekanismgenerators turbine steam <amount:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::new(
            "mekanismgenerators fusion info <pos:block_pos>",
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fusion laser <energy:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fusion rate <rate:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fusion fuel <amount:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fusion ignite <amount:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "mekanismgenerators fusion water <amount:integer> <pos:block_pos>",
            2,
        ));
    }

    /// The command bodies. `info` prints the generator, `energy` sets its stored
    /// FE; the arguments are parsed and resolved by the server's dispatcher, so
    /// this only reads the block entity and answers.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
            return Flow::Continue;
        };
        let line = match literals.as_slice() {
            ["mekanismgenerators", "info"] => {
                let Some(level) = host.level(host.dimension()) else {
                    return Flow::Continue;
                };
                if !may_read(&*host, event.source, level, *pos) {
                    let line = format!(
                        "You must be an operator or within {:.0} blocks of the generator.",
                        runtime::INSPECT_RANGE
                    );
                    let _ = host.commands().feedback(Text::literal(line));
                    return Flow::Cancel;
                }
                heat_generator::info_line(host, *pos)
                    .or_else(|| solar_generator::info_line(host, *pos))
                    .or_else(|| advanced_solar_generator::info_line(host, *pos))
                    .or_else(|| wind_generator::info_line(host, *pos))
                    .or_else(|| bio_generator::info_line(host, *pos))
                    .or_else(|| gas_generator::info_line(host, *pos))
                    .unwrap_or_else(|| "No block entity there.".to_owned())
            }
            ["mekanismgenerators", "shape"] => {
                let Some(level) = host.level(host.dimension()) else {
                    return Flow::Continue;
                };
                shape_readout(&*host, level, *pos).unwrap_or_else(|| "No block there.".to_owned())
            }
            ["mekanismgenerators", "gas"] => {
                let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
                else {
                    return Flow::Continue;
                };
                let chemical = match event.command.argument("chemical") {
                    Some(CommandArgumentValue::String(name)) => Some(name.clone()),
                    Some(CommandArgumentValue::Id(id)) => {
                        Some(format!("{}:{}", id.namespace(), id.path()))
                    }
                    _ => None,
                };
                let fuel = match chemical.as_deref() {
                    Some(name) => match runtime::GasFuel::from_id(name) {
                        Some(fuel) => Some(fuel),
                        None => {
                            let line = format!("Unknown gas {name}: it carries no ChemicalFuel.");
                            let _ = host.commands().feedback(Text::literal(line));
                            return Flow::Cancel;
                        }
                    },
                    None => None,
                };
                match gas_generator::set_gas(host, *pos, *amount, fuel) {
                    Some((after, id)) => format!("Gas set to {after} mB of {id}."),
                    None => "No block entity there.".to_owned(),
                }
            }
            ["mekanismgenerators", "energy"] => {
                let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
                else {
                    return Flow::Continue;
                };
                match heat_generator::set_energy(host, *pos, *amount)
                    .or_else(|| solar_generator::set_energy(host, *pos, *amount))
                    .or_else(|| advanced_solar_generator::set_energy(host, *pos, *amount))
                    .or_else(|| wind_generator::set_energy(host, *pos, *amount))
                    .or_else(|| bio_generator::set_energy(host, *pos, *amount))
                    .or_else(|| gas_generator::set_energy(host, *pos, *amount))
                {
                    Some(after) => format!("Energy set to {after} FE."),
                    None => "No block entity there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fission", "info"] => {
                let Some(level) = host.level(host.dimension()) else {
                    return Flow::Continue;
                };
                if !may_read(&*host, event.source, level, *pos) {
                    let line = format!(
                        "You must be an operator or within {:.0} blocks of the reactor.",
                        runtime::INSPECT_RANGE
                    );
                    let _ = host.commands().feedback(Text::literal(line));
                    return Flow::Cancel;
                }
                fission_reactor::info_line(host, *pos)
                    .unwrap_or_else(|| "No block entity there.".to_owned())
            }
            ["mekanismgenerators", "fission", "fuel"] => {
                let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
                else {
                    return Flow::Continue;
                };
                match fission_reactor::set_fuel(host, *pos, *amount) {
                    Some(after) => format!("Fuel set to {after} mB."),
                    None => "No fission reactor casing there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fission", "rate"] => {
                let Some(CommandArgumentValue::Number(rate)) = event.command.argument("rate")
                else {
                    return Flow::Continue;
                };
                match fission_reactor::set_rate(host, *pos, *rate) {
                    Some(after) => format!("Rate limit set to {after:.2} mB/t."),
                    None => "No fission reactor casing there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fission", "active"] => {
                let Some(CommandArgumentValue::Integer(active)) = event.command.argument("active")
                else {
                    return Flow::Continue;
                };
                match fission_reactor::set_active(host, *pos, *active != 0) {
                    Some(after) => format!("Reactor active: {after}."),
                    None => "No fission reactor casing there.".to_owned(),
                }
            }
            ["mekanismgenerators", "turbine", "info"] => {
                let Some(level) = host.level(host.dimension()) else {
                    return Flow::Continue;
                };
                if !may_read(&*host, event.source, level, *pos) {
                    let line = format!(
                        "You must be an operator or within {:.0} blocks of the turbine.",
                        runtime::INSPECT_RANGE
                    );
                    let _ = host.commands().feedback(Text::literal(line));
                    return Flow::Cancel;
                }
                turbine::info_line(host, *pos)
                    .unwrap_or_else(|| "No block entity there.".to_owned())
            }
            ["mekanismgenerators", "turbine", "steam"] => {
                let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
                else {
                    return Flow::Continue;
                };
                match turbine::set_steam(host, *pos, i64::from(*amount)) {
                    Some(after) => format!("Steam set to {after} mB."),
                    None => "No turbine casing there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fusion", "info"] => {
                let Some(level) = host.level(host.dimension()) else {
                    return Flow::Continue;
                };
                if !may_read(&*host, event.source, level, *pos) {
                    let line = format!(
                        "You must be an operator or within {:.0} blocks of the reactor.",
                        runtime::INSPECT_RANGE
                    );
                    let _ = host.commands().feedback(Text::literal(line));
                    return Flow::Cancel;
                }
                fusion_reactor::info_line(host, *pos)
                    .unwrap_or_else(|| "No block entity there.".to_owned())
            }
            ["mekanismgenerators", "fusion", "laser"] => {
                let Some(CommandArgumentValue::Integer(energy)) = event.command.argument("energy")
                else {
                    return Flow::Continue;
                };
                match fusion_reactor::laser(host, *pos, i64::from(*energy)) {
                    Some(plasma) => format!("Laser energy {energy} J: plasma now {plasma} K."),
                    None => "No formed Fusion Reactor controller there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fusion", "rate"] => {
                let Some(CommandArgumentValue::Integer(rate)) = event.command.argument("rate")
                else {
                    return Flow::Continue;
                };
                match fusion_reactor::set_rate(host, *pos, *rate) {
                    Some(after) => format!("Injection rate set to {after}."),
                    None => "No Fusion Reactor controller there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fusion", "fuel"] => {
                let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
                else {
                    return Flow::Continue;
                };
                match fusion_reactor::set_fuel(host, *pos, i64::from(*amount)) {
                    Some(after) => format!("Deuterium and tritium set to {after} mB each."),
                    None => "No Fusion Reactor controller there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fusion", "ignite"] => {
                let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
                else {
                    return Flow::Continue;
                };
                match fusion_reactor::ignite(host, *pos, i64::from(*amount)) {
                    Some(true) => "Ignited: the D-T fuel is reacting.".to_owned(),
                    Some(false) => {
                        "The plasma is not hot enough: it ignites at 100000000 K.".to_owned()
                    }
                    None => "No Fusion Reactor controller there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fusion", "water"] => {
                let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
                else {
                    return Flow::Continue;
                };
                match fusion_reactor::set_water(host, *pos, *amount) {
                    Some(after) => format!("Water set to {after} mB."),
                    None => "No fusion reactor port there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fission", "water"] => {
                let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
                else {
                    return Flow::Continue;
                };
                match fission_reactor::set_water(host, *pos, *amount) {
                    Some(after) => format!("Water set to {after} mB."),
                    None => "No fission reactor port there.".to_owned(),
                }
            }
            ["mekanismgenerators", "fission", "steam"] => {
                let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
                else {
                    return Flow::Continue;
                };
                match fission_reactor::set_steam(host, *pos, i64::from(*amount)) {
                    Some(after) => format!("Steam set to {after} mB."),
                    None => "No fission reactor controller there.".to_owned(),
                }
            }
            _ => return Flow::Continue,
        };
        let _ = host.commands().feedback(Text::literal(line));
        Flow::Cancel
    }
}
