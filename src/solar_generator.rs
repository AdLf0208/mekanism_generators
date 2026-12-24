//! The Solar Generator's glue: the block entity Part, the block's energy
//! declaration, the saved state and its share of the
//! `/mekanismgenerators info|energy` command bodies.
//!
//! The rule lives in [`crate::runtime`]: production is
//! `trunc(50 x sun brightness x generation multiplier)` when the generator
//! sees the sun (sky light in the dimension, `sky_darken < 4`, and open sky
//! above), a fifth of the biome peak while it rains or thunders, into a
//! 96,000 FE buffer. This file reads the level those inputs from, ticks, and
//! writes the result back, emitting from the bottom face as upstream's
//! `ENERGY_SIDES = {RelativeSide.BOTTOM}` does.
use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, Compound, Direction, ENERGY, Host, HostTransaction, LevelRef,
    LevelSide, ModEnergyBuffer, ServerHost, Tag,
};

use crate::runtime::{
    HorizontalFacing, SOLAR_CAPACITY, SOLAR_GENERATION, SolarEnvironment, SolarGenerator,
    solar_generator_shape, solar_max_output, solar_peak_multiplier,
};

/// The slice's second block; the block entity type declared for it carries
/// the same name.
pub(crate) const GENERATOR: &str = "mekanismgenerators:solar_generator";

/// The block entity type's path, in this mod's namespace.
const GENERATOR_TYPE: &str = "solar_generator";

/// The block entity type declared for the generator, built in `Hooks::register`.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(GENERATOR_TYPE)
        .blocks(&[GENERATOR_TYPE])
        .build()
}

/// The generator's FE buffer: 96,000 FE that a side may drain, and nothing
/// may fill (upstream's buffer is output-only). The declared extract rate is
/// the doubled peak at a peak multiplier of 1 (2 x 50 = 100 FE/t); the push
/// below applies the biome's own doubled peak each tick.
pub(crate) fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: SOLAR_CAPACITY,
        max_insert: 0,
        max_extract: SOLAR_GENERATION * 2,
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

/// A saved double (`Tag::Double` holds IEEE bits), `default` when absent.
fn double(saved: &Tag, key: &str, default: f64) -> f64 {
    match saved.get(key) {
        Some(Tag::Double(bits)) => f64::from_bits(*bits),
        _ => default,
    }
}

/// The generator saved in a block entity's compound.
pub(crate) fn read(saved: &Tag) -> SolarGenerator {
    SolarGenerator::from_saved(int(saved, "energy"))
}

/// Write the tick's result back: the buffer's amount (`energy`, the int the
/// energy capability reads) and the fields `/mekanismgenerators info`
/// reports for this tick (`produced`, `sees`, `peak`, `day`).
fn write(
    saved: &mut Tag,
    state: &SolarGenerator,
    produced: i32,
    sees_sun: bool,
    peak: f32,
    day: i64,
) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    nbt.insert("energy".into(), Tag::Int(state.energy));
    nbt.insert("produced".into(), Tag::Int(produced));
    nbt.insert("sees".into(), Tag::Int(i32::from(sees_sun)));
    nbt.insert("peak".into(), Tag::Double(f64::from(peak).to_bits()));
    nbt.insert("day".into(), Tag::Double((day as f64).to_bits()));
}

/// What `/mekanismgenerators info` prints about one solar generator.
pub(crate) struct Sight {
    pub(crate) id: String,
    pub(crate) pos: [i32; 3],
    pub(crate) energy: i32,
    pub(crate) produced: i32,
    pub(crate) sees_sun: bool,
    pub(crate) peak: f32,
    pub(crate) day_time: i64,
    pub(crate) facing: Option<String>,
}

impl Sight {
    /// The report line, with the world time it was taken at: `t=` is what the
    /// in-game check uses to prove a reply is fresh. `peak` and `day` are the
    /// last tick's biome peak multiplier and overworld clock, so the check
    /// can recompute the jar's production for that tick.
    pub(crate) fn line(&self, t: i64) -> String {
        let facing = self.facing.as_deref().unwrap_or("unknown");
        format!(
            "{} at {},{},{}: {}/{} FE, producing {} FE/t, sees_sun {}, peak {:.6}, day {}, \
             facing {facing}, t={t}",
            self.id,
            self.pos[0],
            self.pos[1],
            self.pos[2],
            self.energy,
            SOLAR_CAPACITY,
            self.produced,
            self.sees_sun,
            self.peak,
            self.day_time,
        )
    }
}

/// `/mekanismgenerators info <pos>` for a solar generator, or `None` when no
/// solar generator stands there.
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
        produced: int(&saved, "produced"),
        sees_sun: int(&saved, "sees") != 0,
        peak: double(&saved, "peak", 1.0) as f32,
        day_time: double(&saved, "day", 0.0) as i64,
        facing: level.block_property(&*host, pos, "facing"),
    };
    Some(sight.line(level.game_time(&*host).unwrap_or(0)))
}

/// `/mekanismgenerators energy <amount> <pos>`: set the buffer's amount, the
/// harness control the in-game check uses. Answers with the amount stored,
/// or `None` when no solar generator stands there.
pub(crate) fn set_energy(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> Option<i32> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let energy = amount.clamp(0, SOLAR_CAPACITY);
    let mut patch = Compound::new();
    patch.insert("energy".into(), Tag::Int(energy));
    entity.merge_data(host, patch).ok().map(|_| energy)
}

/// The level being ticked: the one in place. The sky reads (`day_time`,
/// `can_see_sky`, `biome_at`) answer only on it, where a plain
/// `host.level(host.dimension())` handle reads `None` during a block-entity
/// tick (the `extended_industrialization` panel pattern at this pin).
fn in_place_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
        .or_else(|| host.level(host.dimension()))
}

/// What the sky offers the generator this tick, read from the level: the
/// overworld clock, the rain and thunder levels and states, the sky darken,
/// whether open sky reaches the block and the dimension has a sky, and the
/// biome climate at the block. A read that answers `None` (an unloaded
/// column, a stale handle) makes the sun unseen, so the generator makes
/// nothing that tick rather than guessing.
fn environment(host: &dyn Host, level: Option<LevelRef>, pos: [i32; 3]) -> SolarEnvironment {
    let (day_time, rain_level, thunder_level, sky_darken, can_see_sky, has_skylight) = match level {
        Some(level) => (
            level.day_time(host).unwrap_or(0),
            level.weather(host).map_or(0.0, |(rain, _)| rain),
            level.weather(host).map_or(0.0, |(_, thunder)| thunder),
            level.get_sky_darken(host).unwrap_or(4),
            // Read at the cell above, as the powah and
            // extended-industrialization panels do: at this block's own
            // cell the pin's sky-light read answers false even under
            // open sky (measured by probe, see notes.md).
            level
                .can_see_sky(host, [pos[0], pos[1] + 1, pos[2]])
                .unwrap_or(false),
            level
                .dimension_type(host)
                .is_some_and(|kind| kind.has_skylight),
        ),
        None => (0, 0.0, 0.0, 4, false, false),
    };
    let (raining, thundering) = match level {
        Some(level) => (
            level.is_raining(host).unwrap_or(false),
            level.is_thundering(host).unwrap_or(false),
        ),
        None => (false, false),
    };
    // The biome's base climate (temperature, downfall, precipitation). The
    // pin reports the base temperature, where upstream reads the
    // height-adjusted one; recorded as a deviation in notes.md.
    let (temperature, downfall, has_precipitation) = level
        .and_then(|level| level.biome_at(host, pos))
        .and_then(|biome| level.and_then(|l| l.biome_properties(host, &biome)))
        .map_or((0.8, 0.0, false), |climate| {
            (
                climate.temperature,
                climate.downfall,
                climate.has_precipitation,
            )
        });
    SolarEnvironment {
        day_time,
        rain_level,
        thunder_level,
        sky_darken,
        can_see_sky,
        has_skylight,
        temperature,
        downfall,
        has_precipitation,
        raining,
        thundering,
    }
}

/// A capability's amount as the runtime's `i32`.
fn to_i32(amount: u32) -> i32 {
    i32::try_from(amount).unwrap_or(i32::MAX)
}

/// A wanted amount as the capability's `u32`.
fn to_u32(amount: i32) -> u32 {
    u32::try_from(amount.max(0)).unwrap_or(0)
}

/// Push the buffer into the block below, as `TileEntityGenerator`'s
/// `CableUtils.emit` does on the solar generator's one `BOTTOM` side: at
/// most the doubled biome peak a tick, only what the acceptor takes.
fn emit_down(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &mut SolarGenerator,
    max_output: i32,
) -> i32 {
    let at = [pos[0], pos[1] - 1, pos[2]];
    let Some(target) = level.capability(&mut *host, &ENERGY, at, Some(Direction::Up)) else {
        return 0;
    };
    let stored = to_i32(target.amount(&mut *host));
    let room = to_i32(target.capacity(&mut *host)).saturating_sub(stored);
    let offer = state.output_offer(room, max_output);
    if offer == 0 {
        return 0;
    }
    let accepted = host
        .transaction(|host, tx| Ok::<u32, ()>(target.insert(host, tx, to_u32(offer))))
        .map_or(0, to_i32);
    state.emit(accepted)
}

/// `TileEntityGenerator.setActive`: the block state's `active` property
/// follows whether this tick saw the sun and produced FE.
fn sync_active(host: &mut dyn ServerHost, pos: [i32; 3], active: bool) {
    let _ = host.set_block_property(pos, "active", if active { "true" } else { "false" });
}

/// Publish the block's outline and collision from its block entity
/// (`shapes_from_block_entity`): upstream's `AttributeCustomShape` over
/// `BlockShapes.SOLAR_GENERATOR`, rotated with the block's `facing` as the
/// model is (the heat generator's pattern). `block_entity_identity` answers
/// during the entity's own tick, where `block_entity` does not; the
/// published shapes land when the tick puts the entity back, and the same
/// boxes again change nothing (the pin's `set_shapes` contract).
fn publish_solar_shape(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let facing = match level.block_property(&*host, pos, "facing") {
        Some(name) => HorizontalFacing::of(&name),
        None => HorizontalFacing::North,
    };
    let boxes = solar_generator_shape(facing);
    crate::publish_shape(host, level, pos, &boxes);
}

/// The generator's behaviour: a block entity, ticked on the server.
pub(crate) struct SolarGeneratorPart;

#[mod_api::horizon_part]
impl BlockPart for SolarGeneratorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SolarGeneratorPart {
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

    /// One server tick: read the sky, run the solar tick, emit downward.
    /// The payload is left `Changed` only when the buffer, the production or
    /// the sun-seen state moved, so an idle
    /// generator at night does not dirty its chunk every tick.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let before = read(&saved);
        // The readout fields the last persisted tick wrote. An `Unchanged`
        // reply discards this tick's write at this pin (measured), so a tick
        // whose production or sun-seen flipped must not reply `Unchanged`
        // even when the buffer itself did not move (nightfall, a roof going
        // on): the stored `produced` would otherwise freeze at its last
        // producing value.
        let old_produced = int(&saved, "produced");
        let old_sees = int(&saved, "sees") != 0;
        let mut state = before;
        let level = in_place_level(host);
        let environment = environment(host, level, pos);
        let tick = state.tick(environment);
        if let Some(level) = level {
            emit_down(host, level, pos, &mut state, solar_max_output(&environment));
            sync_active(host, pos, tick.active());
            // The block's own shape, from the block entity: the declared
            // `shapes_from_block_entity` publishes what this tick hands it.
            publish_solar_shape(host, level, pos);
        }
        let peak = solar_peak_multiplier(
            environment.temperature,
            environment.downfall,
            environment.has_precipitation,
        );
        write(
            &mut saved,
            &state,
            tick.produced,
            tick.sees_sun,
            peak,
            environment.day_time,
        );
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if state == before && tick.produced == old_produced && tick.sees_sun == old_sees {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_solar_buffer_is_96000_and_output_only() {
        let buffer = battery();
        assert_eq!(buffer.capacity, SOLAR_CAPACITY, "storage.solarGenerator");
        assert_eq!(buffer.max_insert, 0, "nothing may fill it: output only");
        assert_eq!(buffer.max_extract, 100, "twice the 50 FE/t peak at peak 1");
        assert_eq!(buffer.insert_faces, [false; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_tick_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = Tag::Compound(Compound::new());
        let state = SolarGenerator::from_saved(4_400);
        write(&mut saved, &state, 44, true, 0.88, 6_001);
        assert_eq!(read(&saved), state, "the buffer round-trips");
        assert_eq!(
            saved.get("energy"),
            Some(&Tag::Int(4_400)),
            "the buffer is the int `energy` the energy capability reads"
        );
        assert_eq!(saved.get("produced"), Some(&Tag::Int(44)));
        assert_eq!(saved.get("sees"), Some(&Tag::Int(1)));
        assert_eq!(double(&saved, "peak", 0.0) as f32, 0.88f32);
        assert_eq!(double(&saved, "day", 0.0) as i64, 6_001);
    }

    #[test]
    fn the_info_line_is_the_one_the_e2e_asserts() {
        let sight = Sight {
            id: GENERATOR.to_owned(),
            pos: [8, 100, 8],
            energy: 4_400,
            produced: 44,
            sees_sun: true,
            peak: 0.88,
            day_time: 6_001,
            facing: Some("north".to_owned()),
        };
        assert_eq!(
            sight.line(42),
            "mekanismgenerators:solar_generator at 8,100,8: 4400/96000 FE, producing 44 FE/t, \
             sees_sun true, peak 0.880000, day 6001, facing north, t=42"
        );
    }
}
