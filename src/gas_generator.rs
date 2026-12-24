//! The Gas-Burning Generator's glue: the block entity Part, the block's
//! output-only energy declaration, the saved state, the comparator mirror and
//! its share of the `/mekanismgenerators info|energy|gas` command bodies.
//!
//! The rule lives in [`crate::runtime`]: an 18,000 mB chemical tank holding a
//! `ChemicalFuel` (ethene or hydrogen) burns up to 256 burn ticks a tick at
//! the fuel's own FE rate into a 200,000 FE buffer, whenever the buffer can
//! take a whole rate. The tank is fed by the `/mekanismgenerators gas` harness
//! control: upstream's chemical fuel slot has no item in this game.
use mod_api::{
    self, AnalogOutputEvent, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Direction, ENERGY,
    HasAnalogOutputEvent, Host, HostTransaction, LevelHost, LevelRef, LevelSide, ModEnergyBuffer,
    ServerHost, Tag,
};

use crate::runtime::{
    Burn, GAS_BASE_OUTPUT, GAS_CAPACITY, GAS_TANK_CAPACITY, GasFuel, GasGenerator, GasTick,
    HorizontalFacing, gas_burning_generator_shape, gas_comparator_strength,
};

/// The generator's block; the block entity type declared for it carries the
/// same name.
pub(crate) const GENERATOR: &str = "mekanismgenerators:gas_burning_generator";

/// The block entity type's path, in this mod's namespace.
const GENERATOR_TYPE: &str = "gas_burning_generator";

/// The block entity type declared for the generator, built in `Hooks::register`.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(GENERATOR_TYPE)
        .blocks(&[GENERATOR_TYPE])
        .build()
}

/// The generator's FE buffer: 200,000 FE that a side may drain at the doubled
/// hydrogen rate, and nothing may fill (upstream's buffer is output-only).
pub(crate) fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: GAS_CAPACITY,
        max_insert: 0,
        max_extract: GAS_BASE_OUTPUT,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

/// A saved int, 0 when absent or of another type.
fn int(saved: &Tag, key: &str) -> i32 {
    match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// The tank's chemical as a fuel, from the saved id string.
fn fuel(saved: &Tag) -> Option<GasFuel> {
    match saved.get("gas_type") {
        Some(Tag::String(id)) => GasFuel::from_id(&id.to_string_lossy()),
        _ => None,
    }
}

/// The generator saved in a block entity's compound.
pub(crate) fn read(saved: &Tag) -> GasGenerator {
    GasGenerator::from_saved(
        int(saved, "energy"),
        int(saved, "gas"),
        fuel(saved),
        Burn {
            ticks: int(saved, "burn"),
            max_ticks: int(saved, "max_burn"),
            rate: int(saved, "rate"),
        },
    )
}

/// Write the tick's result back: the buffer (`energy`, the int the energy
/// capability reads), the tank (`gas`, `gas_type`), the burn state and the
/// report fields `/mekanismgenerators info` prints.
fn write(saved: &mut Tag, state: &GasGenerator, tick: GasTick) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    nbt.insert("energy".into(), Tag::Int(state.energy));
    nbt.insert("gas".into(), Tag::Int(state.gas));
    if let Some(fuel) = state.fuel {
        nbt.insert("gas_type".into(), Tag::String(fuel.id().into()));
    }
    nbt.insert("burn".into(), Tag::Int(state.burn.ticks));
    nbt.insert("max_burn".into(), Tag::Int(state.burn.max_ticks));
    nbt.insert("rate".into(), Tag::Int(state.burn.rate));
    nbt.insert("produced".into(), Tag::Int(tick.produced));
    nbt.insert("used".into(), Tag::Int(tick.used));
    nbt.insert("burning".into(), Tag::Int(i32::from(tick.active)));
}

/// The face a block state's `facing` names: the carried barrel template's
/// property, the side `TileEntityGenerator` emits from.
fn facing_of(name: &str) -> Option<Direction> {
    match name {
        "down" => Some(Direction::Down),
        "up" => Some(Direction::Up),
        "north" => Some(Direction::North),
        "south" => Some(Direction::South),
        "west" => Some(Direction::West),
        "east" => Some(Direction::East),
        _ => None,
    }
}

/// The side this generator emits from: its block state's `facing`.
fn emitting_face(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Direction> {
    facing_of(level.block_property(host, pos, "facing")?.as_str())
}

/// A capability's amount as the runtime's `i32`.
fn to_i32(amount: u32) -> i32 {
    i32::try_from(amount).unwrap_or(i32::MAX)
}

/// A wanted amount as the capability's `u32`.
fn to_u32(amount: i32) -> u32 {
    u32::try_from(amount.max(0)).unwrap_or(0)
}

/// Push the buffer into the block in front, as `TileEntityGenerator`'s
/// `CableUtils.emit` does on its one `ENERGY_SIDES` front side: at most this
/// tick's doubled maximum, only what the front block's own handler accepts, and
/// only out of this generator's buffer. Answers the FE that left.
fn emit_front(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &mut GasGenerator,
    max_output: i32,
) -> i32 {
    let Some(face) = emitting_face(&*host, level, pos) else {
        return 0;
    };
    let [dx, dy, dz] = face.normal();
    let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
    let Some(target) = level.capability(&mut *host, &ENERGY, at, Some(face.opposite())) else {
        return 0;
    };
    let stored = to_i32(target.amount(&mut *host));
    let room = to_i32(target.capacity(&mut *host)).saturating_sub(stored);
    let offer = state.output_offer(room, max_output);
    if offer == 0 {
        return 0;
    }
    // One transaction, so an acceptor that over-answers moves nothing at all.
    let accepted = host
        .transaction(|host, tx| Ok::<u32, ()>(target.insert(host, tx, to_u32(offer))))
        .map_or(0, to_i32);
    state.emit(accepted)
}

/// `TileEntityGenerator.setActive`: the block state's `active` property
/// follows whether this tick burned. A no-op when unchanged.
fn sync_active(host: &mut dyn ServerHost, pos: [i32; 3], active: bool) {
    let _ = host.set_block_property(pos, "active", if active { "true" } else { "false" });
}

/// Publish the block's outline and collision from its block entity
/// (`shapes_from_block_entity`): upstream's `AttributeCustomShape` over
/// `BlockShapes.GAS_BURNING_GENERATOR`, rotated with the block's `facing` as
/// the model is.
fn publish_gas_shape(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let facing = match level.block_property(&*host, pos, "facing") {
        Some(name) => HorizontalFacing::of(&name),
        None => HorizontalFacing::North,
    };
    let boxes = gas_burning_generator_shape(facing);
    crate::publish_shape(host, level, pos, &boxes);
}

/// What `/mekanismgenerators info` prints about one gas generator.
pub(crate) struct Sight {
    pub(crate) id: String,
    pub(crate) pos: [i32; 3],
    pub(crate) energy: i32,
    pub(crate) gas: i32,
    pub(crate) gas_type: Option<GasFuel>,
    pub(crate) burn: Burn,
    pub(crate) produced: i32,
    pub(crate) used: i32,
    pub(crate) burning: bool,
    pub(crate) facing: Option<String>,
}

impl Sight {
    /// The report line, with the world time it was taken at: `t=` is what the
    /// in-game check uses to prove a reply is fresh.
    pub(crate) fn line(&self, t: i64) -> String {
        let gas = self.gas_type.map_or("none", GasFuel::id);
        let facing = self.facing.as_deref().unwrap_or("unknown");
        format!(
            "{} at {},{},{}: {}/{} FE, gas {gas} {}/{} mB, burn {}/{}, rate {} FE/t, \
             producing {} FE/t, used {}, burning {}, facing {facing}, t={t}",
            self.id,
            self.pos[0],
            self.pos[1],
            self.pos[2],
            self.energy,
            GAS_CAPACITY,
            self.gas,
            GAS_TANK_CAPACITY,
            self.burn.ticks,
            self.burn.max_ticks,
            self.burn.rate,
            self.produced,
            self.used,
            self.burning,
        )
    }
}

/// `/mekanismgenerators info <pos>`: the report line, or `None` when no gas
/// generator stands there.
pub(crate) fn info_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let level = host.level(host.dimension())?;
    let id = level.block(&*host, pos)?.id(&*host);
    if id != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let saved = Tag::Compound(entity.data(&*host)?);
    let sight = Sight {
        id,
        pos,
        energy: int(&saved, "energy"),
        gas: int(&saved, "gas"),
        gas_type: fuel(&saved),
        burn: Burn {
            ticks: int(&saved, "burn"),
            max_ticks: int(&saved, "max_burn"),
            rate: int(&saved, "rate"),
        },
        produced: int(&saved, "produced"),
        used: int(&saved, "used"),
        burning: int(&saved, "burning") != 0,
        facing: level.block_property(&*host, pos, "facing"),
    };
    Some(sight.line(level.game_time(&*host).unwrap_or(0)))
}

/// `/mekanismgenerators energy <amount> <pos>`: set the buffer's amount, the
/// harness control the in-game check uses. Answers with the amount stored, or
/// `None` when no gas generator stands there.
pub(crate) fn set_energy(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> Option<i32> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let energy = amount.clamp(0, GAS_CAPACITY);
    let mut patch = Compound::new();
    patch.insert("energy".into(), Tag::Int(energy));
    entity.merge_data(host, patch).ok().map(|_| energy)
}

/// `/mekanismgenerators gas <amount> <pos> [chemical]`: set the tank's
/// contents, the harness control the in-game check uses (the chemical item
/// path does not exist here). Answers the stored amount and the chemical id,
/// or `None` when no gas generator stands there.
pub(crate) fn set_gas(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    amount: i32,
    chemical: Option<GasFuel>,
) -> Option<(i32, &'static str)> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let fuel = chemical.unwrap_or(GasFuel::Ethene);
    let gas = amount.clamp(0, GAS_TANK_CAPACITY);
    let mut patch = Compound::new();
    patch.insert("gas".into(), Tag::Int(gas));
    patch.insert("gas_type".into(), Tag::String(fuel.id().into()));
    patch.insert("burn".into(), Tag::Int(0));
    entity
        .merge_data(host, patch)
        .ok()
        .map(|_| (gas, fuel.id()))
}

/// The generator's behaviour: a block entity, ticked on the server.
pub(crate) struct GasGeneratorPart;

#[mod_api::horizon_part]
impl BlockPart for GasGeneratorPart {
    /// `BlockBehaviour.hasAnalogOutputSignal`: upstream's gas generator block
    /// declares a comparator output (on its chemical tank).
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        if level.state_block(event.state) == Some(GENERATOR) {
            event.output = true;
        }
    }

    /// `BlockState.getAnalogOutputSignal`: the tank strength the tick last
    /// mirrored for this position.
    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        if level.state_block(event.state) == Some(GENERATOR) {
            event.output = crate::signal::signal_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for GasGeneratorPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks. Never clear a value an earlier mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: run the gas rule, emit from the front side, mirror
    /// `active` and the tank's comparator strength. The payload is left
    /// `Changed` only when something moved.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let before = read(&saved);
        // An `Unchanged` reply discards this tick's compound write at this pin
        // (measured in the solar slice), so a tick whose report fields
        // changed must not reply `Unchanged` even when the state did not.
        let old_produced = int(&saved, "produced");
        let old_burning = int(&saved, "burning") != 0;
        let mut state = before;
        let tick = state.tick();
        if let Some(level) = host.level(host.dimension()) {
            let max_output = state.max_output(tick.produced);
            emit_front(host, level, pos, &mut state, max_output);
            sync_active(host, pos, tick.active);
            publish_gas_shape(host, level, pos);
            crate::signal::publish(host, level, pos, gas_comparator_strength(state.gas));
        }
        write(&mut saved, &state, tick);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if state == before && tick.produced == old_produced && tick.active == old_burning {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::HYDROGEN_FUEL;

    #[test]
    fn the_gas_buffer_is_200000_and_output_only() {
        let buffer = battery();
        assert_eq!(buffer.capacity, GAS_CAPACITY, "1,000 x hydrogen's density");
        assert_eq!(buffer.max_insert, 0, "nothing may fill it: output only");
        assert_eq!(
            buffer.max_extract, 400,
            "2 x hydrogen's 200 FE/t (updateMaxOutputRaw)"
        );
        assert_eq!(buffer.insert_faces, [false; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_tick_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = Tag::Compound(Compound::new());
        let mut state = GasGenerator::new();
        state.set_tank(500, GasFuel::Hydrogen);
        let tick = state.tick();
        write(&mut saved, &state, tick);
        assert_eq!(read(&saved), state, "the buffer, tank and burn round-trip");
        assert_eq!(
            saved.get("energy"),
            Some(&Tag::Int(state.energy)),
            "the buffer is the int `energy` the energy capability reads"
        );
        assert_eq!(saved.get("gas"), Some(&Tag::Int(state.gas)));
        assert_eq!(
            saved.get("rate"),
            Some(&Tag::Int(HYDROGEN_FUEL.energy_per_tick))
        );
        assert_eq!(saved.get("burning"), Some(&Tag::Int(1)));
    }

    #[test]
    fn the_emit_cap_doubles_the_hydrogen_floor_or_this_tick() {
        let generator = GasGenerator::new();
        assert_eq!(generator.max_output(0), 400, "the base is hydrogen's 200");
        assert_eq!(generator.max_output(705 * 256), 705 * 256 * 2);
    }

    #[test]
    fn the_info_line_is_the_one_the_e2e_asserts() {
        let sight = Sight {
            id: GENERATOR.to_owned(),
            pos: [24, 100, 4],
            energy: 700,
            gas: 1_000,
            gas_type: Some(GasFuel::Ethene),
            burn: Burn {
                ticks: 3,
                max_ticks: 40,
                rate: 705,
            },
            produced: 705,
            used: 1,
            burning: true,
            facing: Some("north".to_owned()),
        };
        assert_eq!(
            sight.line(42),
            "mekanismgenerators:gas_burning_generator at 24,100,4: 700/200000 FE, gas \
             mekanism:ethene 1000/18000 mB, burn 3/40, rate 705 FE/t, producing 705 FE/t, used 1, \
             burning true, facing north, t=42"
        );
    }
}
