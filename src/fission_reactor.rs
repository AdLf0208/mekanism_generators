//! The Fission Reactor's glue: the casing's controller Part (formation scan,
//! saved multiblock state, tick), the port's water tank and their share of the
//! `/mekanismgenerators fission …` command bodies.
//!
//! The rules live in [`crate::runtime`]: the cuboid validator (shell casing and
//! ports, contiguous fuel columns with one control rod on top), the heat
//! capacitor, the fuel burn and the water-to-steam coolant step. This file
//! reads the level those rules need, ticks, and writes the result back.
//!
//! The pin has no multiblock protocol (0 `multiblock` hits in the SDK), so the
//! formation is this port's own scan over `LevelRef::block` reads, exactly the
//! validator's rules. It has no chemical or heat capability either: fuel,
//! waste and steam are saved ints in the controller's compound (the gas
//! generator's tank precedent), and the water coolant is the port block's real
//! `horizon:fluids` tank, which the controller drains through the fluid
//! capability.
//!
//! The controller is the cuboid's minimum corner, so one structure has one
//! master however many of its casings are clicked (upstream keeps one
//! multiblock data shared by every member tile).
use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, Compound, FLUIDS, Host, HostTransaction, InteractionResult,
    LevelRef, LevelSide, ModFluidTanks, ServerHost, StatefulBlockEntityEvent, Tag,
    UseWithoutItemEvent,
};

use crate::runtime::{
    AMBIENT_TEMPERATURE, FISSION_COOLED_COOLANT_PER_TANK, FISSION_DEFAULT_BURN_RATE, FissionCell,
    FissionFormationError, FissionReactor, fission_is_boundary, fission_validate,
};

/// The reactor's blocks; the block entity types declared for the casing and
/// the port carry the same paths.
pub(crate) const CASING: &str = "mekanismgenerators:fission_reactor_casing";
pub(crate) const PORT: &str = "mekanismgenerators:fission_reactor_port";
pub(crate) const FUEL_ASSEMBLY: &str = "mekanismgenerators:fission_fuel_assembly";
pub(crate) const CONTROL_ROD: &str = "mekanismgenerators:control_rod_assembly";

const CASING_TYPE: &str = "fission_reactor_casing";
const PORT_TYPE: &str = "fission_reactor_port";

/// The water fluid id.
const WATER: &str = "minecraft:water";

/// The port's output tank index: tank 1, the heated coolant/waste buffer
/// (tank 0 is the water input).
const OUTPUT_TANK: usize = 1;

/// The port's two tanks: tank 0 water (the per-block coolant capacity
/// `fissionCooledCoolantPerTank`), tank 1 the output (the per-block heated
/// coolant capacity `fissionHeatedCoolantPerTank`). Every face reaches both;
/// the mode decides what the port's code does with them.
pub(crate) fn port_tanks() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![
        FISSION_COOLED_COOLANT_PER_TANK,
        i32::try_from(crate::runtime::FISSION_HEATED_COOLANT_PER_TANK)
            .expect("1,000,000 fits an i32"),
    ];
    tanks.faces = std::array::from_fn(|_| vec![0, 1]);
    tanks.inputs = vec![0, 1];
    tanks.outputs = vec![0, 1];
    tanks
}

/// The casing's block entity type, built in `Hooks::register`.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(CASING_TYPE)
        .blocks(&[CASING_TYPE])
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

/// A saved double (stored as its bits, as the heat generator does), `default`
/// when absent.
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
pub(crate) fn read(saved: &Tag) -> FissionReactor {
    FissionReactor {
        formed: flag(saved, "formed"),
        min: [int(saved, "minx"), int(saved, "miny"), int(saved, "minz")],
        max: [int(saved, "maxx"), int(saved, "maxy"), int(saved, "maxz")],
        assemblies: int(saved, "assemblies"),
        surface_area: int(saved, "surface"),
        fuel: int(saved, "fuel"),
        waste: long(saved, "waste"),
        steam: long(saved, "steam"),
        coolant: long(saved, "coolant"),
        heat: double(saved, "heat", 0.0),
        rate_limit: double(saved, "rate", FISSION_DEFAULT_BURN_RATE),
        burn_remaining: double(saved, "burn_remaining", 0.0),
        partial_waste: double(saved, "partial_waste", 0.0),
        active: flag(saved, "active"),
        damage: double(saved, "damage", 0.0),
        burn_rate: double(saved, "burn_rate", 0.0),
        boil_rate: double(saved, "boil_rate", 0.0),
        environment_loss: double(saved, "environment_loss", 0.0),
    }
}

/// Write the reactor back into a block entity's compound.
fn write(saved: &mut Tag, reactor: &FissionReactor, ports: &[[i32; 3]], reason: &str) {
    let Tag::Compound(nbt) = saved else {
        return;
    };
    nbt.insert("formed".into(), Tag::Int(i32::from(reactor.formed)));
    nbt.insert("minx".into(), Tag::Int(reactor.min[0]));
    nbt.insert("miny".into(), Tag::Int(reactor.min[1]));
    nbt.insert("minz".into(), Tag::Int(reactor.min[2]));
    nbt.insert("maxx".into(), Tag::Int(reactor.max[0]));
    nbt.insert("maxy".into(), Tag::Int(reactor.max[1]));
    nbt.insert("maxz".into(), Tag::Int(reactor.max[2]));
    nbt.insert("assemblies".into(), Tag::Int(reactor.assemblies));
    nbt.insert("surface".into(), Tag::Int(reactor.surface_area));
    nbt.insert("fuel".into(), Tag::Int(reactor.fuel));
    nbt.insert("waste".into(), Tag::Long(reactor.waste));
    nbt.insert("steam".into(), Tag::Long(reactor.steam));
    nbt.insert("coolant".into(), Tag::Long(reactor.coolant));
    nbt.insert("heat".into(), Tag::Double(reactor.heat.to_bits()));
    nbt.insert("rate".into(), Tag::Double(reactor.rate_limit.to_bits()));
    nbt.insert(
        "burn_remaining".into(),
        Tag::Double(reactor.burn_remaining.to_bits()),
    );
    nbt.insert(
        "partial_waste".into(),
        Tag::Double(reactor.partial_waste.to_bits()),
    );
    nbt.insert("active".into(), Tag::Int(i32::from(reactor.active)));
    nbt.insert("damage".into(), Tag::Double(reactor.damage.to_bits()));
    nbt.insert("burn_rate".into(), Tag::Double(reactor.burn_rate.to_bits()));
    nbt.insert("boil_rate".into(), Tag::Double(reactor.boil_rate.to_bits()));
    nbt.insert(
        "environment_loss".into(),
        Tag::Double(reactor.environment_loss.to_bits()),
    );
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
fn cell(level: LevelRef, host: &dyn Host, pos: [i32; 3]) -> FissionCell {
    match level.block(host, pos) {
        Some(block) => match block.id(host).as_str() {
            CASING => FissionCell::Casing,
            PORT => FissionCell::Port,
            FUEL_ASSEMBLY => FissionCell::FuelAssembly,
            CONTROL_ROD => FissionCell::ControlRod,
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => FissionCell::Air,
            _ => FissionCell::Foreign,
        },
        None => FissionCell::Foreign,
    }
}

/// Scan the level around `pos`: the validator's shape plus every port
/// position in the shell.
fn scan(
    level: LevelRef,
    host: &dyn Host,
    pos: [i32; 3],
) -> Result<(crate::runtime::FissionShape, Vec<[i32; 3]>), FissionFormationError> {
    let shape = fission_validate(pos, |at| cell(level, host, at))?;
    let mut ports = Vec::new();
    for x in shape.min[0]..=shape.max[0] {
        for y in shape.min[1]..=shape.max[1] {
            for z in shape.min[2]..=shape.max[2] {
                let at = [x, y, z];
                if fission_is_boundary(shape.min, shape.max, at)
                    && cell(level, host, at) == FissionCell::Port
                {
                    ports.push(at);
                }
            }
        }
    }
    Ok((shape, ports))
}

/// Try to form the reactor around `pos` (the clicked casing), saving the
/// shape or the failure reason in the controller's block entity.
fn form(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let scanned = scan(level, &*host, pos);
    // A successful scan names the controller (the cuboid's minimum corner);
    // a failed one reports on the casing that was clicked.
    let target = match &scanned {
        Ok((shape, _)) => shape.min,
        Err(_) => pos,
    };
    let Some(entity) = host.block_entity(level, target) else {
        return;
    };
    let Some(data) = entity.data(&*host) else {
        return;
    };
    let mut saved = Tag::Compound(data);
    let mut reactor = read(&saved);
    let (ports, reason) = match scanned {
        Ok((shape, ports)) => {
            if !reactor.formed {
                reactor.form(shape, AMBIENT_TEMPERATURE);
            }
            (ports, String::new())
        }
        Err(error) => (Vec::new(), error.reason()),
    };
    write(&mut saved, &reactor, &ports, &reason);
    let Tag::Compound(nbt) = saved else {
        return;
    };
    let _ = entity.merge_data(host, nbt);
}

/// What `/mekanismgenerators fission info` prints about one reactor.
struct Sight<'a> {
    pos: [i32; 3],
    reactor: &'a FissionReactor,
    reason: &'a str,
    /// How many of the saved ports are in an output mode.
    output_ports: i32,
}

impl Sight<'_> {
    /// The report line, with the world time it was taken at (`t=` proves the
    /// reply is fresh, as the other generators' lines do).
    fn line(&self, t: i64) -> String {
        let r = self.reactor;
        let [x, y, z] = r.size();
        let formed = if r.formed {
            format!("formed true {x}x{y}x{z}")
        } else if self.reason.is_empty() {
            "formed false".to_owned()
        } else {
            format!("formed false ({})", self.reason)
        };
        format!(
            "mekanismgenerators:fission_reactor at {},{},{}: {formed}, assemblies {}, surface {}, \
             burn {:.2}/{:.2} mB/t, boil {} mB/t, temp {:.1} K, damage {}%, fuel {}/{} mB, waste \
             {} mB, steam {} mB, coolant {} mB, active {}, output {} ports, t={t}",
            self.pos[0],
            self.pos[1],
            self.pos[2],
            r.assemblies,
            r.surface_area,
            r.burn_rate,
            r.max_burn_rate(),
            r.boil_rate,
            r.temperature(),
            r.damage_percent(),
            r.fuel,
            r.fuel_capacity(),
            r.waste,
            r.steam,
            r.coolant,
            r.active,
            self.output_ports,
        )
    }
}

/// `/mekanismgenerators fission info <pos>`: the reactor (casing) or the port
/// tank standing there.
pub(crate) fn info_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let dimension = host.dimension();
    let Some(level) = in_place_level(host) else {
        return Some(format!(
            "mekanismgenerators:fission_reactor at {},{},{}: no level for {dimension}",
            pos[0], pos[1], pos[2]
        ));
    };
    let Some(block) = level.block(&*host, pos) else {
        return Some(format!(
            "mekanismgenerators:fission_reactor at {},{},{}: no block in {dimension}",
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
                "mekanismgenerators:fission_reactor at {},{},{}: unreadable block entity, t={t}",
                pos[0], pos[1], pos[2]
            ));
        };
        let reactor = read(&saved);
        let reason = saved_reason(&saved);
        let mut output_ports = 0;
        for port in saved_ports(&saved) {
            if port_mode(&*host, level, port) != crate::runtime::FissionPortMode::Input {
                output_ports += 1;
            }
        }
        return Some(
            Sight {
                pos,
                reactor: &reactor,
                reason: &reason,
                output_ports,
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
        let (in_fluid, in_amount) = tank_at(&saved, 0);
        let (out_fluid, out_amount) = tank_at(&saved, OUTPUT_TANK);
        let in_fluid = in_fluid.unwrap_or_else(|| "empty".to_owned());
        let out_fluid = out_fluid.unwrap_or_else(|| "empty".to_owned());
        let in_capacity = FISSION_COOLED_COOLANT_PER_TANK;
        let out_capacity = crate::runtime::FISSION_HEATED_COOLANT_PER_TANK;
        let mode = port_mode(&*host, level, pos);
        let room = mode
            .output_fluid()
            .map_or(0, |fluid| output_room(host, level, pos, fluid));
        return Some(format!(
            "{PORT} at {},{},{}: mode {}, tank0 {} {}/{in_capacity} mB, \
             tank1 {} {}/{out_capacity} mB, room {room}, t={t}",
            pos[0],
            pos[1],
            pos[2],
            mode.name(),
            in_fluid,
            in_amount,
            out_fluid,
            out_amount
        ));
    }
    Some(format!(
        "mekanismgenerators:fission_reactor at {},{},{}: not a fission block ({id}), t={t}",
        pos[0], pos[1], pos[2]
    ))
}

/// The port's first tank entry, `(fluid, amount)` at `index` from the engine's
/// mirror; empty when absent.
fn tank_at(saved: &Tag, index: usize) -> (Option<String>, i64) {
    let Some(Tag::List(list)) = saved.get("fluids") else {
        return (None, 0);
    };
    let Some(entry) = list.get(index) else {
        return (None, 0);
    };
    let fluid = match entry.get("Fluid") {
        Some(Tag::String(fluid)) if fluid.to_string_lossy() != "minecraft:empty" => {
            Some(fluid.to_string_lossy())
        }
        _ => None,
    };
    (fluid, i64::from(int(entry, "Amount")))
}

/// Write one tank of the mirror, keeping the other entries.
fn set_tank(saved: &mut Tag, index: usize, fluid: Option<&str>, amount: i64) {
    let mut list = match saved.get("fluids") {
        Some(Tag::List(list)) => list.clone(),
        _ => Vec::new(),
    };
    while list.len() <= index {
        let mut entry = Compound::new();
        entry.insert("Fluid".into(), Tag::String("minecraft:empty".into()));
        entry.insert("Amount".into(), Tag::Int(0));
        list.push(Tag::Compound(entry));
    }
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(fluid.unwrap_or("minecraft:empty").into()),
    );
    entry.insert(
        "Amount".into(),
        Tag::Int(i32::try_from(amount.max(0)).unwrap_or(i32::MAX)),
    );
    list[index] = Tag::Compound(entry);
    if let Tag::Compound(nbt) = saved {
        nbt.insert("fluids".into(), Tag::List(list));
    }
}

/// The mode of the fission port at `pos`: its block state's `mode` property,
/// INPUT when the state carries none.
fn port_mode(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> crate::runtime::FissionPortMode {
    let name = level.block_property(host, pos, "mode").unwrap_or_default();
    crate::runtime::FissionPortMode::from_name(&name)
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

/// The casing's saved reactor at `pos`, or `None` when no casing stands there.
fn reactor_data(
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

/// `/mekanismgenerators fission fuel <amount> <pos>`: set the fuel tank.
pub(crate) fn set_fuel(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> Option<i32> {
    let (entity, saved) = reactor_data(host, pos)?;
    let mut reactor = read(&saved);
    reactor.set_fuel(amount);
    patch(host, entity, "fuel", Tag::Int(reactor.fuel))?;
    Some(reactor.fuel)
}

/// `/mekanismgenerators fission rate <rate> <pos>`: set the burn rate limit.
pub(crate) fn set_rate(host: &mut dyn ServerHost, pos: [i32; 3], rate: f64) -> Option<f64> {
    let (entity, saved) = reactor_data(host, pos)?;
    let mut reactor = read(&saved);
    reactor.set_rate(rate);
    patch(
        host,
        entity,
        "rate",
        Tag::Double(reactor.rate_limit.to_bits()),
    )?;
    Some(reactor.rate_limit)
}

/// `/mekanismgenerators fission active <0|1> <pos>`: switch the reactor.
pub(crate) fn set_active(host: &mut dyn ServerHost, pos: [i32; 3], active: bool) -> Option<bool> {
    let (entity, _saved) = reactor_data(host, pos)?;
    patch(host, entity, "active", Tag::Int(i32::from(active)))?;
    Some(active)
}

/// `/mekanismgenerators fission water <amount> <pos>`: fill the port's water
/// tank (the harness control; the tank is the real fluid capability a pipe or
/// pump fills). Answers the amount now in the tank.
pub(crate) fn set_water(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> Option<i32> {
    let level = host.level(host.dimension())?;
    if level.block(&*host, pos)?.id(&*host) != PORT {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let water = amount.clamp(0, FISSION_COOLED_COOLANT_PER_TANK);
    set_tank(
        &mut saved,
        0,
        (water > 0).then_some(WATER),
        i64::from(water),
    );
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.merge_data(host, nbt).ok()?;
    Some(water)
}

/// `/mekanismgenerators fission steam <amount> <pos>`: fill the controller's
/// steam tank (the harness control; the reactor's steam is what the ports
/// carry out through their real fluid tanks). Answers the amount now held.
pub(crate) fn set_steam(host: &mut dyn ServerHost, pos: [i32; 3], amount: i64) -> Option<i64> {
    let (entity, saved) = reactor_data(host, pos)?;
    let after = amount.clamp(0, read(&saved).steam_capacity());
    patch(host, entity, "steam", Tag::Long(after))?;
    Some(after)
}

/// The casing's behaviour: the controller Part, ticked on the server.
pub(crate) struct FissionCasingPart;

#[mod_api::horizon_part]
impl BlockPart for FissionCasingPart {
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
impl BlockEntityPart for FissionCasingPart {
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

    /// One server tick: revalidate every 20 ticks, drain water from the ports,
    /// run the reactor's physics, persist.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let before = read(&saved);
        let mut reactor = before;
        let mut ports = saved_ports(&saved);
        let mut reason = saved_reason(&saved);
        if let Some(level) = in_place_level(host) {
            let now = level.game_time(&*host).unwrap_or(0);
            if reactor.formed && now % 20 == 0 {
                match scan(level, &*host, pos) {
                    Ok((shape, found))
                        if shape.min == reactor.min
                            && shape.max == reactor.max
                            && shape.assemblies == reactor.assemblies
                            && shape.surface_area == reactor.surface_area =>
                    {
                        ports = found;
                        reason.clear();
                    }
                    Ok(_) | Err(_) => {
                        reactor.unform();
                        ports.clear();
                        reason = "the structure is no longer a valid Fission Reactor.".to_owned();
                    }
                }
            }
            if reactor.formed {
                drain_coolant(host, level, &ports, &mut reactor);
                reactor.tick(AMBIENT_TEMPERATURE);
                emit_outputs(host, level, &ports, &mut reactor);
            }
        }
        write(&mut saved, &reactor, &ports, &reason);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if reactor == before {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The port's behaviour: a block entity holding the water and output tanks,
/// and the mode property.
pub(crate) struct FissionPortPart;

#[mod_api::horizon_part]
impl BlockPart for FissionPortPart {
    /// Right-click with an empty hand: cycle the port's mode
    /// (`TileEntityFissionReactorPort.onSneakRightClick`; the pin's click
    /// carries no sneak flag, so any empty-hand click cycles).
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let Some(level) = in_place_level(host) else {
            return Some(InteractionResult::Pass);
        };
        let next = port_mode(&*host, level, pos).next();
        host.set_block_property(pos, "mode", next.name());
        let line = format!("Port mode changed to: {}", next.label());
        let _ = host.messages().broadcast(mod_api::Text::literal(line));
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FissionPortPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The port owns a mod block entity too (its tanks).
    fn stateful_block_entity(&self, _host: &dyn Host, event: &mut StatefulBlockEntityEvent<'_>) {
        if event.block == PORT {
            event.stateful = true;
        }
    }

    /// It ticks, to push the output tank.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: in an output mode, move tank 1 into adjacent fluid
    /// handlers (upstream exposes the tank and a pipe pulls; the push is this
    /// port's stand-in, the FE emission's pattern).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        if let Some(level) = in_place_level(host) {
            push_output(host, level, pos, &mut saved);
        }
        let Tag::Compound(nbt) = saved else {
            return;
        };
        event.entity.nbt = nbt;
    }
}

/// Move the port's output tank into adjacent fluid handlers (upstream exposes
/// the tank and a pipe pulls; the push is this port's stand-in, the FE
/// emission's pattern).
fn push_output(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], saved: &mut Tag) {
    use mod_api::{Direction, FluidResource, FluidStack};

    if port_mode(&*host, level, pos) == crate::runtime::FissionPortMode::Input {
        return; // upstream exposes the output tank only outside INPUT mode
    }
    let (fluid, amount) = tank_at(saved, OUTPUT_TANK);
    let Some(fluid) = fluid else {
        return;
    };
    let mut port = crate::runtime::FissionPort {
        fluid: Some(fluid.clone()),
        amount,
    };
    if port.amount <= 0 {
        return;
    }
    let Some(key) = host.fluid_key(&fluid) else {
        return;
    };
    let resource = FluidResource::of(&FluidStack::new(key, 1));
    for face in Direction::ALL {
        if port.amount <= 0 {
            break;
        }
        let [dx, dy, dz] = face.normal();
        let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        let Some(target) = level.capability(&mut *host, &FLUIDS, at, Some(face.opposite())) else {
            continue;
        };
        let tanks = target.size(&mut *host);
        for index in 0..tanks {
            if port.amount <= 0 {
                break;
            }
            let room = i64::from(target.capacity(&mut *host, index, &resource))
                .saturating_sub(i64::from(target.amount(&mut *host, index)));
            let offer = u32::try_from(room.min(port.amount)).unwrap_or(0);
            if offer == 0 {
                continue;
            }
            let moved = host
                .transaction(|host, tx| {
                    Ok::<u32, ()>(target.insert(host, tx, index, &resource, offer))
                })
                .unwrap_or(0);
            let _ = port.take(i64::from(moved));
        }
    }
    set_tank(saved, OUTPUT_TANK, port.fluid.as_deref(), port.amount);
}

/// How much `fluid` the port's output tank can still take; 0 without a tank.
fn output_room(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], fluid: &str) -> i64 {
    use mod_api::{FluidResource, FluidStack};

    let Some(key) = host.fluid_key(fluid) else {
        return 0;
    };
    let resource = FluidResource::of(&FluidStack::new(key, 1));
    let Some(target) = level.capability(&mut *host, &FLUIDS, pos, None) else {
        return 0;
    };
    let capacity = i64::from(target.capacity(&mut *host, OUTPUT_TANK, &resource));
    let held = i64::from(target.amount(&mut *host, OUTPUT_TANK));
    capacity.saturating_sub(held)
}

/// Fill the reactor's coolant from every port tank through the fluid
/// capability, water only.
fn drain_coolant(
    host: &mut dyn ServerHost,
    level: LevelRef,
    ports: &[[i32; 3]],
    reactor: &mut FissionReactor,
) {
    let water = host.fluid_key(WATER);
    for &port in ports {
        // Upstream exposes the coolant tank only in INPUT mode.
        if port_mode(&*host, level, port) != crate::runtime::FissionPortMode::Input {
            continue;
        }
        let room = reactor.coolant_capacity() - reactor.coolant;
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
        reactor.add_coolant(i64::from(moved));
    }
}

/// `ChemicalUtil.emit`: the reactor's steam and waste tanks into the ports
/// whose mode names them, through each port's output tank.
fn emit_outputs(
    host: &mut dyn ServerHost,
    level: LevelRef,
    ports: &[[i32; 3]],
    reactor: &mut FissionReactor,
) {
    use crate::runtime::FissionPortMode;

    for &port in ports {
        let mode = port_mode(&*host, level, port);
        let Some(fluid) = mode.output_fluid() else {
            continue;
        };
        let room = output_room(host, level, port, fluid);
        if mode == FissionPortMode::OutputCoolant {
            let offered = reactor.emit_steam(room);
            let moved = insert_output(host, level, port, fluid, offered);
            reactor.steam += offered - moved;
        } else {
            let offered = reactor.emit_waste(room);
            let moved = insert_output(host, level, port, fluid, offered);
            reactor.waste += offered - moved;
        }
    }
}

/// Insert `amount` of `fluid` into the port's output tank through the fluid
/// capability. Answers what went in.
fn insert_output(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    fluid: &str,
    amount: i64,
) -> i64 {
    use mod_api::{FluidResource, FluidStack};

    let Some(key) = host.fluid_key(fluid) else {
        return 0;
    };
    let resource = FluidResource::of(&FluidStack::new(key, 1));
    let Some(target) = level.capability(&mut *host, &FLUIDS, pos, None) else {
        return 0;
    };
    let capacity = i64::from(target.capacity(&mut *host, OUTPUT_TANK, &resource));
    let held = i64::from(target.amount(&mut *host, OUTPUT_TANK));
    let room = capacity.saturating_sub(held);
    let offer = u32::try_from(amount.clamp(0, room)).unwrap_or(0);
    if offer == 0 {
        return 0;
    }
    let moved = host
        .transaction(|host, tx| {
            Ok::<u32, ()>(target.insert(host, tx, OUTPUT_TANK, &resource, offer))
        })
        .unwrap_or(0);
    i64::from(moved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{
        FISSION_COOLED_COOLANT_PER_TANK, FISSION_HEATED_COOLANT_PER_TANK,
        FISSION_MAX_FUEL_PER_ASSEMBLY, FISSION_STEAM,
    };

    #[test]
    fn the_port_tank_table_is_the_two_tanks_the_jar_sizes() {
        let tanks = port_tanks();
        assert_eq!(
            tanks.tanks,
            vec![
                FISSION_COOLED_COOLANT_PER_TANK,
                i32::try_from(FISSION_HEATED_COOLANT_PER_TANK).unwrap(),
            ],
            "tank 0 water, tank 1 the heated coolant output"
        );
        for face in &tanks.faces {
            assert_eq!(face, &vec![0, 1], "every face reaches both tanks");
        }
        assert_eq!(tanks.inputs, vec![0, 1]);
        assert_eq!(tanks.outputs, vec![0, 1]);
    }

    #[test]
    fn the_two_tank_list_round_trips_through_the_port_compound() {
        let mut saved = Tag::Compound(Compound::new());
        set_tank(&mut saved, 0, Some(WATER), 4_000);
        set_tank(&mut saved, 1, Some(FISSION_STEAM), 9_000);
        assert_eq!(tank_at(&saved, 0), (Some(WATER.to_owned()), 4_000));
        assert_eq!(tank_at(&saved, 1), (Some(FISSION_STEAM.to_owned()), 9_000));
        // A missing entry reads empty, as the engine reads a save from before the tank.
        assert_eq!(tank_at(&saved, 2), (None, 0));
        set_tank(&mut saved, 1, None, 0);
        assert_eq!(tank_at(&saved, 1), (None, 0));
    }

    #[test]
    fn the_reactor_state_round_trips_through_the_compound() {
        let mut saved = Tag::Compound(Compound::new());
        let mut reactor = FissionReactor::new();
        reactor.form(
            crate::runtime::FissionShape {
                min: [2, 2, 2],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 6,
            },
            AMBIENT_TEMPERATURE,
        );
        reactor.set_fuel(1_000);
        reactor.add_coolant(4_000);
        write(&mut saved, &reactor, &[[2, 3, 3]], "why not");
        assert_eq!(read(&saved), reactor, "every saved field round-trips");
        assert_eq!(saved_ports(&saved), vec![[2, 3, 3]]);
        assert_eq!(saved_reason(&saved), "why not");
    }

    #[test]
    fn the_info_line_is_the_one_the_e2e_parses() {
        let mut reactor = FissionReactor::new();
        reactor.form(
            crate::runtime::FissionShape {
                min: [2, 2, 2],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 6,
            },
            AMBIENT_TEMPERATURE,
        );
        reactor.set_fuel(100);
        reactor.active = true;
        reactor.set_rate(0.1);
        reactor.tick(AMBIENT_TEMPERATURE);
        let sight = Sight {
            pos: [4, 4, 4],
            reactor: &reactor,
            reason: "",
            output_ports: 0,
        };
        let line = sight.line(7);
        assert!(line.starts_with("mekanismgenerators:fission_reactor at 4,4,4: formed true 3x4x3"));
        assert!(line.contains("assemblies 1, surface 6"));
        assert!(line.contains("burn 0.10/1.00 mB/t"));
        assert!(
            line.contains("fuel 99/8000 mB"),
            "one tick burned 0.1 mB of 100: {line}"
        );
        assert!(line.contains("active true"));
        assert!(line.ends_with("t=7"));
        let unformed = FissionReactor::new();
        let sight = Sight {
            pos: [0, 0, 1],
            reactor: &unformed,
            reason: "Couldn't form, no fuel assembly structures present.",
            output_ports: 0,
        };
        assert!(sight.line(3).contains("formed false (Couldn't form"));
        assert_eq!(FISSION_MAX_FUEL_PER_ASSEMBLY, 8_000);
    }
}
