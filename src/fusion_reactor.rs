//! The Fusion Reactor's glue: the controller's Part (formation scan, saved
//! multiblock state, tick, FE emission), the port's water tank and their share
//! of the `/mekanismgenerators fusion …` command bodies.
//!
//! The rules live in [`crate::runtime`]: the fixed 5x5x5 validator (top-centre
//! controller, per-face wall grid), the plasma burn and the plasma → casing →
//! water/FE heat transfer. This file reads the level those rules need, ticks,
//! and writes the result back.
//!
//! The pin has no multiblock protocol (0 `multiblock` hits in the SDK), so the
//! formation is this port's own scan over `LevelRef::block` reads, exactly the
//! validator's rules. It has no chemical or heat capability either: deuterium,
//! tritium, D-T fuel, steam and the plasma/casing temperatures are saved values
//! in the controller's compound (the gas generator's tank precedent), and the
//! water coolant is the port block's real `horizon:fluids` tank, which the
//! controller drains through the fluid capability.
//!
//! The controller is the top face centre, upstream's only legal position, so
//! one structure has one master however many of its blocks are clicked.
use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, Compound, Direction, ENERGY, FLUIDS, Host, HostTransaction,
    InteractionResult, LevelRef, LevelSide, ModFluidTanks, ServerHost, StatefulBlockEntityEvent,
    Tag, UseWithoutItemEvent,
};

use crate::runtime::{
    AMBIENT_TEMPERATURE, FUSION_DEFAULT_INJECTION_RATE, FUSION_FUEL_CAPACITY, FUSION_MAX_INJECTION,
    FUSION_WATER_PER_INJECTION, Fusion, FusionCell, FusionFormationError, FusionShape,
    fusion_validate,
};

/// The reactor's blocks; the block entity types declared for the controller
/// and the port carry the same paths.
pub(crate) const FRAME: &str = "mekanismgenerators:fusion_reactor_frame";
pub(crate) const PORT: &str = "mekanismgenerators:fusion_reactor_port";
pub(crate) const CONTROLLER: &str = "mekanismgenerators:fusion_reactor_controller";
pub(crate) const LASER: &str = "mekanismgenerators:laser_focus_matrix";

const CONTROLLER_TYPE: &str = "fusion_reactor_controller";
const PORT_TYPE: &str = "fusion_reactor_port";

/// The water fluid id.
const WATER: &str = "minecraft:water";

/// The port's water tank: one tank for the reactor's capacity at the default
/// injection rate (`injectionRate x waterPerInjection`), fillable and
/// drainable by neighbours and by the controller.
pub(crate) fn water_tank() -> ModFluidTanks {
    let capacity =
        i32::try_from(FUSION_WATER_PER_INJECTION * i64::from(FUSION_DEFAULT_INJECTION_RATE))
            .unwrap_or(i32::MAX);
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![capacity];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = vec![0];
    tanks
}

/// The controller's block entity type, built in `Hooks::register`.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(CONTROLLER_TYPE)
        .blocks(&[CONTROLLER_TYPE])
        .build()
}

/// The port's block entity type.
pub(crate) fn declare_port(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(PORT_TYPE)
        .blocks(&[PORT_TYPE])
        .build()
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

/// A saved double (stored as its bits, as the fission reactor does),
/// `default` when absent.
fn double(saved: &Tag, key: &str, default: f64) -> f64 {
    match saved.get(key) {
        Some(Tag::Double(bits)) => f64::from_bits(*bits),
        _ => default,
    }
}

/// A saved boolean as the int 0/1.
fn flag(saved: &Tag, key: &str) -> bool {
    int(saved, key) != 0
}

/// The port positions saved in the controller's compound.
fn saved_ports(saved: &Tag) -> Vec<[i32; 3]> {
    match saved.get("ports") {
        Some(Tag::List(list)) => list
            .iter()
            .filter_map(|entry| match entry {
                Tag::IntArray(xyz) if xyz.len() == 3 => Some([xyz[0], xyz[1], xyz[2]]),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The saved formation-failure reason, empty when the last scan succeeded.
fn saved_reason(saved: &Tag) -> String {
    match saved.get("reason") {
        Some(Tag::String(text)) => text.to_string_lossy(),
        _ => String::new(),
    }
}

/// The reactor saved in a block entity's compound.
pub(crate) fn read(saved: &Tag) -> Fusion {
    Fusion {
        formed: flag(saved, "formed"),
        min: [int(saved, "minx"), int(saved, "miny"), int(saved, "minz")],
        max: [int(saved, "maxx"), int(saved, "maxy"), int(saved, "maxz")],
        controller: [int(saved, "cx"), int(saved, "cy"), int(saved, "cz")],
        ports: int(saved, "ports_n"),
        lasers: int(saved, "lasers_n"),
        plasma: double(saved, "plasma", AMBIENT_TEMPERATURE),
        case: double(saved, "case", AMBIENT_TEMPERATURE),
        last_plasma: double(saved, "last_plasma", AMBIENT_TEMPERATURE),
        last_case: double(saved, "last_case", AMBIENT_TEMPERATURE),
        case_pending: double(saved, "case_pending", 0.0),
        burning: flag(saved, "burning"),
        rate: match saved.get("rate") {
            Some(Tag::Int(rate)) => *rate,
            _ => FUSION_DEFAULT_INJECTION_RATE,
        },
        deuterium: long(saved, "deuterium"),
        tritium: long(saved, "tritium"),
        fuel: long(saved, "fuel"),
        steam: long(saved, "steam"),
        water: long(saved, "water"),
        energy: long(saved, "energy"),
        last_burned: long(saved, "last_burned"),
        burn_tick: long(saved, "burn_tick"),
        steam_tick: long(saved, "steam_tick"),
        energy_tick: long(saved, "energy_tick"),
    }
}

/// Write the reactor back into a block entity's compound.
fn write(saved: &mut Tag, fusion: &Fusion, ports: &[[i32; 3]], reason: &str) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    nbt.insert("formed".into(), Tag::Int(i32::from(fusion.formed)));
    nbt.insert("minx".into(), Tag::Int(fusion.min[0]));
    nbt.insert("miny".into(), Tag::Int(fusion.min[1]));
    nbt.insert("minz".into(), Tag::Int(fusion.min[2]));
    nbt.insert("maxx".into(), Tag::Int(fusion.max[0]));
    nbt.insert("maxy".into(), Tag::Int(fusion.max[1]));
    nbt.insert("maxz".into(), Tag::Int(fusion.max[2]));
    nbt.insert("cx".into(), Tag::Int(fusion.controller[0]));
    nbt.insert("cy".into(), Tag::Int(fusion.controller[1]));
    nbt.insert("cz".into(), Tag::Int(fusion.controller[2]));
    nbt.insert("ports_n".into(), Tag::Int(fusion.ports));
    nbt.insert("lasers_n".into(), Tag::Int(fusion.lasers));
    nbt.insert("plasma".into(), Tag::Double(fusion.plasma.to_bits()));
    nbt.insert("case".into(), Tag::Double(fusion.case.to_bits()));
    nbt.insert(
        "last_plasma".into(),
        Tag::Double(fusion.last_plasma.to_bits()),
    );
    nbt.insert("last_case".into(), Tag::Double(fusion.last_case.to_bits()));
    nbt.insert(
        "case_pending".into(),
        Tag::Double(fusion.case_pending.to_bits()),
    );
    nbt.insert("burning".into(), Tag::Int(i32::from(fusion.burning)));
    nbt.insert("rate".into(), Tag::Int(fusion.rate));
    nbt.insert("deuterium".into(), Tag::Long(fusion.deuterium));
    nbt.insert("tritium".into(), Tag::Long(fusion.tritium));
    nbt.insert("fuel".into(), Tag::Long(fusion.fuel));
    nbt.insert("steam".into(), Tag::Long(fusion.steam));
    nbt.insert("water".into(), Tag::Long(fusion.water));
    nbt.insert("energy".into(), Tag::Long(fusion.energy));
    nbt.insert("last_burned".into(), Tag::Long(fusion.last_burned));
    nbt.insert("burn_tick".into(), Tag::Long(fusion.burn_tick));
    nbt.insert("steam_tick".into(), Tag::Long(fusion.steam_tick));
    nbt.insert("energy_tick".into(), Tag::Long(fusion.energy_tick));
    nbt.insert(
        "ports".into(),
        Tag::List(
            ports
                .iter()
                .map(|pos| Tag::IntArray(vec![pos[0], pos[1], pos[2]]))
                .collect(),
        ),
    );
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

/// One cell of the reactor box, by the block standing there.
fn cell(level: LevelRef, host: &dyn Host, pos: [i32; 3]) -> FusionCell {
    match level.block(host, pos) {
        Some(block) => match block.id(host).as_str() {
            FRAME => FusionCell::Frame,
            PORT => FusionCell::Port,
            CONTROLLER => FusionCell::Controller,
            LASER => FusionCell::Laser,
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => FusionCell::Air,
            _ => FusionCell::Foreign,
        },
        None => FusionCell::Foreign,
    }
}

/// Scan the level around `pos`: the validator's shape plus every port position
/// in the shell.
fn scan(
    level: LevelRef,
    host: &dyn Host,
    pos: [i32; 3],
) -> Result<(FusionShape, Vec<[i32; 3]>), FusionFormationError> {
    let shape = fusion_validate(pos, |at| cell(level, host, at))?;
    let mut ports = Vec::new();
    for x in shape.min[0]..=shape.max[0] {
        for y in shape.min[1]..=shape.max[1] {
            for z in shape.min[2]..=shape.max[2] {
                let at = [x, y, z];
                if cell(level, host, at) == FusionCell::Port {
                    ports.push(at);
                }
            }
        }
    }
    Ok((shape, ports))
}

/// Try to form the reactor around `pos` (the clicked shell block), saving the
/// shape or the failure reason in the controller's block entity.
fn form(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let scanned = scan(level, &*host, pos);
    // A successful scan names the controller (the top face centre); a failed
    // one reports on the block that was clicked.
    let target = match &scanned {
        Ok((shape, _)) => shape.controller,
        Err(_) => pos,
    };
    let Some(entity) = host.block_entity(level, target) else {
        return;
    };
    let Some(data) = entity.data(&*host) else {
        return;
    };
    let mut saved = Tag::Compound(data);
    let mut fusion = read(&saved);
    let (ports, reason) = match scanned {
        Ok((shape, ports)) => {
            if !fusion.formed {
                fusion.form(shape);
            }
            (ports, String::new())
        }
        Err(error) => (Vec::new(), error.reason()),
    };
    write(&mut saved, &fusion, &ports, &reason);
    let Tag::Compound(nbt) = saved else {
        return;
    };
    let _ = entity.merge_data(host, nbt);
}

/// What `/mekanismgenerators fusion info` prints about one reactor.
struct Sight<'a> {
    pos: [i32; 3],
    fusion: &'a Fusion,
    reason: &'a str,
}

impl Sight<'_> {
    /// The report line, with the world time it was taken at (`t=` proves the
    /// reply is fresh, as the other reactors' lines do).
    fn line(&self, t: i64) -> String {
        let r = self.fusion;
        let [x, y, z] = r.size();
        let formed = if r.formed {
            format!("formed true {x}x{y}x{z}")
        } else if self.reason.is_empty() {
            "formed false".to_owned()
        } else {
            format!("formed false ({})", self.reason)
        };
        format!(
            "mekanismgenerators:fusion_reactor at {},{},{}: {formed}, controller {},{},{}, ports {}, \
             lasers {}, plasma {} K, case {} K, burning {}, rate {}, deuterium {} mB, tritium {} mB, \
             fuel {}/{} mB, steam {} mB, water {}/{} mB, energy {}/{} FE, burned {}, t={t}",
            self.pos[0],
            self.pos[1],
            self.pos[2],
            r.controller[0],
            r.controller[1],
            r.controller[2],
            r.ports,
            r.lasers,
            r.plasma,
            r.case,
            r.burning,
            r.rate,
            r.deuterium,
            r.tritium,
            r.fuel,
            FUSION_FUEL_CAPACITY,
            r.steam,
            r.water,
            r.max_water(),
            r.energy,
            crate::runtime::FUSION_ENERGY_CAPACITY,
            r.last_burned,
        )
    }
}

/// `/mekanismgenerators fusion info <pos>`: the reactor (controller) or the
/// port tank standing there.
pub(crate) fn info_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let dimension = host.dimension();
    let Some(level) = in_place_level(host) else {
        return Some(format!(
            "mekanismgenerators:fusion_reactor at {},{},{}: no level for {dimension}",
            pos[0], pos[1], pos[2]
        ));
    };
    let Some(block) = level.block(&*host, pos) else {
        return Some(format!(
            "mekanismgenerators:fusion_reactor at {},{},{}: no block in {dimension}",
            pos[0], pos[1], pos[2]
        ));
    };
    let id = block.id(&*host);
    let t = level.game_time(&*host).unwrap_or(0);
    if id == CONTROLLER {
        let Some(saved) = host
            .block_entity(level, pos)
            .and_then(|entity| entity.data(&*host))
            .map(Tag::Compound)
        else {
            return Some(format!(
                "mekanismgenerators:fusion_reactor at {},{},{}: unreadable block entity, t={t}",
                pos[0], pos[1], pos[2]
            ));
        };
        let fusion = read(&saved);
        let reason = saved_reason(&saved);
        return Some(
            Sight {
                pos,
                fusion: &fusion,
                reason: &reason,
            }
            .line(t),
        );
    }
    if id == PORT {
        let Some(saved) = host
            .block_entity(level, pos)
            .and_then(|entity| entity.data(&*host))
            .map(Tag::Compound)
        else {
            return Some(format!(
                "{PORT} at {},{},{}: unreadable block entity, t={t}",
                pos[0], pos[1], pos[2]
            ));
        };
        let water = tank_entry(&saved).map_or(0, |(_, amount)| amount);
        let capacity =
            i32::try_from(FUSION_WATER_PER_INJECTION * i64::from(FUSION_DEFAULT_INJECTION_RATE))
                .unwrap_or(i32::MAX);
        return Some(format!(
            "{PORT} at {},{},{}: water {water}/{capacity} mB, t={t}",
            pos[0], pos[1], pos[2]
        ));
    }
    Some(format!(
        "mekanismgenerators:fusion_reactor at {},{},{}: not a fusion block ({id}), t={t}",
        pos[0], pos[1], pos[2]
    ))
}

/// The port's first tank entry `(fluid, amount)` from the engine's mirror.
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

/// The controller's saved reactor at `pos`, or `None` when no controller
/// stands there.
fn fusion_data(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<(mod_api::BlockEntityRef, Tag)> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != CONTROLLER {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let saved = Tag::Compound(entity.data(&*host)?);
    Some((entity, saved))
}

/// `/mekanismgenerators fusion rate <rate> <pos>`: set the injection rate.
pub(crate) fn set_rate(host: &mut dyn ServerHost, pos: [i32; 3], rate: i32) -> Option<i32> {
    let (entity, saved) = fusion_data(host, pos)?;
    let mut fusion = read(&saved);
    let after = fusion.set_rate(rate);
    patch(host, entity, "rate", Tag::Int(after))?;
    Some(after)
}

/// `/mekanismgenerators fusion laser <energy> <pos>`: the laser focus
/// matrix's energy input into the plasma. Answers the plasma temperature.
pub(crate) fn laser(host: &mut dyn ServerHost, pos: [i32; 3], energy: i64) -> Option<f64> {
    let (entity, saved) = fusion_data(host, pos)?;
    let mut fusion = read(&saved);
    if !fusion.formed {
        return None;
    }
    fusion.add_laser_energy(energy);
    patch(host, entity, "plasma", Tag::Double(fusion.plasma.to_bits()))?;
    Some(fusion.plasma)
}

/// `/mekanismgenerators fusion fuel <amount> <pos>`: set the deuterium and
/// tritium tanks. Answers the amount in each.
pub(crate) fn set_fuel(host: &mut dyn ServerHost, pos: [i32; 3], amount: i64) -> Option<i64> {
    let (entity, _saved) = fusion_data(host, pos)?;
    let stored = amount.clamp(0, i64::from(FUSION_MAX_INJECTION) * FUSION_FUEL_CAPACITY);
    patch(host, entity, "deuterium", Tag::Long(stored))?;
    patch(host, entity, "tritium", Tag::Long(stored))?;
    Some(stored)
}

/// `/mekanismgenerators fusion ignite <amount> <pos>`: the hohlraum's effect
/// (insert D-T fuel, start the reaction) when the plasma is hot enough.
/// Answers whether it ignited.
pub(crate) fn ignite(host: &mut dyn ServerHost, pos: [i32; 3], amount: i64) -> Option<bool> {
    let (entity, saved) = fusion_data(host, pos)?;
    let mut fusion = read(&saved);
    if !fusion.ignite(amount) {
        return Some(false);
    }
    patch(host, entity, "fuel", Tag::Long(fusion.fuel))?;
    patch(host, entity, "burning", Tag::Int(1))?;
    Some(true)
}

/// `/mekanismgenerators fusion water <amount> <pos>`: fill the port's water
/// tank (the harness control; the tank is the real fluid capability a pipe or
/// pump fills). Answers the amount now in the tank.
pub(crate) fn set_water(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> Option<i32> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != PORT {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let capacity =
        i32::try_from(FUSION_WATER_PER_INJECTION * i64::from(FUSION_DEFAULT_INJECTION_RATE))
            .unwrap_or(i32::MAX);
    let water = amount.clamp(0, capacity);
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(if water > 0 { WATER } else { "minecraft:empty" }.into()),
    );
    entry.insert("Amount".into(), Tag::Int(water));
    patch(
        host,
        entity,
        "fluids",
        Tag::List(vec![Tag::Compound(entry)]),
    )?;
    Some(water)
}

/// The controller's behaviour: the multiblock master, ticked on the server.
pub(crate) struct FusionControllerPart;

#[mod_api::horizon_part]
impl BlockPart for FusionControllerPart {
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
impl BlockEntityPart for FusionControllerPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// This block owns a mod block entity: the state factory that makes the
    /// controller's saved data real.
    fn stateful_block_entity(&self, _host: &dyn Host, event: &mut StatefulBlockEntityEvent<'_>) {
        if event.block == CONTROLLER {
            event.stateful = true;
        }
    }

    /// `EntityBlock.getTicker`: it ticks.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: revalidate every 20 ticks, drain water from the ports,
    /// run the reactor's physics, emit the FE, persist.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let before = read(&saved);
        let mut fusion = before;
        let mut ports = saved_ports(&saved);
        let mut reason = saved_reason(&saved);
        if let Some(level) = in_place_level(host) {
            let now = level.game_time(&*host).unwrap_or(0);
            if fusion.formed && now % 20 == 0 {
                match scan(level, &*host, pos) {
                    Ok((shape, found))
                        if shape.min == fusion.min
                            && shape.max == fusion.max
                            && shape.ports == fusion.ports
                            && shape.lasers == fusion.lasers =>
                    {
                        ports = found;
                        reason.clear();
                    }
                    Ok(_) | Err(_) => {
                        fusion.unform();
                        ports.clear();
                        reason = "the structure is no longer a valid Fusion Reactor.".to_owned();
                    }
                }
            }
            if fusion.formed {
                drain_water(host, level, &ports, &mut fusion);
                fusion.tick(AMBIENT_TEMPERATURE);
                emit_energy(host, level, pos, &mut fusion);
            }
        }
        let _ =
            host.set_block_property(pos, "active", if fusion.formed { "true" } else { "false" });
        write(&mut saved, &fusion, &ports, &reason);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if fusion == before {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// Fill the reactor's water from every port tank through the fluid
/// capability, water only.
fn drain_water(
    host: &mut dyn ServerHost,
    level: LevelRef,
    ports: &[[i32; 3]],
    fusion: &mut Fusion,
) {
    let water = host.fluid_key(WATER);
    for &port in ports {
        let room = fusion.max_water() - fusion.water;
        if room <= 0 {
            break;
        }
        let Some(target) = level.capability(&mut *host, &FLUIDS, port, None) else {
            continue;
        };
        let Some(resource) = target.resource(&mut *host, 0) else {
            continue;
        };
        if resource.fluid().key() != water {
            continue;
        }
        let amount = u32::try_from(room.min(i64::from(u32::MAX))).unwrap_or(u32::MAX);
        let moved = host
            .transaction(|host, tx| Ok::<u32, ()>(target.extract(host, tx, 0, &resource, amount)))
            .unwrap_or(0);
        fusion.add_water(i64::from(moved));
    }
}

/// Push the FE buffer into every adjacent energy acceptor, the emission
/// upstream does through its valves' `CableUtils.emit`.
fn emit_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], fusion: &mut Fusion) {
    if fusion.energy <= 0 {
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
        let offer = u32::try_from(fusion.energy).unwrap_or(u32::MAX);
        let accepted = host
            .transaction(|host, tx| Ok::<u32, ()>(target.insert(host, tx, offer)))
            .unwrap_or(0);
        fusion.energy -= i64::from(accepted);
        if fusion.energy <= 0 {
            break;
        }
    }
}

/// The port's behaviour: a block entity holding the water tank.
pub(crate) struct FusionPortPart;

#[mod_api::horizon_part]
impl BlockPart for FusionPortPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for FusionPortPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The port owns a mod block entity too (its water tank).
    fn stateful_block_entity(&self, _host: &dyn Host, event: &mut StatefulBlockEntityEvent<'_>) {
        if event.block == PORT {
            event.stateful = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reactor_state_round_trips_through_the_compound() {
        let mut saved = Tag::Compound(Compound::new());
        let mut fusion = Fusion::new();
        let shape = fusion_validate([1, 2, 3], |pos| {
            let min = [1, 2, 3];
            let last = [5, 6, 7];
            if pos == [3, 6, 5] {
                FusionCell::Controller
            } else if (0..3).all(|axis| pos[axis] >= min[axis] && pos[axis] <= last[axis])
                && (0..3).any(|axis| pos[axis] == min[axis] || pos[axis] == last[axis])
            {
                FusionCell::Frame
            } else {
                FusionCell::Air
            }
        })
        .expect("the frame shell forms");
        fusion.form(shape);
        fusion.add_laser_energy(1_000);
        fusion.plasma = crate::runtime::FUSION_BURN_TEMPERATURE;
        fusion.ignite(200);
        fusion.add_water(500);
        write(&mut saved, &fusion, &[[1, 2, 3]], "why not");
        assert_eq!(read(&saved), fusion, "every saved field round-trips");
        assert_eq!(saved_ports(&saved), vec![[1, 2, 3]]);
        assert_eq!(saved_reason(&saved), "why not");
    }

    #[test]
    fn the_rate_command_clamps_even_and_the_readout_keeps_it() {
        let mut fusion = Fusion::new();
        assert_eq!(fusion.rate, FUSION_DEFAULT_INJECTION_RATE);
        assert_eq!(fusion.set_rate(99), 98);
        assert_eq!(fusion.set_rate(3), 2);
    }
}
