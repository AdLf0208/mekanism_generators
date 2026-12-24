//! The Wind Generator's glue: the block entity Part, the block's energy
//! declaration, the saved state and its share of the
//! `/mekanismgenerators info|energy` command bodies.
//!
//! The rule lives in [`crate::runtime`]: generation interpolates between
//! 60 and 480 FE/t by the height four above the block (clamped to the
//! config Y range inside the world's logical ceiling), and is zero when
//! that cell holds fluid, does not see the sky, or the dimension is on the
//! no-wind blacklist. This file reads the level those inputs from, ticks,
//! and writes the result back, emitting from the front and bottom faces as
//! upstream's `ENERGY_SIDES = {FRONT, BOTTOM}` does.
use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, Compound, Direction, ENERGY, Host, HostTransaction, LevelRef,
    LevelSide, ModEnergyBuffer, ServerHost, Tag,
};

use crate::runtime::{
    HorizontalFacing, WIND_CAPACITY, WIND_GENERATION_MAX, WIND_MAX_OUTPUT, WindEnvironment,
    WindGenerator, split_emit, wind_generator_shape, wind_max_y, wind_min_y,
};

/// The slice's third block; the block entity type declared for it carries
/// the same name.
pub(crate) const GENERATOR: &str = "mekanismgenerators:wind_generator";

/// The block entity type's path, in this mod's namespace.
const GENERATOR_TYPE: &str = "wind_generator";

/// Dimensions on Mekanism's `NO_WIND` tag, by id: the pin has no
/// dimension-tag read, so the vanilla ids stand in for the tag (the heat
/// generator's nether test does the same for `ultraWarm`).
const NO_WIND_DIMENSIONS: [&str; 2] = ["minecraft:the_nether", "minecraft:the_end"];

/// The block entity type declared for the generator, built in `Hooks::register`.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(GENERATOR_TYPE)
        .blocks(&[GENERATOR_TYPE])
        .build()
}

/// The generator's FE buffer: 200,000 FE that a side may drain, and nothing
/// may fill (upstream's buffer is output-only). The declared extract rate
/// is the doubled max generation (2 x 480 = 960 FE/t), upstream's
/// `getMaxOutput` for this generator.
pub(crate) fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: WIND_CAPACITY,
        max_insert: 0,
        max_extract: WIND_MAX_OUTPUT,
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

/// The generator saved in a block entity's compound.
pub(crate) fn read(saved: &Tag) -> WindGenerator {
    WindGenerator::from_saved(int(saved, "energy"))
}

/// Write the tick's result back: the buffer's amount (`energy`, the int the
/// energy capability reads) and the fields `/mekanismgenerators info`
/// reports for this tick (`produced`, `above`, `miny`, `maxy`).
fn write(
    saved: &mut Tag,
    state: &WindGenerator,
    produced: i32,
    above: i32,
    min_y: i32,
    max_y: i32,
) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    nbt.insert("energy".into(), Tag::Int(state.energy));
    nbt.insert("produced".into(), Tag::Int(produced));
    nbt.insert("above".into(), Tag::Int(above));
    nbt.insert("miny".into(), Tag::Int(min_y));
    nbt.insert("maxy".into(), Tag::Int(max_y));
}

/// What `/mekanismgenerators info` prints about one wind generator.
pub(crate) struct Sight {
    pub(crate) id: String,
    pub(crate) pos: [i32; 3],
    pub(crate) energy: i32,
    pub(crate) produced: i32,
    pub(crate) above: i32,
    pub(crate) min_y: i32,
    pub(crate) max_y: i32,
    pub(crate) facing: Option<String>,
}

impl Sight {
    /// The report line, with the world time it was taken at: `t=` is what the
    /// in-game check uses to prove a reply is fresh. `above`, `miny` and
    /// `maxy` are the last tick's clamped interpolation heights, so the
    /// check can recompute the jar's exact generation for that height.
    pub(crate) fn line(&self, t: i64) -> String {
        let facing = self.facing.as_deref().unwrap_or("unknown");
        format!(
            "{} at {},{},{}: {}/{} FE, producing {} FE/t, above {}, miny {}, maxy {}, \
             facing {facing}, t={t}",
            self.id,
            self.pos[0],
            self.pos[1],
            self.pos[2],
            self.energy,
            WIND_CAPACITY,
            self.produced,
            self.above,
            self.min_y,
            self.max_y,
        )
    }
}

/// `/mekanismgenerators info <pos>` for a wind generator, or `None` when no
/// wind generator stands there.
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
        above: int(&saved, "above"),
        min_y: int(&saved, "miny"),
        max_y: int(&saved, "maxy"),
        facing: level.block_property(&*host, pos, "facing"),
    };
    Some(sight.line(level.game_time(&*host).unwrap_or(0)))
}

/// `/mekanismgenerators energy <amount> <pos>`: set the buffer's amount, the
/// harness control the in-game check uses. Answers with the amount stored,
/// or `None` when no wind generator stands there.
pub(crate) fn set_energy(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> Option<i32> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let energy = amount.clamp(0, WIND_CAPACITY);
    let mut patch = Compound::new();
    patch.insert("energy".into(), Tag::Int(energy));
    entity.merge_data(host, patch).ok().map(|_| energy)
}

/// The level being ticked: the one in place. The height and sky reads
/// answer only on it, where a plain `host.level(host.dimension())` handle
/// reads `None` during a block-entity tick (the solar generator's pattern
/// at this pin).
fn in_place_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
        .or_else(|| host.level(host.dimension()))
}

/// What the world offers the generator this tick, read from the level: the
/// build heights and logical height, whether the cell four above sees the
/// sky and holds no fluid, and whether the dimension is blacklisted. A
/// read that answers `None` makes its input fail closed (no sky seen),
/// except the fluid read: vanilla answers the empty fluid outside the
/// build height, which is what a generator at the ceiling reads at +4.
fn environment(host: &dyn Host, level: Option<LevelRef>, pos: [i32; 3]) -> WindEnvironment {
    let above = [pos[0], pos[1] + 4, pos[2]];
    let (min_build_height, max_build_height, logical_height, can_see_sky_above, fluid_empty_above) =
        match level {
            Some(level) => {
                let (min_y, height) = level.height(host).unwrap_or((-64, 384));
                (
                    min_y,
                    min_y + height,
                    level.logical_height(host).unwrap_or(height),
                    level.can_see_sky(host, above).unwrap_or(false),
                    level
                        .fluid_state(host, above)
                        .is_none_or(|fluid| fluid.is_empty()),
                )
            }
            None => (-64, 320, 384, false, false),
        };
    WindEnvironment {
        y: pos[1],
        min_build_height,
        max_build_height,
        logical_height,
        can_see_sky_above,
        fluid_empty_above,
        blacklisted: NO_WIND_DIMENSIONS.contains(&host.dimension()),
    }
}

/// The face a block state's `facing` names (the heat generator's reader).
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

/// Push the buffer into the neighbours on the wind generator's two emit
/// sides, as `TileEntityGenerator`'s `CableUtils.emit` does: it hands
/// `EmitUtils.sendToAcceptors` the doubled max output ONCE for all of
/// `ENERGY_SIDES`, and that total is split fairly across the acceptor
/// handlers (480 each when both sides accept, the whole 960 when one does,
/// the excess moving to the other side when one has less room).
fn emit(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], state: &mut WindGenerator) {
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
    let total = state.output_offer(i32::MAX, WIND_MAX_OUTPUT);
    let shares = split_emit(total, &rooms);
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
/// follows whether this tick produced FE.
fn sync_active(host: &mut dyn ServerHost, pos: [i32; 3], active: bool) {
    let _ = host.set_block_property(pos, "active", if active { "true" } else { "false" });
}

/// Publish the block's outline and collision from its block entity
/// (`shapes_from_block_entity`): upstream's `AttributeCustomShape` over
/// `BlockShapes.WIND_GENERATOR`, rotated with the block's `facing` as the
/// model is (the solar generator's pattern).
fn publish_wind_shape(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let facing = match level.block_property(&*host, pos, "facing") {
        Some(name) => HorizontalFacing::of(&name),
        None => HorizontalFacing::North,
    };
    let boxes = wind_generator_shape(facing);
    crate::publish_shape(host, level, pos, &boxes);
}

/// The generator's behaviour: a block entity, ticked on the server.
pub(crate) struct WindGeneratorPart;

#[mod_api::horizon_part]
impl BlockPart for WindGeneratorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for WindGeneratorPart {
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

    /// One server tick: read the heights and the +4 cell, run the wind
    /// tick, emit front and down. The payload is left `Changed` only when
    /// the buffer or a reported field moved, so an idle generator does not
    /// dirty its chunk every tick.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let before = read(&saved);
        // The readout fields the last persisted tick wrote. An `Unchanged`
        // reply discards this tick's write at this pin (measured on the
        // solar generator), so a tick whose production or heights flipped
        // must not reply `Unchanged`.
        let old_produced = int(&saved, "produced");
        let old_above = int(&saved, "above");
        let old_miny = int(&saved, "miny");
        let old_maxy = int(&saved, "maxy");
        let mut state = before;
        let level = in_place_level(host);
        let environment = environment(host, level, pos);
        let tick = state.tick(environment);
        if let Some(level) = level {
            emit(host, level, pos, &mut state);
            sync_active(host, pos, tick.active());
            publish_wind_shape(host, level, pos);
        }
        let above = crate::runtime::wind_above_y(&environment);
        let min_y = wind_min_y(&environment);
        let max_y = wind_max_y(&environment);
        write(&mut saved, &state, tick.produced, above, min_y, max_y);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if state == before
            && tick.produced == old_produced
            && above == old_above
            && min_y == old_miny
            && max_y == old_maxy
        {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The doubled max generation the emit sides offer (`getMaxOutput`).
const _: () = assert!(WIND_MAX_OUTPUT == WIND_GENERATION_MAX * 2);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wind_buffer_is_200000_and_output_only() {
        let buffer = battery();
        assert_eq!(buffer.capacity, WIND_CAPACITY, "storage.windGenerator");
        assert_eq!(buffer.max_insert, 0, "nothing may fill it: output only");
        assert_eq!(buffer.max_extract, 960, "twice the 480 FE/t max generation");
        assert_eq!(buffer.insert_faces, [false; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_tick_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = Tag::Compound(Compound::new());
        let state = WindGenerator::from_saved(34_600);
        write(&mut saved, &state, 173, 104, 24, 319);
        assert_eq!(read(&saved), state, "the buffer round-trips");
        assert_eq!(
            saved.get("energy"),
            Some(&Tag::Int(34_600)),
            "the buffer is the int `energy` the energy capability reads"
        );
        assert_eq!(saved.get("produced"), Some(&Tag::Int(173)));
        assert_eq!(saved.get("above"), Some(&Tag::Int(104)));
        assert_eq!(saved.get("miny"), Some(&Tag::Int(24)));
        assert_eq!(saved.get("maxy"), Some(&Tag::Int(319)));
    }

    #[test]
    fn the_info_line_is_the_one_the_e2e_asserts() {
        let sight = Sight {
            id: GENERATOR.to_owned(),
            pos: [12, 100, 8],
            energy: 34_600,
            produced: 173,
            above: 104,
            min_y: 24,
            max_y: 319,
            facing: Some("north".to_owned()),
        };
        assert_eq!(
            sight.line(42),
            "mekanismgenerators:wind_generator at 12,100,8: 34600/200000 FE, producing 173 FE/t, \
             above 104, miny 24, maxy 319, facing north, t=42"
        );
    }
}
