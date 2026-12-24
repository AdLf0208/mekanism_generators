//! The Industrial Turbine's glue: the casing's controller Part (formation
//! scan, saved multiblock state, tick, FE emission) and the
//! `/mekanismgenerators turbine …` command bodies.
//!
//! The rules live in [`crate::runtime`]: the cuboid validator (odd length and
//! width, one centred rotational complex, a contiguous rotor stack under it,
//! connected coils above it, vents at or above it) and the steam → FE
//! conversion. This file reads the level those rules need, ticks, and writes
//! the result back.
//!
//! The pin has no multiblock protocol (0 `multiblock` hits in the SDK), so the
//! formation is this port's own scan over `LevelRef::block` reads, exactly the
//! validator's rules. It has no chemical capability either: steam is a saved
//! long in the controller's compound (the gas generator's tank precedent),
//! fed by the harness command, and the FE buffer is a saved long the tick
//! pushes into adjacent energy acceptors (API 142).
//!
//! The controller is the cuboid's minimum corner, so one structure has one
//! master however many of its casings are clicked (upstream keeps one
//! multiblock data shared by every member tile).
use mod_api::{
    self, BlockDropsEvent, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Direction, ENERGY, Host,
    HostTransaction, InteractionResult, ItemDrop, ItemKey, ItemPlace, ItemResource, ItemStack,
    LevelHost, LevelRef, LevelSide, ModFluidTanks, ServerHost, StatefulBlockEntityEvent, Tag,
    UseItemOnEvent, UseWithoutItemEvent,
};

use crate::runtime::{
    BladeChange, BladeHeld, RotorClick, Turbine, TurbineCell, TurbineFormationError, TurbineShape,
    blade_drops, blade_use, steam_in, turbine_validate,
};

/// The turbine's blocks; the block entity type declared for the casing
/// carries the same path.
pub(crate) const CASING: &str = "mekanismgenerators:turbine_casing";
pub(crate) const VALVE: &str = "mekanismgenerators:turbine_valve";
pub(crate) const VENT: &str = "mekanismgenerators:turbine_vent";
pub(crate) const ROTOR: &str = "mekanismgenerators:turbine_rotor";
pub(crate) const COMPLEX: &str = "mekanismgenerators:rotational_complex";
pub(crate) const COIL: &str = "mekanismgenerators:electromagnetic_coil";
pub(crate) const CONDENSER: &str = "mekanismgenerators:saturating_condenser";

/// The Turbine Blade item the rotor installs.
pub(crate) const BLADE: &str = "mekanismgenerators:turbine_blade";

const CASING_TYPE: &str = "turbine_casing";
const VALVE_TYPE: &str = "turbine_valve";
const VENT_TYPE: &str = "turbine_vent";
const ROTOR_TYPE: &str = "turbine_rotor";

/// The blade item's key, resolved once in `register`: the click event gives a
/// borrowed stack, and naming the item needs the registrar.
pub(crate) static BLADE_ITEM: std::sync::OnceLock<ItemKey> = std::sync::OnceLock::new();

/// The water fluid id: the vent tank is water-only.
const WATER: &str = "minecraft:water";

/// The valve's inlet tank, in mB: the 5x5x5 turbine's steam capacity
/// (`25 x 64,000`), the smallest a formed turbine has. Upstream's tank scales
/// with the structure, but the pin's tank declaration is static, so a larger
/// turbine's capacity is not reachable through this inlet (recorded).
pub(crate) const TURBINE_INLET_TANK: i32 = 1_600_000;

/// The casing's block entity type, built in `Hooks::register`.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(CASING_TYPE)
        .blocks(&[CASING_TYPE])
        .build()
}

/// The valve's block entity type, built in `Hooks::register`.
pub(crate) fn declare_valve(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(VALVE_TYPE)
        .blocks(&[VALVE_TYPE])
        .build()
}

/// The vent's block entity type, built in `Hooks::register`.
pub(crate) fn declare_vent(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(VENT_TYPE)
        .blocks(&[VENT_TYPE])
        .build()
}

/// The rotor's block entity type, built in `Hooks::register`: each rotor
/// houses its own blades.
pub(crate) fn declare_rotor(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(ROTOR_TYPE)
        .blocks(&[ROTOR_TYPE])
        .build()
}

/// The valve's inlet tank, as `Registrar::block_fluids` declares it: one
/// 1,600,000 mB tank every face reaches, fillable and drainable (upstream's
/// valve exposes the multiblock's steam tank to pipes).
pub(crate) fn steam_tank() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![TURBINE_INLET_TANK];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = vec![0];
    tanks
}

/// The vent's water tank, as `Registrar::block_fluids` declares it: one
/// [`crate::runtime::TURBINE_VENT_TANK`] mB tank every face drains, nothing
/// fills (upstream's vent tank is output-only and the vents extract it).
pub(crate) fn vent_tank() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![crate::runtime::TURBINE_VENT_TANK];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.outputs = vec![0];
    tanks
}

/// The first tank's entry in a saved compound, as the game's `fluids` list
/// keeps it (`{Fluid, Amount}`); `None` when the compound carries no tank.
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

/// Write the first tank's entry back: the fluid and its amount, empty at 0.
fn set_tank(saved: &mut Tag, fluid: &str, amount: i64) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    let mut entry = Compound::new();
    if amount > 0 {
        entry.insert("Fluid".into(), Tag::String(fluid.into()));
        let clamped = i32::try_from(amount).unwrap_or(i32::MAX);
        entry.insert("Amount".into(), Tag::Int(clamped));
    } else {
        entry.insert("Fluid".into(), Tag::String("minecraft:empty".into()));
        entry.insert("Amount".into(), Tag::Int(0));
    }
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

/// A saved position list, flat `x y z` ints, in box order.
fn read_positions(saved: &Tag, key: &str) -> Vec<[i32; 3]> {
    let mut positions = Vec::new();
    let Some(Tag::List(list)) = saved.get(key) else {
        return positions;
    };
    for chunk in list.chunks(3) {
        if let [Tag::Int(x), Tag::Int(y), Tag::Int(z)] = chunk {
            positions.push([*x, *y, *z]);
        }
    }
    positions
}

/// Save a position list, flat `x y z` ints.
fn write_positions(saved: &mut Tag, key: &str, positions: &[[i32; 3]]) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    let mut list = Vec::with_capacity(positions.len() * 3);
    for position in positions {
        list.extend([
            Tag::Int(position[0]),
            Tag::Int(position[1]),
            Tag::Int(position[2]),
        ]);
    }
    nbt.insert(key.into(), Tag::List(list));
}

/// The valve positions saved at formation, in box order.
fn read_valves(saved: &Tag) -> Vec<[i32; 3]> {
    read_positions(saved, "valves")
}

/// Save the valve positions, flat `x y z` ints.
fn write_valves(saved: &mut Tag, valves: &[[i32; 3]]) {
    write_positions(saved, "valves", valves);
}

/// The vent positions saved at formation, in box order.
fn read_vents(saved: &Tag) -> Vec<[i32; 3]> {
    read_positions(saved, "vents_positions")
}

/// Save the vent positions, flat `x y z` ints.
fn write_vents(saved: &mut Tag, vents: &[[i32; 3]]) {
    write_positions(saved, "vents_positions", vents);
}

/// A saved int, 0 when absent or of another type.
fn int(saved: &Tag, key: &str) -> i32 {
    match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// A saved long, 0 when absent or of another type.
fn long(saved: &Tag, key: &str) -> i64 {
    match saved.get(key) {
        Some(Tag::Long(value)) => *value,
        _ => 0,
    }
}

/// A saved boolean as the int 0/1.
fn flag(saved: &Tag, key: &str) -> bool {
    int(saved, key) != 0
}

/// The saved formation-failure reason, empty when the last scan succeeded.
fn saved_reason(saved: &Tag) -> String {
    match saved.get("reason") {
        Some(Tag::String(text)) => text.to_string_lossy(),
        _ => String::new(),
    }
}

/// The turbine saved in a block entity's compound.
pub(crate) fn read(saved: &Tag) -> Turbine {
    Turbine {
        formed: flag(saved, "formed"),
        min: [int(saved, "minx"), int(saved, "miny"), int(saved, "minz")],
        max: [int(saved, "maxx"), int(saved, "maxy"), int(saved, "maxz")],
        complex: [int(saved, "cx"), int(saved, "cy"), int(saved, "cz")],
        blades: int(saved, "blades"),
        coils: int(saved, "coils"),
        vents: int(saved, "vents"),
        condensers: int(saved, "condensers"),
        lower_volume: int(saved, "lower_volume"),
        steam: long(saved, "steam"),
        energy: long(saved, "energy"),
        water: long(saved, "water"),
        flow: long(saved, "flow"),
        production: long(saved, "production"),
    }
}

/// Write the turbine back into a block entity's compound.
fn write(saved: &mut Tag, turbine: &Turbine, reason: &str) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    nbt.insert("formed".into(), Tag::Int(i32::from(turbine.formed)));
    nbt.insert("minx".into(), Tag::Int(turbine.min[0]));
    nbt.insert("miny".into(), Tag::Int(turbine.min[1]));
    nbt.insert("minz".into(), Tag::Int(turbine.min[2]));
    nbt.insert("maxx".into(), Tag::Int(turbine.max[0]));
    nbt.insert("maxy".into(), Tag::Int(turbine.max[1]));
    nbt.insert("maxz".into(), Tag::Int(turbine.max[2]));
    nbt.insert("cx".into(), Tag::Int(turbine.complex[0]));
    nbt.insert("cy".into(), Tag::Int(turbine.complex[1]));
    nbt.insert("cz".into(), Tag::Int(turbine.complex[2]));
    nbt.insert("blades".into(), Tag::Int(turbine.blades));
    nbt.insert("coils".into(), Tag::Int(turbine.coils));
    nbt.insert("vents".into(), Tag::Int(turbine.vents));
    nbt.insert("condensers".into(), Tag::Int(turbine.condensers));
    nbt.insert("lower_volume".into(), Tag::Int(turbine.lower_volume));
    nbt.insert("steam".into(), Tag::Long(turbine.steam));
    nbt.insert("energy".into(), Tag::Long(turbine.energy));
    nbt.insert("water".into(), Tag::Long(turbine.water));
    nbt.insert("flow".into(), Tag::Long(turbine.flow));
    nbt.insert("production".into(), Tag::Long(turbine.production));
    nbt.insert("reason".into(), Tag::String(reason.into()));
}

/// The level being ticked: the one in place (the wind generator's helper).
fn in_place_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
        .or_else(|| host.level(host.dimension()))
}

/// One cell of the turbine box, by the block standing there; a rotor carries
/// the blades its block entity houses.
fn cell(level: LevelRef, host: &mut dyn ServerHost, pos: [i32; 3]) -> TurbineCell {
    let Some(block) = level.block(&*host, pos) else {
        return TurbineCell::Foreign;
    };
    let id = block.id(&*host);
    match id.as_str() {
        CASING => TurbineCell::Casing,
        VALVE => TurbineCell::Valve,
        VENT => TurbineCell::Vent,
        ROTOR => TurbineCell::Rotor {
            blades: rotor_blades(level, host, pos),
        },
        COMPLEX => TurbineCell::Complex,
        COIL => TurbineCell::Coil,
        CONDENSER => TurbineCell::Condenser,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => TurbineCell::Air,
        _ => TurbineCell::Foreign,
    }
}

/// The blades a rotor block entity houses, clamped to the rotor's cap; 0
/// when the block entity cannot be read (an empty rotor).
fn rotor_blades(level: LevelRef, host: &mut dyn ServerHost, pos: [i32; 3]) -> i32 {
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    let Some(data) = entity.data(&*host) else {
        return 0;
    };
    housed_blades(&Tag::Compound(data))
}

/// The saved blade count, read through the cap (`TileEntityTurbineRotor.blades`).
fn housed_blades(saved: &Tag) -> i32 {
    int(saved, "blades").clamp(0, crate::runtime::TURBINE_BLADES_PER_ROTOR)
}

/// Scan the level around `pos`: the validator's shape.
fn scan(
    level: LevelRef,
    host: &mut dyn ServerHost,
    pos: [i32; 3],
) -> Result<TurbineShape, TurbineFormationError> {
    turbine_validate(pos, |at| cell(level, host, at))
}

/// The shell positions of a formed shape holding `wanted`, in box order.
fn shell_positions_of(
    level: LevelRef,
    host: &mut dyn ServerHost,
    shape: &TurbineShape,
    wanted: TurbineCell,
) -> Vec<[i32; 3]> {
    let mut found = Vec::new();
    for x in shape.min[0]..=shape.max[0] {
        for y in shape.min[1]..=shape.max[1] {
            for z in shape.min[2]..=shape.max[2] {
                let pos = [x, y, z];
                if !crate::runtime::turbine_is_boundary(shape.min, shape.max, pos) {
                    continue;
                }
                if cell(level, host, pos) == wanted {
                    found.push(pos);
                }
            }
        }
    }
    found
}

/// The valve positions of a formed shape, in box order.
fn valves_of(level: LevelRef, host: &mut dyn ServerHost, shape: &TurbineShape) -> Vec<[i32; 3]> {
    shell_positions_of(level, host, shape, TurbineCell::Valve)
}

/// The vent positions of a formed shape, in box order.
fn vents_of(level: LevelRef, host: &mut dyn ServerHost, shape: &TurbineShape) -> Vec<[i32; 3]> {
    shell_positions_of(level, host, shape, TurbineCell::Vent)
}

/// Try to form the turbine around `pos` (the clicked casing), saving the
/// shape or the failure reason in the controller's block entity.
fn form(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let scanned = scan(level, host, pos);
    // A successful scan names the controller (the cuboid's minimum corner);
    // a failed one reports on the casing that was clicked.
    let target = match &scanned {
        Ok(shape) => shape.min,
        Err(_) => pos,
    };
    let Some(entity) = host.block_entity(level, target) else {
        return;
    };
    let Some(data) = entity.data(&*host) else {
        return;
    };
    let mut saved = Tag::Compound(data);
    let mut turbine = read(&saved);
    let mut valves = read_valves(&saved);
    let mut vents = read_vents(&saved);
    let reason = match scanned {
        Ok(shape) => {
            turbine.form(shape);
            valves = valves_of(level, host, &shape);
            vents = vents_of(level, host, &shape);
            String::new()
        }
        Err(error) => {
            valves.clear();
            vents.clear();
            error.reason()
        }
    };
    write(&mut saved, &turbine, &reason);
    write_valves(&mut saved, &valves);
    write_vents(&mut saved, &vents);
    let Tag::Compound(nbt) = saved else {
        return;
    };
    let _ = entity.merge_data(host, nbt);
}

/// Move steam from the saved valves' inlet tanks into the turbine's steam
/// store, clamped to its capacity (upstream's valves expose the multiblock's
/// chemical tank; here the tank is on each valve and the controller drains it).
fn pull_steam(
    host: &mut dyn ServerHost,
    level: LevelRef,
    valves: &[[i32; 3]],
    turbine: &mut Turbine,
) {
    for &pos in valves {
        let room = turbine.steam_capacity() - turbine.steam;
        if room <= 0 {
            break;
        }
        let Some(entity) = host.block_entity(level, pos) else {
            continue;
        };
        let Some(data) = entity.data(&*host) else {
            continue;
        };
        let mut saved = Tag::Compound(data);
        let Some((fluid, amount)) = tank_entry(&saved) else {
            continue;
        };
        let moved = steam_in(&fluid, i64::from(amount), room);
        if moved <= 0 {
            continue;
        }
        turbine.steam += moved;
        set_tank(&mut saved, &fluid, i64::from(amount) - moved);
        if let Tag::Compound(nbt) = saved {
            let _ = entity.merge_data(host, nbt);
        }
    }
}

/// Hand the controller's vent tank to the vents' own tanks, each up to its
/// room (upstream's vents expose the multiblock vent tank; the pin's fluid
/// capability is per block). Each vent's Part then emits it to its neighbours.
fn push_vent_water(
    host: &mut dyn ServerHost,
    level: LevelRef,
    vents: &[[i32; 3]],
    turbine: &mut Turbine,
) {
    for &pos in vents {
        if turbine.water <= 0 {
            break;
        }
        let Some(entity) = host.block_entity(level, pos) else {
            continue;
        };
        let Some(data) = entity.data(&*host) else {
            continue;
        };
        let mut saved = Tag::Compound(data);
        let (fluid, amount) = tank_entry(&saved).unwrap_or(("minecraft:empty".to_owned(), 0));
        if amount > 0 && fluid != WATER {
            continue; // the vent tank is water-only: a foreign fluid fills it
        }
        let room = i64::from(crate::runtime::TURBINE_VENT_TANK) - i64::from(amount);
        let moved = turbine.vent_out(room);
        if moved <= 0 {
            continue;
        }
        set_tank(&mut saved, WATER, i64::from(amount) + moved);
        if let Tag::Compound(nbt) = saved {
            let _ = entity.merge_data(host, nbt);
        }
    }
}

/// What `/mekanismgenerators turbine info` prints about one turbine.
struct Sight<'a> {
    pos: [i32; 3],
    turbine: &'a Turbine,
    reason: &'a str,
    /// The water held by the structure's vent tanks, summed.
    vent_water: i64,
}

impl Sight<'_> {
    /// The report line, with the world time it was taken at (`t=` proves the
    /// reply is fresh, as the other generators' lines do).
    fn line(&self, t: i64) -> String {
        let r = self.turbine;
        let [x, y, z] = r.size();
        let formed = if r.formed {
            format!("formed true {x}x{y}x{z}")
        } else if self.reason.is_empty() {
            "formed false".to_owned()
        } else {
            format!("formed false ({})", self.reason)
        };
        format!(
            "mekanismgenerators:turbine_casing at {},{},{}: {formed}, blades {}, coils {}, \
             vents {}, condensers {}, dispersers {}, lower volume {}, volume {}, steam {}/{} mB, \
             flow {} mB/t, production {} FE/t, energy {}/{} FE, water {}/{} mB, vent water {} mB, \
             t={t}",
            self.pos[0],
            self.pos[1],
            self.pos[2],
            r.blades,
            r.coils,
            r.vents,
            r.condensers,
            r.dispersers(),
            r.lower_volume,
            r.volume(),
            r.steam,
            r.steam_capacity(),
            r.flow,
            r.production,
            r.energy,
            r.energy_capacity(),
            r.water,
            r.vent_capacity(),
            self.vent_water,
        )
    }
}

/// `/mekanismgenerators turbine info <pos>`: the controller standing there.
pub(crate) fn info_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let dimension = host.dimension();
    let Some(level) = in_place_level(host) else {
        return Some(format!(
            "mekanismgenerators:turbine_casing at {},{},{}: no level for {dimension}",
            pos[0], pos[1], pos[2]
        ));
    };
    let Some(block) = level.block(&*host, pos) else {
        return Some(format!(
            "mekanismgenerators:turbine_casing at {},{},{}: no block in {dimension}",
            pos[0], pos[1], pos[2]
        ));
    };
    let id = block.id(&*host);
    let t = level.game_time(&*host).unwrap_or(0);
    if id == CASING {
        let Some(saved) = host
            .block_entity(level, pos)
            .and_then(|entity| entity.data(&*host))
            .map(Tag::Compound)
        else {
            return Some(format!(
                "mekanismgenerators:turbine_casing at {},{},{}: unreadable block entity, t={t}",
                pos[0], pos[1], pos[2]
            ));
        };
        let turbine = read(&saved);
        let reason = saved_reason(&saved);
        let mut vent_water = 0_i64;
        for vent in read_vents(&saved) {
            let Some(entity) = host.block_entity(level, vent) else {
                continue;
            };
            let Some(data) = entity.data(&*host) else {
                continue;
            };
            vent_water +=
                tank_entry(&Tag::Compound(data)).map_or(0, |(_, amount)| i64::from(amount));
        }
        return Some(
            Sight {
                pos,
                turbine: &turbine,
                reason: &reason,
                vent_water,
            }
            .line(t),
        );
    }
    Some(format!(
        "mekanismgenerators:turbine_casing at {},{},{}: not the controller ({id}), t={t}",
        pos[0], pos[1], pos[2]
    ))
}

/// Merge one field into a block entity's saved compound.
fn patch(
    host: &mut dyn ServerHost,
    entity: mod_api::BlockEntityRef,
    key: &str,
    value: Tag,
) -> Option<()> {
    let mut field = Compound::new();
    field.insert(key.into(), value);
    entity.merge_data(host, field).ok().map(|_| ())
}

/// The controller's saved turbine at `pos`, or `None` when no casing stands
/// there.
fn turbine_data(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
) -> Option<(mod_api::BlockEntityRef, Tag)> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != CASING {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let saved = Tag::Compound(entity.data(&*host)?);
    Some((entity, saved))
}

/// `/mekanismgenerators turbine steam <amount> <pos>`: set the steam tank.
pub(crate) fn set_steam(host: &mut dyn ServerHost, pos: [i32; 3], amount: i64) -> Option<i64> {
    let (entity, saved) = turbine_data(host, pos)?;
    let mut turbine = read(&saved);
    let after = turbine.set_steam(amount);
    patch(host, entity, "steam", Tag::Long(after))?;
    Some(after)
}

/// Push the buffer into every adjacent energy acceptor, the emission
/// upstream does through its valves' `CableUtils.emit`.
fn emit_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], turbine: &mut Turbine) {
    if turbine.energy <= 0 {
        return;
    }
    for face in [
        Direction::Down,
        Direction::Up,
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ] {
        let [dx, dy, dz] = face.normal();
        let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        let Some(target) = level.capability(&mut *host, &ENERGY, at, Some(face.opposite())) else {
            continue;
        };
        let offer = u32::try_from(turbine.energy).unwrap_or(u32::MAX);
        let accepted = host
            .transaction(|host, tx| Ok::<u32, ()>(target.insert(host, tx, offer)))
            .unwrap_or(0);
        turbine.energy -= i64::from(accepted);
        if turbine.energy <= 0 {
            break;
        }
    }
}

/// The casing's behaviour: the controller Part, ticked on the server.
pub(crate) struct TurbineCasingPart;

#[mod_api::horizon_part]
impl BlockPart for TurbineCasingPart {
    /// Right-click with an empty hand: try to form (upstream's `onRightClick`).
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        form(host, event.click.pos);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineCasingPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// This block owns a mod block entity: the state factory that makes the
    /// casing's saved data real.
    fn stateful_block_entity(&self, _host: &dyn Host, event: &mut StatefulBlockEntityEvent<'_>) {
        if event.block == CASING {
            event.stateful = true;
        }
    }

    /// `EntityBlock.getTicker`: it ticks.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: revalidate every 20 ticks, run the turbine's
    /// conversion, emit the FE and the vent water, persist.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let before = read(&saved);
        let mut valves = read_valves(&saved);
        let before_valves = valves.clone();
        let mut vents = read_vents(&saved);
        let before_vents = vents.clone();
        let mut turbine = before;
        let mut reason = saved_reason(&saved);
        if let Some(level) = in_place_level(host) {
            let now = level.game_time(&*host).unwrap_or(0);
            if turbine.formed && now % 20 == 0 {
                match scan(level, host, pos) {
                    Ok(shape)
                        if shape.min == turbine.min
                            && shape.max == turbine.max
                            && shape.complex == turbine.complex
                            && shape.coils == turbine.coils
                            && shape.vents == turbine.vents
                            && shape.condensers == turbine.condensers
                            && shape.lower_volume == turbine.lower_volume =>
                    {
                        // A blade installed on a running turbine updates the
                        // count (upstream's `multiblock.blades++`), it does not
                        // unform the structure: only the multiplier changes.
                        turbine.blades = shape.blades;
                        valves = valves_of(level, host, &shape);
                        vents = vents_of(level, host, &shape);
                        reason.clear();
                    }
                    Ok(_) | Err(_) => {
                        turbine.unform();
                        valves.clear();
                        vents.clear();
                        reason =
                            "the structure is no longer a valid Industrial Turbine.".to_owned();
                    }
                }
            }
            if turbine.formed {
                pull_steam(host, level, &valves, &mut turbine);
                turbine.tick();
                push_vent_water(host, level, &vents, &mut turbine);
                emit_energy(host, level, pos, &mut turbine);
            }
        }
        write(&mut saved, &turbine, &reason);
        write_valves(&mut saved, &valves);
        write_vents(&mut saved, &vents);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if turbine == before && valves == before_valves && vents == before_vents {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The rotor's behaviour: its block entity houses up to two Turbine Blades,
/// and the validator reads the saved count instead of a fixed number.
pub(crate) struct TurbineRotorPart;

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineRotorPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The rotor owns a mod block entity too (its blades).
    fn stateful_block_entity(&self, _host: &dyn Host, event: &mut StatefulBlockEntityEvent<'_>) {
        if event.block == ROTOR {
            event.stateful = true;
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for TurbineRotorPart {
    /// Right-click a rotor: a Turbine Blade installs one up to two, and a
    /// sneak-click with an empty hand or a blade stack takes one back
    /// (upstream's `BlockTurbineRotor.useItemOn` -> `TileEntityTurbineRotor`'s
    /// `addBlade`/take-back branch).
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let blade = *BLADE_ITEM.get()?;
        let level = host.level(host.dimension())?;
        let entity = host.block_entity(level, event.click.pos)?;
        let saved = Tag::Compound(entity.data(&*host)?);
        let housed = housed_blades(&saved);
        let held = match event.click.stack {
            None => BladeHeld::Empty,
            Some(stack) if stack.item() == blade => BladeHeld::Blade,
            Some(_) => BladeHeld::Other,
        };
        let click = if sneaking(host, level, event.click.player) {
            RotorClick::Sneak
        } else {
            RotorClick::Use
        };
        let place = ItemPlace::PlayerHand {
            player: event.click.player,
            hand: event.click.hand,
        };
        let after = match blade_use(housed, click, held) {
            BladeChange::None => return None,
            BladeChange::Install(after) => {
                // The engine's own item move: a creative hand gives the blade
                // without losing it, and the changed slot is synced.
                let stack = event.click.stack?;
                let resource = ItemResource::of(stack);
                let taken = host
                    .transaction(|host, tx| Ok::<u32, ()>(place.extract(host, tx, &resource, 1)))
                    .unwrap_or(0);
                if taken == 0 {
                    return None;
                }
                after
            }
            BladeChange::Remove(after) => {
                // One blade goes back into the clicker's hand.
                let stack = ItemStack::of(blade);
                let resource = ItemResource::of(&stack);
                let given = host
                    .transaction(|host, tx| Ok::<u32, ()>(place.insert(host, tx, &resource, 1)))
                    .unwrap_or(0);
                if given == 0 {
                    return None;
                }
                after
            }
        };
        let mut field = Compound::new();
        field.insert("blades".into(), Tag::Int(after));
        let _ = entity.merge_data(host, field);
        Some(InteractionResult::Consume)
    }
}

/// Whether the clicking player holds sneak (`Player.isSecondaryUseActive`,
/// what `BlockTurbineRotor.useItemOn` branches on). A player not in the
/// level's player list reads as not sneaking.
fn sneaking(host: &mut dyn ServerHost, level: LevelRef, player: u128) -> bool {
    level
        .online_players(&*host)
        .unwrap_or_default()
        .into_iter()
        .find(|online| online.uuid() == player)
        .and_then(|online| online.is_secondary_use_active(&*host))
        .unwrap_or(false)
}

/// A broken rotor gives its housed blades back as `turbine_blade` item drops
/// (`TileEntityTurbineRotor.blockRemoved` pops `getHousedBlades()` of the item).
pub(crate) fn rotor_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>, blade: ItemKey) {
    if level.state_block(event.state) != Some(ROTOR) {
        return;
    }
    let Some(entity) = event.block_entity else {
        return;
    };
    let Some(saved) = level.block_entity_data(entity) else {
        return;
    };
    let housed = blade_drops(housed_blades(&Tag::Compound(saved)));
    let Some(stack) = ItemStack::new(blade, u32::try_from(housed).unwrap_or(0)) else {
        return;
    };
    let position = [
        f64::from(event.pos.x) + 0.5,
        f64::from(event.pos.y) + 0.5,
        f64::from(event.pos.z) + 0.5,
    ];
    event
        .drops
        .push(ItemDrop::new(stack, position, [0.0, 0.0, 0.0], 10));
}

/// The valve's behaviour: it owns the inlet tank the controller drains.
pub(crate) struct TurbineValvePart;

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineValvePart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The valve owns a mod block entity too (its inlet tank).
    fn stateful_block_entity(&self, _host: &dyn Host, event: &mut StatefulBlockEntityEvent<'_>) {
        if event.block == VALVE {
            event.stateful = true;
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for TurbineValvePart {}

/// The vent's behaviour: it owns the water tank the controller fills and
/// emits it to adjacent fluid handlers (upstream's vents extract the vent
/// tank with `FluidUtils.emit`).
pub(crate) struct TurbineVentPart;

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineVentPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The vent owns a mod block entity too (its water tank).
    fn stateful_block_entity(&self, _host: &dyn Host, event: &mut StatefulBlockEntityEvent<'_>) {
        if event.block == VENT {
            event.stateful = true;
        }
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: move the water tank into adjacent fluid handlers.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let mut moved = 0_i64;
        if let Some(level) = in_place_level(host) {
            moved = emit_water(host, level, pos, &mut saved);
        }
        let Tag::Compound(nbt) = saved else {
            return;
        };
        event.entity.nbt = nbt;
        if moved == 0 {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for TurbineVentPart {}

/// Move the vent's water tank into adjacent fluid handlers. Answers what left.
fn emit_water(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], saved: &mut Tag) -> i64 {
    use mod_api::{FLUIDS, FluidResource, FluidStack};

    let Some((fluid, amount)) = tank_entry(saved) else {
        return 0;
    };
    if amount <= 0 || fluid != WATER {
        return 0;
    }
    let Some(key) = host.fluid_key(WATER) else {
        return 0;
    };
    let resource = FluidResource::of(&FluidStack::new(key, 1));
    let mut left = i64::from(amount);
    for face in Direction::ALL {
        if left <= 0 {
            break;
        }
        let [dx, dy, dz] = face.normal();
        let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        // The valve is this turbine's steam inlet: upstream's valve tank is
        // steam-only and refuses water, but the pin's tank declaration is
        // untyped, so the vent leaves it alone rather than polluting it.
        let adjacent = level.block(&*host, at);
        if adjacent.is_some_and(|block| block.id(&*host) == VALVE) {
            continue;
        }
        let Some(target) = level.capability(&mut *host, &FLUIDS, at, Some(face.opposite())) else {
            continue;
        };
        for index in 0..target.size(&mut *host) {
            if left <= 0 {
                break;
            }
            let room = i64::from(target.capacity(&mut *host, index, &resource))
                .saturating_sub(i64::from(target.amount(&mut *host, index)));
            let offer = u32::try_from(room.min(left)).unwrap_or(0);
            if offer == 0 {
                continue;
            }
            let accepted = host
                .transaction(|host, tx| {
                    Ok::<u32, ()>(target.insert(host, tx, index, &resource, offer))
                })
                .unwrap_or(0);
            left -= i64::from(accepted);
        }
    }
    set_tank(saved, WATER, left);
    i64::from(amount) - left
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_turbine_state_round_trips_through_the_compound() {
        let mut saved = Tag::Compound(Compound::new());
        let mut turbine = Turbine::new();
        turbine.form(TurbineShape {
            min: [2, 2, 2],
            max: [6, 6, 6],
            complex: [4, 4, 4],
            blades: 2,
            coils: 1,
            vents: 1,
            condensers: 0,
            lower_volume: 25,
        });
        turbine.set_steam(1_000_000);
        turbine.tick();
        write(&mut saved, &turbine, "why not");
        assert_eq!(read(&saved), turbine, "every saved field round-trips");
        assert_eq!(saved_reason(&saved), "why not");
    }

    #[test]
    fn the_info_line_is_the_one_the_e2e_parses() {
        let mut turbine = Turbine::new();
        turbine.form(TurbineShape {
            min: [2, 2, 2],
            max: [6, 6, 6],
            complex: [4, 4, 4],
            blades: 2,
            coils: 1,
            vents: 1,
            condensers: 0,
            lower_volume: 25,
        });
        turbine.set_steam(1_600_000);
        turbine.tick();
        let sight = Sight {
            pos: [2, 2, 2],
            turbine: &turbine,
            reason: "",
            vent_water: 0,
        };
        let line = sight.line(7);
        assert!(line.starts_with("mekanismgenerators:turbine_casing at 2,2,2: formed true 5x5x5"));
        assert!(line.contains(
            "blades 2, coils 1, vents 1, condensers 0, dispersers 8, lower volume 25, volume 98"
        ));
        assert!(line.contains("steam 1568000/1600000 mB"));
        assert!(line.contains("flow 32000 mB/t"));
        assert!(line.contains("production 22857 FE/t"));
        assert!(line.contains("energy 22857/1568000000 FE"));
        assert!(line.contains("water 0/0 mB"), "no condenser, no vent tank");
        assert!(line.contains("vent water 0 mB"), "no vent tank water read");
        assert!(line.ends_with("t=7"));
        let unformed = Turbine::new();
        let sight = Sight {
            pos: [0, 0, 1],
            turbine: &unformed,
            reason: "Couldn't form, no Rotational Complex present.",
            vent_water: 0,
        };
        assert!(sight.line(3).contains("formed false (Couldn't form"));
    }

    #[test]
    fn the_valve_tank_is_the_inlet_every_face_reaches() {
        let tanks = steam_tank();
        assert_eq!(tanks.tanks, vec![TURBINE_INLET_TANK]);
        for face in &tanks.faces {
            assert_eq!(face.len(), 1, "every face reaches the inlet");
            assert_eq!(face[0], 0, "every face reaches the inlet");
        }
        assert_eq!(tanks.inputs, vec![0]);
        assert_eq!(tanks.outputs, vec![0]);
    }

    #[test]
    fn the_vent_tank_is_the_output_every_face_reaches() {
        let tanks = vent_tank();
        assert_eq!(tanks.tanks, vec![crate::runtime::TURBINE_VENT_TANK]);
        for face in &tanks.faces {
            assert_eq!(face.len(), 1, "every face reaches the vent tank");
            assert_eq!(face[0], 0, "every face reaches the vent tank");
        }
        assert!(tanks.inputs.is_empty(), "nothing fills it: output only");
        assert_eq!(tanks.outputs, vec![0]);
    }

    #[test]
    fn the_rotor_saved_blades_are_clamped_to_the_cap() {
        let mut saved = Tag::Compound(Compound::new());
        assert_eq!(housed_blades(&saved), 0, "a fresh rotor houses none");
        if let Tag::Compound(nbt) = &mut saved {
            nbt.insert("blades".into(), Tag::Int(1));
        }
        assert_eq!(housed_blades(&saved), 1);
        if let Tag::Compound(nbt) = &mut saved {
            nbt.insert("blades".into(), Tag::Int(2));
        }
        assert_eq!(housed_blades(&saved), 2);
        if let Tag::Compound(nbt) = &mut saved {
            nbt.insert("blades".into(), Tag::Int(9));
        }
        assert_eq!(housed_blades(&saved), 2, "a corrupt count reads as the cap");
    }

    #[test]
    fn the_saved_vent_list_round_trips_through_the_compound() {
        let mut saved = Tag::Compound(Compound::new());
        write_vents(&mut saved, &[[1, 2, 3], [4, 5, 6]]);
        assert_eq!(read_vents(&saved), vec![[1, 2, 3], [4, 5, 6]]);
        assert_eq!(read_valves(&saved), Vec::<[i32; 3]>::new(), "its own key");
        write_vents(&mut saved, &[]);
        assert!(read_vents(&saved).is_empty());
    }

    #[test]
    fn the_saved_valve_list_round_trips_through_the_compound() {
        let mut saved = Tag::Compound(Compound::new());
        write_valves(&mut saved, &[[1, 2, 3], [4, 5, 6]]);
        assert_eq!(read_valves(&saved), vec![[1, 2, 3], [4, 5, 6]]);
        write_valves(&mut saved, &[]);
        assert!(read_valves(&saved).is_empty());
    }

    #[test]
    fn a_valve_tank_entry_reads_as_steam_only_when_it_holds_steam() {
        let steam = crate::runtime::STEAM_FLUID;
        let mut saved = Tag::Compound(Compound::new());
        set_tank(&mut saved, steam, 10_730);
        assert_eq!(tank_entry(&saved), Some((steam.to_owned(), 10_730)));
        set_tank(&mut saved, "minecraft:water", 500);
        let (fluid, amount) = tank_entry(&saved).expect("the tank entry is written");
        assert_eq!(steam_in(&fluid, i64::from(amount), 1_600_000), 0);
        assert_eq!(tank_entry(&Tag::Compound(Compound::new())), None);
    }
}
