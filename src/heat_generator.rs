//! The Heat Generator's glue: the block entity Part, the block's container and
//! energy declarations, the saved state and the `/mekanismgenerators` command
//! bodies.
//!
//! Every rule lives in [`crate::runtime`] (the retired bundle's `runtime.rs`,
//! byte-identical); this file reads the game, calls it and writes the result
//! back. It has no rules of its own, so its tests pin what it *declares* (one
//! fuel slot, an output-only buffer), that the state written to the saved
//! compound reads back, and the exact line `/mekanismgenerators info` prints.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

use mod_api::{
    self, AnalogOutputEvent, BlockDropsEvent, BlockEntityClientTickEvent,
    BlockEntityClientTicksEvent, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, ClientHost, Compound, Direction,
    DrawContext, ENERGY, HasAnalogOutputEvent, Host, HostTransaction, ITEM_ENERGY, ItemKey,
    ItemStack, LevelHost, LevelRef, LevelSide, MenuContainer, MenuPart, MenuSlotRulesEvent,
    ModContainer, ModEnergyBuffer, ModFluidTanks, ParticleKey, ParticleOptions, Screen,
    ScreenDrawEvent, ScreenEvent, ServerHost, SoundPlay, SoundRef, SoundSource, SoundState, Tag,
};

use crate::runtime::{
    AMBIENT_TEMPERATURE, CAPACITY, Environment, HEAT_CAPACITY, HeatGenerator, HorizontalFacing,
    LAVA_CAPACITY, LAVA_FLUID, MAX_OUTPUT, comparator_strength, energy_gauge_permille,
    heat_generator_shape, lava_gauge_permille, lava_in,
};

/// The slice's one block; the block entity type declared for it carries the
/// same name.
pub(crate) const GENERATOR: &str = "mekanismgenerators:heat_generator";

/// The block entity type's path, in this mod's namespace: `/mekanismgenerators`
/// has no bearing on it.
const GENERATOR_TYPE: &str = "heat_generator";

/// The block entity type's own registry id: the `id` a carried
/// `minecraft:block_entity_data` payload is tagged with, so vanilla's
/// placement loads it only into this generator (`TypedEntityData.loadInto`).
pub(crate) const GENERATOR_TYPE_ID: &str = "mekanismgenerators:heat_generator";

/// Vanilla's component that carries a block entity's saved data on its item.
const BLOCK_ENTITY_DATA: &str = "minecraft:block_entity_data";

/// The heat generator's own sound event (`tile.generator.heat` in the jar's
/// `sounds.json`, carried with its `heat.ogg`): the looping hum the client
/// copy plays while the generator works.
const GENERATOR_SOUND: &str = "mekanismgenerators:tile.generator.heat";

/// Upstream's replay cooldown (`TileEntityMekanism.updateSound` sets
/// `playSoundCooldown = 20` after a play): the looping sound's repeat delay.
const SOUND_REPEAT_DELAY: i32 = 20;

/// The smoke particle key, resolved once in `register`: a client tick cannot
/// name a particle it did not register.
pub(crate) static SMOKE_PARTICLE: OnceLock<ParticleKey> = OnceLock::new();

/// The lava block a neighbour's block key names.
const LAVA_BLOCK: &str = "minecraft:lava";

/// The Nether, the pack's only ultrawarm dimension. The pin has no
/// `DimensionType.ultraWarm` read, so the dimension id is the test (the retired
/// bundle did the same).
const NETHER: &str = "minecraft:the_nether";

/// The fuel slot (upstream's `fuelSlot`): the furnace menu's input slot.
const FUEL_SLOT: usize = 0;

/// The energy slot (upstream's `EnergyInventorySlot`): the furnace menu's
/// second slot, where a chargeable item is drained into the FE buffer.
const ENERGY_SLOT: usize = 1;

/// How many slots the generator's container has: the vanilla furnace menu's
/// three (input, fuel, result), of which slot 0 is the fuel slot automation and
/// the tick reach, and slot 1 is the energy slot the tick drains. The engine
/// drops a declared menu whose slot count differs from the container's, and no
/// one-slot vanilla menu exists, so the container declares the furnace menu's
/// three exactly as the parent `mekanism` smelter/chamber do; slot 2 is an
/// inert menu slot here.
const SLOTS: usize = 3;

/// The block entity type declared for the generator, built in `Hooks::register`.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(GENERATOR_TYPE)
        .blocks(&[GENERATOR_TYPE])
        .build()
}

/// The vanilla menu the fuel slot shows in when the block is used: the
/// furnace menu (the engine's `MOD_MENUS` set), whose first slot is this
/// container's fuel slot. Upstream's own screen (fuel/energy slots and the
/// lava gauge) is a custom screen this port does not draw; the slot itself
/// is the same entity slot automation and the menu write to, so coal
/// inserted through the menu is consumed by the same fuel rule.
pub(crate) const MENU: &str = "minecraft:furnace";

/// The generator's container: the fuel slot every face reaches
/// (`native_block_entity_container`'s `ModContainer` at the retired pin) and
/// the energy slot the menu and the tick reach.
pub(crate) fn container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        // Automation reaches only the fuel slot: the energy slot is the menu's.
        faces: std::array::from_fn(|_| vec![FUEL_SLOT]),
        // The energy slot takes items too (upstream's battery slot): an
        // `ITEM_ENERGY` exchange into a tablet there stays there instead of
        // spilling to the fuel slot (the parent port's slice-29 lesson).
        inputs: vec![FUEL_SLOT, ENERGY_SLOT],
        // The player may take the tablet back out of the menu; no face reaches
        // slot 1, so this exposes no extra automation.
        outputs: vec![FUEL_SLOT, ENERGY_SLOT],
        menu: Some(MENU.to_owned()),
    }
}

/// The generator's FE buffer: 160,000 FE that a side may drain at 1,020 FE/t,
/// and nothing may fill (upstream's buffer is output-only).
pub(crate) fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CAPACITY,
        max_insert: 0,
        max_extract: MAX_OUTPUT,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

/// The generator's fluid tank, as `Registrar::block_fluids` declares it: one
/// 24,000 mB tank every face reaches, fillable and drainable (upstream's
/// `lavaTank` is an `IFluidHandler` on the input sides; this slice's recorded
/// deviation is that every face reaches it, as the fuel slot does — there is
/// no side configuration). What the tank holds lives in the entity's saved
/// `fluids` list, the shape the game's own `horizon:fluids` capability reads
/// and writes; lava-only is enforced by [`lava_in`] when the tick syncs it
/// into the generator's int.
pub(crate) fn lava_tanks() -> ModFluidTanks {
    // `ModFluidTanks` is `#[non_exhaustive]`: filled one field at a time.
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![LAVA_CAPACITY];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = vec![0];
    tanks
}

/// The first tank's entry in a saved compound, as the game's `fluids` list
/// keeps it (`{Fluid, Amount}`); `None` when the compound carries no tank
/// list yet (a save from before this declaration, whose `lava` int stands).
fn tank_entry(saved: &Tag) -> Option<(String, i32)> {
    let Tag::List(list) = saved.get("fluids")? else {
        return None;
    };
    let entry = list.first()?;
    let fluid = match entry.get("Fluid") {
        Some(Tag::String(fluid)) => fluid.to_string_lossy(),
        _ => "minecraft:empty".to_owned(),
    };
    Some((fluid, int(entry, "Amount")))
}

/// The generator saved in a block entity's compound; a fresh one is empty and
/// ambient.
pub(crate) fn read(saved: &Tag) -> HeatGenerator {
    HeatGenerator::from_saved(
        int(saved, "energy"),
        int(saved, "lava"),
        double(saved, "heat", AMBIENT_TEMPERATURE * HEAT_CAPACITY),
    )
}

/// Write the tick's result back: the buffer's amount (`energy`, the int the
/// energy capability reads), the lava, the capacitor's heat, and the two fields
/// `/mekanismgenerators info` reports (`produced`, `burning`).
pub(crate) fn write(saved: &mut Tag, state: &HeatGenerator, produced: i32, burning: bool) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    nbt.insert("energy".into(), Tag::Int(state.energy));
    nbt.insert("lava".into(), Tag::Int(state.lava));
    nbt.insert("heat".into(), Tag::Double(state.heat.to_bits()));
    nbt.insert("produced".into(), Tag::Int(produced));
    nbt.insert("burning".into(), Tag::Int(i32::from(burning)));
    // The fluid capability's own view of the same tank: one entry, lava when
    // it holds any, `minecraft:empty` otherwise, so a neighbour's fill or
    // drain (which writes this list between ticks) and the `lava` int above
    // describe one tank.
    let fluid: &str = if state.lava > 0 {
        LAVA_FLUID
    } else {
        "minecraft:empty"
    };
    let mut entry = Compound::new();
    entry.insert("Fluid".into(), Tag::String(fluid.into()));
    entry.insert("Amount".into(), Tag::Int(state.lava));
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

/// The `minecraft:block_entity_data` payload a broken generator's item
/// carries: its own saved compound tagged with its type id. This is the jar
/// loot table's `copy_components` (`mekanism:energy`, `mekanism:fluids`,
/// `mekanism:heat_data` from the block entity) in this port's saved keys:
/// the `energy` int, the `lava` int + `fluids` list and the `heat` double.
pub(crate) fn carried_payload(saved: &Compound, type_id: &str) -> Compound {
    let mut payload = saved.clone();
    payload.insert("id".into(), Tag::String(type_id.into()));
    payload
}

/// `BlockDropsEvent` for this generator: put the broken block entity's saved
/// data on its dropped item, so placing that item restores the FE, the lava
/// and the heat (vanilla applies `minecraft:block_entity_data` on placement;
/// [`read`] clamps whatever a doctored payload asks for). A foreign block's
/// drops are left alone.
pub(crate) fn carry_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>, item: ItemKey) {
    if level.state_block(event.state) != Some(GENERATOR) {
        return;
    }
    let Some(entity) = event.block_entity else {
        return;
    };
    let Some(saved) = level.block_entity_data(entity) else {
        return;
    };
    let mut patch = Compound::new();
    patch.insert(
        BLOCK_ENTITY_DATA.into(),
        Tag::Compound(carried_payload(&saved, GENERATOR_TYPE_ID)),
    );
    for drop in event.drops.iter_mut() {
        if drop.stack.item() == item {
            let _ = drop.stack.apply_components(&patch);
        }
    }
}

/// The menu data slots the server sends the client screen and the client
/// tick: `[lava mB, energy permille, heat (tenths of a kelvin), active]`.
/// Data slots are 16-bit on the wire, so the buffer travels as a permille —
/// a raw 160,000 FE would wrap. Heat is `temperature * HEAT_CAPACITY`, and
/// the capacity is 10, so the stored heat already is tenths of a kelvin.
pub(crate) fn screen_data(state: &HeatGenerator, active: bool) -> Vec<i32> {
    vec![
        state.lava.clamp(0, LAVA_CAPACITY),
        energy_gauge_permille(state.energy),
        state.heat.round().clamp(0.0, f64::from(i16::MAX)) as i32,
        i32::from(active),
    ]
}

/// The generator menu's layout: a 176x166 panel with the furnace menu's
/// slot positions (input, fuel, result), of which slot 0 is the fuel slot and
/// slot 1 the energy slot. The lava gauge and power bar are drawn over the
/// panel by `screen_draw`; upstream's own energy-slot widget is not drawn.
pub(crate) fn heat_screen() -> Screen {
    Screen {
        width: 176.0,
        height: 166.0,
        slots: vec![Some([56.0, 17.0]), Some([56.0, 53.0]), Some([116.0, 35.0])],
        inventory_y: 84.0,
        inventory_x: 8.0,
        own_labels: false,
        own_background: false,
        ..Screen::default()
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

/// What `/mekanismgenerators info` prints about one block entity.
pub(crate) struct Sight {
    pub(crate) id: String,
    pub(crate) pos: [i32; 3],
    pub(crate) energy: i32,
    pub(crate) lava: i32,
    pub(crate) temperature: f64,
    pub(crate) produced: i32,
    pub(crate) burning: bool,
    /// The block state's `facing`: the side the generator emits from.
    pub(crate) facing: Option<String>,
    pub(crate) fuel: Option<(String, u32)>,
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
            "{} at {},{},{}: {}/{} FE, lava {}/{} mB, temp {:.1} K, producing {} FE/t, burning {}, \
             facing {facing}, fuel {fuel}, t={t}",
            self.id,
            self.pos[0],
            self.pos[1],
            self.pos[2],
            self.energy,
            CAPACITY,
            self.lava,
            LAVA_CAPACITY,
            self.temperature,
            self.produced,
            self.burning,
        )
    }
}

/// `/mekanismgenerators info <pos>`: the report line, or `None` when no heat
/// generator stands there. The block id is the test, as the retired bundle's
/// `native_with_mod_block_entity` only ever saw this mod's block entities: a
/// chest at that position is "No block entity there.", not a generator at 0 FE.
pub(crate) fn info_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let level = host.level(host.dimension())?;
    let id = level.block(&*host, pos)?.id(&*host);
    if id != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let saved = Tag::Compound(entity.data(&*host)?);
    let fuel = entity
        .item_slot(&*host, FUEL_SLOT as u32)
        .ok()
        .flatten()
        .map(|stack| (stack.item().id(&*host), stack.count()));
    let sight = Sight {
        id,
        pos,
        energy: int(&saved, "energy"),
        lava: int(&saved, "lava"),
        temperature: double(&saved, "heat", AMBIENT_TEMPERATURE * HEAT_CAPACITY) / HEAT_CAPACITY,
        produced: int(&saved, "produced"),
        burning: int(&saved, "burning") != 0,
        facing: level.block_property(&*host, pos, "facing"),
        fuel,
    };
    Some(sight.line(level.game_time(&*host).unwrap_or(0)))
}

/// `/mekanismgenerators energy <amount> <pos>`: set the buffer's amount, the
/// harness control the in-game check uses. Answers with the amount it stored,
/// or `None` when no heat generator stands there (a foreign block entity is left
/// completely alone: writing `energy` into a chest's saved data would be a
/// foreign key in someone else's compound).
pub(crate) fn set_energy(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> Option<i32> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != GENERATOR {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let energy = amount.clamp(0, CAPACITY);
    let mut patch = Compound::new();
    patch.insert("energy".into(), Tag::Int(energy));
    // `merge_data` is `/data merge block`: it loads the patch and marks the chunk
    // changed, which is the `setChanged` the retired bundle had to fake.
    entity.merge_data(host, patch).ok().map(|_| energy)
}

/// What the world offers one tick: the ambient temperature, how many of the six
/// neighbours are lava, and whether the dimension is ultrawarm. The
/// biome-dependent ambient temperature is a recorded gap.
fn environment(host: &dyn Host, level: Option<LevelRef>, pos: [i32; 3]) -> Environment {
    let lava = host.block_key(LAVA_BLOCK);
    let lava_sides = level.map_or(0, |level| {
        u8::try_from(
            Direction::ALL
                .iter()
                .filter(|face| {
                    let [dx, dy, dz] = face.normal();
                    let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                    lava.is_some_and(|lava| level.block(host, at) == Some(lava))
                })
                .count(),
        )
        .unwrap_or(0)
    });
    Environment {
        ambient_temperature: AMBIENT_TEMPERATURE,
        lava_sides,
        ultrawarm: host.dimension() == NETHER,
    }
}

/// The engine's fuel value (`minecraft:cooking_fuel.burn_time`), 0 if none.
fn burn_time(host: &dyn Host, stack: &ItemStack) -> u32 {
    host.item_burn_time(stack.item()).unwrap_or(0).max(0) as u32
}

/// `ItemStack.shrink(1)` + `getCraftingRemainingItem`: one item is consumed and a
/// remainder (a lava bucket's bucket) takes its place when the stack runs out.
fn consume(host: &dyn Host, stack: &ItemStack) -> Option<ItemStack> {
    stack
        .clone()
        .shrink(1)
        .or_else(|| host.item_crafting_remainder(stack))
}

/// Drain the energy slot's chargeable item into the FE buffer for one tick, as
/// upstream's `EnergyInventorySlot.fillContainerOrConvert` does: the slot's
/// stack is held in a scratch place, its `horizon:item_energy` handler (the
/// item's own provider, so the stored amount and the rate are the item's)
/// gives what the buffer has room for, and the changed stack goes back into the
/// slot. A full buffer asks for nothing, so the item is preserved. Answers the
/// FE moved.
///
/// The tick's block entity is out of the world while it ticks, so the slot is
/// read and written on the payload (`event.entity.items`), not through its own
/// capability (the parent port's slice-30 route).
fn drain_energy_slot(
    host: &mut dyn ServerHost,
    items: &mut [Option<ItemStack>],
    energy: &mut HeatGenerator,
) -> i32 {
    let Some(stack) = items.get(ENERGY_SLOT).cloned().flatten() else {
        return 0;
    };
    // The payload stack is edited whole, and upstream's tablet stacks to one.
    if stack.count() != 1 || energy.charge_room() == 0 {
        return 0;
    }
    let asked = u32::try_from(energy.charge_room()).unwrap_or(u32::MAX);
    let outcome = host.transaction(|host, tx| {
        let Some(place) = host.scratch_stack(tx, stack.clone()).ok().flatten() else {
            return Ok::<(u32, Option<ItemStack>), ()>((0, None));
        };
        let moved = match place.capability(host, &ITEM_ENERGY) {
            Some(handler) => handler.extract(host, tx, asked),
            None => 0,
        };
        if moved > asked {
            // An item that over-answers moves nothing: the scratch write
            // aborts and the slot keeps its stack.
            return Err(());
        }
        Ok((moved, host.scratch_take(tx, &place)))
    });
    let Ok((moved, after)) = outcome else {
        return 0;
    };
    if let Some(after) = after {
        items[ENERGY_SLOT] = Some(after);
    }
    energy.accept_charge(i32::try_from(moved).unwrap_or(i32::MAX))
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

/// Push the buffer into the block in front, as `TileEntityGenerator`'s
/// `CableUtils.emit` does on its one `ENERGY_SIDES` front side: at most
/// `MAX_OUTPUT` FE a tick, only what the front block's own handler accepts, and
/// only out of this generator's buffer.
///
/// The buffer lives in the compound this tick holds, so the move is measured by
/// the acceptor's reply instead of extracting through our own capability: that
/// would read the state the tick has already taken out of the block entity.
/// Answers the FE that left.
fn emit_front(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &mut HeatGenerator,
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
    let offer = state.output_offer(room, MAX_OUTPUT);
    if offer == 0 {
        return 0;
    }
    // One transaction, so an acceptor that over-answers moves nothing at all.
    let accepted = host
        .transaction(|host, tx| Ok::<u32, ()>(target.insert(host, tx, to_u32(offer))))
        .map_or(0, to_i32);
    state.emit(accepted)
}

/// A capability's amount as the runtime's `i32` (it never exceeds a buffer's
/// capacity, which is an `i32` here).
fn to_i32(amount: u32) -> i32 {
    i32::try_from(amount).unwrap_or(i32::MAX)
}

/// A wanted amount as the capability's `u32` (positive, by every caller).
fn to_u32(amount: i32) -> u32 {
    u32::try_from(amount.max(0)).unwrap_or(0)
}

/// Recompute the tank's comparator strength, mirror it, and wake the
/// neighbours when it changes, so a comparator beside the generator re-reads
/// it. Called once per tick with the tick's final lava amount. The mirror
/// itself is [`crate::signal`], shared with the other generators.
fn publish_signal(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], lava: i32) {
    crate::signal::publish(host, level, pos, comparator_strength(lava));
}

/// `TileEntityGenerator.setActive`: the block state's `active` property
/// follows whether this tick burned lava or made FE (`Tick::active`). The
/// property write is a no-op when it already holds the value, so it needs no
/// read first, and it keeps the block entity (unlike a `set_block`).
fn sync_active(host: &mut dyn ServerHost, pos: [i32; 3], active: bool) {
    let _ = host.set_block_property(pos, "active", if active { "true" } else { "false" });
}

/// Publish the block's outline and collision from its block entity
/// (`shapes_from_block_entity`): upstream's `AttributeCustomShape` over
/// `BlockShapes.HEAT_GENERATOR`, rotated with the block's `facing` as the
/// model is. Runs from the entity's own tick on the in-place level, where
/// `block_entity_identity` answers (the advanced solar's pattern).
fn publish_heat_shape(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let facing = match level.block_property(&*host, pos, "facing") {
        Some(name) => HorizontalFacing::of(&name),
        None => HorizontalFacing::North,
    };
    let boxes = heat_generator_shape(facing);
    crate::publish_shape(host, level, pos, &boxes);
}

/// Per-position client tick counts, so the smoke and flame particles are
/// rate-limited (upstream spawns them from the client's random display tick;
/// a steady cadence at the same average rate reads the same and is testable).
static CLIENT_TICKS: LazyLock<Mutex<HashMap<[i32; 3], u32>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// The looping hum each working generator's client copy is playing, by
/// position. Started when the copy reads active, stopped when it reads
/// idle; a copy removed without another tick keeps its loop until the level
/// changes (the pin has no client block-entity-removed notice — recorded).
static CLIENT_SOUNDS: LazyLock<Mutex<HashMap<[i32; 3], SoundRef>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// One pseudo-random offset in [0, 1) from a position and a tick count, so
/// successive particles do not rise from the same point.
fn scatter(pos: [i32; 3], tick: u32, lane: u32) -> f64 {
    let mut x = (pos[0] as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((pos[1] as u32).wrapping_mul(0x85EB_CA6B))
        .wrapping_add((pos[2] as u32).wrapping_mul(0xC2B2_AE35))
        .wrapping_add(tick.wrapping_mul(0x27D4_EB2F))
        .wrapping_add(lane.wrapping_mul(0x1656_67B1));
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    f64::from(x % 1_000_000) / 1_000_000.0
}

/// The centre of the block at `pos`, in world coordinates.
fn centre(pos: [i32; 3]) -> [f64; 3] {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ]
}

/// The generator's behaviour: a block entity, ticked on the server.
pub(crate) struct HeatGeneratorPart;

#[mod_api::horizon_part]
impl BlockPart for HeatGeneratorPart {
    /// `BlockBehaviour.hasAnalogOutputSignal`: upstream's heat generator
    /// block declares a comparator output (on its lava tank).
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
impl BlockEntityPart for HeatGeneratorPart {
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

    /// `EntityBlock.getTicker` on the client too: the client copy's tick
    /// starts and stops its hum and adds its particles.
    fn block_entity_client_ticks(
        &self,
        _host: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    /// Upstream's `GuiHeatGenerator` elements over this port's furnace-slot
    /// layout: the fuel slot, the lava gauge and the vertical power bar are
    /// drawn from the menu data the server tick publishes; the energy slot's
    /// chargeable item is drained by the tick but has no widget of its own.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(heat_screen())
    }

    /// Draw the lava gauge (wide, at the panel's left) and the power bar
    /// (vertical, at its right) from the data slots `[lava, energy permille,
    /// heat tenths, active]`, over the panel the layout declares. Both fills
    /// rise from the bottom of their frames by the permille the runtime
    /// computed server-side for the energy, and the lava fraction here.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let lava = event.data.first().copied().unwrap_or(0);
        let energy_permille = event.data.get(1).copied().unwrap_or(0);
        let heat_tenths = event.data.get(2).copied().unwrap_or(0);
        let [ox, oy] = event.origin;
        let draw: &mut dyn DrawContext = &mut *event.draw;
        // The lava gauge: a dark frame with the lava fill rising from its
        // bottom (upstream's `GuiFluidGauge`, WIDE).
        let gauge = [ox + 14.0, oy + 18.0, 16.0, 64.0];
        draw.fill(gauge, 0xFF20_2020);
        let lava_fill = lava_gauge_permille(lava) as f32 / 1_000.0;
        let lava_h = 60.0 * lava_fill;
        if lava_h > 0.0 {
            draw.fill(
                [gauge[0] + 2.0, gauge[1] + 64.0 - 2.0 - lava_h, 12.0, lava_h],
                0xFFE8_5A00,
            );
        }
        // The power bar: a dark frame with the buffer fill rising from its
        // bottom (upstream's `GuiVerticalPowerBar`).
        let bar = [ox + 158.0, oy + 15.0, 12.0, 64.0];
        draw.fill(bar, 0xFF20_2020);
        let energy_fill = energy_permille.clamp(0, 1_000) as f32 / 1_000.0;
        let energy_h = 60.0 * energy_fill;
        if energy_h > 0.0 {
            draw.fill(
                [bar[0] + 2.0, bar[1] + 64.0 - 2.0 - energy_h, 8.0, energy_h],
                0xFFFF_D94A,
            );
        }
        draw.text(
            &format!("{:.1} K", f64::from(heat_tenths) / 10.0),
            [ox + 44.0, oy + 86.0],
            0xFF40_4040,
            false,
        );
    }

    /// The client copy's tick: while it reads active, rise smoke and flame
    /// from the block (upstream's `AttributeParticleFX` SMOKE + FLAME) and
    /// play the `tile.generator.heat` hum looping; when it reads idle, stop
    /// the hum. The data slot it reads is the server tick's `active`.
    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let pos = event.pos;
        let active = event.entity.data.get(3) == Some(&1);
        let mut sounds = CLIENT_SOUNDS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if active {
            let playing = sounds
                .get(&pos)
                .is_some_and(|sound| sound.state(&*host) != Some(SoundState::Stopped));
            if !playing {
                let sound = SoundPlay::at(GENERATOR_SOUND, SoundSource::Blocks, centre(pos))
                    .looping(SOUND_REPEAT_DELAY);
                if let Some(started) = host.play_local_sound(&sound, 0) {
                    sounds.insert(pos, started);
                }
            }
        } else if let Some(sound) = sounds.remove(&pos) {
            sound.stop(&*host);
        }
        drop(sounds);
        if !active {
            return;
        }
        let tick = {
            let mut ticks = CLIENT_TICKS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let entry = ticks.entry(pos).or_insert(0);
            *entry = entry.wrapping_add(1);
            *entry
        };
        if tick % 9 == 0
            && let Some(smoke) = SMOKE_PARTICLE.get().copied()
        {
            let at = [
                f64::from(pos[0]) + 0.2 + 0.6 * scatter(pos, tick, 1),
                f64::from(pos[1]) + 1.05,
                f64::from(pos[2]) + 0.2 + 0.6 * scatter(pos, tick, 2),
            ];
            host.add_particle(&ParticleOptions::simple(smoke), at, [0.0, 0.04, 0.0]);
        }
        if tick % 13 == 0 {
            let at = [
                f64::from(pos[0]) + 0.2 + 0.6 * scatter(pos, tick, 3),
                f64::from(pos[1]) + 0.9,
                f64::from(pos[2]) + 0.2 + 0.6 * scatter(pos, tick, 4),
            ];
            host.flame_particle(at, false);
        }
    }

    /// One server tick: load one fuel item into the lava tank when it fits, then
    /// run the generator's tick. The payload is left `Changed` only when
    /// something moved, so an idle generator does not dirty its chunk every tick
    /// (the retired bundle's `mark_modified` condition).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let resized = event.entity.items.len() != SLOTS;
        if resized {
            event.entity.items.resize(SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let before = read(&saved);
        let mut state = before;
        // A neighbour pushes or pulls through `horizon:fluids` between this
        // block's ticks (this entity is out of the world while it ticks, so
        // no fill lands mid-tick): the tank list is the authority, and the
        // `lava` int is only its mirror from the last write. No list yet
        // (an older save) keeps the int.
        if let Some((fluid, amount)) = tank_entry(&saved) {
            state.lava = lava_in(&fluid, amount);
        }
        // Upstream ticks its energy slot before the generator's own update: a
        // chargeable item there tops the buffer up first.
        drain_energy_slot(host, &mut event.entity.items, &mut state);
        let mut fuel_used = false;
        if let Some(stack) = event.entity.items[FUEL_SLOT].clone()
            && state.accept_fuel(burn_time(host, &stack))
        {
            event.entity.items[FUEL_SLOT] = consume(host, &stack);
            fuel_used = true;
        }
        let level = host.level(host.dimension());
        let tick = state.tick(environment(host, level, pos));
        // Upstream emits after the generator's own update, into the front side.
        if let Some(level) = level {
            emit_front(host, level, pos, &mut state);
            // The block mirrors this tick: its `active` state, and the tank
            // strength a comparator reads.
            sync_active(host, pos, tick.active());
            publish_signal(host, level, pos, state.lava);
        }
        // The block's own shape, from the block entity: the declared
        // `shapes_from_block_entity` publishes what this tick hands it.
        if let Some(level) = crate::in_place_level(host) {
            publish_heat_shape(host, level, pos);
        }
        write(&mut saved, &state, tick.produced, tick.burned_lava);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        // The client copy's screen data and its hum/particles key off this:
        // publish it whenever it moved, and keep the reply Changed then.
        let data = screen_data(&state, tick.active());
        let data_changed = event.entity.data != data;
        if data_changed {
            event.entity.data = data;
        }
        if !resized && !fuel_used && !data_changed && state == before {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The heat generator's menu rules: the furnace menu's second container slot
/// is the energy slot (upstream's `EnergyInventorySlot`), but its vanilla role
/// is the fuel slot, whose rule refuses a chargeable item and accepts fuel.
/// The mod rule is upstream's: only an item answering `horizon:item_energy`
/// goes in, one per slot (`covers` asks the capability registration by item,
/// the question a menu rule can ask without a place or a transaction), and the
/// tick drains what it holds into the buffer. Other menus, the player's slots
/// and every other block keep the engine's own answer.
pub(crate) struct HeatGeneratorMenu;

#[mod_api::horizon_part]
impl MenuPart for HeatGeneratorMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != MENU || event.container != MenuContainer::Main || event.slot != ENERGY_SLOT
        {
            return;
        }
        // The furnace menu is shared with vanilla furnaces: rule only this
        // generator's own block entity, named by the menu's block position.
        let Some(pos) = event.context.pos else {
            return;
        };
        let ours = host
            .level(host.dimension())
            .and_then(|level| level.block(host, pos))
            .is_some_and(|block| block.id(host) == GENERATOR);
        if ours {
            event.may_place = ITEM_ENERGY.covers(host, event.stack.item());
            event.max_stack = 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fuel_slot_is_slot_zero_of_the_furnaces_three_and_every_face_reaches_it() {
        let container = container();
        assert_eq!(
            container.slots, SLOTS,
            "the furnace menu's three slots: the engine drops a menu whose \
             slot count differs from the container's, and no one-slot \
             vanilla menu exists"
        );
        assert_eq!(
            container.inputs,
            vec![FUEL_SLOT, ENERGY_SLOT],
            "fuel and the energy slot's tablet may be inserted"
        );
        assert_eq!(
            container.outputs,
            vec![FUEL_SLOT, ENERGY_SLOT],
            "and taken back out"
        );
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| vec![FUEL_SLOT]),
            "automation reaches only the fuel slot from every face: there is \
             no side configuration, and the energy slot is the menu's"
        );
        assert_eq!(
            container.menu,
            Some(MENU.to_owned()),
            "the fuel slot shows in the vanilla furnace menu when the block is used"
        );
        assert_eq!(MENU, "minecraft:furnace", "the parent mekanism shape");
        assert_eq!(ENERGY_SLOT, 1, "the energy slot is the menu's second");
    }

    #[test]
    fn the_generator_declares_its_output_only_buffer() {
        let buffer = battery();
        assert_eq!(buffer.capacity, CAPACITY, "the generator's own capacity");
        assert_eq!(buffer.max_insert, 0, "nothing may fill it: output only");
        assert_eq!(
            buffer.max_extract, MAX_OUTPUT,
            "it drains at its output rate"
        );
        assert_eq!(buffer.insert_faces, [false; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_lava_tank_is_one_24000_tank_every_face_fills_and_drains() {
        let tanks = lava_tanks();
        assert_eq!(tanks.tanks, vec![LAVA_CAPACITY], "one 24,000 mB tank");
        assert_eq!(
            tanks.faces,
            std::array::from_fn(|_| vec![0]),
            "every face reaches the tank: there is no side configuration"
        );
        assert_eq!(tanks.inputs, vec![0], "a pipe may fill it");
        assert_eq!(tanks.outputs, vec![0], "and may read it");
    }

    #[test]
    fn the_written_tank_entry_is_the_one_the_fluid_capability_reads() {
        let mut saved = Tag::Compound(Compound::new());
        let state = HeatGenerator::from_saved(0, 10_730, 3_000.0);
        write(&mut saved, &state, 0, false);
        assert_eq!(
            tank_entry(&saved),
            Some((LAVA_FLUID.to_owned(), 10_730)),
            "the capability's list carries the same lava the int does"
        );
        let empty = HeatGenerator::new();
        write(&mut saved, &empty, 0, false);
        assert_eq!(
            tank_entry(&saved),
            Some(("minecraft:empty".to_owned(), 0)),
            "an empty tank reads empty, in place"
        );
        assert_eq!(
            tank_entry(&Tag::Compound(Compound::new())),
            None,
            "no list yet: an older save keeps its `lava` int"
        );
    }

    #[test]
    fn a_fresh_compound_is_an_empty_ambient_generator() {
        assert_eq!(read(&Tag::Compound(Compound::new())), HeatGenerator::new());
    }

    #[test]
    fn the_tick_s_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = Tag::Compound(Compound::new());
        let state = HeatGenerator::from_saved(49_152, 10_730, 6_755.0);
        write(&mut saved, &state, 112, true);
        assert_eq!(read(&saved), state, "energy, lava and heat round-trip");
        assert_eq!(
            saved.get("energy"),
            Some(&Tag::Int(49_152)),
            "the buffer is the int `energy` the energy capability reads"
        );
        assert_eq!(saved.get("produced"), Some(&Tag::Int(112)));
        assert_eq!(saved.get("burning"), Some(&Tag::Int(1)));
        assert_eq!(
            read(&saved).temperature(),
            675.5,
            "the heat is a double of the capacitor's stored heat"
        );
    }

    #[test]
    fn the_info_line_is_the_one_the_e2e_asserts() {
        let sight = Sight {
            id: GENERATOR.to_owned(),
            pos: [0, 100, 0],
            energy: 49_152,
            lava: 10_730,
            temperature: 675.46,
            produced: 112,
            burning: true,
            facing: Some("north".to_owned()),
            fuel: None,
        };
        assert_eq!(
            sight.line(768),
            "mekanismgenerators:heat_generator at 0,100,0: 49152/160000 FE, lava 10730/24000 mB, \
             temp 675.5 K, producing 112 FE/t, burning true, facing north, fuel empty, t=768"
        );
        let with_fuel = Sight {
            fuel: Some(("minecraft:coal".to_owned(), 55)),
            ..sight
        };
        assert!(
            with_fuel
                .line(459)
                .ends_with(", burning true, facing north, fuel minecraft:coal x55, t=459"),
            "a loaded fuel slot prints its item and count"
        );
    }

    #[test]
    fn a_broken_generators_payload_restores_its_state_clamped() {
        // The item a broken generator drops carries its saved compound as
        // vanilla's `minecraft:block_entity_data`, tagged with the block
        // entity's type id; placing it applies that compound, and `read`
        // clamps what a doctored payload asks for.
        let mut tag = Tag::Compound(Compound::new());
        write(
            &mut tag,
            &HeatGenerator::from_saved(160_000, 10_730, 6_755.0),
            0,
            false,
        );
        let Tag::Compound(compound) = &tag else {
            panic!("a written save is a compound");
        };
        let payload = carried_payload(compound, GENERATOR_TYPE_ID);
        assert_eq!(
            Tag::Compound(payload.clone()).get("id"),
            Some(&Tag::String(GENERATOR_TYPE_ID.into())),
            "the payload names the block entity it may be loaded into"
        );
        assert_eq!(
            read(&Tag::Compound(payload)),
            HeatGenerator::from_saved(160_000, 10_730, 6_755.0),
            "FE, lava and heat come back off the dropped item"
        );
        let mut forged = Compound::new();
        forged.insert("energy".into(), Tag::Int(999_999));
        forged.insert("lava".into(), Tag::Int(999_999));
        forged.insert(
            "heat".into(),
            Tag::Double(HeatGenerator::new().heat.to_bits()),
        );
        let restored = read(&Tag::Compound(carried_payload(&forged, GENERATOR_TYPE_ID)));
        assert_eq!(
            restored.energy, CAPACITY,
            "a doctored buffer clamps to full"
        );
        assert_eq!(
            restored.lava, LAVA_CAPACITY,
            "a doctored tank clamps to full"
        );
    }

    #[test]
    fn the_screen_data_carries_the_gauges_within_the_wire_range() {
        let state = HeatGenerator::from_saved(80_000, 12_000, 6_755.0);
        let data = screen_data(&state, true);
        assert_eq!(
            data,
            vec![12_000, 500, 6_755, 1],
            "lava mB, energy permille, heat x10, active — every slot fits the \
             16-bit wire (a raw 80,000 FE would wrap)"
        );
        assert!(
            screen_data(&HeatGenerator::new(), false)
                .iter()
                .all(|value| *value >= 0 && *value <= i16::MAX as i32),
            "an idle generator's data also fits"
        );
    }

    #[test]
    fn the_emitting_face_is_the_one_the_block_state_names() {
        assert_eq!(facing_of("north"), Some(Direction::North));
        assert_eq!(facing_of("south"), Some(Direction::South));
        assert_eq!(facing_of("west"), Some(Direction::West));
        assert_eq!(facing_of("east"), Some(Direction::East));
        assert_eq!(facing_of("up"), Some(Direction::Up));
        assert_eq!(facing_of("down"), Some(Direction::Down));
        assert_eq!(facing_of("sideways"), None, "an unknown name emits nowhere");
        assert_eq!(facing_of(""), None);
        assert_eq!(
            Direction::North.normal(),
            [0, 0, -1],
            "north is -z: the e2e's cube goes there"
        );
    }
}
