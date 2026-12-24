//! The Bio Generator's glue: the block entity Part, the block's container and
//! energy declarations, the saved state, the comparator mirror and its share
//! of the `/mekanismgenerators info|energy` command bodies.
//!
//! The rule lives in [`crate::runtime`]: a fuel slot turns `c:fuels/bio`
//! items into 200 mB of bioethanol (blocks: 1,800) while the whole amount fits
//! the 24,000 mB tank, and one mB a tick burns into the jar's 350 FE whenever
//! the 160,000 FE buffer has room for the whole amount. This file reads the
//! game (the item tags, the slot, the level), calls it and writes the result
//! back, emitting from the block's `facing` side as `TileEntityGenerator`
//! does.
use std::sync::OnceLock;

use mod_api::{
    self, AnalogOutputEvent, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Direction, ENERGY,
    HasAnalogOutputEvent, Host, HostTransaction, Identifier, ItemKey, ItemStack, LevelHost,
    LevelRef, LevelSide, ModContainer, ModEnergyBuffer, ServerHost, Tag, TagKey,
};

use crate::runtime::{
    BIO_CAPACITY, BIO_MAX_OUTPUT, BIO_TANK_CAPACITY, BioGenerator, HorizontalFacing,
    bio_comparator_strength, bio_generator_shape, fuel_value,
};

/// The second block of this slice family; the block entity type declared for
/// it carries the same name.
pub(crate) const GENERATOR: &str = "mekanismgenerators:bio_generator";

/// The block entity type's path, in this mod's namespace.
const GENERATOR_TYPE: &str = "bio_generator";

/// The fuel slot (upstream's `fuelSlot`; the energy slot is not ported).
const FUEL_SLOT: usize = 0;

/// How many slots the generator's container has: the one fuel slot. No menu is
/// declared for it (upstream's GUI is a custom screen this port does not
/// draw), so the engine's menu-slot-count rule does not apply.
const SLOTS: usize = 1;

/// The block entity type declared for the generator, built in `Hooks::register`.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(GENERATOR_TYPE)
        .blocks(&[GENERATOR_TYPE])
        .build()
}

/// The generator's FE buffer: 160,000 FE that a side may drain at 700 FE/t,
/// and nothing may fill (upstream's buffer is output-only).
pub(crate) fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: BIO_CAPACITY,
        max_insert: 0,
        max_extract: BIO_MAX_OUTPUT,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

/// The generator's container: one fuel slot every face reaches. Upstream lets
/// the fuel slot be reached from front/left/back/top/bottom and keeps the
/// energy slot on the right; with no side configuration here every face
/// reaches the one slot (the heat generator's recorded deviation shape).
pub(crate) fn container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| vec![FUEL_SLOT]),
        inputs: vec![FUEL_SLOT],
        outputs: vec![FUEL_SLOT],
        menu: None,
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
pub(crate) fn read(saved: &Tag) -> BioGenerator {
    BioGenerator::from_saved(int(saved, "energy"), int(saved, "biofuel"))
}

/// Write the tick's result back: the buffer (`energy`, the int the energy
/// capability reads), the tank (`biofuel`) and the two report fields
/// (`produced`, `burning`) `/mekanismgenerators info` prints.
fn write(saved: &mut Tag, state: &BioGenerator, produced: i32, burned: bool) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    nbt.insert("energy".into(), Tag::Int(state.energy));
    nbt.insert("biofuel".into(), Tag::Int(state.biofuel));
    nbt.insert("produced".into(), Tag::Int(produced));
    nbt.insert("burning".into(), Tag::Int(i32::from(burned)));
}

/// The `c:fuels/bio` tag key, resolved once (a tag key outlives reloads, its
/// members do not).
static BIO_TAG: OnceLock<Option<TagKey>> = OnceLock::new();

/// The `c:fuels/block/bio` tag key, resolved once.
static BIO_BLOCK_TAG: OnceLock<Option<TagKey>> = OnceLock::new();

/// One tag key by name, or `None` when the runtime cannot allocate it.
fn tag_key(host: &dyn Host, name: &str) -> Option<TagKey> {
    let (namespace, path) = name.split_once(':')?;
    let id = Identifier::from_parts(namespace, path).ok()?;
    host.tags().key(&id)
}

/// Whether `item` is in the tag `name`, cached by the [`OnceLock`] slot.
fn in_tag(host: &dyn Host, cached: &OnceLock<Option<TagKey>>, name: &str, item: ItemKey) -> bool {
    let key = cached.get_or_init(|| tag_key(host, name));
    key.and_then(|key| host.tags().is_in_tag(item, key))
        .unwrap_or(false)
}

/// The bioethanol (mB) one stack is worth: upstream's fuel-value lambda over
/// the item tags `c:fuels/bio` and `c:fuels/block/bio`.
fn fuel_mb(host: &dyn Host, stack: &ItemStack) -> i32 {
    let item = stack.item();
    fuel_value(
        in_tag(host, &BIO_TAG, "c:fuels/bio", item),
        in_tag(host, &BIO_BLOCK_TAG, "c:fuels/block/bio", item),
    )
}

/// `ItemStack.shrink(1)` + `getCraftingRemainingItem`: one item is consumed and a
/// remainder (a bucket) takes its place when the stack runs out.
fn consume(host: &dyn Host, stack: &ItemStack) -> Option<ItemStack> {
    stack
        .clone()
        .shrink(1)
        .or_else(|| host.item_crafting_remainder(stack))
}

/// The face a block state's `facing` names: the carried barrel template's
/// property, which is the direction the generator faces and therefore the side
/// `TileEntityGenerator` emits from (`ENERGY_SIDES = {RelativeSide.FRONT}`).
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

/// The side this generator emits from: its block state's `facing`, or `None`
/// when the state names no direction this can read (nothing is pushed then).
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
/// `CableUtils.emit` does on its one `ENERGY_SIDES` front side: at most
/// `BIO_MAX_OUTPUT` FE a tick, only what the front block's own handler accepts,
/// and only out of this generator's buffer. Answers the FE that left.
fn emit_front(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &mut BioGenerator,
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
    let offer = state.output_offer(room, BIO_MAX_OUTPUT);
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
/// follows whether this tick burned fuel. A no-op when unchanged.
fn sync_active(host: &mut dyn ServerHost, pos: [i32; 3], active: bool) {
    let _ = host.set_block_property(pos, "active", if active { "true" } else { "false" });
}

/// Publish the block's outline and collision from its block entity
/// (`shapes_from_block_entity`): upstream's `AttributeCustomShape` over
/// `BlockShapes.BIO_GENERATOR`, turned 180 degrees and rotated with the
/// block's `facing` as the model is.
fn publish_bio_shape(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let facing = match level.block_property(&*host, pos, "facing") {
        Some(name) => HorizontalFacing::of(&name),
        None => HorizontalFacing::North,
    };
    let boxes = bio_generator_shape(facing);
    crate::publish_shape(host, level, pos, &boxes);
}

/// What `/mekanismgenerators info` prints about one bio generator.
pub(crate) struct Sight {
    pub(crate) id: String,
    pub(crate) pos: [i32; 3],
    pub(crate) energy: i32,
    pub(crate) biofuel: i32,
    pub(crate) produced: i32,
    pub(crate) burning: bool,
    pub(crate) facing: Option<String>,
    pub(crate) fuel: Option<(String, u32)>,
    /// The bioethanol the fuel slot's stack is worth right now (0, 200 or
    /// 1,800): the tag rule's own reading, so the in-game check can tell a
    /// tag miss from a conversion miss.
    pub(crate) fuel_mb: i32,
}

impl Sight {
    /// The report line, with the world time it was taken at: `t=` is what the
    /// in-game check uses to prove a reply is fresh.
    pub(crate) fn line(&self, t: i64) -> String {
        let fuel = match &self.fuel {
            Some((item, count)) => format!("{item} x{count}"),
            None => "empty".to_owned(),
        };
        let facing = self.facing.as_deref().unwrap_or("unknown");
        format!(
            "{} at {},{},{}: {}/{} FE, biofuel {}/{} mB, fuel_value {} mB, producing {} FE/t, \
             burning {}, facing {facing}, fuel {fuel}, t={t}",
            self.id,
            self.pos[0],
            self.pos[1],
            self.pos[2],
            self.energy,
            BIO_CAPACITY,
            self.biofuel,
            BIO_TANK_CAPACITY,
            self.fuel_mb,
            self.produced,
            self.burning,
        )
    }
}

/// `/mekanismgenerators info <pos>`: the report line, or `None` when no bio
/// generator stands there.
pub(crate) fn info_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let level = host.level(host.dimension())?;
    let id = level.block(&*host, pos)?.id(&*host);
    if id != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let saved = Tag::Compound(entity.data(&*host)?);
    let stack = entity.item_slot(&*host, FUEL_SLOT as u32).ok().flatten();
    let fuel = stack
        .as_ref()
        .map(|stack| (stack.item().id(&*host), stack.count()));
    let fuel_mb = stack.as_ref().map_or(0, |stack| fuel_mb(&*host, stack));
    let sight = Sight {
        id,
        pos,
        energy: int(&saved, "energy"),
        biofuel: int(&saved, "biofuel"),
        produced: int(&saved, "produced"),
        burning: int(&saved, "burning") != 0,
        facing: level.block_property(&*host, pos, "facing"),
        fuel,
        fuel_mb,
    };
    Some(sight.line(level.game_time(&*host).unwrap_or(0)))
}

/// `/mekanismgenerators energy <amount> <pos>`: set the buffer's amount, the
/// harness control the in-game check uses. Answers with the amount stored, or
/// `None` when no bio generator stands there.
pub(crate) fn set_energy(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> Option<i32> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let energy = amount.clamp(0, BIO_CAPACITY);
    let mut patch = Compound::new();
    patch.insert("energy".into(), Tag::Int(energy));
    entity.merge_data(host, patch).ok().map(|_| energy)
}

/// The generator's behaviour: a block entity, ticked on the server.
pub(crate) struct BioGeneratorPart;

#[mod_api::horizon_part]
impl BlockPart for BioGeneratorPart {
    /// `BlockBehaviour.hasAnalogOutputSignal`: upstream's bio generator
    /// block declares a comparator output (on its bioethanol tank).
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
impl BlockEntityPart for BioGeneratorPart {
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

    /// One server tick: convert one fuel item into the tank when it fits, run
    /// the generator's tick, emit from the front side. The payload is left
    /// `Changed` only when something moved.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let resized = event.entity.items.len() != SLOTS;
        if resized {
            event.entity.items.resize(SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let before = read(&saved);
        // The report fields the last persisted tick wrote. An `Unchanged`
        // reply discards this tick's compound write at this pin (measured in
        // the solar slice), so a tick whose production or burn flipped must
        // not reply `Unchanged` even when the buffer and tank did not move:
        // a full buffer would otherwise keep reading `producing 350` from the
        // last tick that burned.
        let old_produced = int(&saved, "produced");
        let old_burning = int(&saved, "burning") != 0;
        let mut state = before;
        let mut fuel_used = false;
        if let Some(stack) = event.entity.items[FUEL_SLOT].clone()
            && state.accept_fuel(fuel_mb(host, &stack))
        {
            event.entity.items[FUEL_SLOT] = consume(host, &stack);
            fuel_used = true;
        }
        let level = host.level(host.dimension());
        let tick = state.tick();
        // Upstream emits after the generator's own update, into the front side,
        // and mirrors `active` and the tank's comparator strength.
        if let Some(level) = level {
            emit_front(host, level, pos, &mut state);
            sync_active(host, pos, tick.active());
            publish_bio_shape(host, level, pos);
            crate::signal::publish(host, level, pos, bio_comparator_strength(state.biofuel));
        }
        write(&mut saved, &state, tick.produced, tick.burned);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !resized
            && !fuel_used
            && state == before
            && tick.produced == old_produced
            && tick.burned == old_burning
        {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BIO_GENERATION;

    #[test]
    fn the_bio_buffer_is_160000_and_output_only() {
        let buffer = battery();
        assert_eq!(buffer.capacity, BIO_CAPACITY, "storage.bioGenerator");
        assert_eq!(buffer.max_insert, 0, "nothing may fill it: output only");
        assert_eq!(
            buffer.max_extract, 700,
            "twice the 350 FE/t production (updateMaxOutputRaw)"
        );
        assert_eq!(buffer.insert_faces, [false; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_fuel_slot_is_the_only_slot_and_every_face_reaches_it() {
        let container = container();
        assert_eq!(
            container.slots, 1,
            "one fuel slot; the energy slot is not ported"
        );
        assert!(
            container.faces.iter().all(|faces| faces == &vec![0]),
            "every face reaches slot 0"
        );
        assert_eq!(container.inputs, vec![0]);
        assert_eq!(container.outputs, vec![0]);
        assert_eq!(
            container.menu, None,
            "no menu is declared for the bio generator"
        );
    }

    #[test]
    fn the_tick_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = Tag::Compound(Compound::new());
        let state = BioGenerator::from_saved(1_400, 600);
        write(&mut saved, &state, BIO_GENERATION, true);
        assert_eq!(read(&saved), state, "the buffer and the tank round-trip");
        assert_eq!(
            saved.get("energy"),
            Some(&Tag::Int(1_400)),
            "the buffer is the int `energy` the energy capability reads"
        );
        assert_eq!(saved.get("biofuel"), Some(&Tag::Int(600)));
        assert_eq!(saved.get("produced"), Some(&Tag::Int(BIO_GENERATION)));
        assert_eq!(saved.get("burning"), Some(&Tag::Int(1)));
    }

    #[test]
    fn the_info_line_is_the_one_the_e2e_asserts() {
        let sight = Sight {
            id: GENERATOR.to_owned(),
            pos: [16, 100, 4],
            energy: 700,
            biofuel: 250,
            produced: 350,
            burning: true,
            facing: Some("north".to_owned()),
            fuel: Some(("minecraft:kelp".to_owned(), 3)),
            fuel_mb: 200,
        };
        assert_eq!(
            sight.line(42),
            "mekanismgenerators:bio_generator at 16,100,4: 700/160000 FE, biofuel 250/24000 mB, \
             fuel_value 200 mB, producing 350 FE/t, burning true, facing north, fuel \
             minecraft:kelp x3, t=42"
        );
    }
}
