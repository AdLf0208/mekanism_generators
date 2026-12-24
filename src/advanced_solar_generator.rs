//! The Advanced Solar Generator's glue: the block entity Part, the block's
//! energy declaration, the saved state and its share of the
//! `/mekanismgenerators info|energy` command bodies.
//!
//! The rule lives in [`crate::runtime`]: nine check cells in the layer two
//! above the block (the centre and the eight around it) each read their
//! biome peak and whether they see the sun; the generator sees the sun
//! when more than four cells do, and production is
//! `trunc(300 x sun brightness x average generation multiplier)` into a
//! 200,000 FE buffer. This file reads the level those inputs from, ticks,
//! and writes the result back, emitting from the front and bottom faces as
//! upstream's `ENERGY_SIDES = {FRONT, BOTTOM}` does: one doubled-average-peak
//! total split fairly across the acceptors on those faces.
use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, Compound, Direction, ENERGY, Host, HostTransaction, LevelRef,
    LevelSide, ModEnergyBuffer, ServerHost, Tag,
};

use crate::runtime::{
    ADVANCED_SOLAR_CAPACITY, ADVANCED_SOLAR_CELLS, ADVANCED_SOLAR_GENERATION, AdvancedSolarCell,
    AdvancedSolarEnvironment, AdvancedSolarGenerator, HorizontalFacing,
    advanced_cell_generation_multiplier, advanced_max_output, advanced_peak_multiplier,
    advanced_seeing_cells, advanced_solar_shape, solar_peak_multiplier,
};

/// The advanced block; the block entity type declared for it carries the
/// same name.
pub(crate) const GENERATOR: &str = "mekanismgenerators:advanced_solar_generator";

/// The block entity type's path, in this mod's namespace.
const GENERATOR_TYPE: &str = "advanced_solar_generator";

/// The nine check cells' offsets from the block, centre first then the
/// ring in `TileEntityAdvancedSolarGenerator.recheckSettings` order, all
/// in the layer two above the block.
const CELL_OFFSETS: [[i32; 2]; ADVANCED_SOLAR_CELLS] = [
    [0, 0],
    [-1, -1],
    [-1, 0],
    [-1, 1],
    [0, -1],
    [0, 1],
    [1, -1],
    [1, 0],
    [1, 1],
];

/// The block entity type declared for the generator, built in `Hooks::register`.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(GENERATOR_TYPE)
        .blocks(&[GENERATOR_TYPE])
        .build()
}

/// The generator's FE buffer: 200,000 FE that a side may drain, and
/// nothing may fill (upstream's buffer is output-only). The declared
/// extract rate is the doubled peak at an average peak multiplier of 1
/// (2 x 300 = 600 FE/t); the push below splits the nine cells' own
/// doubled average peak across the two emit sides each tick.
pub(crate) fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: ADVANCED_SOLAR_CAPACITY,
        max_insert: 0,
        max_extract: ADVANCED_SOLAR_GENERATION * 2,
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
pub(crate) fn read(saved: &Tag) -> AdvancedSolarGenerator {
    AdvancedSolarGenerator::from_saved(int(saved, "energy"))
}

/// Write the tick's result back: the buffer's amount (`energy`, the int
/// the energy capability reads) and the fields
/// `/mekanismgenerators info` reports for this tick (`produced`, `sees`,
/// `cells`, `peak`, `day`).
fn write(
    saved: &mut Tag,
    state: &AdvancedSolarGenerator,
    produced: i32,
    sees_sun: bool,
    seeing_cells: usize,
    peak: f32,
    day: i64,
) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    nbt.insert("energy".into(), Tag::Int(state.energy));
    nbt.insert("produced".into(), Tag::Int(produced));
    nbt.insert("sees".into(), Tag::Int(i32::from(sees_sun)));
    nbt.insert("cells".into(), Tag::Int(seeing_cells as i32));
    nbt.insert("peak".into(), Tag::Double(f64::from(peak).to_bits()));
    nbt.insert("day".into(), Tag::Double((day as f64).to_bits()));
}

/// What `/mekanismgenerators info` prints about one advanced generator.
pub(crate) struct Sight {
    pub(crate) id: String,
    pub(crate) pos: [i32; 3],
    pub(crate) energy: i32,
    pub(crate) produced: i32,
    pub(crate) sees_sun: bool,
    pub(crate) seeing_cells: usize,
    pub(crate) peak: f32,
    pub(crate) day_time: i64,
    pub(crate) facing: Option<String>,
}

impl Sight {
    /// The report line, with the world time it was taken at: `t=` is what
    /// the in-game check uses to prove a reply is fresh. `peak` (the
    /// nine cells' average peak), `cells` and `day` are the last tick's,
    /// so the check can recompute the jar's production for that tick
    /// when every cell sees the sun.
    pub(crate) fn line(&self, t: i64) -> String {
        let facing = self.facing.as_deref().unwrap_or("unknown");
        format!(
            "{} at {},{},{}: {}/{} FE, producing {} FE/t, sees_sun {}, cells {}/{}, \
             peak {:.6}, day {}, facing {facing}, t={t}",
            self.id,
            self.pos[0],
            self.pos[1],
            self.pos[2],
            self.energy,
            ADVANCED_SOLAR_CAPACITY,
            self.produced,
            self.sees_sun,
            self.seeing_cells,
            ADVANCED_SOLAR_CELLS,
            self.peak,
            self.day_time,
        )
    }
}

/// `/mekanismgenerators info <pos>` for an advanced generator, or `None`
/// when no advanced generator stands there.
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
        seeing_cells: int(&saved, "cells").max(0) as usize,
        peak: double(&saved, "peak", 1.0) as f32,
        day_time: double(&saved, "day", 0.0) as i64,
        facing: level.block_property(&*host, pos, "facing"),
    };
    Some(sight.line(level.game_time(&*host).unwrap_or(0)))
}

/// `/mekanismgenerators energy <amount> <pos>`: set the buffer's amount,
/// the harness control the in-game check uses. Answers with the amount
/// stored, or `None` when no advanced generator stands there.
pub(crate) fn set_energy(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> Option<i32> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let energy = amount.clamp(0, ADVANCED_SOLAR_CAPACITY);
    let mut patch = Compound::new();
    patch.insert("energy".into(), Tag::Int(energy));
    entity.merge_data(host, patch).ok().map(|_| energy)
}

/// Whether one check cell sees the sun, upstream's
/// `AdvancedSolarCheck.recheckCanSeeSun`: sky light in the dimension and
/// an undarkened sky, then an empty fluid state at the cell with open
/// sky there, or (fluid at the cell) open sky at the cell above with no
/// fluid there. The jar's last clause also reads the block above's
/// light-block opacity, for which the pin has no read (recorded in
/// notes.md); the fluid-empty read stands in for its liquid test. A
/// read that answers `None` fails closed.
fn cell_sees_sun(
    host: &dyn Host,
    level: Option<LevelRef>,
    cell: [i32; 3],
    sky_darken: i32,
    has_skylight: bool,
) -> bool {
    if !has_skylight || sky_darken >= 4 {
        return false;
    }
    let Some(level) = level else {
        return false;
    };
    if level
        .fluid_state(host, cell)
        .is_none_or(|fluid| fluid.is_empty())
    {
        return level.can_see_sky(host, cell).unwrap_or(false);
    }
    let above = [cell[0], cell[1] + 1, cell[2]];
    level.can_see_sky(host, above).unwrap_or(false)
        && level
            .fluid_state(host, above)
            .is_none_or(|fluid| fluid.is_empty())
}

/// What the sky offers the generator this tick: the overworld clock, the
/// weather, and the nine cells in the layer two above the block, each
/// with its biome peak (the pin's base climate, as on the basic solar)
/// and its sun-seen state. A biome read that answers `None` falls back
/// to the basic solar's neutral climate; a sky read that answers
/// `None` makes the cell unseen.
fn environment(
    host: &dyn Host,
    level: Option<LevelRef>,
    pos: [i32; 3],
) -> AdvancedSolarEnvironment {
    let (day_time, rain_level, thunder_level, sky_darken, has_skylight) = match level {
        Some(level) => (
            level.day_time(host).unwrap_or(0),
            level.weather(host).map_or(0.0, |(rain, _)| rain),
            level.weather(host).map_or(0.0, |(_, thunder)| thunder),
            level.get_sky_darken(host).unwrap_or(4),
            level
                .dimension_type(host)
                .is_some_and(|kind| kind.has_skylight),
        ),
        None => (0, 0.0, 0.0, 4, false),
    };
    let (raining, thundering) = match level {
        Some(level) => (
            level.is_raining(host).unwrap_or(false),
            level.is_thundering(host).unwrap_or(false),
        ),
        None => (false, false),
    };
    let mut cells = [AdvancedSolarCell {
        peak: 1.0,
        can_see_sun: false,
        generation_multiplier: 0.0,
    }; ADVANCED_SOLAR_CELLS];
    for (cell, [dx, dz]) in cells.iter_mut().zip(CELL_OFFSETS) {
        let at = [pos[0] + dx, pos[1] + 2, pos[2] + dz];
        let (temperature, downfall, has_precipitation) = level
            .and_then(|level| level.biome_at(host, at))
            .and_then(|biome| level.and_then(|l| l.biome_properties(host, &biome)))
            .map_or((0.8, 0.0, false), |climate| {
                (
                    climate.temperature,
                    climate.downfall,
                    climate.has_precipitation,
                )
            });
        let peak = solar_peak_multiplier(temperature, downfall, has_precipitation);
        let can_see_sun = cell_sees_sun(host, level, at, sky_darken, has_skylight);
        *cell = AdvancedSolarCell {
            peak,
            can_see_sun,
            generation_multiplier: advanced_cell_generation_multiplier(
                peak,
                can_see_sun,
                has_precipitation,
                raining,
                thundering,
            ),
        };
    }
    AdvancedSolarEnvironment {
        day_time,
        rain_level,
        thunder_level,
        cells,
    }
}

/// The face a block state's `facing` names (the wind generator's reader).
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

/// A capability's amount as the runtime's `i32`.
fn to_i32(amount: u32) -> i32 {
    i32::try_from(amount).unwrap_or(i32::MAX)
}

/// A wanted amount as the capability's `u32`.
fn to_u32(amount: i32) -> u32 {
    u32::try_from(amount.max(0)).unwrap_or(0)
}

/// Push the buffer into the neighbours on the advanced generator's two
/// emit sides, as `TileEntityGenerator`'s `CableUtils.emit` does: it hands
/// `EmitUtils.sendToAcceptors` the doubled max output ONCE for all of
/// `ENERGY_SIDES`, and that total is split fairly across the acceptor
/// handlers (half each when both accept, the whole when one does, the
/// excess moving to the other side when one has less room).
fn emit(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &mut AdvancedSolarGenerator,
    max_output: i32,
) {
    // Upstream's ENERGY_SIDES order: front first, bottom second (the
    // remainder of an odd split goes to the earlier side).
    let mut sides: [Option<([i32; 3], Direction)>; 2] = [None, None];
    if let Some(face) = level
        .block_property(&*host, pos, "facing")
        .as_deref()
        .and_then(facing_of)
    {
        let [dx, dy, dz] = face.normal();
        sides[0] = Some(([pos[0] + dx, pos[1] + dy, pos[2] + dz], face));
    }
    sides[1] = Some(([pos[0], pos[1] - 1, pos[2]], Direction::Down));

    // Probe every acceptor's room first: the split is a decision over all
    // sides together, not one insert at a time.
    let mut rooms = [0_i32; 2];
    for (i, side) in sides.iter().enumerate() {
        let Some((at, from)) = side else { continue };
        if let Some(target) = level.capability(&mut *host, &ENERGY, *at, Some(from.opposite())) {
            let stored = to_i32(target.amount(&mut *host));
            rooms[i] = to_i32(target.capacity(&mut *host)).saturating_sub(stored);
        }
    }
    let shares = state.emit_shares(max_output, &rooms);
    for (i, side) in sides.iter().enumerate() {
        let Some((at, from)) = side else { continue };
        if shares[i] == 0 {
            continue;
        }
        let Some(target) = level.capability(&mut *host, &ENERGY, *at, Some(from.opposite())) else {
            continue;
        };
        let accepted = host
            .transaction(|host, tx| Ok::<u32, ()>(target.insert(host, tx, to_u32(shares[i]))))
            .map_or(0, to_i32);
        state.emit(accepted);
    }
}

/// `TileEntityGenerator.setActive`: the block state's `active` property
/// follows whether this tick saw the sun overall and produced FE.
fn sync_active(host: &mut dyn ServerHost, pos: [i32; 3], active: bool) {
    let _ = host.set_block_property(pos, "active", if active { "true" } else { "false" });
}

/// Publish the block's outline and collision from its block entity
/// (`shapes_from_block_entity`): upstream's `AttributeCustomShape` over
/// `BlockShapes.ADVANCED_SOLAR_GENERATOR`, rotated with the block's
/// `facing` as the model is. `block_entity_identity` answers during the
/// entity's own tick, where `block_entity` does not; the published shapes
/// land when the tick puts the entity back, and the same boxes again change
/// nothing (the pin's `set_shapes` contract).
fn publish_shape(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let facing = match level.block_property(&*host, pos, "facing") {
        Some(name) => HorizontalFacing::of(&name),
        None => HorizontalFacing::North,
    };
    let boxes = advanced_solar_shape(facing);
    crate::publish_shape(host, level, pos, &boxes);
}

/// The generator's behaviour: a block entity, ticked on the server.
pub(crate) struct AdvancedSolarGeneratorPart;

#[mod_api::horizon_part]
impl BlockPart for AdvancedSolarGeneratorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AdvancedSolarGeneratorPart {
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

    /// One server tick: read the nine cells, run the advanced tick, emit
    /// front and down. The payload is left `Changed` only when the
    /// buffer, the production, the sun-seen state or the seeing-cell
    /// count moved, so an idle generator does not dirty its chunk every
    /// tick (an `Unchanged` reply discards that tick's write at this pin).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let before = read(&saved);
        let old_produced = int(&saved, "produced");
        let old_sees = int(&saved, "sees") != 0;
        let old_cells = int(&saved, "cells");
        let mut state = before;
        let level = crate::in_place_level(host);
        let environment = environment(host, level, pos);
        let tick = state.tick(environment);
        if let Some(level) = level {
            emit(
                host,
                level,
                pos,
                &mut state,
                advanced_max_output(&environment),
            );
            sync_active(host, pos, tick.active());
            publish_shape(host, level, pos);
        }
        let seeing_cells = advanced_seeing_cells(&environment);
        let peak = advanced_peak_multiplier(&environment);
        write(
            &mut saved,
            &state,
            tick.produced,
            tick.sees_sun,
            seeing_cells,
            peak,
            environment.day_time,
        );
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if state == before
            && tick.produced == old_produced
            && tick.sees_sun == old_sees
            && seeing_cells as i32 == old_cells
        {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_advanced_buffer_is_200000_and_output_only() {
        let buffer = battery();
        assert_eq!(
            buffer.capacity, ADVANCED_SOLAR_CAPACITY,
            "storage.advancedSolarGenerator"
        );
        assert_eq!(buffer.max_insert, 0, "nothing may fill it: output only");
        assert_eq!(
            buffer.max_extract, 600,
            "twice the 300 FE/t peak at average peak 1"
        );
        assert_eq!(buffer.insert_faces, [false; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_tick_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = Tag::Compound(Compound::new());
        let state = AdvancedSolarGenerator::from_saved(26_400);
        write(&mut saved, &state, 264, true, 9, 0.88, 6_001);
        assert_eq!(read(&saved), state, "the buffer round-trips");
        assert_eq!(
            saved.get("energy"),
            Some(&Tag::Int(26_400)),
            "the buffer is the int `energy` the energy capability reads"
        );
        assert_eq!(saved.get("produced"), Some(&Tag::Int(264)));
        assert_eq!(saved.get("sees"), Some(&Tag::Int(1)));
        assert_eq!(saved.get("cells"), Some(&Tag::Int(9)));
        assert_eq!(double(&saved, "peak", 0.0) as f32, 0.88f32);
        assert_eq!(double(&saved, "day", 0.0) as i64, 6_001);
    }

    #[test]
    fn the_info_line_is_the_one_the_e2e_asserts() {
        let sight = Sight {
            id: GENERATOR.to_owned(),
            pos: [20, 100, 8],
            energy: 26_400,
            produced: 264,
            sees_sun: true,
            seeing_cells: 9,
            peak: 0.88,
            day_time: 6_001,
            facing: Some("north".to_owned()),
        };
        assert_eq!(
            sight.line(42),
            "mekanismgenerators:advanced_solar_generator at 20,100,8: 26400/200000 FE, \
             producing 264 FE/t, sees_sun true, cells 9/9, peak 0.880000, day 6001, \
             facing north, t=42"
        );
    }
}
