// The pure core of Mekanism: Generators slice 1: the Heat Generator's fuel,
// lava buffer, heat capacitor and FE buffer.
//
// This exact file is the standalone `horizon-mekanismgenerators` library and,
// injected by horizon-mixins, the `crate::game::mekanismgenerators` module of
// the staged game. It has no game types: the block entity glue passes in the
// ambient temperature and the lava beside the block, and reads back the stored
// FE, lava and heat.
//
// The numbers are Mekanism 10.7.19.85's compiled defaults (read from
// `GeneratorsConfig`/`GeneratorsStorageConfig` at tag `v1.21.1-10.7.19.85`):
// `heatGeneration` 200, `heatGenerationLava` 30, `heatGenerationNether` 100,
// `heatTankCapacity` 24 buckets, `heatGenerationFluidRate` 10 mB/t, the heat
// generator's storage 160,000 FE, and `TileEntityHeatGenerator`'s thermal
// constants (heat capacity 10, inverse conduction 5, inverse insulation 100,
// thermal efficiency 0.5). The heat withdrawn per tick is capped at
// `MAX_PRODUCTION` 510 (30 x 7 lava sides + 100 nether + 200): an upper bound
// the Carnot conversion keeps the generator below (a fuelled one settles near
// 112 FE/t, six lava sides near 96).

/// The FE buffer's capacity, in FE (`storage.heatGenerator`, 160,000).
pub const CAPACITY: i32 = 160_000;

/// The lava tank's capacity, in mB (`heatTankCapacity`, 24 buckets).
pub const LAVA_CAPACITY: i32 = 24_000;

/// Lava the generator burns a tick while it has room (`heatGenerationFluidRate`).
pub const LAVA_PER_TICK: i32 = 10;

/// Ticks of burn time that become one mB of lava (upstream's `burnTime / 20`).
pub const BURN_TICKS_PER_MB: u32 = 20;

/// The most FE one tick of heat may become (`heatGenerationLava` x 7 sides +
/// `heatGenerationNether` + `heatGeneration`).
pub const MAX_PRODUCTION: i32 = 510;

/// The most FE a side may take from the generator (`getMaxOutput` doubles it).
pub const MAX_OUTPUT: i32 = MAX_PRODUCTION * 2;

/// Heat one tick of burning lava adds (`heatGeneration` 200).
pub const HEAT_GENERATION: f64 = 200.0;

/// Heat a tick of heat each lava block beside the generator adds
/// (`heatGenerationLava` 30).
pub const LAVA_SIDE_BONUS: f64 = 30.0;

/// Heat a tick of heat an ultrawarm dimension adds (`heatGenerationNether` 100).
pub const NETHER_BONUS: f64 = 100.0;

/// The capacitor's heat capacity (`HEAT_CAPACITY` 10).
pub const HEAT_CAPACITY: f64 = 10.0;

/// The capacitor's inverse conduction coefficient (`INVERSE_CONDUCTION_COEFFICIENT`
/// 5).
pub const INVERSE_CONDUCTION: f64 = 5.0;

/// The capacitor's inverse insulation coefficient
/// (`INVERSE_INSULATION_COEFFICIENT` 100).
pub const INVERSE_INSULATION: f64 = 100.0;

/// The inverse insulation of the bottom face, which leaks like bare air
/// (`HeatAPI.DEFAULT_INVERSE_INSULATION` 0).
pub const DOWN_INVERSE_INSULATION: f64 = 0.0;

/// The heat transfer coefficient for air (`HeatAPI.AIR_INVERSE_COEFFICIENT`).
pub const AIR_INVERSE_COEFFICIENT: f64 = 10_000.0;

/// How much of the capacitor's heat becomes work (`THERMAL_EFFICIENCY` 0.5).
pub const THERMAL_EFFICIENCY: f64 = 0.5;

/// The ambient temperature this slice assumes (`HeatAPI.AMBIENT_TEMP`). The
/// biome-dependent temperature is a recorded gap.
pub const AMBIENT_TEMPERATURE: f64 = 300.0;

/// What the world offers one tick: the ambient temperature, how many of the six
/// neighbours are lava, and whether the dimension is ultrawarm (the Nether).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Environment {
    /// The ambient temperature in kelvin.
    pub ambient_temperature: f64,
    /// How many of the six neighbouring blocks are lava (0 to 6).
    pub lava_sides: u8,
    /// Whether the dimension is ultrawarm (`DimensionType.ultraWarm`).
    pub ultrawarm: bool,
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            ambient_temperature: AMBIENT_TEMPERATURE,
            lava_sides: 0,
            ultrawarm: false,
        }
    }
}

/// What one tick did: the FE that reached the buffer and whether it burned lava.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tick {
    /// FE added to the buffer this tick (upstream's production rate).
    pub produced: i32,
    /// Whether a tick of lava was burned into heat.
    pub burned_lava: bool,
}

impl Tick {
    /// Whether this tick makes the generator the `active` block: it burned
    /// lava, or it produced FE from passive heat. A full buffer does neither,
    /// so a hot-but-full generator reads inactive, as an idle one does.
    #[must_use]
    pub fn active(&self) -> bool {
        self.burned_lava || self.produced > 0
    }
}

/// The inverse insulation of each of the six faces; only the bottom leaks like
/// bare air, as `getInverseInsulation(Direction.DOWN)` makes it.
const FACE_INVERSE_INSULATION: [f64; 6] = [
    DOWN_INVERSE_INSULATION,
    INVERSE_INSULATION,
    INVERSE_INSULATION,
    INVERSE_INSULATION,
    INVERSE_INSULATION,
    INVERSE_INSULATION,
];

/// A Heat Generator: its fuel as lava, its heat capacitor and its FE buffer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeatGenerator {
    /// Stored FE, the int `energy` in the block entity's saved compound.
    pub energy: i32,
    /// Stored lava in mB (upstream's `lavaTank`).
    pub lava: i32,
    /// The capacitor's stored heat, `temperature * HEAT_CAPACITY`.
    pub heat: f64,
}

impl Default for HeatGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl HeatGenerator {
    /// A generator with no fuel, no FE and an ambient capacitor.
    #[must_use]
    pub fn new() -> Self {
        Self::from_saved(0, 0, AMBIENT_TEMPERATURE * HEAT_CAPACITY)
    }

    /// A generator read back from a saved compound, clamped to valid values.
    #[must_use]
    pub fn from_saved(energy: i32, lava: i32, heat: f64) -> Self {
        let ambient_heat = AMBIENT_TEMPERATURE * HEAT_CAPACITY;
        Self {
            energy: energy.clamp(0, CAPACITY),
            lava: lava.clamp(0, LAVA_CAPACITY),
            heat: if heat.is_finite() {
                heat.max(ambient_heat)
            } else {
                ambient_heat
            },
        }
    }

    /// The capacitor's temperature in kelvin.
    #[must_use]
    pub fn temperature(&self) -> f64 {
        self.heat / HEAT_CAPACITY
    }

    /// Turn one fuel item's burn time into lava, as `FluidFuelInventorySlot`
    /// does: `burnTime / 20` mB, and only when the whole amount fits the tank.
    /// False when nothing was taken.
    pub fn accept_fuel(&mut self, burn_time_ticks: u32) -> bool {
        let lava = burn_time_ticks / BURN_TICKS_PER_MB;
        let room = LAVA_CAPACITY - self.lava;
        if lava == 0 || room <= 0 || lava > room as u32 {
            return false;
        }
        self.lava += lava as i32;
        true
    }

    /// One server tick, following `TileEntityHeatGenerator.onUpdateServer`:
    /// passive heat, a tick of lava burned while the buffer has room, the
    /// Carnot conversion of the heat lost, then the environment's leak.
    pub fn tick(&mut self, environment: Environment) -> Tick {
        let before = self.energy;
        let passive = LAVA_SIDE_BONUS * f64::from(environment.lava_sides)
            + if environment.ultrawarm {
                NETHER_BONUS
            } else {
                0.0
            };
        self.heat += passive;
        let burned_lava = self.energy < CAPACITY && self.lava >= LAVA_PER_TICK;
        if burned_lava {
            self.lava -= LAVA_PER_TICK;
            self.heat += HEAT_GENERATION;
        }
        let ambient = environment.ambient_temperature;
        let temperature = self.temperature();
        let heat_lost = THERMAL_EFFICIENCY * (temperature - ambient);
        self.heat -= heat_lost;
        let from_heat = (heat_lost.abs() * carnot_efficiency(temperature, ambient))
            .clamp(0.0, f64::from(MAX_PRODUCTION));
        let space = CAPACITY - self.energy;
        let produced = (from_heat as i32).min(space).max(0);
        self.energy += produced;
        self.leak(ambient);
        Tick {
            produced: self.energy - before,
            burned_lava,
        }
    }

    /// What this tick offers the block in front: the buffer, capped by the
    /// output rate and by the room the front block has.
    ///
    /// `TileEntityGenerator.onUpdateServer` calls `CableUtils.emit(outputs,
    /// container, getMaxOutput())`, which extracts at most `getMaxOutput()` and
    /// lets the acceptor take what fits, so the offer is the same arithmetic
    /// before the acceptor is asked.
    #[must_use]
    pub fn output_offer(&self, room: i32, max_output: i32) -> i32 {
        self.energy.min(max_output.max(0)).min(room.max(0)).max(0)
    }

    /// Take the FE the front block accepted out of the buffer, and answer how
    /// much left it. An over-answer cannot take more than the buffer holds, and
    /// a refused one (`0`) takes nothing.
    pub fn emit(&mut self, accepted: i32) -> i32 {
        let moved = accepted.clamp(0, self.energy.max(0));
        self.energy -= moved;
        moved
    }

    /// The room the FE buffer has for a charge from the energy slot: what a
    /// chargeable item there may give. Upstream asks the machine's energy
    /// container for `getNeeded()`: a full buffer asks for nothing, so the item
    /// in the slot is preserved instead of drained.
    #[must_use]
    pub fn charge_room(&self) -> i32 {
        CAPACITY - self.energy.clamp(0, CAPACITY)
    }

    /// Take FE a chargeable item in the energy slot gave: clamped to the
    /// buffer's room, so an item that over-answers cannot overfill it. Answers
    /// how much was accepted.
    pub fn accept_charge(&mut self, offered: i32) -> i32 {
        let moved = offered.clamp(0, self.charge_room());
        self.energy = (self.energy.max(0) + moved).min(CAPACITY);
        moved
    }

    /// `ITileHeatHandler.simulateEnvironment`: each face leaks
    /// `(temperature - ambient) / (air + insulation + conduction)` kelvin of
    /// the capacitor's heat.
    fn leak(&mut self, ambient: f64) {
        let delta = self.temperature() - ambient;
        let mut lost = 0.0;
        for inverse_insulation in FACE_INVERSE_INSULATION {
            let inverse = AIR_INVERSE_COEFFICIENT + inverse_insulation + INVERSE_CONDUCTION;
            lost += delta / inverse * HEAT_CAPACITY;
        }
        self.heat -= lost;
    }
}

/// `1 - Qc / Qh` with the colder of the two temperatures below the hotter.
fn carnot_efficiency(temperature: f64, ambient: f64) -> f64 {
    let cold = temperature.min(ambient);
    let hot = temperature.max(ambient);
    if hot <= 0.0 { 0.0 } else { 1.0 - cold / hot }
}

/// How far a player without operator permission may be from a generator to read it.
pub const INSPECT_RANGE: f64 = 8.0;

/// `Commands.LEVEL_ADMINS`: the permission level that bypasses the reach check.
pub const LEVEL_ADMINS: u8 = 2;

/// Whether a caller may read a generator's contents: an operator, or a player in
/// the same level within [`INSPECT_RANGE`] of the block.
pub fn may_inspect(op: bool, same_level: bool, distance: f64) -> bool {
    op || (same_level && distance <= INSPECT_RANGE)
}

/// The one fluid the lava tank holds and accepts (`lavaTank`, lava only).
pub const LAVA_FLUID: &str = "minecraft:lava";

/// Whether `fluid` is the tank's fluid.
#[must_use]
pub fn is_lava(fluid: &str) -> bool {
    fluid == LAVA_FLUID
}

/// The comparator signal the lava tank answers (upstream's comparator is on
/// the tank): zero when empty, else `1 + floor(14 x lava / capacity)`, the
/// vanilla container scale, clamped to the tank.
#[must_use]
pub fn comparator_strength(lava: i32) -> i32 {
    let lava = lava.clamp(0, LAVA_CAPACITY);
    if lava == 0 {
        0
    } else {
        1 + (14 * lava) / LAVA_CAPACITY
    }
}

/// The lava gauge's fill in permille (0..=1000): what `GuiFluidGauge` draws
/// for a tank holding `lava` mB of its 24,000.
#[must_use]
pub fn lava_gauge_permille(lava: i32) -> i32 {
    lava.clamp(0, LAVA_CAPACITY) * 1_000 / LAVA_CAPACITY
}

/// The vertical power bar's fill in permille (0..=1000): `GuiVerticalPowerBar`
/// for a buffer holding `energy` FE of its 160,000.
#[must_use]
pub fn energy_gauge_permille(energy: i32) -> i32 {
    energy.clamp(0, CAPACITY) * 1_000 / CAPACITY
}

/// The lava a tank entry contributes: its amount clamped to the tank when it
/// holds lava, and none for any other fluid (the tank is lava-only, so a
/// foreign entry is not fuel).
#[must_use]
pub fn lava_in(fluid: &str, amount: i32) -> i32 {
    if is_lava(fluid) {
        amount.clamp(0, LAVA_CAPACITY)
    } else {
        0
    }
}

/// The Solar Generator's FE buffer capacity (`storage.solarGenerator`,
/// 96,000 FE in `GeneratorsStorageConfig`).
pub const SOLAR_CAPACITY: i32 = 96_000;

/// The Solar Generator's peak generation (`solarGeneration`, 50 FE/t in
/// `GeneratorsConfig`: the value at sun brightness 1 in a biome whose peak
/// multiplier is 1).
pub const SOLAR_GENERATION: i32 = 50;

/// What the sky offers a solar generator one tick: the time of day, the rain
/// and thunder levels, whether the sun is up (`sky_darken < 4`, upstream's
/// `WorldUtils.canSeeSun`), whether open sky reaches the block, whether the
/// dimension has a sky at all, and the biome climate the peak multiplier is
/// read from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolarEnvironment {
    /// The overworld clock in ticks (`Level.getDayTime`).
    pub day_time: i64,
    /// The rain level, 0 to 1.
    pub rain_level: f32,
    /// The thunder level, 0 to 1.
    pub thunder_level: f32,
    /// `Level.getSkyDarken`: the sky-light reduction from time and weather.
    pub sky_darken: i32,
    /// Whether nothing above the block blocks the sky light (`canSeeSky`).
    pub can_see_sky: bool,
    /// Whether the dimension type has a sky (`DimensionType.hasSkyLight`).
    pub has_skylight: bool,
    /// The biome's base temperature.
    pub temperature: f32,
    /// The biome's downfall (rainfall).
    pub downfall: f32,
    /// Whether the biome has precipitation at all.
    pub has_precipitation: bool,
    /// Whether it is raining (`Level.isRaining`).
    pub raining: bool,
    /// Whether it is thundering (`Level.isThundering`).
    pub thundering: bool,
}

/// `WorldUtils.getSunBrightness(level, 1.0)`: the sun's brightness from the
/// time of day, scaled down by rain and thunder, floored at 0.2 and peaking
/// at 1.0 at noon. The `+1` is upstream's partial tick of 1.0.
#[must_use]
pub fn sun_brightness(day_time: i64, rain_level: f32, thunder_level: f32) -> f32 {
    let fraction = ((day_time + 1).rem_euclid(24_000) as f32) / 24_000.0 - 0.25;
    let fraction = if fraction < 0.0 {
        fraction + 1.0
    } else {
        fraction
    };
    let mut brightness = 1.0_f32 - (fraction * std::f32::consts::TAU).cos() * 2.0 - 0.2;
    brightness = brightness.clamp(0.0, 1.0);
    brightness = 1.0 - brightness;
    brightness *= 1.0 - rain_level * 5.0 / 16.0;
    brightness *= 1.0 - thunder_level * 5.0 / 16.0;
    brightness * 0.8 + 0.2
}

/// `SolarCheck`'s peak multiplier: 1 plus a temperature term (best at 0.8,
/// scaled to about 30%) and, only where it can rain, a humidity term of
/// `-0.3 * downfall`.
#[must_use]
pub fn solar_peak_multiplier(temperature: f32, downfall: f32, has_precipitation: bool) -> f32 {
    let temperature_term = 0.3 * (0.8 - temperature);
    let humidity_term = if has_precipitation {
        -0.3 * downfall
    } else {
        0.0
    };
    1.0 + temperature_term + humidity_term
}

/// Whether the generator sees the sun (`WorldUtils.canSeeSun`): the dimension
/// has a sky, the sky is not darkened to night, and open sky reaches it.
#[must_use]
pub fn can_see_sun(environment: &SolarEnvironment) -> bool {
    environment.has_skylight && environment.sky_darken < 4 && environment.can_see_sky
}

/// `SolarCheck.getGenerationMultiplier`: nothing without the sun, a fifth of
/// the peak while it rains or thunders in a biome that can rain, else the
/// peak.
#[must_use]
pub fn solar_generation_multiplier(environment: &SolarEnvironment) -> f32 {
    let peak = solar_peak_multiplier(
        environment.temperature,
        environment.downfall,
        environment.has_precipitation,
    );
    if !can_see_sun(environment) {
        0.0
    } else if environment.has_precipitation && (environment.raining || environment.thundering) {
        peak * 0.2
    } else {
        peak
    }
}

/// `TileEntitySolarGenerator.getProduction`: `clampToLong(50 * brightness *
/// generation multiplier)` — the f32 product truncated, as `MathUtils.
/// clampToLong` casts.
#[must_use]
pub fn solar_production(environment: &SolarEnvironment) -> i32 {
    let produced = SOLAR_GENERATION as f32
        * sun_brightness(
            environment.day_time,
            environment.rain_level,
            environment.thunder_level,
        )
        * solar_generation_multiplier(environment);
    produced as i32
}

/// `TileEntityGenerator.getMaxOutput` for a solar generator: the raw peak
/// `clampToLong(50 * peak multiplier)`, doubled by `updateMaxOutputRaw`.
#[must_use]
pub fn solar_max_output(environment: &SolarEnvironment) -> i32 {
    let peak = solar_peak_multiplier(
        environment.temperature,
        environment.downfall,
        environment.has_precipitation,
    );
    let raw = (SOLAR_GENERATION as f32 * peak) as i32;
    raw.max(0) * 2
}

/// What one solar tick did: the FE that reached the buffer and whether the
/// generator saw the sun.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SolarTick {
    /// FE added to the buffer this tick (upstream's production rate).
    pub produced: i32,
    /// Whether the generator saw the sun this tick.
    pub sees_sun: bool,
}

impl SolarTick {
    /// Whether this tick makes the generator the `active` block: it saw the
    /// sun and produced FE into a buffer with room (`setActive` in
    /// `onUpdateServer`). A full buffer produces nothing, so it reads
    /// inactive even in the sun.
    #[must_use]
    pub fn active(&self) -> bool {
        self.sees_sun && self.produced > 0
    }
}

/// A Solar Generator: its FE buffer. It has no fuel, no tank and no heat.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SolarGenerator {
    /// Stored FE, the int `energy` in the block entity's saved compound.
    pub energy: i32,
}

impl SolarGenerator {
    /// A generator with an empty buffer.
    #[must_use]
    pub fn new() -> Self {
        Self { energy: 0 }
    }

    /// A generator read back from a saved compound, clamped to the buffer.
    #[must_use]
    pub fn from_saved(energy: i32) -> Self {
        Self {
            energy: energy.clamp(0, SOLAR_CAPACITY),
        }
    }

    /// One server tick (`TileEntitySolarGenerator.onUpdateServer`): in the
    /// sun, with room in the buffer, the production reaches the buffer; at
    /// night or in shade nothing is made and the generator is inactive.
    pub fn tick(&mut self, environment: SolarEnvironment) -> SolarTick {
        let sees_sun = can_see_sun(&environment);
        let room = SOLAR_CAPACITY - self.energy;
        let produced = if sees_sun {
            solar_production(&environment).min(room).max(0)
        } else {
            0
        };
        self.energy += produced;
        SolarTick { produced, sees_sun }
    }

    /// What this tick offers the block below: the buffer, capped by the
    /// output rate and by the room the acceptor has.
    #[must_use]
    pub fn output_offer(&self, room: i32, max_output: i32) -> i32 {
        self.energy.min(max_output.max(0)).min(room.max(0)).max(0)
    }

    /// Take the FE the acceptor accepted out of the buffer.
    pub fn emit(&mut self, accepted: i32) -> i32 {
        let moved = accepted.clamp(0, self.energy.max(0));
        self.energy -= moved;
        moved
    }
}

/// The Wind Generator's FE buffer capacity (`storage.windGenerator`,
/// 200,000 FE in `GeneratorsStorageConfig`: class constant `ldc2_w 200000l`).
pub const WIND_CAPACITY: i32 = 200_000;

/// The Wind Generator's minimum generation (`windGenerationMin`, 60 FE/t in
/// `GeneratorsConfig`: class constant `ldc2_w 60l`).
pub const WIND_GENERATION_MIN: i32 = 60;

/// The Wind Generator's maximum generation (`windGenerationMax`, 480 FE/t:
/// class constant `ldc2_w 480l`).
pub const WIND_GENERATION_MAX: i32 = 480;

/// The config's minimum Y (`windGenerationMinY`, default 24: `bipush 24` in
/// `GeneratorsConfig`, clamped by the level's minimum build height).
pub const WIND_GENERATION_MIN_Y: i32 = 24;

/// The most FE a side may take from the wind generator:
/// `TileEntityGenerator.updateMaxOutputRaw` doubles the constructor's
/// supplier value, which for wind is `windGenerationMax` (480), so 960 FE/t.
pub const WIND_MAX_OUTPUT: i32 = WIND_GENERATION_MAX * 2;

/// Distribute an emitter's total output across the sides that can accept it,
/// as upstream's `EmitUtils.sendToAcceptors` splits `maxOutput`: an even share
/// per acceptor, the remainder to the earlier sides, and a side that cannot
/// take its share leaves the excess to the others. `rooms` is each side's free
/// space in the same order; the returned shares never exceed `amount` in total
/// or a side's room.
#[must_use]
pub fn split_emit(amount: i32, rooms: &[i32]) -> Vec<i32> {
    let mut shares = vec![0; rooms.len()];
    let mut left = amount.max(0);
    let mut open: Vec<usize> = (0..rooms.len()).filter(|&i| rooms[i] > 0).collect();
    while left > 0 && !open.is_empty() {
        let share = left / open.len() as i32;
        let remainder = left % open.len() as i32;
        let mut moved = 0;
        let mut still_open = Vec::with_capacity(open.len());
        for (n, &i) in open.iter().enumerate() {
            let want = share + if (n as i32) < remainder { 1 } else { 0 };
            let give = want.min(rooms[i] - shares[i]).max(0);
            shares[i] += give;
            moved += give;
            if shares[i] < rooms[i] {
                still_open.push(i);
            }
        }
        left -= moved;
        if moved == 0 {
            break;
        }
        open = still_open;
    }
    shares
}

/// What the world offers a wind generator one tick: the block's height, the
/// level's build heights and logical height (the clamps of
/// `TileEntityWindGenerator.getMultiplier`), whether the cell four above the
/// block sees the sky and holds no fluid, and whether the dimension is on
/// the no-wind blacklist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindEnvironment {
    /// The block's Y (`BlockPos.getY`); the reading cell is four above it.
    pub y: i32,
    /// `Level.getMinBuildHeight`.
    pub min_build_height: i32,
    /// `Level.getMaxBuildHeight` (minimum build height plus level height).
    pub max_build_height: i32,
    /// `DimensionType.logicalHeight` (`Level.getLogicalHeight`).
    pub logical_height: i32,
    /// `Level.canSeeSky` at the cell four above the block.
    pub can_see_sky_above: bool,
    /// Whether the fluid state four above the block is empty
    /// (`Level.getFluidState(...).isEmpty`).
    pub fluid_empty_above: bool,
    /// Whether the dimension type is in Mekanism's `NO_WIND` tag
    /// (`isBlacklistDimension` in `setLevel`).
    pub blacklisted: bool,
}

/// The effective minimum Y: the config minimum clamped up to the level's
/// minimum build height (`Math.max(windGenerationMinY, getMinBuildHeight())`).
#[must_use]
pub fn wind_min_y(environment: &WindEnvironment) -> i32 {
    WIND_GENERATION_MIN_Y.max(environment.min_build_height)
}

/// The effective maximum Y: the clamped build ceiling,
/// `min(getMaxBuildHeight(), minBuildHeight + logicalHeight) - 1`. The
/// config maximum Y defaults to `DimensionType.MAX_Y`
/// (`GeneratorsConfig` reads that field), which no legal dimension's
/// logical ceiling reaches, so the world clamp is the binding one.
#[must_use]
pub fn wind_max_y(environment: &WindEnvironment) -> i32 {
    let logical_top = environment
        .min_build_height
        .saturating_add(environment.logical_height);
    environment.max_build_height.min(logical_top) - 1
}

/// The height the interpolation reads: the cell four above the block
/// (`getBlockPos().above(4)`), clamped between the effective min and max Y.
#[must_use]
pub fn wind_above_y(environment: &WindEnvironment) -> i32 {
    (environment.y + 4).clamp(
        wind_min_y(environment),
        wind_max_y(environment).max(wind_min_y(environment)),
    )
}

/// `TileEntityWindGenerator.getCurrentGeneration`: the interpolated height
/// generation truncated to a long, or 0 when the +4 cell holds fluid, does
/// not see the sky, or the dimension is blacklisted. The interpolation is
/// in f64 exactly as upstream (`(max-min) as f64 / (maxY-minY) as f64`, then
/// `min + slope * (y - minY)`); the truncation is the `as i32` cast, as
/// `MathUtils.clampToLong` casts.
#[must_use]
pub fn wind_generation(environment: &WindEnvironment) -> i32 {
    if environment.blacklisted || !environment.fluid_empty_above || !environment.can_see_sky_above {
        return 0;
    }
    let min_y = wind_min_y(environment);
    let max_y = wind_max_y(environment);
    if max_y <= min_y {
        return WIND_GENERATION_MIN;
    }
    let slope = f64::from(WIND_GENERATION_MAX - WIND_GENERATION_MIN) / f64::from(max_y - min_y);
    let at = f64::from(wind_above_y(environment) - min_y);
    (f64::from(WIND_GENERATION_MIN) + slope * at) as i32
}

/// What one wind tick did: the FE that reached the buffer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WindTick {
    /// FE added to the buffer this tick (upstream's production rate: the
    /// generation when active, clamped by the buffer's space).
    pub produced: i32,
}

impl WindTick {
    /// Whether this tick makes the generator the `active` block: it produced
    /// FE into a buffer with room. Upstream sets `active` from
    /// `canFunction && currentMultiplier != 0` on its 20-tick refresh; a
    /// full buffer makes `canFunction` false, which is the same reading.
    #[must_use]
    pub fn active(&self) -> bool {
        self.produced > 0
    }
}

/// A Wind Generator: its FE buffer. It has no fuel, no tank and no heat.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WindGenerator {
    /// Stored FE, the int `energy` in the block entity's saved compound.
    pub energy: i32,
}

impl WindGenerator {
    /// A generator with an empty buffer.
    #[must_use]
    pub fn new() -> Self {
        Self { energy: 0 }
    }

    /// A generator read back from a saved compound, clamped to the buffer.
    #[must_use]
    pub fn from_saved(energy: i32) -> Self {
        Self {
            energy: energy.clamp(0, WIND_CAPACITY),
        }
    }

    /// One server tick (`TileEntityWindGenerator.onUpdateServer`): when the
    /// multiplier is non-zero, the generator can function and the buffer has
    /// room, the current generation reaches the buffer.
    pub fn tick(&mut self, environment: WindEnvironment) -> WindTick {
        let room = WIND_CAPACITY - self.energy;
        let produced = wind_generation(&environment).min(room).max(0);
        self.energy += produced;
        WindTick { produced }
    }

    /// What this tick offers an emitting side: the buffer, capped by the
    /// output rate and by the room the acceptor has.
    #[must_use]
    pub fn output_offer(&self, room: i32, max_output: i32) -> i32 {
        self.energy.min(max_output.max(0)).min(room.max(0)).max(0)
    }

    /// Take the FE the acceptor accepted out of the buffer.
    pub fn emit(&mut self, accepted: i32) -> i32 {
        let moved = accepted.clamp(0, self.energy.max(0));
        self.energy -= moved;
        moved
    }
}

/// The Advanced Solar Generator's FE buffer capacity
/// (`storage.advancedSolarGenerator`, 200,000 FE in
/// `GeneratorsStorageConfig`: class constant `ldc2_w 200000l`).
pub const ADVANCED_SOLAR_CAPACITY: i32 = 200_000;

/// The Advanced Solar Generator's peak generation
/// (`advancedSolarGeneration`, 300 FE/t in `GeneratorsConfig`: class
/// constant `ldc2_w 300l`; the basic solar's is 50).
pub const ADVANCED_SOLAR_GENERATION: i32 = 300;

/// The number of sky-check cells the advanced generator averages: the
/// centre cell two above the block plus the eight around it in the same
/// layer (`TileEntityAdvancedSolarGenerator`, nine `SolarCheck`s).
pub const ADVANCED_SOLAR_CELLS: usize = 9;

/// One of the advanced generator's nine sky checks: its biome peak
/// multiplier, whether its cell sees the sun, and the generation
/// multiplier that follows (`SolarCheck.getGenerationMultiplier`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdvancedSolarCell {
    /// The cell biome's peak multiplier (`SolarCheck.getPeakMultiplier`).
    pub peak: f32,
    /// Whether this cell sees the sun (`AdvancedSolarCheck.canSeeSun`).
    pub can_see_sun: bool,
    /// This cell's generation multiplier: 0 unseen, a fifth of the peak
    /// while raining in a precipitating biome, else the peak.
    pub generation_multiplier: f32,
}

/// What the world offers an advanced solar generator one tick: the
/// level-wide clock and weather plus its nine check cells, centre first
/// then the ring in upstream's order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdvancedSolarEnvironment {
    /// The overworld clock in ticks (`Level.getDayTime`).
    pub day_time: i64,
    /// The rain level, 0 to 1.
    pub rain_level: f32,
    /// The thunder level, 0 to 1.
    pub thunder_level: f32,
    /// The nine cells: `[centre, (-1,-1), (-1,0), (-1,1), (0,-1), (0,1),
    /// (1,-1), (1,0), (1,1)]` in the layer two above the block.
    pub cells: [AdvancedSolarCell; ADVANCED_SOLAR_CELLS],
}

/// `SolarCheck.getGenerationMultiplier` for one advanced cell: nothing
/// without the sun, a fifth of the peak while it rains or thunders in a
/// biome that can precipitate, else the peak.
#[must_use]
pub fn advanced_cell_generation_multiplier(
    peak: f32,
    can_see_sun: bool,
    has_precipitation: bool,
    raining: bool,
    thundering: bool,
) -> f32 {
    if !can_see_sun {
        0.0
    } else if has_precipitation && (raining || thundering) {
        peak * 0.2
    } else {
        peak
    }
}

/// The average peak multiplier over the nine cells, summed in upstream's
/// order (centre, then the ring) and divided by nine: the value
/// `recheckSettings` feeds `updateMaxOutputRaw`.
#[must_use]
pub fn advanced_peak_multiplier(environment: &AdvancedSolarEnvironment) -> f32 {
    let mut sum = environment.cells[0].peak;
    for cell in &environment.cells[1..] {
        sum += cell.peak;
    }
    sum / ADVANCED_SOLAR_CELLS as f32
}

/// The average generation multiplier over the nine cells, summed in
/// upstream's order: `getProduction`'s multiplier before brightness.
#[must_use]
pub fn advanced_generation_multiplier(environment: &AdvancedSolarEnvironment) -> f32 {
    let mut sum = environment.cells[0].generation_multiplier;
    for cell in &environment.cells[1..] {
        sum += cell.generation_multiplier;
    }
    sum / ADVANCED_SOLAR_CELLS as f32
}

/// How many of the nine cells see the sun this tick.
#[must_use]
pub fn advanced_seeing_cells(environment: &AdvancedSolarEnvironment) -> usize {
    environment
        .cells
        .iter()
        .filter(|cell| cell.can_see_sun)
        .count()
}

/// `TileEntityAdvancedSolarGenerator.checkCanSeeSun`: the generator sees
/// the sun only when more than four of its nine cells do.
#[must_use]
pub fn advanced_sees_sun(environment: &AdvancedSolarEnvironment) -> bool {
    advanced_seeing_cells(environment) > 4
}

/// `TileEntityAdvancedSolarGenerator.getProduction` as gated by
/// `onUpdateServer`: nothing unless the generator sees the sun overall,
/// else `clampToLong(300 * brightness * average generation multiplier)`
/// in f32, truncated as `MathUtils.clampToLong` casts.
#[must_use]
pub fn advanced_production(environment: &AdvancedSolarEnvironment) -> i32 {
    if !advanced_sees_sun(environment) {
        return 0;
    }
    let produced = ADVANCED_SOLAR_GENERATION as f32
        * sun_brightness(
            environment.day_time,
            environment.rain_level,
            environment.thunder_level,
        )
        * advanced_generation_multiplier(environment);
    produced as i32
}

/// `TileEntityGenerator.getMaxOutput` for an advanced solar generator:
/// `updateMaxOutputRaw(clampToLong(300 * average peak))` doubles the raw
/// average peak, so 2 x `trunc(300 * average peak)` FE/t.
#[must_use]
pub fn advanced_max_output(environment: &AdvancedSolarEnvironment) -> i32 {
    let raw = (ADVANCED_SOLAR_GENERATION as f32 * advanced_peak_multiplier(environment)) as i32;
    raw.max(0) * 2
}

/// What one advanced solar tick did: the FE that reached the buffer and
/// whether the generator saw the sun overall.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AdvancedSolarTick {
    /// FE added to the buffer this tick (upstream's production rate).
    pub produced: i32,
    /// Whether more than four cells saw the sun this tick.
    pub sees_sun: bool,
}

impl AdvancedSolarTick {
    /// Whether this tick makes the generator the `active` block: it saw
    /// the sun and produced FE into a buffer with room (`setActive` in
    /// `TileEntitySolarGenerator.onUpdateServer`, which the advanced
    /// generator inherits). A full buffer reads inactive.
    #[must_use]
    pub fn active(&self) -> bool {
        self.sees_sun && self.produced > 0
    }
}

/// An Advanced Solar Generator: its FE buffer. It has no fuel, no tank
/// and no heat, like the basic solar generator.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AdvancedSolarGenerator {
    /// Stored FE, the int `energy` in the block entity's saved compound.
    pub energy: i32,
}

impl AdvancedSolarGenerator {
    /// A generator with an empty buffer.
    #[must_use]
    pub fn new() -> Self {
        Self { energy: 0 }
    }

    /// A generator read back from a saved compound, clamped to the buffer.
    #[must_use]
    pub fn from_saved(energy: i32) -> Self {
        Self {
            energy: energy.clamp(0, ADVANCED_SOLAR_CAPACITY),
        }
    }

    /// One server tick: when the nine cells see the sun overall and the
    /// buffer has room, the advanced production reaches the buffer; at
    /// night or under a roof nothing is made and it is inactive.
    pub fn tick(&mut self, environment: AdvancedSolarEnvironment) -> AdvancedSolarTick {
        let sees_sun = advanced_sees_sun(&environment);
        let room = ADVANCED_SOLAR_CAPACITY - self.energy;
        let produced = if sees_sun {
            advanced_production(&environment).min(room).max(0)
        } else {
            0
        };
        self.energy += produced;
        AdvancedSolarTick { produced, sees_sun }
    }

    /// What one emitting side is offered this tick: the buffer, capped
    /// by the output rate and by the room the acceptor has.
    #[must_use]
    pub fn output_offer(&self, room: i32, max_output: i32) -> i32 {
        self.energy.min(max_output.max(0)).min(room.max(0)).max(0)
    }

    /// The per-side offers for one emit: upstream hands `getMaxOutput` to
    /// `CableUtils.emit` ONCE for `ENERGY_SIDES = {FRONT, BOTTOM}` and
    /// `EmitUtils.sendToAcceptors` splits that total fairly across the
    /// acceptor handlers, so the doubled average peak is not a cap per side.
    /// `rooms` is each side's free space in that order.
    #[must_use]
    pub fn emit_shares(&self, max_output: i32, rooms: &[i32]) -> Vec<i32> {
        split_emit(self.output_offer(i32::MAX, max_output), rooms)
    }

    /// Take the FE the acceptor accepted out of the buffer.
    pub fn emit(&mut self, accepted: i32) -> i32 {
        let moved = accepted.clamp(0, self.energy.max(0));
        self.energy -= moved;
        moved
    }
}

/// Boxes in the Advanced Solar Generator's shape.
pub const ADVANCED_SOLAR_BOXES: usize = 17;

/// The Advanced Solar Generator's outline and collision boxes, in block
/// units, from upstream `BlockShapes.ADVANCED_SOLAR_GENERATOR`
/// (tag `v1.21.1-10.7.19.85`): seventeen boxes in block pixels, combined
/// and then `.move(0, 1, 0)`, in upstream's order: the pole, tube1, tube2,
/// the barrel, ring1, ring2, the connector, the base, base2, base3, the
/// port, the east panel, its base and arm, the west panel, its base and
/// arm. The model spans three blocks, so the shape does too: x and z
/// -1..2, y -15/16..33/16.
pub const ADVANCED_SOLAR_SHAPE: [[f64; 6]; ADVANCED_SOLAR_BOXES] = [
    [0.375, -0.1875, 0.375, 0.625, 1.625, 0.625],
    [0.25, 1.4375, 0.125, 0.375, 1.5625, 0.875],
    [0.625, 1.4375, 0.125, 0.75, 1.5625, 0.875],
    [0.25, 1.625, 0.3125, 0.75, 2.0, 0.6875],
    [0.3125, 1.5625, 0.25, 0.375, 2.0625, 0.75],
    [0.625, 1.5625, 0.25, 0.6875, 2.0625, 0.75],
    [0.3125, -0.625, 0.0625, 0.6875, -0.25, 0.25],
    [0.0, -0.9375, 0.0, 1.0, -0.8125, 1.0],
    [0.1875, -0.8125, 0.1875, 0.8125, -0.6875, 0.8125],
    [0.25, -0.6875, 0.25, 0.75, -0.1875, 0.75],
    [0.25, -0.6875, 0.0, 0.75, -0.1875, 0.0625],
    [0.875, 1.9375, -1.0, 2.0, 2.0, 2.0],
    [0.9375, 1.875, -0.9375, 1.9375, 1.9375, 1.9375],
    [0.75, 1.75, 0.4375, 1.75, 1.875, 0.5625],
    [-1.0, 1.9375, -1.0, 0.125, 2.0, 2.0],
    [-0.9375, 1.875, -0.9375, 0.0625, 1.9375, 1.9375],
    [-0.75, 1.75, 0.4375, 0.25, 1.875, 0.5625],
];

/// A horizontal facing of a generator's block, as the shape rotation
/// upstream `VoxelShapeUtils.rotateHorizontal` keys it (the shared rotation
/// of the advanced solar and heat shapes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizontalFacing {
    /// The model's own orientation (blockstate `y: 0`).
    North,
    /// A clockwise quarter turn (blockstate `y: 90`).
    East,
    /// A half turn (blockstate `y: 180`).
    South,
    /// A counter-clockwise quarter turn (blockstate `y: -90`).
    West,
}

impl HorizontalFacing {
    /// The facing a block state's `facing` names. Upstream's block is
    /// horizontal, so the barrel template's vertical values (and an absent
    /// property) keep the model's own orientation.
    #[must_use]
    pub fn of(name: &str) -> Self {
        match name {
            "east" => Self::East,
            "south" => Self::South,
            "west" => Self::West,
            _ => Self::North,
        }
    }

    /// Clockwise quarter turns from the model's orientation.
    fn quarters(self) -> u8 {
        match self {
            Self::North => 0,
            Self::East => 1,
            Self::South => 2,
            Self::West => 3,
        }
    }
}

/// One box turned about the block's centre by `quarters` clockwise quarter
/// turns, as the blockstate turns the model: `(x, z)` goes to `(1-z, x)` a
/// quarter turn, `(1-x, 1-z)` a half and `(z, 1-x)` three quarters. The
/// corners are re-sorted, so the result is always `min <= max`.
fn turn_box(b: [f64; 6], quarters: u8) -> [f64; 6] {
    match quarters % 4 {
        0 => b,
        1 => [1.0 - b[5], b[1], b[0], 1.0 - b[2], b[4], b[3]],
        2 => [1.0 - b[3], b[1], 1.0 - b[5], 1.0 - b[0], b[4], 1.0 - b[2]],
        _ => [b[2], b[1], 1.0 - b[3], b[5], b[4], 1.0 - b[0]],
    }
}

/// The shape's boxes as one facing shows them.
#[must_use]
pub fn advanced_solar_shape(facing: HorizontalFacing) -> [[f64; 6]; ADVANCED_SOLAR_BOXES] {
    let quarters = facing.quarters();
    ADVANCED_SOLAR_SHAPE.map(|b| turn_box(b, quarters))
}

/// Boxes in the Heat Generator's shape.
pub const HEAT_GENERATOR_BOXES: usize = 16;

/// The Heat Generator's outline and collision boxes, in block units, from
/// upstream `BlockShapes.HEAT_GENERATOR` (tag `v1.21.1-10.7.19.85`):
/// sixteen boxes in block pixels, combined, in upstream's order: the drum,
/// base, ring1, ring2, back, bar1, bar2, port, fin7, fin8 and fin1..fin6.
pub const HEAT_GENERATOR_SHAPE: [[f64; 6]; HEAT_GENERATOR_BOXES] = [
    [0.0, 0.4375, 0.375, 1.0, 1.0, 0.9375],         // drum
    [0.0, 0.0, 0.0, 1.0, 0.375, 1.0],               // base
    [0.1875, 0.375, 0.3125, 0.3125, 0.9375, 1.0],   // ring1
    [0.6875, 0.375, 0.3125, 0.8125, 0.9375, 1.0],   // ring2
    [0.0, 0.375, 0.125, 1.0, 1.0, 0.3125],          // back
    [0.1875, 0.375, 0.0625, 0.3125, 0.9375, 0.125], // bar1
    [0.6875, 0.375, 0.0625, 0.8125, 0.9375, 0.125], // bar2
    [0.25, 0.375, 0.0, 0.75, 0.75, 0.125],          // port
    [0.0, 0.8125, 0.0, 1.0, 0.875, 0.125],          // fin7
    [0.0, 0.9375, 0.0, 1.0, 1.0, 0.125],            // fin8
    [0.0, 0.6875, 0.0, 0.25, 0.75, 0.125],          // fin1
    [0.0, 0.5625, 0.0, 0.25, 0.625, 0.125],         // fin2
    [0.0, 0.4375, 0.0, 0.25, 0.5, 0.125],           // fin3
    [0.75, 0.6875, 0.0, 1.0, 0.75, 0.125],          // fin4
    [0.75, 0.5625, 0.0, 1.0, 0.625, 0.125],         // fin5
    [0.75, 0.4375, 0.0, 1.0, 0.5, 0.125],           // fin6
];

/// The Heat Generator's shape as one facing shows it (the same horizontal
/// rotation the advanced solar's uses).
#[must_use]
pub fn heat_generator_shape(facing: HorizontalFacing) -> [[f64; 6]; HEAT_GENERATOR_BOXES] {
    let quarters = facing.quarters();
    HEAT_GENERATOR_SHAPE.map(|b| turn_box(b, quarters))
}

/// Boxes in the Solar Generator's shape.
pub const SOLAR_GENERATOR_BOXES: usize = 10;

/// The Solar Generator's outline and collision boxes, in block units, from
/// upstream `BlockShapes.SOLAR_GENERATOR` (tag `v1.21.1-10.7.19.85`): ten
/// boxes in block pixels, combined, in upstream's order: the panel, its
/// port, connector, rod1, rod2, both rod3s, rod4, the pipe base and the
/// bottom plate.
pub const SOLAR_GENERATOR_SHAPE: [[f64; 6]; SOLAR_GENERATOR_BOXES] = [
    [0.0, 0.375, 0.0, 1.0, 0.5, 1.0],                // solarPanel
    [0.25, 0.0, 0.25, 0.75, 0.0625, 0.75],           // solarPanelPort
    [0.375, 0.25, 0.375, 0.625, 0.375, 0.625],       // solarPanelConnector
    [0.4375, 0.125, 0.4375, 0.5625, 0.25, 0.5625],   // solarPanelRod1
    [0.3125, 0.0625, 0.3125, 0.375, 0.3125, 0.375],  // solarPanelRod2
    [0.625, 0.0625, 0.3125, 0.6875, 0.3125, 0.375],  // solarPanelRod3 (east)
    [0.3125, 0.0625, 0.625, 0.375, 0.3125, 0.6875],  // solarPanelRod3 (west)
    [0.625, 0.0625, 0.625, 0.6875, 0.3125, 0.6875],  // solarPanelRod4
    [0.375, 0.0625, 0.375, 0.625, 0.125, 0.625],     // solarPanelPipeBase
    [0.0625, 0.3125, 0.0625, 0.9375, 0.375, 0.9375], // solarPanelBottom
];

/// The Solar Generator's shape as one facing shows it (the same horizontal
/// rotation the heat generator's uses).
#[must_use]
pub fn solar_generator_shape(facing: HorizontalFacing) -> [[f64; 6]; SOLAR_GENERATOR_BOXES] {
    let quarters = facing.quarters();
    SOLAR_GENERATOR_SHAPE.map(|b| turn_box(b, quarters))
}

/// Boxes in the Wind Generator's shape.
pub const WIND_GENERATOR_BOXES: usize = 21;

/// The Wind Generator's outline and collision boxes, in block units, from
/// upstream `BlockShapes.WIND_GENERATOR` (tag `v1.21.1-10.7.19.85`): twenty-one
/// boxes in block pixels, combined, in upstream's order: the blade housing,
/// the small base, its bracket, the hub, the cap, the bottom platform, the
/// five tail vanes, the collar and the eight tower segments. The model reaches
/// y = 75.5 pixels (4.71875 blocks).
pub const WIND_GENERATOR_SHAPE: [[f64; 6]; WIND_GENERATOR_BOXES] = [
    [0.28125, 4.28125, 0.25, 0.71875, 4.71875, 0.8125],
    [0.3125, 0.3125, 0.0625, 0.6875, 0.6875, 0.6875],
    [0.375, 0.1875, 0.15625, 0.625, 0.3125, 0.28125],
    [0.25, 0.25, 0.0, 0.75, 0.75, 0.0625],
    [0.125, 0.0625, 0.125, 0.875, 0.1875, 0.875],
    [0.0, 0.0, 0.0, 1.0, 0.125, 1.0],
    [0.34375, 4.28125, 0.8125, 0.65625, 4.67625, 0.89375],
    [0.34375, 4.296875, 0.89375, 0.65625, 4.63125, 0.93125],
    [0.40625, 4.3, 0.93125, 0.59375, 4.6125, 0.95625],
    [0.40625, 4.3125, 0.95625, 0.59375, 4.5, 0.975],
    [0.40625, 4.3125, 0.975, 0.59375, 4.39375, 1.0],
    [0.328125, 4.1875, 0.328125, 0.671875, 4.375, 0.671875],
    [0.3125, 3.6875, 0.3125, 0.6875, 4.1875, 0.6875],
    [0.296875, 3.1875, 0.296875, 0.703125, 3.6875, 0.703125],
    [0.28125, 2.6875, 0.28125, 0.71875, 3.1875, 0.71875],
    [0.265625, 2.1875, 0.265625, 0.734375, 2.6875, 0.734375],
    [0.25, 1.6875, 0.25, 0.75, 2.1875, 0.75],
    [0.234375, 1.1875, 0.234375, 0.765625, 1.6875, 0.765625],
    [0.21875, 0.6875, 0.21875, 0.78125, 1.1875, 0.78125],
    [0.203125, 0.9375, 0.203125, 0.796875, 1.1875, 0.796875],
    [0.1875, 0.1875, 0.1875, 0.8125, 0.9375, 0.8125],
];

/// The Wind Generator's shape as one facing shows it.
#[must_use]
pub fn wind_generator_shape(facing: HorizontalFacing) -> [[f64; 6]; WIND_GENERATOR_BOXES] {
    let quarters = facing.quarters();
    WIND_GENERATOR_SHAPE.map(|b| turn_box(b, quarters))
}

/// Boxes in the Bio Generator's shape.
pub const BIO_GENERATOR_BOXES: usize = 6;

/// The Bio Generator's outline and collision boxes, in block units, from
/// upstream `BlockShapes.BIO_GENERATOR` (tag `v1.21.1-10.7.19.85`): six boxes
/// combined and turned `Rotation.CLOCKWISE_180`, in upstream's order after
/// that rotation: the base, bar, sideRight, sideLeft, back and glass.
pub const BIO_GENERATOR_SHAPE: [[f64; 6]; BIO_GENERATOR_BOXES] = [
    [0.0, 0.0, 0.0, 1.0, 0.4375, 1.0],
    [0.1875, 0.875625, 0.061875, 0.8125, 0.938125, 0.124375],
    [0.8125, 0.4375, 0.0, 1.0, 1.0, 0.5],
    [0.0, 0.4375, 0.0, 0.1875, 1.0, 0.5],
    [0.0, 0.4375, 0.5, 1.0, 1.0, 1.0],
    [0.125, 0.4375, 0.0625, 0.875, 0.9375, 0.5],
];

/// The Bio Generator's shape as one facing shows it (`BIO_GENERATOR_SHAPE`
/// already has upstream's `Rotation.CLOCKWISE_180` folded in).
#[must_use]
pub fn bio_generator_shape(facing: HorizontalFacing) -> [[f64; 6]; BIO_GENERATOR_BOXES] {
    let quarters = facing.quarters();
    BIO_GENERATOR_SHAPE.map(|b| turn_box(b, quarters))
}

/// Boxes in the Gas-Burning Generator's shape.
pub const GAS_BURNING_GENERATOR_BOXES: usize = 23;

/// The Gas-Burning Generator's outline and collision boxes, in block units,
/// from upstream `BlockShapes.GAS_BURNING_GENERATOR` (tag
/// `v1.21.1-10.7.19.85`): twenty-three boxes in block pixels, combined, in
/// upstream's order: the twelve port and bottom connectors, the chamber, four
/// tanks, the base, the platform and the four side ports. The angled connector
/// reaches y = 18.0858 pixels (1.1303625 blocks).
pub const GAS_BURNING_GENERATOR_SHAPE: [[f64; 6]; GAS_BURNING_GENERATOR_BOXES] = [
    [0.25, 0.75, 0.8125, 0.75, 0.8125, 0.875],
    [0.25, 0.7096, 0.7904, 0.75, 0.80335, 0.8529],
    [0.03125, 0.75, 0.25, 0.125, 0.8125, 0.75],
    [0.125, 0.75, 0.25, 0.1875, 0.8125, 0.75],
    [0.0625, 0.3125, 0.25, 0.125, 0.3125, 0.75],
    [0.25, 0.3125, 0.875, 0.75, 0.3125, 0.9375],
    [0.875, 0.3125, 0.25, 0.9375, 0.3125, 0.75],
    [0.25, 0.3125, 0.0625, 0.75, 0.3125, 0.125],
    [0.25, 0.75, 0.125, 0.75, 0.8125, 0.1875],
    [0.25, 0.6654, 0.12879375, 0.75, 0.75915, 0.19129375],
    [0.80269375, 1.0678625, 0.25, 0.89644375, 1.1303625, 0.75],
    [0.8125, 0.75, 0.25, 0.875, 0.8125, 0.75],
    [0.1875, 0.375, 0.1875, 0.8125, 1.0, 0.8125],
    [0.75, 0.3125, 0.0625, 0.9375, 0.875, 0.25],
    [0.0625, 0.3125, 0.0625, 0.25, 0.875, 0.25],
    [0.0625, 0.3125, 0.75, 0.25, 0.875, 0.9375],
    [0.75, 0.3125, 0.75, 0.9375, 0.875, 0.9375],
    [0.0, 0.0, 0.0, 1.0, 0.25, 1.0],
    [0.125, 0.25, 0.125, 0.875, 0.3125, 0.875],
    [0.25, 0.25, 0.0, 0.75, 0.75, 0.0625],
    [0.9375, 0.25, 0.25, 1.0, 0.75, 0.75],
    [0.25, 0.25, 0.9375, 0.75, 0.75, 1.0],
    [0.0, 0.25, 0.25, 0.0625, 0.75, 0.75],
];

/// The Gas-Burning Generator's shape as one facing shows it.
#[must_use]
pub fn gas_burning_generator_shape(
    facing: HorizontalFacing,
) -> [[f64; 6]; GAS_BURNING_GENERATOR_BOXES] {
    let quarters = facing.quarters();
    GAS_BURNING_GENERATOR_SHAPE.map(|b| turn_box(b, quarters))
}

/// The Bio Generator's FE buffer capacity (`storage.bioGenerator`, 160,000
/// FE in `GeneratorsStorageConfig`).
pub const BIO_CAPACITY: i32 = 160_000;

/// The Bio Generator's production (`bioGeneration`, 350 FE/t in
/// `GeneratorsConfig`: `CachedLongValue.definePositive(..., 350L)`).
pub const BIO_GENERATION: i32 = 350;

/// The bio fuel tank's capacity (`bioTankCapacity`, 24 buckets: the config's
/// `tankCapacity` default `24 * FluidType.BUCKET_VOLUME`).
pub const BIO_TANK_CAPACITY: i32 = 24_000;

/// The most FE a side may take from the bio generator:
/// `TileEntityGenerator.updateMaxOutputRaw` doubles `bioGeneration`.
pub const BIO_MAX_OUTPUT: i32 = BIO_GENERATION * 2;

/// Bioethanol (mB) one `c:fuels/bio` item becomes
/// (`FluidFuelInventorySlot.forFuel`: `200`).
pub const BIO_FUEL_PER_ITEM: i32 = 200;

/// Bioethanol (mB) one `c:fuels/block/bio` item becomes (`200 * 9`).
pub const BIO_FUEL_PER_BLOCK: i32 = 200 * 9;

/// Bioethanol (mB) the generator burns a tick: one
/// (`bioFuelTank.shrinkStack(1)` beside one `bioGeneration` insert).
pub const BIO_FUEL_PER_TICK: i32 = 1;

/// The bio fuel value of an item: upstream's fuel-value lambda reads the
/// item tags `c:fuels/bio` (200 mB) then `c:fuels/block/bio` (1,800 mB), the
/// first branch winning; an item in neither is not fuel (0).
#[must_use]
pub fn fuel_value(bio: bool, block_bio: bool) -> i32 {
    if bio {
        BIO_FUEL_PER_ITEM
    } else if block_bio {
        BIO_FUEL_PER_BLOCK
    } else {
        0
    }
}

/// What one bio tick did: the FE that reached the buffer and whether a mB of
/// bioethanol was burned.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BioTick {
    /// FE added to the buffer this tick (`bioGeneration` when it burned).
    pub produced: i32,
    /// Whether a mB of bioethanol was burned this tick.
    pub burned: bool,
}

impl BioTick {
    /// Whether this tick makes the generator the `active` block:
    /// `setActive(true)` runs exactly when the burn inserted.
    #[must_use]
    pub fn active(&self) -> bool {
        self.burned
    }
}

/// A Bio Generator: its bioethanol tank and its FE buffer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BioGenerator {
    /// Stored FE, the int `energy` in the block entity's saved compound.
    pub energy: i32,
    /// Stored bioethanol in mB (upstream's `bioFuelTank`).
    pub biofuel: i32,
}

impl BioGenerator {
    /// A generator with an empty tank and an empty buffer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            energy: 0,
            biofuel: 0,
        }
    }

    /// A generator read back from a saved compound, clamped to both stores.
    #[must_use]
    pub fn from_saved(energy: i32, biofuel: i32) -> Self {
        Self {
            energy: energy.clamp(0, BIO_CAPACITY),
            biofuel: biofuel.clamp(0, BIO_TANK_CAPACITY),
        }
    }

    /// `FluidFuelInventorySlot.fillOrBurn`'s conversion: one item becomes its
    /// fuel amount only when the whole amount fits the tank. Answers whether
    /// it was converted.
    pub fn accept_fuel(&mut self, fuel_mb: i32) -> bool {
        let needed = BIO_TANK_CAPACITY - self.biofuel;
        if fuel_mb > 0 && fuel_mb <= needed {
            self.biofuel += fuel_mb;
            true
        } else {
            false
        }
    }

    /// One server tick (`TileEntityBioGenerator.onUpdateServer`): with fuel in
    /// the tank and room for the whole `bioGeneration` in the buffer, one mB
    /// burns into 350 FE. The insertion is all-or-nothing, so a buffer with
    /// 349 free burns nothing.
    pub fn tick(&mut self) -> BioTick {
        if self.biofuel <= 0 || self.energy > BIO_CAPACITY - BIO_GENERATION {
            return BioTick::default();
        }
        self.biofuel -= BIO_FUEL_PER_TICK;
        self.energy += BIO_GENERATION;
        BioTick {
            produced: BIO_GENERATION,
            burned: true,
        }
    }

    /// What this tick offers an emitting side: the buffer, capped by the
    /// output rate and by the room the acceptor has.
    #[must_use]
    pub fn output_offer(&self, room: i32, max_output: i32) -> i32 {
        self.energy.min(max_output.max(0)).min(room.max(0)).max(0)
    }

    /// Take the FE the acceptor accepted out of the buffer.
    pub fn emit(&mut self, accepted: i32) -> i32 {
        let moved = accepted.clamp(0, self.energy.max(0));
        self.energy -= moved;
        moved
    }
}

/// The comparator strength of the bioethanol tank:
/// `Mth.lerpDiscrete(amount / capacity, 0, 15)` = `floor(amount x 15 / capacity)`.
#[must_use]
pub fn bio_comparator_strength(biofuel: i32) -> i32 {
    if biofuel <= 0 {
        return 0;
    }
    (i64::from(biofuel.min(BIO_TANK_CAPACITY)) * 15 / i64::from(BIO_TANK_CAPACITY)) as i32
}

/// The Gas-Burning Generator's FE buffer capacity: `1_000 x
/// ChemicalUtil.hydrogenEnergyDensity()` = `1_000 x 200` FE
/// (`GeneratorsBlockTypes` GAS_BURNING_GENERATOR's `.withEnergyConfig`).
pub const GAS_CAPACITY: i32 = 200_000;

/// The gas fuel tank's capacity in mB (`gbgTankCapacity`: `tankCapacity`
/// default 18,000 in `GeneratorsConfig`).
pub const GAS_TANK_CAPACITY: i32 = 18_000;

/// The 256 in `getToUse`'s `ceil(256 x stored / capacity)` cap: the most burn
/// ticks one tick may consume.
pub const GAS_BURN_TICKS_PER_TICK: i32 = 256;

/// A chemical fuel's data-map entry (`ChemicalFuel`: `burnTicks` and
/// `energyPerTick`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChemicalFuel {
    /// Ticks one mB burns for (`burnTicks`).
    pub burn_ticks: i32,
    /// FE made each burning tick (`energyPerTick`).
    pub energy_per_tick: i32,
}

impl ChemicalFuel {
    /// The FE one mB is worth (`energyDensity = energyPerTick x burnTicks`).
    #[must_use]
    pub fn energy_density(self) -> i32 {
        self.energy_per_tick.saturating_mul(self.burn_ticks)
    }
}

/// Hydrogen's fuel, from the parent jar's `ChemicalFuel` data map
/// (`chemical_attribute_fuel.json`: `burn_time` 1, `energy` 200).
pub const HYDROGEN_FUEL: ChemicalFuel = ChemicalFuel {
    burn_ticks: 1,
    energy_per_tick: 200,
};

/// The gas generator's baseline output: `ChemicalUtil.hydrogenEnergyPerTick()`
/// doubled by `TileEntityGenerator.updateMaxOutputRaw`.
pub const GAS_BASE_OUTPUT: i32 = HYDROGEN_FUEL.energy_per_tick * 2;

/// The two fuels the parent jar's `chemical_attribute_fuel.json` defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GasFuel {
    /// `mekanism:hydrogen`: `burn_time` 1, `energy` 200.
    Hydrogen,
    /// `mekanism:ethene`: `burn_time` 40, `energy` 705 (the data map's
    /// `energy` is `ChemicalFuel.energyPerTick` itself, so 705 FE/t).
    Ethene,
}

impl GasFuel {
    /// Every fuel, in the data map's order.
    pub const ALL: [Self; 2] = [Self::Hydrogen, Self::Ethene];

    /// The chemical id the data map keys it by.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Hydrogen => "mekanism:hydrogen",
            Self::Ethene => "mekanism:ethene",
        }
    }

    /// The fuel a chemical id names, or `None` when it carries no
    /// `ChemicalFuel`.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|fuel| fuel.id() == id)
    }

    /// Its data-map entry.
    #[must_use]
    pub fn fuel(self) -> ChemicalFuel {
        match self {
            Self::Hydrogen => HYDROGEN_FUEL,
            Self::Ethene => ChemicalFuel {
                burn_ticks: 40,
                energy_per_tick: 705,
            },
        }
    }
}

/// The burn state a saved gas generator carries: the remainder of the mB
/// being burned, the cycle it belongs to and the last read rate.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Burn {
    /// Burn ticks left over from the last mB (`TileEntityGasGenerator.burnTicks`).
    pub ticks: i32,
    /// Burn ticks one mB lasts (`maxBurnTicks`).
    pub max_ticks: i32,
    /// FE a burning tick makes (`generationRate`).
    pub rate: i32,
}

/// What one gas tick did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GasTick {
    /// FE added to the buffer this tick.
    pub produced: i32,
    /// Burn ticks consumed this tick (upstream's `toUse`).
    pub used: i32,
    /// Whether the generator entered its burning branch (`setActive(true)`).
    pub active: bool,
}

/// A Gas-Burning Generator: its chemical tank, its burn state and its FE
/// buffer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GasGenerator {
    /// Stored FE, the int `energy` in the block entity's saved compound.
    pub energy: i32,
    /// Stored chemical in mB (`fuelTank`).
    pub gas: i32,
    /// The chemical in the tank, when it carries a `ChemicalFuel`.
    pub fuel: Option<GasFuel>,
    /// The burn remainder, its cycle and the last read rate.
    pub burn: Burn,
}

impl GasGenerator {
    /// A generator with an empty tank and an empty buffer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A generator read back from a saved compound, clamped to its stores.
    #[must_use]
    pub fn from_saved(energy: i32, gas: i32, fuel: Option<GasFuel>, burn: Burn) -> Self {
        let max_ticks = burn.max_ticks.max(0);
        let gas = gas.clamp(0, GAS_TANK_CAPACITY);
        Self {
            energy: energy.clamp(0, GAS_CAPACITY),
            gas,
            fuel: fuel.filter(|_| gas > 0),
            burn: Burn {
                ticks: burn.ticks.clamp(0, max_ticks),
                max_ticks,
                rate: burn.rate.max(0),
            },
        }
    }

    /// Set the tank to `amount` mB of `fuel` (the harness control: upstream
    /// fills it from a chemical item slot, which has no item in this game).
    pub fn set_tank(&mut self, amount: i32, fuel: GasFuel) {
        self.gas = amount.clamp(0, GAS_TANK_CAPACITY);
        self.fuel = (self.gas > 0).then_some(fuel);
        self.burn.ticks = 0;
    }

    /// `getToUse`: the burn ticks this tick may consume, capped by the tank's
    /// own burn ticks, by the 256 scale of its fill and by the buffer's room.
    fn to_use(self, needed: i32) -> i32 {
        if self.burn.rate == 0 || self.gas <= 0 {
            return 0;
        }
        let by_fill = (f64::from(GAS_BURN_TICKS_PER_TICK) * f64::from(self.gas)
            / f64::from(GAS_TANK_CAPACITY))
        .ceil();
        let held =
            i64::from(self.burn.max_ticks) * i64::from(self.gas) + i64::from(self.burn.ticks);
        // MathUtils.clampToLong(needed / (double) rate): truncation.
        let by_room = (f64::from(needed) / f64::from(self.burn.rate)) as i64;
        (by_fill as i64)
            .min(held)
            .min(by_room)
            .clamp(0, i64::from(i32::MAX)) as i32
    }

    /// One server tick (`TileEntityGasGenerator.onUpdateServer`): while the
    /// tank holds a fuel and the buffer can take a whole `rate`, consume up to
    /// `getToUse` burn ticks and add `rate x toUse` FE, carrying the rest of
    /// the mB in the burn remainder.
    pub fn tick(&mut self) -> GasTick {
        let Some(fuel) = self.fuel.filter(|_| self.gas > 0) else {
            if self.gas <= 0 && self.burn.ticks == 0 {
                self.burn = Burn::default();
            }
            return GasTick::default();
        };
        let needed = GAS_CAPACITY - self.energy;
        // The energy insert is simulated for the whole rate first.
        if needed < self.burn.rate {
            return GasTick::default();
        }
        let data = fuel.fuel();
        self.burn.max_ticks = data.burn_ticks.max(1);
        self.burn.rate = data.energy_per_tick;
        let used = self.to_use(needed);
        let produced = self.burn.rate.saturating_mul(used);
        let total = i64::from(self.burn.ticks)
            + i64::from(self.gas) * i64::from(self.burn.max_ticks)
            - i64::from(used);
        self.energy = (self.energy + produced).min(GAS_CAPACITY);
        self.gas = (total / i64::from(self.burn.max_ticks)) as i32;
        self.burn.ticks = (total % i64::from(self.burn.max_ticks)) as i32;
        GasTick {
            produced,
            used,
            active: true,
        }
    }

    /// What this tick offers an emitting side: the buffer, capped by the
    /// output rate and by the room the acceptor has.
    #[must_use]
    pub fn output_offer(&self, room: i32, max_output: i32) -> i32 {
        self.energy.min(max_output.max(0)).min(room.max(0)).max(0)
    }

    /// Take the FE the acceptor accepted out of the buffer.
    pub fn emit(&mut self, accepted: i32) -> i32 {
        let moved = accepted.clamp(0, self.energy.max(0));
        self.energy -= moved;
        moved
    }

    /// The emit cap this tick: `updateMaxOutputRaw(max(hydrogenEnergyPerTick,
    /// toUseGeneration))`, i.e. twice that maximum.
    #[must_use]
    pub fn max_output(&self, produced: i32) -> i32 {
        2 * HYDROGEN_FUEL.energy_per_tick.max(produced)
    }
}

/// The comparator strength of the gas tank:
/// `Mth.lerpDiscrete(amount / capacity, 0, 15)` = `floor(amount x 15 / capacity)`.
#[must_use]
pub fn gas_comparator_strength(gas: i32) -> i32 {
    if gas <= 0 {
        return 0;
    }
    (i64::from(gas.min(GAS_TANK_CAPACITY)) * 15 / i64::from(GAS_TANK_CAPACITY)) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One tick with no lava beside the block and a 300 K ambient.
    fn plain() -> Environment {
        Environment::default()
    }

    #[test]
    fn the_gauges_read_their_fill_in_permille() {
        assert_eq!(lava_gauge_permille(0), 0, "an empty tank's gauge is empty");
        assert_eq!(lava_gauge_permille(12_000), 500, "half a tank is half");
        assert_eq!(
            lava_gauge_permille(LAVA_CAPACITY),
            1_000,
            "a full tank is full"
        );
        assert_eq!(
            lava_gauge_permille(LAVA_CAPACITY + 1),
            1_000,
            "an over-full reading clamps to full, never past the gauge"
        );
        assert_eq!(
            lava_gauge_permille(-5),
            0,
            "a negative reading clamps to empty"
        );
        assert_eq!(energy_gauge_permille(0), 0);
        assert_eq!(energy_gauge_permille(80_000), 500);
        assert_eq!(energy_gauge_permille(CAPACITY), 1_000);
        assert_eq!(
            energy_gauge_permille(CAPACITY * 2),
            1_000,
            "clamped like lava"
        );
        assert_eq!(energy_gauge_permille(-1), 0);
    }

    #[test]
    fn a_new_generator_is_empty_and_ambient() {
        let generator = HeatGenerator::new();
        assert_eq!(generator.energy, 0);
        assert_eq!(generator.lava, 0);
        assert_eq!(generator.temperature(), AMBIENT_TEMPERATURE);
        assert_eq!(generator.energy, 0, "a fresh generator stores no FE");
    }

    #[test]
    fn an_unfuelled_generator_produces_nothing() {
        let mut generator = HeatGenerator::new();
        for _ in 0..200 {
            let tick = generator.tick(plain());
            assert_eq!(tick.produced, 0, "no fuel and no lava heat makes no FE");
            assert!(!tick.burned_lava);
        }
        assert_eq!(generator.energy, 0);
        assert_eq!(generator.lava, 0);
        assert_eq!(generator.temperature(), AMBIENT_TEMPERATURE);
    }

    #[test]
    fn one_coal_becomes_eighty_millibuckets_of_lava() {
        let mut generator = HeatGenerator::new();
        assert!(generator.accept_fuel(1_600), "a coal's 1600 ticks fit");
        assert_eq!(generator.lava, 80);
        assert_eq!(generator.energy, 0, "loading fuel makes no FE");
    }

    #[test]
    fn a_lava_bucket_becomes_a_thousand_millibuckets() {
        let mut generator = HeatGenerator::new();
        assert!(generator.accept_fuel(20_000));
        assert_eq!(generator.lava, 1_000);
    }

    #[test]
    fn fuel_the_tank_cannot_hold_is_refused_whole() {
        let mut generator = HeatGenerator::new();
        assert!(generator.accept_fuel(20_000));
        assert!(generator.accept_fuel(20_000));
        assert_eq!(generator.lava, 2_000);
        // 2,000 + 23,000 = 25,000 mB would not fit in the 24,000 mB tank.
        assert!(!generator.accept_fuel(20 * 23_000 + 20));
        assert_eq!(generator.lava, 2_000, "a refused item adds nothing");
    }

    #[test]
    fn a_fuel_the_tank_can_just_hold_is_accepted() {
        let mut generator = HeatGenerator::new();
        generator.lava = LAVA_CAPACITY - 10;
        assert!(generator.accept_fuel(200), "200 ticks are exactly 10 mB");
        assert_eq!(generator.lava, LAVA_CAPACITY);
    }

    #[test]
    fn an_item_with_no_burn_time_is_not_fuel() {
        let mut generator = HeatGenerator::new();
        assert!(!generator.accept_fuel(0));
        assert_eq!(generator.lava, 0);
    }

    #[test]
    fn burning_lava_settles_at_112_fe_a_tick() {
        // 200 heat/t against the 0.5 Carnot conversion and the environment
        // leak settles the capacitor 395.3 K above ambient (695.3 K): the heat
        // lost is 197.6/t, Carnot efficiency 1 - 300/695.3 = 0.5685, so
        // 197.6 x 0.5685 = 112 FE/t.
        let mut generator = HeatGenerator::new();
        // Four buckets: 4,000 mB is 400 burning ticks at 10 mB/t.
        for _ in 0..4 {
            assert!(generator.accept_fuel(20_000));
        }
        let mut last = Tick::default();
        for _ in 0..300 {
            last = generator.tick(plain());
        }
        assert_eq!(last.produced, 112, "one burning tick settles at 112 FE");
        assert!(
            last.produced < MAX_PRODUCTION,
            "the 510 cap is an upper bound"
        );
        assert!(generator.energy > 25_000, "300 ticks make over 25,000 FE");
        assert_eq!(generator.lava, 1_000, "300 ticks burn exactly 3,000 mB");
    }

    #[test]
    fn one_burning_tick_uses_ten_millibuckets() {
        let mut generator = HeatGenerator::new();
        generator.accept_fuel(20_000);
        let tick = generator.tick(plain());
        assert!(tick.burned_lava);
        assert_eq!(generator.lava, 990);
    }

    #[test]
    fn a_full_buffer_burns_no_lava_and_makes_no_fe() {
        let mut generator = HeatGenerator::new();
        generator.energy = CAPACITY;
        generator.lava = 500;
        for _ in 0..100 {
            let tick = generator.tick(plain());
            assert_eq!(tick.produced, 0);
            assert!(!tick.burned_lava, "a full buffer does not burn fuel");
        }
        assert_eq!(generator.energy, CAPACITY);
        assert_eq!(generator.lava, 500, "the fuel is kept");
    }

    #[test]
    fn energy_never_exceeds_the_buffer() {
        let mut generator = HeatGenerator::new();
        for _ in 0..4 {
            assert!(generator.accept_fuel(20_000));
        }
        // Warm the capacitor up first: a cold generator produces nothing on
        // its first tick, so the space test needs a producing one.
        for _ in 0..200 {
            generator.tick(plain());
        }
        generator.energy = CAPACITY - 1;
        let tick = generator.tick(plain());
        assert_eq!(tick.produced, 1);
        assert_eq!(generator.energy, CAPACITY);
        assert_eq!(generator.tick(plain()).produced, 0);
        assert_eq!(generator.energy, CAPACITY);
    }

    #[test]
    fn lava_beside_the_block_heats_it_without_fuel() {
        let mut generator = HeatGenerator::new();
        let hot = Environment {
            lava_sides: 6,
            ..Environment::default()
        };
        let mut last = Tick::default();
        for _ in 0..300 {
            last = generator.tick(hot);
        }
        // 180 heat/t settles 355.8 K above ambient (655.8 K): 177.9 heat/t is
        // lost, Carnot efficiency 1 - 300/655.8 = 0.5425, so 96 FE/t.
        assert_eq!(last.produced, 96);
        assert!(last.produced < MAX_PRODUCTION);
        assert!(generator.energy > 25_000);
        assert_eq!(generator.lava, 0, "passive heat burns no fuel");
        assert!(generator.temperature() > AMBIENT_TEMPERATURE);
    }

    #[test]
    fn no_lava_beside_the_block_and_no_fuel_makes_no_heat() {
        let mut generator = HeatGenerator::new();
        for _ in 0..300 {
            generator.tick(plain());
        }
        assert_eq!(generator.energy, 0);
        assert_eq!(generator.temperature(), AMBIENT_TEMPERATURE);
    }

    #[test]
    fn the_nether_bonus_heats_the_generator_without_fuel() {
        let mut generator = HeatGenerator::new();
        let nether = Environment {
            ultrawarm: true,
            ..Environment::default()
        };
        let mut last = Tick::default();
        for _ in 0..300 {
            last = generator.tick(nether);
        }
        // 100 heat/t alone settles 197.7 K above ambient (497.7 K): 98.8
        // heat/t lost, Carnot efficiency 1 - 300/497.7 = 0.397, so 39 FE/t.
        assert_eq!(last.produced, 39);
        assert!(generator.energy > 10_000);
    }

    #[test]
    fn a_hot_generator_cools_down_without_input() {
        let mut generator = HeatGenerator::new();
        generator.accept_fuel(20_000);
        for _ in 0..100 {
            generator.tick(plain());
        }
        let hot = generator.temperature();
        let mut last = Tick::default();
        for _ in 0..2_000 {
            last = generator.tick(plain());
        }
        assert!(generator.temperature() < hot, "it cools");
        assert!(generator.temperature() < AMBIENT_TEMPERATURE + 0.1);
        assert_eq!(last.produced, 0, "a cold generator makes nothing");
    }

    #[test]
    fn producing_is_the_energy_delta() {
        let mut generator = HeatGenerator::new();
        generator.accept_fuel(20_000);
        for _ in 0..80 {
            let before = generator.energy;
            let tick = generator.tick(plain());
            assert_eq!(tick.produced, generator.energy - before);
        }
    }

    #[test]
    fn saved_state_is_clamped_and_read_back() {
        let generator = HeatGenerator::from_saved(1_234, 567, 3_015.5);
        assert_eq!(generator.energy, 1_234);
        assert_eq!(generator.lava, 567);
        assert_eq!(generator.temperature(), 301.55);
        let clamped = HeatGenerator::from_saved(CAPACITY + 1, LAVA_CAPACITY + 1, -5.0);
        assert_eq!(clamped.energy, CAPACITY);
        assert_eq!(clamped.lava, LAVA_CAPACITY);
        assert!(clamped.heat >= AMBIENT_TEMPERATURE * HEAT_CAPACITY);
    }

    #[test]
    fn temperature_is_stored_heat_over_the_heat_capacity() {
        let mut generator = HeatGenerator::new();
        generator.heat = 3_500.0;
        assert_eq!(generator.temperature(), 350.0);
    }

    #[test]
    fn more_lava_sides_make_more_heat() {
        let mut one = HeatGenerator::new();
        let mut six = HeatGenerator::new();
        for _ in 0..40 {
            one.tick(Environment {
                lava_sides: 1,
                ..Environment::default()
            });
            six.tick(Environment {
                lava_sides: 6,
                ..Environment::default()
            });
        }
        assert!(six.energy > one.energy, "six sides beat one");
        assert!(one.energy > 0, "one side already heats it");
    }

    #[test]
    fn the_front_block_is_offered_the_buffer_up_to_the_output_rate() {
        let mut generator = HeatGenerator::new();
        generator.energy = 50_000;
        assert_eq!(
            generator.output_offer(i32::MAX, MAX_OUTPUT),
            MAX_OUTPUT,
            "the rate caps what a large buffer offers"
        );
        generator.energy = 500;
        assert_eq!(
            generator.output_offer(i32::MAX, MAX_OUTPUT),
            500,
            "a small buffer offers only what it holds"
        );
        generator.energy = 50_000;
        assert_eq!(
            generator.output_offer(300, MAX_OUTPUT),
            300,
            "the front block's room caps the offer"
        );
        assert_eq!(
            generator.output_offer(0, MAX_OUTPUT),
            0,
            "a full front block gets nothing"
        );
        assert_eq!(
            HeatGenerator::new().output_offer(i32::MAX, MAX_OUTPUT),
            0,
            "an empty buffer offers nothing"
        );
    }

    #[test]
    fn emitting_takes_only_what_the_front_block_accepted() {
        let mut generator = HeatGenerator::new();
        generator.energy = 1_000;
        assert_eq!(
            generator.emit(400),
            400,
            "the accepted FE leaves the buffer"
        );
        assert_eq!(generator.energy, 600);
        assert_eq!(
            generator.emit(5_000),
            600,
            "an over-answer cannot take more than the buffer holds"
        );
        assert_eq!(generator.energy, 0);
        assert_eq!(generator.emit(-5), 0, "a negative answer moves nothing");
        assert_eq!(generator.energy, 0);
    }

    #[test]
    fn the_energy_slot_asks_only_for_the_buffers_room_and_cannot_overfill() {
        let mut generator = HeatGenerator::new();
        assert_eq!(
            generator.charge_room(),
            CAPACITY,
            "an empty buffer offers its whole capacity to a chargeable item"
        );
        assert_eq!(
            generator.accept_charge(12_345),
            12_345,
            "the charge the item gave reaches the buffer"
        );
        assert_eq!(generator.energy, 12_345);
        generator.energy = CAPACITY - 1_000;
        assert_eq!(generator.charge_room(), 1_000);
        assert_eq!(
            generator.accept_charge(5_000),
            1_000,
            "an item that over-answers cannot overfill the buffer"
        );
        assert_eq!(generator.energy, CAPACITY);
        assert_eq!(generator.charge_room(), 0, "a full buffer asks for nothing");
        assert_eq!(
            generator.accept_charge(5_000),
            0,
            "a full buffer takes nothing: the energy slot preserves the item"
        );
        assert_eq!(
            generator.accept_charge(-5),
            0,
            "a negative charge gives nothing"
        );
    }

    #[test]
    fn a_readout_needs_an_operator_reach_or_the_same_level() {
        assert!(may_inspect(true, false, f64::MAX), "an operator");
        assert!(may_inspect(false, true, 3.0), "a player in reach");
        assert!(!may_inspect(false, true, 8.5), "out of reach");
        assert!(!may_inspect(false, false, 1.0), "another level");
    }

    #[test]
    fn a_burning_tick_is_active_and_an_idle_one_is_not() {
        let mut generator = HeatGenerator::new();
        generator.accept_fuel(20_000);
        let burning = generator.tick(plain());
        assert!(burning.burned_lava);
        assert!(burning.active(), "burning lava is the active state");

        let idle = HeatGenerator::new().tick(plain());
        assert!(!idle.burned_lava && idle.produced == 0);
        assert!(!idle.active(), "an ambient, unfuelled tick is inactive");
    }

    #[test]
    fn passive_heat_alone_is_active_but_a_full_buffer_is_not() {
        // Six lava sides heat the capacitor without burning tank lava: the
        // generator is producing, so it is active.
        let mut passive = HeatGenerator::new();
        let hot = Environment {
            lava_sides: 6,
            ..Environment::default()
        };
        let mut last = Tick::default();
        for _ in 0..300 {
            last = passive.tick(hot);
        }
        assert!(!last.burned_lava && last.produced > 0, "passive production");
        assert!(last.active(), "producing from passive heat is active");

        // A full buffer burns nothing and makes nothing: inactive even with
        // lava in the tank.
        let mut full = HeatGenerator::new();
        full.energy = CAPACITY;
        full.lava = 500;
        let tick = full.tick(plain());
        assert!(!tick.burned_lava && tick.produced == 0);
        assert!(!tick.active(), "a full, idle buffer is inactive");
    }

    #[test]
    fn the_comparator_reads_the_tank_fill_on_the_vanilla_scale() {
        assert_eq!(comparator_strength(0), 0, "an empty tank reads zero");
        assert_eq!(comparator_strength(-5), 0, "a negative amount is empty");
        assert_eq!(comparator_strength(1), 1, "any lava reads at least one");
        assert_eq!(
            comparator_strength(7_000),
            5,
            "1 + floor(14 x 7000 / 24000)"
        );
        assert_eq!(comparator_strength(LAVA_CAPACITY / 2), 8, "half full");
        assert_eq!(comparator_strength(LAVA_CAPACITY), 15, "full tank");
        assert_eq!(
            comparator_strength(LAVA_CAPACITY + 1),
            15,
            "an overfull reading clamps to fifteen"
        );
    }

    /// A clear noon in the plains: sun up, open sky, plains climate
    /// (temperature 0.8, downfall 0.4, precipitation possible, not raining).
    fn solar_noon() -> SolarEnvironment {
        SolarEnvironment {
            day_time: 6_000,
            rain_level: 0.0,
            thunder_level: 0.0,
            sky_darken: 0,
            can_see_sky: true,
            has_skylight: true,
            temperature: 0.8,
            downfall: 0.4,
            has_precipitation: true,
            raining: false,
            thundering: false,
        }
    }

    #[test]
    fn a_clear_noon_in_the_plains_makes_44_fe_a_tick() {
        // Jar: production = trunc(50 * brightness * generationMultiplier);
        // brightness at noon clear is 1.0, and the plains peak multiplier is
        // 1 + 0.3*(0.8-0.8) - 0.3*0.4 = 0.88, so 50 * 0.88 = 44 FE/t.
        assert_eq!(solar_production(&solar_noon()), 44);
        let mut generator = SolarGenerator::new();
        let tick = generator.tick(solar_noon());
        assert_eq!(tick.produced, 44);
        assert!(tick.sees_sun);
        assert!(tick.active(), "producing in the sun is the active state");
        assert_eq!(generator.energy, 44);
    }

    #[test]
    fn night_makes_nothing_and_is_inactive() {
        let mut night = solar_noon();
        night.day_time = 18_000;
        night.sky_darken = 4;
        assert_eq!(solar_production(&night), 0, "the sun is down");
        let mut generator = SolarGenerator::new();
        let tick = generator.tick(night);
        assert_eq!(tick.produced, 0);
        assert!(!tick.active());
        assert_eq!(generator.energy, 0);
    }

    #[test]
    fn a_shaded_generator_makes_nothing_at_noon() {
        let mut shaded = solar_noon();
        shaded.can_see_sky = false;
        assert_eq!(solar_production(&shaded), 0, "a roof blocks the sun");
        let mut generator = SolarGenerator::new();
        let tick = generator.tick(shaded);
        assert_eq!(tick.produced, 0);
        assert!(!tick.sees_sun);
        assert!(!tick.active());
    }

    #[test]
    fn rain_cuts_production_to_a_fifth_of_the_peak() {
        let mut rainy = solar_noon();
        rainy.raining = true;
        rainy.rain_level = 1.0;
        // Brightness at full rain: (1 - 5/16) then *0.8 + 0.2 = 0.75; the
        // generation multiplier drops to peak * 0.2 = 0.176, so
        // trunc(50 * 0.75 * 0.176) = 6 FE/t.
        assert_eq!(solar_production(&rainy), 6);
    }

    #[test]
    fn a_hot_dry_biome_peaks_lower() {
        let mut desert = solar_noon();
        desert.temperature = 2.0;
        desert.downfall = 0.0;
        desert.has_precipitation = false;
        // Peak 1 + 0.3*(0.8-2.0) = 0.64 (no humidity term: it never rains),
        // so a clear noon makes trunc(50 * 0.64) = 32 FE/t.
        assert_eq!(solar_production(&desert), 32);
    }

    #[test]
    fn sun_brightness_peaks_at_noon_and_floors_at_midnight() {
        assert_eq!(sun_brightness(6_000, 0.0, 0.0), 1.0);
        assert!((sun_brightness(18_000, 0.0, 0.0) - 0.2).abs() < 1e-6);
    }

    #[test]
    fn a_full_solar_buffer_makes_nothing_and_is_inactive() {
        let mut generator = SolarGenerator::from_saved(SOLAR_CAPACITY);
        let tick = generator.tick(solar_noon());
        assert_eq!(tick.produced, 0, "no room, no production");
        assert!(!tick.active());
        assert_eq!(generator.energy, SOLAR_CAPACITY);
    }

    #[test]
    fn solar_production_is_clamped_by_the_buffer_space() {
        let mut generator = SolarGenerator::from_saved(SOLAR_CAPACITY - 10);
        let tick = generator.tick(solar_noon());
        assert_eq!(tick.produced, 10);
        assert_eq!(generator.energy, SOLAR_CAPACITY);
    }

    #[test]
    fn the_solar_max_output_is_twice_the_peak_production() {
        // TileEntityGenerator.updateMaxOutputRaw doubles the raw peak:
        // trunc(50 * 0.88) = 44, doubled is 88 FE/t in the plains.
        assert_eq!(solar_max_output(&solar_noon()), 88);
        let mut generator = SolarGenerator::from_saved(1_000);
        assert_eq!(
            generator.emit(generator.output_offer(i32::MAX, 88)),
            88,
            "the emit cap is the doubled peak"
        );
        assert_eq!(generator.energy, 912);
    }

    /// An open-sky overworld at block height `y`: min build height -64, max
    /// 320, logical height 384, nothing above the +4 cell, no fluid there.
    fn wind_env(y: i32) -> WindEnvironment {
        WindEnvironment {
            y,
            min_build_height: -64,
            max_build_height: 320,
            logical_height: 384,
            can_see_sky_above: true,
            fluid_empty_above: true,
            blacklisted: false,
        }
    }

    #[test]
    fn wind_at_the_minimum_height_makes_the_minimum_generation() {
        // Jar: above = y+4 clamped to [max(24, minY), ...] = 24 at y=20, so
        // 60 + (480-60)/(319-24) * (24-24) = 60 FE/t.
        assert_eq!(wind_generation(&wind_env(20)), 60);
        let mut generator = WindGenerator::new();
        let tick = generator.tick(wind_env(20));
        assert_eq!(tick.produced, 60);
        assert!(tick.active(), "producing is the active state");
        assert_eq!(generator.energy, 60);
    }

    #[test]
    fn wind_generation_interpolates_by_height() {
        // y=100: above 104; 60 + 420/295 * 80 = 173.89... truncates to 173.
        assert_eq!(wind_generation(&wind_env(100)), 173);
        // y=171: above 175; 60 + 420/295 * 151 = 274.91... truncates to 274.
        assert_eq!(wind_generation(&wind_env(171)), 274);
        // y=64: above 68; 60 + 420/295 * 44 = 122.64... truncates to 122.
        assert_eq!(wind_generation(&wind_env(64)), 122);
    }

    #[test]
    fn wind_at_the_ceiling_clamp_makes_the_maximum_generation() {
        // The clamped max Y is min(320, -64+384) - 1 = 319; y=315 puts the
        // +4 cell at 319, and anything higher clamps to the same value:
        // 60 + 420/295 * (319-24) = 480 FE/t.
        assert_eq!(wind_generation(&wind_env(315)), 480);
        assert_eq!(wind_generation(&wind_env(400)), 480);
        assert_eq!(wind_above_y(&wind_env(315)), 319);
        assert_eq!(wind_max_y(&wind_env(315)), 319);
        assert_eq!(wind_min_y(&wind_env(315)), 24);
    }

    #[test]
    fn wind_blocked_sky_fluid_or_blacklist_dimension_makes_nothing() {
        let mut shaded = wind_env(315);
        shaded.can_see_sky_above = false;
        assert_eq!(wind_generation(&shaded), 0, "canSeeSky(+4) is required");
        let mut wet = wind_env(315);
        wet.fluid_empty_above = false;
        assert_eq!(wind_generation(&wet), 0, "the +4 cell must hold no fluid");
        let mut blacklisted = wind_env(315);
        blacklisted.blacklisted = true;
        assert_eq!(wind_generation(&blacklisted), 0, "NO_WIND dimensions");
        let mut generator = WindGenerator::new();
        let tick = generator.tick(shaded);
        assert_eq!(tick.produced, 0);
        assert!(!tick.active());
        assert_eq!(generator.energy, 0);
    }

    #[test]
    fn a_full_wind_buffer_makes_nothing_and_is_inactive() {
        let mut generator = WindGenerator::from_saved(WIND_CAPACITY);
        let tick = generator.tick(wind_env(315));
        assert_eq!(tick.produced, 0, "no room, no production");
        assert!(!tick.active());
        assert_eq!(generator.energy, WIND_CAPACITY);
        let mut almost = WindGenerator::from_saved(WIND_CAPACITY - 10);
        let tick = almost.tick(wind_env(315));
        assert_eq!(tick.produced, 10, "production clamps to the buffer space");
        assert_eq!(almost.energy, WIND_CAPACITY);
    }

    #[test]
    fn the_wind_max_output_is_twice_the_max_generation() {
        // TileEntityGenerator.updateMaxOutputRaw doubles the supplier value;
        // the wind constructor supplies windGenerationMax (480), so 960 FE/t.
        assert_eq!(WIND_MAX_OUTPUT, 960);
        let mut generator = WindGenerator::from_saved(5_000);
        assert_eq!(
            generator.emit(generator.output_offer(i32::MAX, WIND_MAX_OUTPUT)),
            960,
            "the emit cap is the doubled max generation"
        );
        assert_eq!(generator.energy, 4_040);
    }

    #[test]
    fn emitting_splits_the_doubled_max_output_across_the_acceptor_sides() {
        // TileEntityGenerator hands CableUtils.emit maxOutput (960) ONCE for
        // all of ENERGY_SIDES, and EmitUtils.sendToAcceptors splits that total
        // fairly among the handlers: two accepting sides get 480 each, not
        // 960 each.
        assert_eq!(split_emit(960, &[i32::MAX, i32::MAX]), vec![480, 480]);
        assert_eq!(
            split_emit(960, &[i32::MAX]),
            vec![960],
            "one acceptor takes the whole output"
        );
        assert_eq!(
            split_emit(960, &[100, i32::MAX]),
            vec![100, 860],
            "a side with less room passes the excess to the other"
        );
        assert_eq!(
            split_emit(961, &[i32::MAX, i32::MAX]),
            vec![481, 480],
            "the remainder goes to the earlier side"
        );
        assert_eq!(
            split_emit(500, &[i32::MAX, i32::MAX]),
            vec![250, 250],
            "a short buffer is split too"
        );
        assert_eq!(
            split_emit(1_000, &[10, 20]),
            vec![10, 20],
            "never more than the room"
        );
        assert_eq!(split_emit(0, &[i32::MAX, i32::MAX]), vec![0, 0]);
        assert_eq!(
            split_emit(960, &[0, 0]),
            vec![0, 0],
            "no room, nothing sent"
        );
    }

    #[test]
    fn only_lava_fills_the_lava_tank() {
        assert!(is_lava(LAVA_FLUID), "the tank takes its own fluid");
        assert!(!is_lava("minecraft:water"), "and refuses any other");
        assert!(!is_lava("minecraft:empty"));
        assert!(!is_lava(""));
    }

    #[test]
    fn a_tank_entry_reads_as_lava_only_when_it_holds_lava() {
        assert_eq!(
            lava_in(LAVA_FLUID, 10_730),
            10_730,
            "the amount comes through"
        );
        assert_eq!(
            lava_in(LAVA_FLUID, LAVA_CAPACITY + 5),
            LAVA_CAPACITY,
            "an overfull entry is clamped to the tank"
        );
        assert_eq!(
            lava_in("minecraft:water", 5_000),
            0,
            "the tank is lava-only"
        );
        assert_eq!(lava_in(LAVA_FLUID, -4), 0, "a negative amount is none");
    }

    /// One advanced-solar check cell in the plains (peak 0.88), seeing or not.
    fn adv_plains_cell(can_see_sun: bool) -> AdvancedSolarCell {
        let peak = solar_peak_multiplier(0.8, 0.4, true);
        AdvancedSolarCell {
            peak,
            can_see_sun,
            generation_multiplier: advanced_cell_generation_multiplier(
                peak,
                can_see_sun,
                true,
                false,
                false,
            ),
        }
    }

    /// A clear-noon plains environment whose nine cells see the sun as given.
    fn advanced_noon(seeing: [bool; 9]) -> AdvancedSolarEnvironment {
        AdvancedSolarEnvironment {
            day_time: 6_000,
            rain_level: 0.0,
            thunder_level: 0.0,
            cells: seeing.map(adv_plains_cell),
        }
    }

    #[test]
    fn an_advanced_clear_noon_in_the_plains_makes_264_fe_a_tick() {
        // Jar: trunc(300 * brightness * average generation multiplier);
        // brightness at clear noon is 1.0 and every one of the nine cells
        // averages the plains peak 0.88, so trunc(300 * 0.88) = 264 FE/t.
        let environment = advanced_noon([true; 9]);
        assert_eq!(advanced_production(&environment), 264);
        assert!(advanced_sees_sun(&environment));
        assert_eq!(advanced_seeing_cells(&environment), 9);
        assert!(
            (advanced_peak_multiplier(&environment) - 0.88).abs() < 1e-6,
            "the average peak is the plains peak: {}",
            advanced_peak_multiplier(&environment)
        );
        let mut generator = AdvancedSolarGenerator::new();
        let tick = generator.tick(environment);
        assert_eq!(tick.produced, 264);
        assert!(tick.active(), "producing in the sun is the active state");
        assert_eq!(generator.energy, 264);
    }

    #[test]
    fn advanced_solar_needs_more_than_four_cells_seeing_the_sun() {
        // checkCanSeeSun counts the nine cells: the generator sees the sun
        // only when the count is greater than four.
        let four = advanced_noon([true, true, true, true, false, false, false, false, false]);
        assert!(!advanced_sees_sun(&four), "four of nine is not enough");
        assert_eq!(
            advanced_production(&four),
            0,
            "production is gated on seeing the sun overall"
        );
        let mut generator = AdvancedSolarGenerator::new();
        let tick = generator.tick(four);
        assert_eq!(tick.produced, 0);
        assert!(!tick.active());

        let five = advanced_noon([true, true, true, true, true, false, false, false, false]);
        assert!(advanced_sees_sun(&five), "five of nine sees the sun");
        // trunc(300 * (5 * 0.88 / 9)) = trunc(146.66...) = 146 FE/t.
        assert_eq!(advanced_production(&five), 146);
    }

    #[test]
    fn a_fully_shaded_advanced_generator_makes_nothing() {
        let shaded = advanced_noon([false; 9]);
        assert_eq!(advanced_production(&shaded), 0, "a roof blocks every cell");
        let mut generator = AdvancedSolarGenerator::new();
        let tick = generator.tick(shaded);
        assert_eq!(tick.produced, 0);
        assert!(!tick.sees_sun);
        assert!(!tick.active());
    }

    #[test]
    fn advanced_rain_cuts_each_cells_multiplier_to_a_fifth() {
        assert_eq!(
            advanced_cell_generation_multiplier(0.88, true, true, true, false),
            0.88 * 0.2,
            "precipitating biome while raining: a fifth of the peak"
        );
        assert_eq!(
            advanced_cell_generation_multiplier(0.88, true, false, true, false),
            0.88,
            "a biome that cannot precipitate keeps its peak"
        );
        assert_eq!(
            advanced_cell_generation_multiplier(0.88, false, true, false, false),
            0.0,
            "a cell that cannot see the sun generates nothing"
        );
        let peak = solar_peak_multiplier(0.8, 0.4, true);
        let cell = AdvancedSolarCell {
            peak,
            can_see_sun: true,
            generation_multiplier: advanced_cell_generation_multiplier(
                peak, true, true, true, false,
            ),
        };
        let rainy = AdvancedSolarEnvironment {
            day_time: 6_000,
            rain_level: 1.0,
            thunder_level: 0.0,
            cells: [cell; 9],
        };
        // Brightness at full rain 0.75; trunc(300 * 0.75 * 0.176) = 39 FE/t.
        assert_eq!(advanced_production(&rainy), 39);
    }

    #[test]
    fn a_hot_dry_biome_peaks_lower_for_advanced_solar() {
        let peak = solar_peak_multiplier(2.0, 0.0, false);
        let cell = AdvancedSolarCell {
            peak,
            can_see_sun: true,
            generation_multiplier: advanced_cell_generation_multiplier(
                peak, true, false, false, false,
            ),
        };
        let desert = AdvancedSolarEnvironment {
            day_time: 6_000,
            rain_level: 0.0,
            thunder_level: 0.0,
            cells: [cell; 9],
        };
        // Peak 1 + 0.3*(0.8-2.0) = 0.64 per cell; averaging nine copies
        // in f32 lands a hair under 0.64, so the jar's sequential sum
        // truncates to 191 FE/t, not 192 (checked by f32 emulation).
        assert_eq!(advanced_production(&desert), 191);
    }

    #[test]
    fn a_full_advanced_buffer_makes_nothing_and_is_inactive() {
        let mut generator = AdvancedSolarGenerator::from_saved(ADVANCED_SOLAR_CAPACITY);
        let tick = generator.tick(advanced_noon([true; 9]));
        assert_eq!(tick.produced, 0, "no room, no production");
        assert!(!tick.active());
        assert_eq!(generator.energy, ADVANCED_SOLAR_CAPACITY);
        let mut almost = AdvancedSolarGenerator::from_saved(ADVANCED_SOLAR_CAPACITY - 10);
        let tick = almost.tick(advanced_noon([true; 9]));
        assert_eq!(tick.produced, 10, "production clamps to the buffer space");
        assert_eq!(almost.energy, ADVANCED_SOLAR_CAPACITY);
    }

    #[test]
    fn the_advanced_max_output_is_twice_the_average_peak_production() {
        // updateMaxOutputRaw(clampToLong(300 * average peak)) doubles it:
        // trunc(300 * 0.88) = 264, doubled is 528 FE/t in the plains.
        assert_eq!(advanced_max_output(&advanced_noon([true; 9])), 528);
        let mut generator = AdvancedSolarGenerator::from_saved(1_000);
        assert_eq!(
            generator.emit(generator.output_offer(i32::MAX, 528)),
            528,
            "the emit cap is the doubled average peak"
        );
        assert_eq!(generator.energy, 472);
    }

    #[test]
    fn the_advanced_doubled_max_output_is_one_total_split_across_the_sides() {
        // EmitUtils.sendToAcceptors: the doubled average peak the advanced
        // generator hands CableUtils.emit is split across the {FRONT, BOTTOM}
        // handlers, not offered to each. A side with no room leaves its share
        // to the other, and the buffer caps the total.
        let generator = AdvancedSolarGenerator::from_saved(120_000);
        assert_eq!(
            generator.emit_shares(528, &[i32::MAX, i32::MAX]),
            vec![264, 264],
            "two accepting sides take half the 528 FE/t total each"
        );
        assert_eq!(
            generator.emit_shares(528, &[i32::MAX]),
            vec![528],
            "one acceptor takes the whole total"
        );
        assert_eq!(
            generator.emit_shares(528, &[100, i32::MAX]),
            vec![100, 428],
            "a side that cannot take its share leaves the excess to the other"
        );
        assert_eq!(
            generator.emit_shares(528, &[0, 0]),
            vec![0, 0],
            "no room, nothing to move"
        );
        let low = AdvancedSolarGenerator::from_saved(300);
        assert_eq!(
            low.emit_shares(528, &[i32::MAX, i32::MAX]),
            vec![150, 150],
            "the buffer caps the total, not each side"
        );
        let mut draining = AdvancedSolarGenerator::from_saved(1_000);
        for share in draining.emit_shares(528, &[i32::MAX, i32::MAX]) {
            draining.emit(share);
        }
        assert_eq!(
            draining.energy, 472,
            "taking both shares moves 528 once, not twice"
        );
    }

    /// Upstream's `BlockShapes.ADVANCED_SOLAR_GENERATOR` boxes in pixels
    /// after its `.move(0, 1, 0)`, transcribed by hand from the tag's source
    /// (`src/generators/java/.../content/blocktype/BlockShapes.java`), in its
    /// own order. The independent oracle for the constant under test.
    const UPSTREAM_ADVANCED_PIXELS: [[f64; 6]; 17] = [
        [6.0, -3.0, 6.0, 10.0, 26.0, 10.0],    // pole
        [4.0, 23.0, 2.0, 6.0, 25.0, 14.0],     // tube1
        [10.0, 23.0, 2.0, 12.0, 25.0, 14.0],   // tube2
        [4.0, 26.0, 5.0, 12.0, 32.0, 11.0],    // barrel
        [5.0, 25.0, 4.0, 6.0, 33.0, 12.0],     // ring1
        [10.0, 25.0, 4.0, 11.0, 33.0, 12.0],   // ring2
        [5.0, -10.0, 1.0, 11.0, -4.0, 4.0],    // connector
        [0.0, -15.0, 0.0, 16.0, -13.0, 16.0],  // base
        [3.0, -13.0, 3.0, 13.0, -11.0, 13.0],  // base2
        [4.0, -11.0, 4.0, 12.0, -3.0, 12.0],   // base3
        [4.0, -11.0, 0.0, 12.0, -3.0, 1.0],    // port
        [14.0, 31.0, -16.0, 32.0, 32.0, 32.0], // solar_panel_east
        [15.0, 30.0, -15.0, 31.0, 31.0, 31.0], // solar_panel_east_base
        [12.0, 28.0, 7.0, 28.0, 30.0, 9.0],    // solar_panel_east_arm
        [-16.0, 31.0, -16.0, 2.0, 32.0, 32.0], // solar_panel_west
        [-15.0, 30.0, -15.0, 1.0, 31.0, 31.0], // solar_panel_west_base
        [-12.0, 28.0, 7.0, 4.0, 30.0, 9.0],    // solar_panel_west_arm
    ];

    #[test]
    fn the_advanced_shape_is_upstreams_seventeen_boxes() {
        assert_eq!(ADVANCED_SOLAR_BOXES, 17);
        let scaled: Vec<[f64; 6]> = ADVANCED_SOLAR_SHAPE
            .iter()
            .map(|b| b.map(|v| v * 16.0))
            .collect();
        assert_eq!(
            scaled,
            UPSTREAM_ADVANCED_PIXELS.to_vec(),
            "the shape is upstream's box list, in its order, in block units"
        );
    }

    #[test]
    fn a_facing_turns_the_advanced_shape_as_the_model_does() {
        // The port box is asymmetric between x and z, so a wrong turn shows.
        let port = ADVANCED_SOLAR_SHAPE[10];
        assert_eq!(
            advanced_solar_shape(HorizontalFacing::North)[10],
            port,
            "north is the model's own orientation (blockstate y=0)"
        );
        let pixels = |facing| advanced_solar_shape(facing)[10].map(|v| v * 16.0);
        assert_eq!(
            pixels(HorizontalFacing::East),
            [15.0, -11.0, 4.0, 16.0, -3.0, 12.0],
            "east is the blockstate's y=90 turn: (x,z) -> (1-z, x)"
        );
        assert_eq!(
            pixels(HorizontalFacing::South),
            [4.0, -11.0, 15.0, 12.0, -3.0, 16.0],
            "south is y=180: (x,z) -> (1-x, 1-z)"
        );
        assert_eq!(
            pixels(HorizontalFacing::West),
            [0.0, -11.0, 4.0, 1.0, -3.0, 12.0],
            "west is y=-90: (x,z) -> (z, 1-x)"
        );
        // Four quarter turns are the identity, and each turn keeps the union
        // bounds (the model's reach is symmetric even though its boxes are not).
        let mut turned = port;
        for _ in 0..4 {
            turned = turn_box(turned, 1);
        }
        assert_eq!(turned, port, "four quarter turns come back");
        for facing in [
            HorizontalFacing::North,
            HorizontalFacing::East,
            HorizontalFacing::South,
            HorizontalFacing::West,
        ] {
            let boxes = advanced_solar_shape(facing);
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for b in boxes {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(b[axis]);
                    hi[axis] = hi[axis].max(b[axis + 3]);
                }
            }
            assert_eq!(
                [lo[0], hi[0], lo[2], hi[2]],
                [-1.0, 2.0, -1.0, 2.0],
                "the turned shape reaches three blocks in x and z"
            );
        }
    }

    #[test]
    fn the_advanced_shape_is_tall_and_not_the_full_cube() {
        // The model spans three blocks: the panels reach -1 and 2 in x/z, the
        // rings 33/16 above and the base -15/16 below.
        let boxes = advanced_solar_shape(HorizontalFacing::North);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for b in boxes {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(b[axis]);
                hi[axis] = hi[axis].max(b[axis + 3]);
            }
        }
        assert_eq!(lo, [-1.0, -15.0 / 16.0, -1.0]);
        assert_eq!(hi, [2.0, 33.0 / 16.0, 2.0]);
        assert!(hi[1] > 2.0, "the shape stands more than two blocks tall");
        assert!(lo[1] < 0.0, "and reaches below its own cell");
        assert!(
            !boxes.contains(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            "not the template's full cube"
        );
        // The cell directly above the block is collided: the pole and the
        // barrel stand in it.
        let contains = |point: [f64; 3]| {
            boxes
                .iter()
                .any(|b| (0..3).all(|axis| point[axis] >= b[axis] && point[axis] <= b[axis + 3]))
        };
        assert!(contains([0.5, 1.5, 0.5]), "the cell above is blocked");
        assert!(!contains([0.5, 2.05, 0.5]), "but not above the barrel top");
    }

    #[test]
    fn a_vertical_facing_keeps_the_advanced_shape_upright() {
        // The barrel template allows up/down, which upstream's horizontal
        // block does not have: those keep the model's own orientation.
        assert_eq!(HorizontalFacing::of("north"), HorizontalFacing::North);
        assert_eq!(HorizontalFacing::of("east"), HorizontalFacing::East);
        assert_eq!(HorizontalFacing::of("up"), HorizontalFacing::North);
        assert_eq!(HorizontalFacing::of("down"), HorizontalFacing::North);
        assert_eq!(
            advanced_solar_shape(HorizontalFacing::of("up")),
            ADVANCED_SOLAR_SHAPE
        );
    }

    /// Upstream's `BlockShapes.HEAT_GENERATOR` boxes in pixels, transcribed
    /// by hand from the tag's source
    /// (`src/generators/java/.../content/blocktype/BlockShapes.java`), in its
    /// own order: drum, base, ring1, ring2, back, bar1, bar2, port, fin7,
    /// fin8 and fin1..fin6. The independent oracle for the constant under
    /// test.
    const UPSTREAM_HEAT_PIXELS: [[f64; 6]; 16] = [
        [0.0, 7.0, 6.0, 16.0, 16.0, 15.0],  // drum
        [0.0, 0.0, 0.0, 16.0, 6.0, 16.0],   // base
        [3.0, 6.0, 5.0, 5.0, 15.0, 16.0],   // ring1
        [11.0, 6.0, 5.0, 13.0, 15.0, 16.0], // ring2
        [0.0, 6.0, 2.0, 16.0, 16.0, 5.0],   // back
        [3.0, 6.0, 1.0, 5.0, 15.0, 2.0],    // bar1
        [11.0, 6.0, 1.0, 13.0, 15.0, 2.0],  // bar2
        [4.0, 6.0, 0.0, 12.0, 12.0, 2.0],   // port
        [0.0, 13.0, 0.0, 16.0, 14.0, 2.0],  // fin7
        [0.0, 15.0, 0.0, 16.0, 16.0, 2.0],  // fin8
        [0.0, 11.0, 0.0, 4.0, 12.0, 2.0],   // fin1
        [0.0, 9.0, 0.0, 4.0, 10.0, 2.0],    // fin2
        [0.0, 7.0, 0.0, 4.0, 8.0, 2.0],     // fin3
        [12.0, 11.0, 0.0, 16.0, 12.0, 2.0], // fin4
        [12.0, 9.0, 0.0, 16.0, 10.0, 2.0],  // fin5
        [12.0, 7.0, 0.0, 16.0, 8.0, 2.0],   // fin6
    ];

    #[test]
    fn the_heat_shape_is_upstreams_sixteen_boxes() {
        assert_eq!(HEAT_GENERATOR_BOXES, 16);
        let scaled: Vec<[f64; 6]> = HEAT_GENERATOR_SHAPE
            .iter()
            .map(|b| b.map(|v| v * 16.0))
            .collect();
        assert_eq!(
            scaled,
            UPSTREAM_HEAT_PIXELS.to_vec(),
            "the shape is upstream's box list, in its order, in block units"
        );
    }

    #[test]
    fn a_facing_turns_the_heat_shape_as_the_model_does() {
        // The port box is asymmetric between x and z, so a wrong turn shows.
        let port = HEAT_GENERATOR_SHAPE[7];
        assert_eq!(
            heat_generator_shape(HorizontalFacing::North)[7],
            port,
            "north is the model's own orientation (blockstate y=0)"
        );
        let pixels = |facing| heat_generator_shape(facing)[7].map(|v| v * 16.0);
        assert_eq!(
            pixels(HorizontalFacing::East),
            [14.0, 6.0, 4.0, 16.0, 12.0, 12.0],
            "east is the blockstate's y=90 turn: (x,z) -> (1-z, x)"
        );
        assert_eq!(
            pixels(HorizontalFacing::South),
            [4.0, 6.0, 14.0, 12.0, 12.0, 16.0],
            "south is y=180: (x,z) -> (1-x, 1-z)"
        );
        assert_eq!(
            pixels(HorizontalFacing::West),
            [0.0, 6.0, 4.0, 2.0, 12.0, 12.0],
            "west is y=-90: (x,z) -> (z, 1-x)"
        );
    }

    #[test]
    fn the_heat_shape_covers_the_cell_with_holes_the_cube_does_not() {
        // The union fills the cell's bounds exactly (so a bounds check alone
        // cannot tell it from the cube) but not its volume: the drum, the back
        // ring and the fins leave gaps a full cube does not have.
        let boxes = heat_generator_shape(HorizontalFacing::North);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for b in boxes {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(b[axis]);
                hi[axis] = hi[axis].max(b[axis + 3]);
            }
        }
        assert_eq!(lo, [0.0, 0.0, 0.0]);
        assert_eq!(hi, [1.0, 1.0, 1.0], "the union spans the block's own cell");
        assert!(
            !boxes.contains(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            "not the template's full cube"
        );
        let contains = |point: [f64; 3]| {
            boxes
                .iter()
                .any(|b| (0..3).all(|axis| point[axis] >= b[axis] && point[axis] <= b[axis + 3]))
        };
        assert!(contains([0.5, 0.5, 0.5]), "the drum is solid");
        assert!(contains([0.5, 0.25, 0.5]), "the base is solid");
        assert!(contains([0.5, 0.40625, 0.1875]), "the back is solid");
        assert!(
            !contains([0.5, 0.40625, 0.34375]),
            "the gap between the base-drum and back is open (the cube would be solid)"
        );
        assert!(!contains([0.5, 1.1, 0.5]), "nothing stands above the cell");
    }

    #[test]
    fn a_vertical_facing_keeps_the_heat_shape_upright() {
        assert_eq!(
            heat_generator_shape(HorizontalFacing::North),
            HEAT_GENERATOR_SHAPE
        );
        assert_eq!(
            heat_generator_shape(HorizontalFacing::of("up")),
            HEAT_GENERATOR_SHAPE
        );
        assert_eq!(
            heat_generator_shape(HorizontalFacing::of("down")),
            HEAT_GENERATOR_SHAPE
        );
    }

    /// Upstream's `BlockShapes.SOLAR_GENERATOR` boxes in pixels,
    /// transcribed by hand from the tag's source
    /// (`src/generators/java/.../content/blocktype/BlockShapes.java`), in its
    /// own order: the panel, its port, connector, rod1, rod2, both rod3s,
    /// rod4, the pipe base and the bottom plate. The independent oracle for
    /// the constant under test.
    const UPSTREAM_SOLAR_PIXELS: [[f64; 6]; 10] = [
        [0.0, 6.0, 0.0, 16.0, 8.0, 16.0],   // solarPanel
        [4.0, 0.0, 4.0, 12.0, 1.0, 12.0],   // solarPanelPort
        [6.0, 4.0, 6.0, 10.0, 6.0, 10.0],   // solarPanelConnector
        [7.0, 2.0, 7.0, 9.0, 4.0, 9.0],     // solarPanelRod1
        [5.0, 1.0, 5.0, 6.0, 5.0, 6.0],     // solarPanelRod2
        [10.0, 1.0, 5.0, 11.0, 5.0, 6.0],   // solarPanelRod3 (east)
        [5.0, 1.0, 10.0, 6.0, 5.0, 11.0],   // solarPanelRod3 (west)
        [10.0, 1.0, 10.0, 11.0, 5.0, 11.0], // solarPanelRod4
        [6.0, 1.0, 6.0, 10.0, 2.0, 10.0],   // solarPanelPipeBase
        [1.0, 5.0, 1.0, 15.0, 6.0, 15.0],   // solarPanelBottom
    ];

    #[test]
    fn the_solar_shape_is_upstreams_ten_boxes() {
        assert_eq!(SOLAR_GENERATOR_BOXES, 10);
        let scaled: Vec<[f64; 6]> = SOLAR_GENERATOR_SHAPE
            .iter()
            .map(|b| b.map(|v| v * 16.0))
            .collect();
        assert_eq!(
            scaled,
            UPSTREAM_SOLAR_PIXELS.to_vec(),
            "the shape is upstream's box list, in its order, in block units"
        );
    }

    #[test]
    fn a_facing_turns_the_solar_shape_as_the_model_does() {
        // The east rod is asymmetric between x and z, so a wrong turn shows.
        let rod = SOLAR_GENERATOR_SHAPE[5];
        assert_eq!(
            solar_generator_shape(HorizontalFacing::North)[5],
            rod,
            "north is the model's own orientation (blockstate y=0)"
        );
        let pixels = |facing| solar_generator_shape(facing)[5].map(|v| v * 16.0);
        assert_eq!(
            pixels(HorizontalFacing::East),
            [10.0, 1.0, 10.0, 11.0, 5.0, 11.0],
            "east is the blockstate's y=90 turn: (x,z) -> (1-z, x)"
        );
        assert_eq!(
            pixels(HorizontalFacing::South),
            [5.0, 1.0, 10.0, 6.0, 5.0, 11.0],
            "south is y=180: (x,z) -> (1-x, 1-z)"
        );
        assert_eq!(
            pixels(HorizontalFacing::West),
            [5.0, 1.0, 5.0, 6.0, 5.0, 6.0],
            "west is y=-90: (x,z) -> (z, 1-x)"
        );
    }

    #[test]
    fn the_solar_shape_stops_halfway_up_the_cell() {
        // The panel is the only box at the top: its y is 6..8 pixels, so the
        // union's ceiling is half a block, where the cube reaches 16.
        let boxes = solar_generator_shape(HorizontalFacing::North);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for b in boxes {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(b[axis]);
                hi[axis] = hi[axis].max(b[axis + 3]);
            }
        }
        assert_eq!(lo, [0.0, 0.0, 0.0]);
        assert_eq!(hi, [1.0, 0.5, 1.0], "the panel's top is y = 8 pixels");
        assert!(
            !boxes.contains(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            "not the template's full cube"
        );
        let contains = |point: [f64; 3]| {
            boxes
                .iter()
                .any(|b| (0..3).all(|axis| point[axis] >= b[axis] && point[axis] <= b[axis + 3]))
        };
        assert!(contains([0.5, 0.45, 0.5]), "the panel is solid");
        assert!(contains([0.5, 0.03, 0.5]), "the port is solid");
        assert!(contains([0.5, 0.34, 0.1]), "the bottom plate is solid");
        assert!(
            !contains([0.5, 0.75, 0.5]),
            "the cell above the panel is open (the cube would be solid there)"
        );
        assert!(
            !contains([0.5, 0.2, 0.2]),
            "the space under the panel between the port and the rods is open"
        );
    }

    #[test]
    fn a_vertical_facing_keeps_the_solar_shape_upright() {
        assert_eq!(
            solar_generator_shape(HorizontalFacing::North),
            SOLAR_GENERATOR_SHAPE
        );
        assert_eq!(
            solar_generator_shape(HorizontalFacing::of("up")),
            SOLAR_GENERATOR_SHAPE
        );
        assert_eq!(
            solar_generator_shape(HorizontalFacing::of("down")),
            SOLAR_GENERATOR_SHAPE
        );
    }

    /// Upstream's `BlockShapes.WIND_GENERATOR` boxes in pixels, transcribed by
    /// hand from the tag's source in its own order: the blade housing, the
    /// small base, its bracket, the hub, the cap, the bottom platform, the
    /// five tail vanes, the collar and the eight tower segments.
    const UPSTREAM_WIND_PIXELS: [[f64; 6]; 21] = [
        [4.5, 68.5, 4.0, 11.5, 75.5, 13.0],
        [5.0, 5.0, 1.0, 11.0, 11.0, 11.0],
        [6.0, 3.0, 2.5, 10.0, 5.0, 4.5],
        [4.0, 4.0, 0.0, 12.0, 12.0, 1.0],
        [2.0, 1.0, 2.0, 14.0, 3.0, 14.0],
        [0.0, 0.0, 0.0, 16.0, 2.0, 16.0],
        [5.5, 68.5, 13.0, 10.5, 74.82, 14.3],
        [5.5, 68.75, 14.3, 10.5, 74.1, 14.9],
        [6.5, 68.8, 14.9, 9.5, 73.8, 15.3],
        [6.5, 69.0, 15.3, 9.5, 72.0, 15.6],
        [6.5, 69.0, 15.6, 9.5, 70.3, 16.0],
        [5.25, 67.0, 5.25, 10.75, 70.0, 10.75],
        [5.0, 59.0, 5.0, 11.0, 67.0, 11.0],
        [4.75, 51.0, 4.75, 11.25, 59.0, 11.25],
        [4.5, 43.0, 4.5, 11.5, 51.0, 11.5],
        [4.25, 35.0, 4.25, 11.75, 43.0, 11.75],
        [4.0, 27.0, 4.0, 12.0, 35.0, 12.0],
        [3.75, 19.0, 3.75, 12.25, 27.0, 12.25],
        [3.5, 11.0, 3.5, 12.5, 19.0, 12.5],
        [3.25, 15.0, 3.25, 12.75, 19.0, 12.75],
        [3.0, 3.0, 3.0, 13.0, 15.0, 13.0],
    ];

    #[test]
    fn the_wind_shape_is_upstreams_twenty_one_boxes() {
        assert_eq!(WIND_GENERATOR_BOXES, 21);
        let scaled: Vec<[f64; 6]> = WIND_GENERATOR_SHAPE
            .iter()
            .map(|b| b.map(|v| v * 16.0))
            .collect();
        assert_eq!(
            scaled,
            UPSTREAM_WIND_PIXELS.to_vec(),
            "the shape is upstream's box list, in its order, in block units"
        );
    }

    #[test]
    fn a_facing_turns_the_wind_shape_as_the_model_does() {
        let pixels = |facing| wind_generator_shape(facing)[6].map(|v| v * 16.0);
        let near = |got: [f64; 6], want: [f64; 6]| {
            for (g, w) in got.iter().zip(want) {
                assert!((g - w).abs() < 1e-9, "got {got:?}, want {want:?}");
            }
        };
        near(
            pixels(HorizontalFacing::North),
            [5.5, 68.5, 13.0, 10.5, 74.82, 14.3],
        );
        near(
            pixels(HorizontalFacing::East),
            [1.7, 68.5, 5.5, 3.0, 74.82, 10.5],
        );
        near(
            pixels(HorizontalFacing::South),
            [5.5, 68.5, 1.7, 10.5, 74.82, 3.0],
        );
        near(
            pixels(HorizontalFacing::West),
            [13.0, 68.5, 5.5, 14.3, 74.82, 10.5],
        );
    }

    #[test]
    fn the_wind_shape_reaches_far_above_the_cell() {
        let boxes = wind_generator_shape(HorizontalFacing::North);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for b in boxes {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(b[axis]);
                hi[axis] = hi[axis].max(b[axis + 3]);
            }
        }
        assert_eq!(lo, [0.0, 0.0, 0.0]);
        assert_eq!(
            hi,
            [1.0, 75.5 / 16.0, 1.0],
            "the blade top is y=75.5 pixels"
        );
        assert!(
            !boxes.contains(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            "not the template's full cube"
        );
        let contains = |point: [f64; 3]| {
            boxes
                .iter()
                .any(|b| (0..3).all(|axis| point[axis] >= b[axis] && point[axis] <= b[axis + 3]))
        };
        assert!(contains([0.5, 0.05, 0.5]), "the bottom platform is solid");
        assert!(contains([0.5, 2.5, 0.5]), "the tower is solid");
        assert!(contains([0.5, 4.5, 0.85]), "the tail vane is solid");
        assert!(
            !contains([0.1, 2.5, 0.1]),
            "the open corner around the tower is empty (a cube would be solid there)"
        );
        assert!(!contains([0.5, 4.9, 0.5]), "above the blades is open");
    }

    #[test]
    fn a_vertical_facing_keeps_the_wind_shape_upright() {
        assert_eq!(
            wind_generator_shape(HorizontalFacing::North),
            WIND_GENERATOR_SHAPE
        );
        assert_eq!(
            wind_generator_shape(HorizontalFacing::of("up")),
            WIND_GENERATOR_SHAPE
        );
        assert_eq!(
            wind_generator_shape(HorizontalFacing::of("down")),
            WIND_GENERATOR_SHAPE
        );
    }

    /// Upstream's `BlockShapes.BIO_GENERATOR` six boxes after
    /// `VoxelShapeUtils.rotate(..., Rotation.CLOCKWISE_180)`, in pixels. The
    /// independent oracle for the constant under test.
    const UPSTREAM_BIO_PIXELS: [[f64; 6]; 6] = [
        [0.0, 0.0, 0.0, 16.0, 7.0, 16.0],
        [3.0, 14.01, 0.99, 13.0, 15.01, 1.99],
        [13.0, 7.0, 0.0, 16.0, 16.0, 8.0],
        [0.0, 7.0, 0.0, 3.0, 16.0, 8.0],
        [0.0, 7.0, 8.0, 16.0, 16.0, 16.0],
        [2.0, 7.0, 1.0, 14.0, 15.0, 8.0],
    ];

    #[test]
    fn the_bio_shape_is_upstreams_six_boxes_turned_180() {
        assert_eq!(BIO_GENERATOR_BOXES, 6);
        let scaled: Vec<[f64; 6]> = BIO_GENERATOR_SHAPE
            .iter()
            .map(|b| b.map(|v| v * 16.0))
            .collect();
        assert_eq!(
            scaled,
            UPSTREAM_BIO_PIXELS.to_vec(),
            "the shape is upstream's combine rotated CLOCKWISE_180, in block units"
        );
    }

    #[test]
    fn a_facing_turns_the_bio_shape_as_the_model_does() {
        let pixels = |facing| bio_generator_shape(facing)[1].map(|v| v * 16.0);
        assert_eq!(
            pixels(HorizontalFacing::North),
            [3.0, 14.01, 0.99, 13.0, 15.01, 1.99]
        );
        assert_eq!(
            pixels(HorizontalFacing::East),
            [14.01, 14.01, 3.0, 15.01, 15.01, 13.0],
            "east is y=90: (x,z) -> (1-z, x)"
        );
        assert_eq!(
            pixels(HorizontalFacing::South),
            [3.0, 14.01, 14.01, 13.0, 15.01, 15.01],
            "south is y=180: (x,z) -> (1-x, 1-z)"
        );
    }

    #[test]
    fn the_bio_shape_has_the_cells_holes_the_cube_does_not() {
        let boxes = bio_generator_shape(HorizontalFacing::North);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for b in boxes {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(b[axis]);
                hi[axis] = hi[axis].max(b[axis + 3]);
            }
        }
        assert_eq!(lo, [0.0, 0.0, 0.0]);
        assert_eq!(hi, [1.0, 1.0, 1.0]);
        assert!(
            !boxes.contains(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            "not the template's full cube"
        );
        let contains = |point: [f64; 3]| {
            boxes
                .iter()
                .any(|b| (0..3).all(|axis| point[axis] >= b[axis] && point[axis] <= b[axis + 3]))
        };
        assert!(contains([0.5, 0.2, 0.5]), "the base is solid");
        assert!(contains([0.5, 0.7, 0.75]), "the back wall is solid");
        assert!(contains([0.9, 0.7, 0.25]), "the right side is solid");
        assert!(
            !contains([0.5, 0.96, 0.1]),
            "above the glass front is open (a cube would be solid there)"
        );
        assert!(
            !contains([0.5, 0.96, 0.4]),
            "the gap above the glass front is open (a cube would be solid there)"
        );
    }

    #[test]
    fn a_vertical_facing_keeps_the_bio_shape_upright() {
        assert_eq!(
            bio_generator_shape(HorizontalFacing::North),
            BIO_GENERATOR_SHAPE
        );
        assert_eq!(
            bio_generator_shape(HorizontalFacing::of("up")),
            BIO_GENERATOR_SHAPE
        );
        assert_eq!(
            bio_generator_shape(HorizontalFacing::of("down")),
            BIO_GENERATOR_SHAPE
        );
    }

    /// Upstream's `BlockShapes.GAS_BURNING_GENERATOR` boxes in pixels, in its
    /// own order: the twelve port/bottom connectors, the chamber, the four
    /// tanks, the base and platform, and the four side ports.
    const UPSTREAM_GAS_PIXELS: [[f64; 6]; 23] = [
        [4.0, 12.0, 13.0, 12.0, 13.0, 14.0],
        [4.0, 11.3536, 12.6464, 12.0, 12.8536, 13.6464],
        [0.5, 12.0, 4.0, 2.0, 13.0, 12.0],
        [2.0, 12.0, 4.0, 3.0, 13.0, 12.0],
        [1.0, 5.0, 4.0, 2.0, 5.0, 12.0],
        [4.0, 5.0, 14.0, 12.0, 5.0, 15.0],
        [14.0, 5.0, 4.0, 15.0, 5.0, 12.0],
        [4.0, 5.0, 1.0, 12.0, 5.0, 2.0],
        [4.0, 12.0, 2.0, 12.0, 13.0, 3.0],
        [4.0, 10.6464, 2.0607, 12.0, 12.1464, 3.0607],
        [12.8431, 17.0858, 4.0, 14.3431, 18.0858, 12.0],
        [13.0, 12.0, 4.0, 14.0, 13.0, 12.0],
        [3.0, 6.0, 3.0, 13.0, 16.0, 13.0],
        [12.0, 5.0, 1.0, 15.0, 14.0, 4.0],
        [1.0, 5.0, 1.0, 4.0, 14.0, 4.0],
        [1.0, 5.0, 12.0, 4.0, 14.0, 15.0],
        [12.0, 5.0, 12.0, 15.0, 14.0, 15.0],
        [0.0, 0.0, 0.0, 16.0, 4.0, 16.0],
        [2.0, 4.0, 2.0, 14.0, 5.0, 14.0],
        [4.0, 4.0, 0.0, 12.0, 12.0, 1.0],
        [15.0, 4.0, 4.0, 16.0, 12.0, 12.0],
        [4.0, 4.0, 15.0, 12.0, 12.0, 16.0],
        [0.0, 4.0, 4.0, 1.0, 12.0, 12.0],
    ];

    #[test]
    fn the_gas_shape_is_upstreams_twenty_three_boxes() {
        assert_eq!(GAS_BURNING_GENERATOR_BOXES, 23);
        let scaled: Vec<[f64; 6]> = GAS_BURNING_GENERATOR_SHAPE
            .iter()
            .map(|b| b.map(|v| v * 16.0))
            .collect();
        assert_eq!(
            scaled,
            UPSTREAM_GAS_PIXELS.to_vec(),
            "the shape is upstream's box list, in its order, in block units"
        );
    }

    #[test]
    fn a_facing_turns_the_gas_shape_as_the_model_does() {
        let pixels = |facing| gas_burning_generator_shape(facing)[10].map(|v| v * 16.0);
        let near = |got: [f64; 6], want: [f64; 6]| {
            for (g, w) in got.iter().zip(want) {
                assert!((g - w).abs() < 1e-9, "got {got:?}, want {want:?}");
            }
        };
        near(
            pixels(HorizontalFacing::North),
            [12.8431, 17.0858, 4.0, 14.3431, 18.0858, 12.0],
        );
        near(
            pixels(HorizontalFacing::East),
            [4.0, 17.0858, 12.8431, 12.0, 18.0858, 14.3431],
        );
        near(
            pixels(HorizontalFacing::South),
            [1.6569, 17.0858, 4.0, 3.1569, 18.0858, 12.0],
        );
    }

    #[test]
    fn the_gas_shape_reaches_above_the_cell_and_has_holes() {
        let boxes = gas_burning_generator_shape(HorizontalFacing::North);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for b in boxes {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(b[axis]);
                hi[axis] = hi[axis].max(b[axis + 3]);
            }
        }
        assert_eq!(lo, [0.0, 0.0, 0.0]);
        assert_eq!(hi, [1.0, 18.0858 / 16.0, 1.0]);
        assert!(
            !boxes.contains(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            "not the template's full cube"
        );
        let contains = |point: [f64; 3]| {
            boxes
                .iter()
                .any(|b| (0..3).all(|axis| point[axis] >= b[axis] && point[axis] <= b[axis + 3]))
        };
        assert!(contains([0.5, 0.1, 0.5]), "the base is solid");
        assert!(contains([0.5, 0.7, 0.5]), "the chamber is solid");
        assert!(contains([0.85, 1.1, 0.5]), "the angled connector is solid");
        assert!(
            !contains([0.5, 1.1, 0.5]),
            "above the chamber is open (a cube would be solid there)"
        );
        assert!(!contains([0.5, 0.78, 0.03]), "above the port bar is open");
    }

    #[test]
    fn a_vertical_facing_keeps_the_gas_shape_upright() {
        assert_eq!(
            gas_burning_generator_shape(HorizontalFacing::North),
            GAS_BURNING_GENERATOR_SHAPE
        );
        assert_eq!(
            gas_burning_generator_shape(HorizontalFacing::of("up")),
            GAS_BURNING_GENERATOR_SHAPE
        );
        assert_eq!(
            gas_burning_generator_shape(HorizontalFacing::of("down")),
            GAS_BURNING_GENERATOR_SHAPE
        );
    }

    #[test]
    fn a_bio_fuel_item_is_200_mb_and_a_block_is_1800() {
        // FluidFuelInventorySlot.forFuel: 200 for c:fuels/bio,
        // 200 x 9 for c:fuels/block/bio, 0 otherwise (the first branch wins).
        assert_eq!(BIO_FUEL_PER_ITEM, 200);
        assert_eq!(BIO_FUEL_PER_BLOCK, 1_800, "200 x 9");
        assert_eq!(fuel_value(true, false), BIO_FUEL_PER_ITEM);
        assert_eq!(fuel_value(false, true), BIO_FUEL_PER_BLOCK);
        assert_eq!(fuel_value(true, true), BIO_FUEL_PER_ITEM);
        assert_eq!(fuel_value(false, false), 0);
    }

    #[test]
    fn the_fuel_slot_takes_only_a_whole_fuel_amount_that_fits() {
        let mut generator = BioGenerator::new();
        assert!(generator.accept_fuel(BIO_FUEL_PER_ITEM));
        assert_eq!(generator.biofuel, 200);
        assert!(
            !generator.accept_fuel(BIO_TANK_CAPACITY),
            "no room for the whole amount: fillOrBurn refuses it"
        );
        assert_eq!(generator.biofuel, 200, "a refused amount adds nothing");
        assert!(
            generator.accept_fuel(BIO_TANK_CAPACITY - 200),
            "the exact remaining room fits"
        );
        assert_eq!(generator.biofuel, BIO_TANK_CAPACITY);
    }

    #[test]
    fn burning_one_mb_makes_the_jars_350_fe() {
        // GeneratorsConfig.bioGeneration default 350L.
        assert_eq!(BIO_GENERATION, 350);
        let mut generator = BioGenerator::from_saved(0, 10);
        let tick = generator.tick();
        assert!(tick.burned);
        assert_eq!(tick.produced, BIO_GENERATION);
        assert!(tick.active(), "a burning generator is the active block");
        assert_eq!(generator.biofuel, 9, "one mB burned");
        assert_eq!(generator.energy, 350);
    }

    #[test]
    fn no_fuel_no_production() {
        let mut generator = BioGenerator::new();
        let tick = generator.tick();
        assert!(!tick.burned);
        assert_eq!(tick.produced, 0);
        assert!(!tick.active());
        assert_eq!(generator.biofuel, 0);
        assert_eq!(generator.energy, 0);
    }

    #[test]
    fn a_buffer_without_room_for_all_350_burns_nothing() {
        // getEnergyContainer().insert(350, SIMULATE) == 0 needs room for the
        // whole amount, not merely some: 349 free holds no burn.
        let mut almost = BioGenerator::from_saved(BIO_CAPACITY - 349, 10);
        let tick = almost.tick();
        assert!(!tick.burned);
        assert_eq!(tick.produced, 0);
        assert_eq!(almost.biofuel, 10, "the fuel is kept");
        let mut exact = BioGenerator::from_saved(BIO_CAPACITY - 350, 10);
        let tick = exact.tick();
        assert!(tick.burned, "exactly 350 free holds one burn");
        assert_eq!(exact.energy, BIO_CAPACITY);
        let mut full = BioGenerator::from_saved(BIO_CAPACITY, 10);
        let tick = full.tick();
        assert!(!tick.burned);
        assert!(!tick.active(), "a full buffer is inactive");
        assert_eq!(full.energy, BIO_CAPACITY);
    }

    #[test]
    fn a_bio_generator_reads_back_from_saved_clamped() {
        let generator = BioGenerator::from_saved(BIO_CAPACITY + 1, BIO_TANK_CAPACITY + 1);
        assert_eq!(generator.energy, BIO_CAPACITY);
        assert_eq!(generator.biofuel, BIO_TANK_CAPACITY);
        let negative = BioGenerator::from_saved(-5, -5);
        assert_eq!(negative.energy, 0);
        assert_eq!(negative.biofuel, 0);
    }

    #[test]
    fn emitting_moves_only_what_the_acceptor_took() {
        let mut generator = BioGenerator::from_saved(1_000, 0);
        assert_eq!(BIO_MAX_OUTPUT, 700, "2 x bioGeneration");
        assert_eq!(
            generator.output_offer(i32::MAX, BIO_MAX_OUTPUT),
            700,
            "the output rate caps the offer"
        );
        assert_eq!(
            generator.output_offer(100, BIO_MAX_OUTPUT),
            100,
            "the acceptor's room caps it too"
        );
        assert_eq!(generator.emit(700), 700);
        assert_eq!(generator.energy, 300);
        assert_eq!(generator.emit(10_000), 300, "never past the buffer");
        assert_eq!(generator.energy, 0);
    }

    #[test]
    fn the_comparator_reads_the_tank_on_the_vanilla_scale() {
        // Mth.lerpDiscrete(fraction, 0, 15) = floor(fraction x 15).
        assert_eq!(bio_comparator_strength(0), 0, "an empty tank is 0");
        assert_eq!(bio_comparator_strength(BIO_TANK_CAPACITY), 15);
        assert_eq!(bio_comparator_strength(BIO_TANK_CAPACITY / 2), 7);
        assert_eq!(bio_comparator_strength(1), 0, "a drop rounds down");
        assert_eq!(
            bio_comparator_strength(BIO_TANK_CAPACITY + 10),
            15,
            "clamped"
        );
    }

    #[test]
    fn the_fuel_table_is_the_parent_jars_data_map() {
        // data/mekanism/data_maps/mekanism/chemical/chemical_attribute_fuel.json
        // in the parent jar: ethene burn_time 40 energy 705, hydrogen 1 energy
        // 200; the CODEC maps `energy` straight onto ChemicalFuel.energyPerTick
        // (hydrogen's 200 is what ChemicalUtil.hydrogenEnergyPerTick returns).
        assert_eq!(
            GasFuel::from_id("mekanism:hydrogen"),
            Some(GasFuel::Hydrogen)
        );
        assert_eq!(GasFuel::from_id("mekanism:ethene"), Some(GasFuel::Ethene));
        assert_eq!(
            GasFuel::from_id("mekanism:oxygen"),
            None,
            "oxygen carries no ChemicalFuel"
        );
        let hydrogen = GasFuel::Hydrogen.fuel();
        assert_eq!((hydrogen.burn_ticks, hydrogen.energy_per_tick), (1, 200));
        assert_eq!(hydrogen.energy_density(), 200);
        let ethene = GasFuel::Ethene.fuel();
        assert_eq!(
            (ethene.burn_ticks, ethene.energy_per_tick),
            (40, 705),
            "the data map's energy is the per-tick rate"
        );
        assert_eq!(ethene.energy_density(), 28_200);
    }

    #[test]
    fn the_gas_buffer_and_tank_are_the_jars_sizes() {
        // GeneratorsBlockTypes GAS_BURNING_GENERATOR:
        // 1_000 x ChemicalUtil.hydrogenEnergyDensity(); gbgTankCapacity 18,000.
        assert_eq!(GAS_CAPACITY, 200_000);
        assert_eq!(GAS_TANK_CAPACITY, 18_000);
        assert_eq!(GAS_BASE_OUTPUT, 400, "2 x hydrogen's 200 FE/t");
    }

    #[test]
    fn a_full_tank_burns_the_get_to_use_cap() {
        let mut generator = GasGenerator::new();
        generator.set_tank(GAS_TANK_CAPACITY, GasFuel::Ethene);
        let tick = generator.tick();
        // ceil(256 x 18000 / 18000) = 256; the tank holds 720,000 burn ticks,
        // and the buffer room is not the limit yet.
        assert_eq!(tick.produced, 705 * 256);
        assert!(tick.used > 0);
        assert!(tick.active);
        assert_eq!(generator.burn.ticks, (18_000 * 40 - 256) % 40);
    }

    #[test]
    fn get_to_use_never_takes_more_than_the_tank_or_the_buffer_space() {
        // The tank bound: ceil(256 x 18 / 18000) = 1 burn tick a tick.
        let mut small = GasGenerator::new();
        small.set_tank(18, GasFuel::Hydrogen);
        assert_eq!(small.tick().produced, 200);
        // The buffer bound: needed 250 over rate 200 truncates to 1.
        let mut nearly_full = GasGenerator::from_saved(
            GAS_CAPACITY - 250,
            GAS_TANK_CAPACITY,
            Some(GasFuel::Hydrogen),
            Burn {
                ticks: 0,
                max_ticks: 1,
                rate: 200,
            },
        );
        assert_eq!(nearly_full.tick().produced, 200);
        assert_eq!(nearly_full.energy, GAS_CAPACITY - 50);
    }

    #[test]
    fn a_full_buffer_stops_the_gas_and_keeps_it() {
        let mut generator = GasGenerator::from_saved(
            GAS_CAPACITY,
            1_000,
            Some(GasFuel::Ethene),
            Burn {
                ticks: 5,
                max_ticks: 40,
                rate: 705,
            },
        );
        for _ in 0..100 {
            let tick = generator.tick();
            assert_eq!(tick.produced, 0);
            assert!(!tick.active);
        }
        assert_eq!(generator.gas, 1_000, "a full buffer burns no gas");
        assert_eq!(generator.energy, GAS_CAPACITY);
    }

    #[test]
    fn burning_leaves_the_remainder_as_burn_ticks() {
        let mut generator = GasGenerator::new();
        generator.set_tank(1, GasFuel::Ethene);
        assert_eq!(generator.tick().produced, 705);
        assert_eq!(
            generator.gas, 0,
            "one tick spent the only burn tick the cap allows"
        );
        assert_eq!(
            generator.burn.ticks, 39,
            "the mB's other 39 ticks carry over"
        );
        // The tank is empty, so nothing burns until it is refilled (upstream
        // requires a non-empty tank); the remainder is kept.
        assert_eq!(generator.tick().produced, 0);
        assert_eq!(generator.burn.ticks, 39);
    }

    #[test]
    fn hydrogen_burns_out_to_its_exact_energy_density() {
        let mut generator = GasGenerator::new();
        generator.set_tank(100, GasFuel::Hydrogen);
        let mut produced = 0;
        for _ in 0..500 {
            produced += generator.tick().produced;
            if generator.gas == 0 {
                break;
            }
        }
        assert_eq!(generator.gas, 0);
        assert_eq!(produced, 100 * 200, "100 mB x hydrogen's 200 FE density");
        assert_eq!(generator.energy, 20_000);
    }

    #[test]
    fn the_comparator_reads_the_gas_tank_on_the_vanilla_scale() {
        assert_eq!(gas_comparator_strength(0), 0, "an empty tank is 0");
        assert_eq!(gas_comparator_strength(GAS_TANK_CAPACITY), 15);
        assert_eq!(gas_comparator_strength(GAS_TANK_CAPACITY / 2), 7);
        assert_eq!(gas_comparator_strength(1), 0, "a drop rounds down");
        assert_eq!(
            gas_comparator_strength(GAS_TANK_CAPACITY + 10),
            15,
            "clamped"
        );
    }
}

// ---- Fission Reactor (the multiblock) ----

/// The smallest reactor edge: `CuboidStructureValidator`'s default min bounds
/// (3x3x3); the interior must still hold a fuel column plus its control rod.
pub const FISSION_MIN_SIZE: i32 = 3;

/// The largest reactor edge: `CuboidStructureValidator`'s default max bounds.
pub const FISSION_MAX_SIZE: i32 = 18;

/// Heat made by one whole mB of fissile fuel
/// (`GeneratorsConfig.energyPerFissionFuel` default `1_000_000`).
pub const FISSION_ENERGY_PER_FUEL: f64 = 1_000_000.0;

/// Heat capacity one casing block adds
/// (`GeneratorsConfig.fissionCasingHeatCapacity` default `1_000`).
pub const FISSION_CASING_HEAT_CAPACITY: f64 = 1_000.0;

/// Average fuel surface area per assembly at which boil efficiency reaches 1
/// (`GeneratorsConfig.fissionSurfaceAreaTarget` default `4`).
pub const FISSION_SURFACE_AREA_TARGET: f64 = 4.0;

/// `GeneratorsConfig.defaultBurnRate` default `0.1` mB/t.
pub const FISSION_DEFAULT_BURN_RATE: f64 = 0.1;

/// The extra burn rate one fuel assembly allows
/// (`GeneratorsConfig.burnPerAssembly` default `1`).
pub const FISSION_BURN_PER_ASSEMBLY: f64 = 1.0;

/// Fuel (and waste) capacity one assembly contributes
/// (`GeneratorsConfig.maxFuelPerAssembly` default `8 * 1_000` mB).
pub const FISSION_MAX_FUEL_PER_ASSEMBLY: i32 = 8_000;

/// Cooled coolant capacity one block of reactor volume contributes
/// (`GeneratorsConfig.fissionCooledCoolantPerTank` default `100 * 1_000` mB).
pub const FISSION_COOLED_COOLANT_PER_TANK: i32 = 100_000;

/// Heated coolant (steam) capacity one block of volume contributes
/// (`GeneratorsConfig.fissionHeatedCoolantPerTank` default `1_000 * 1_000`).
pub const FISSION_HEATED_COOLANT_PER_TANK: i64 = 1_000_000;

/// The declared tank fluid the heated coolant is emitted as. Upstream steam is
/// the parent's chemical `mekanism:steam`; the pin has no chemical capability,
/// so the port declares a tank-only fluid in its own namespace.
pub const FISSION_STEAM: &str = "mekanismgenerators:steam";

/// The declared tank fluid the nuclear waste is emitted as (upstream
/// `mekanism:nuclear_waste`, a chemical).
pub const FISSION_NUCLEAR_WASTE: &str = "mekanismgenerators:nuclear_waste";

/// The boiling point `HeatUtils.BASE_BOIL_TEMP`: 100 °C above absolute zero.
pub const FISSION_BASE_BOIL_TEMP: f64 = 373.15;

/// Water's conductivity in the coolant step (`waterConductivity`).
pub const FISSION_WATER_CONDUCTIVITY: f64 = 0.5;

/// `HeatUtils.getSteamEnergyEfficiency()` (0.2).
pub const FISSION_STEAM_ENERGY_EFFICIENCY: f64 = 0.2;

/// `HeatUtils.getWaterThermalEnthalpy()`: `maxEnergyPerSteam`, default 10.
pub const FISSION_WATER_THERMAL_ENTHALPY: f64 = 10.0;

/// The environmental loss coefficients: `HeatAPI.AIR_INVERSE_COEFFICIENT`
/// plus the fission `10_000` insulation and `10` conduction.
pub const FISSION_AIR_INVERSE_COEFFICIENT: f64 = 10_000.0;
pub const FISSION_INVERSE_INSULATION: f64 = 10_000.0;
pub const FISSION_INVERSE_CONDUCTION: f64 = 10.0;

/// Damage starts at 1,200 K and stops growing at 1,800 K
/// (`FissionReactorMultiblockData.MIN/MAX_DAMAGE_TEMPERATURE`).
pub const FISSION_MIN_DAMAGE_TEMPERATURE: f64 = 1_200.0;
pub const FISSION_MAX_DAMAGE_TEMPERATURE: f64 = 1_800.0;

/// The damage level at which the reactor is at 100 %
/// (`FissionReactorMultiblockData.MAX_DAMAGE`).
pub const FISSION_MAX_DAMAGE: f64 = 100.0;

/// One cell of a candidate reactor box, as the validator sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FissionCell {
    /// Nothing (the interior).
    Air,
    /// `mekanismgenerators:fission_reactor_casing`.
    Casing,
    /// `mekanismgenerators:fission_reactor_port`.
    Port,
    /// `mekanismgenerators:fission_fuel_assembly`.
    FuelAssembly,
    /// `mekanismgenerators:control_rod_assembly`.
    ControlRod,
    /// Anything else in the level.
    Foreign,
}

impl FissionCell {
    /// Whether it may be part of the reactor's shell: a casing or a port
    /// (`getCasingType` FRAME/VALVE; the logic adapter is not carried).
    fn is_shell(self) -> bool {
        matches!(self, Self::Casing | Self::Port)
    }

    /// Whether it may be a frame (edge) block: the validator requires edges to
    /// be casing (`StructureRequirement.FRAME`).
    fn is_frame(self) -> bool {
        self == Self::Casing
    }

    /// Whether it may stand inside: air or one of the two assembly blocks
    /// (`validateInner`).
    fn is_inner_ok(self) -> bool {
        matches!(self, Self::Air | Self::FuelAssembly | Self::ControlRod)
    }
}

/// Whether `pos` lies on the boundary of the box `min..=max` (the shell).
#[must_use]
pub fn fission_is_boundary(min: [i32; 3], max: [i32; 3], pos: [i32; 3]) -> bool {
    (0..3).any(|axis| pos[axis] == min[axis] || pos[axis] == max[axis])
}

/// Whether `pos` lies on an edge of the box (two or more boundary axes), the
/// frame the validator requires to be casing.
#[must_use]
pub fn fission_is_edge(min: [i32; 3], max: [i32; 3], pos: [i32; 3]) -> bool {
    (0..3)
        .filter(|&axis| pos[axis] == min[axis] || pos[axis] == max[axis])
        .count()
        >= 2
}

/// Why a candidate reactor did not form, mirroring the jar's fission lang keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FissionFormationError {
    /// The connected shell is smaller than 3x3x3.
    TooSmall { size: [i32; 3] },
    /// The connected shell is larger than 18x18x18.
    TooLarge,
    /// A boundary position is not a shell block (casing/port), or an edge is
    /// not casing.
    NotAShell([i32; 3]),
    /// An interior position is neither air nor an assembly.
    InvalidInner([i32; 3]),
    /// No fuel assembly or control rod at all.
    NoAssemblies,
    /// A fuel column without its control rod.
    MissingControlRod { x: i32, z: i32 },
    /// A control rod with no fuel under it.
    MissingFuelAssembly { x: i32, z: i32 },
    /// More than one control rod in one column.
    ExtraControlRod([i32; 3]),
    /// A gap in a fuel column.
    MalformedFuelAssembly([i32; 3]),
    /// The control rod is not directly above the fuel column.
    BadControlRod([i32; 3]),
}

impl FissionFormationError {
    /// The line the controller's readout prints, in the jar's wording.
    #[must_use]
    pub fn reason(&self) -> String {
        match *self {
            Self::TooSmall { size } => format!(
                "Couldn't form, the structure is smaller than 3x3x3: {}x{}x{}.",
                size[0], size[1], size[2]
            ),
            Self::TooLarge => "Couldn't form, the structure is larger than 18x18x18.".to_owned(),
            Self::NotAShell([x, y, z]) => {
                format!("Couldn't form, invalid frame or wall block at {x},{y},{z}.")
            }
            Self::InvalidInner([x, y, z]) => {
                format!("Couldn't form, invalid inner block at {x},{y},{z}.")
            }
            Self::NoAssemblies => "Couldn't form, no fuel assembly structures present.".to_owned(),
            Self::MissingControlRod { x, z } => {
                format!("Couldn't form, missing control rod for fuel assembly at ({x}, {z}).")
            }
            Self::MissingFuelAssembly { x, z } => {
                format!("Couldn't form, missing fuel assembly for control rod at ({x}, {z}).")
            }
            Self::ExtraControlRod([x, y, z]) => {
                format!("Couldn't form, found extra Control Rod Assembly at {x},{y},{z}.")
            }
            Self::MalformedFuelAssembly([x, y, z]) => {
                format!("Couldn't form, invalid Fission Fuel Assembly placement at {x},{y},{z}.")
            }
            Self::BadControlRod([x, y, z]) => format!(
                "Couldn't form, improper placement for Control Rod Assembly at {x},{y},{z}."
            ),
        }
    }
}

/// A formed reactor's measured shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FissionShape {
    /// The lowest corner of the cuboid.
    pub min: [i32; 3],
    /// The highest corner of the cuboid.
    pub max: [i32; 3],
    /// Fuel assembly blocks in the interior.
    pub assemblies: i32,
    /// Fuel surface area: 6 a block, 2 less per shared face.
    pub surface_area: i32,
}

impl FissionShape {
    /// The cuboid's size along each axis.
    #[must_use]
    pub fn size(&self) -> [i32; 3] {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// The multiblock's volume: every shell block (`locations.size()`), the
    /// frame and the walls alike, not the interior.
    #[must_use]
    pub fn volume(&self) -> i32 {
        let [x, y, z] = self.size();
        x * y * z - (x - 2) * (y - 2) * (z - 2)
    }
}

/// The six axis directions, in vanilla's enumeration order.
const FISSION_DIRECTIONS: [[i32; 3]; 6] = [
    [-1, 0, 0],
    [1, 0, 0],
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
];

/// Validate a candidate fission reactor around `origin` (the clicked casing).
///
/// The port's own formation protocol: the connected shell of casing/port
/// blocks is flooded from `origin` (upstream's `Structure` frame flood), its
/// bounding box must be 3..18 on every axis, every boundary position must be a
/// shell block (edges casing), every interior position air or an assembly, and
/// every assembly column must be contiguous fuel with exactly one control rod
/// directly on top (`FissionReactorValidator.postcheck`).
///
/// # Errors
///
/// Every rule above has its own [`FissionFormationError`].
pub fn fission_validate<F>(origin: [i32; 3], at: F) -> Result<FissionShape, FissionFormationError>
where
    F: Fn([i32; 3]) -> FissionCell,
{
    let mut seen: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::new();
    let mut queue: std::collections::VecDeque<[i32; 3]> = std::collections::VecDeque::new();
    if !at(origin).is_shell() {
        return Err(FissionFormationError::NotAShell(origin));
    }
    seen.insert(origin);
    queue.push_back(origin);
    let mut min = origin;
    let mut max = origin;
    while let Some(pos) = queue.pop_front() {
        for [dx, dy, dz] in FISSION_DIRECTIONS {
            let next = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
            if seen.contains(&next) || !at(next).is_shell() {
                continue;
            }
            let mut next_min = min;
            let mut next_max = max;
            for axis in 0..3 {
                next_min[axis] = min[axis].min(next[axis]);
                next_max[axis] = max[axis].max(next[axis]);
                if next_max[axis] - next_min[axis] + 1 > FISSION_MAX_SIZE {
                    return Err(FissionFormationError::TooLarge);
                }
            }
            seen.insert(next);
            queue.push_back(next);
            min = next_min;
            max = next_max;
        }
        if seen.len() > (FISSION_MAX_SIZE * FISSION_MAX_SIZE * FISSION_MAX_SIZE) as usize {
            return Err(FissionFormationError::TooLarge);
        }
    }
    let size = [
        max[0] - min[0] + 1,
        max[1] - min[1] + 1,
        max[2] - min[2] + 1,
    ];
    if size.iter().any(|&side| side < FISSION_MIN_SIZE) {
        return Err(FissionFormationError::TooSmall { size });
    }
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                if fission_is_boundary(min, max, pos) {
                    let cell = at(pos);
                    let ok = if fission_is_edge(min, max, pos) {
                        cell.is_frame()
                    } else {
                        cell.is_shell()
                    };
                    if !ok {
                        return Err(FissionFormationError::NotAShell(pos));
                    }
                } else if !at(pos).is_inner_ok() {
                    return Err(FissionFormationError::InvalidInner(pos));
                }
            }
        }
    }
    // The assembly postcheck: group the interior fuel/control blocks by column.
    let mut columns: std::collections::BTreeMap<(i32, i32), (Vec<i32>, Vec<i32>)> =
        std::collections::BTreeMap::new();
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                if fission_is_boundary(min, max, pos) {
                    continue;
                }
                match at(pos) {
                    FissionCell::FuelAssembly => columns.entry((x, z)).or_default().0.push(y),
                    FissionCell::ControlRod => columns.entry((x, z)).or_default().1.push(y),
                    _ => {}
                }
            }
        }
    }
    if columns.is_empty() {
        return Err(FissionFormationError::NoAssemblies);
    }
    let mut assemblies = 0_i32;
    for (&(x, z), (fuel, control)) in &columns {
        if control.is_empty() {
            return Err(FissionFormationError::MissingControlRod { x, z });
        }
        if control.len() > 1 {
            return Err(FissionFormationError::ExtraControlRod([x, control[1], z]));
        }
        if fuel.is_empty() {
            return Err(FissionFormationError::MissingFuelAssembly { x, z });
        }
        let mut previous = -1;
        for &y in fuel {
            if previous != -1 && y != previous + 1 {
                return Err(FissionFormationError::MalformedFuelAssembly([x, y, z]));
            }
            previous = y;
        }
        if control[0] != previous + 1 {
            return Err(FissionFormationError::BadControlRod([x, control[0], z]));
        }
        assemblies += i32::try_from(fuel.len()).unwrap_or(i32::MAX);
    }
    let mut surface_area = 0_i32;
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                if fission_is_boundary(min, max, pos) || at(pos) != FissionCell::FuelAssembly {
                    continue;
                }
                surface_area += 6;
                // Each shared face once: only the positive neighbours.
                for [dx, dy, dz] in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
                    if at([x + dx, y + dy, z + dz]) == FissionCell::FuelAssembly {
                        surface_area -= 2;
                    }
                }
            }
        }
    }
    Ok(FissionShape {
        min,
        max,
        assemblies,
        surface_area,
    })
}

/// What one reactor tick measured, for the readout.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FissionTick {
    /// Fissile fuel burned this tick (mB), upstream's `lastBurnRate`.
    pub burn_rate: f64,
    /// Coolant boiled this tick (mB), upstream's `lastBoilRate`.
    pub boil_rate: f64,
}

/// A formed fission reactor's saved state (the controller's multiblock data).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FissionReactor {
    /// Whether a formation scan last succeeded.
    pub formed: bool,
    /// The formed cuboid's corners.
    pub min: [i32; 3],
    pub max: [i32; 3],
    /// Fuel assembly count and surface area from the scan.
    pub assemblies: i32,
    pub surface_area: i32,
    /// Fissile fuel (mB), upstream's fuel tank.
    pub fuel: i32,
    /// Nuclear waste (mB), the waste tank.
    pub waste: i64,
    /// Steam (mB), the heated coolant tank.
    pub steam: i64,
    /// Water (mB), the cooled coolant tank.
    pub coolant: i64,
    /// Absolute heat (J), upstream's heat capacitor heat.
    pub heat: f64,
    /// Configured burn rate limit (mB/t).
    pub rate_limit: f64,
    /// The fractional fuel left after a burn.
    pub burn_remaining: f64,
    /// The fractional waste left after a burn.
    pub partial_waste: f64,
    /// Whether the reactor is switched on.
    pub active: bool,
    /// Damage (0..100+).
    pub damage: f64,
    /// The last tick's burn rate, boil rate and environment loss.
    pub burn_rate: f64,
    pub boil_rate: f64,
    pub environment_loss: f64,
}

impl Default for FissionReactor {
    fn default() -> Self {
        Self {
            formed: false,
            min: [0; 3],
            max: [0; 3],
            assemblies: 0,
            surface_area: 0,
            fuel: 0,
            waste: 0,
            steam: 0,
            coolant: 0,
            heat: 0.0,
            rate_limit: FISSION_DEFAULT_BURN_RATE,
            burn_remaining: 0.0,
            partial_waste: 0.0,
            active: false,
            damage: 0.0,
            burn_rate: 0.0,
            boil_rate: 0.0,
            environment_loss: 0.0,
        }
    }
}

impl FissionReactor {
    /// An unformed reactor, at the default burn rate.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adopt a formed shape: the volume sets the heat capacity, the coolant
    /// and steam tank sizes, and the capacitor starts at `ambient`.
    pub fn form(&mut self, shape: FissionShape, ambient: f64) {
        self.formed = true;
        self.min = shape.min;
        self.max = shape.max;
        self.assemblies = shape.assemblies;
        self.surface_area = shape.surface_area;
        self.heat = ambient.max(0.0) * self.heat_capacity();
        self.rate_limit = self.rate_limit.clamp(0.0, self.max_burn_rate());
        self.coolant = self.coolant.min(self.coolant_capacity());
        self.steam = self.steam.min(self.steam_capacity());
        self.fuel = self.fuel.min(self.fuel_capacity());
        self.waste = self.waste.min(self.waste_capacity());
    }

    /// Lose the structure: no more burning or boiling until it forms again.
    pub fn unform(&mut self) {
        self.formed = false;
        self.burn_rate = 0.0;
        self.boil_rate = 0.0;
    }

    /// The formed size along each axis, or zero when unformed.
    #[must_use]
    pub fn size(&self) -> [i32; 3] {
        if !self.formed {
            return [0; 3];
        }
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// The shell block count, `locations.size()`.
    #[must_use]
    pub fn volume(&self) -> i32 {
        if !self.formed {
            return 0;
        }
        let [x, y, z] = self.size();
        x * y * z - (x - 2) * (y - 2) * (z - 2)
    }

    /// The heat capacitor's capacity: 1,000 J/K a casing block
    /// (`fissionCasingHeatCapacity * locations.size()`).
    #[must_use]
    pub fn heat_capacity(&self) -> f64 {
        FISSION_CASING_HEAT_CAPACITY * f64::from(self.volume())
    }

    /// The core temperature (K): heat over capacity, ambient when unformed.
    #[must_use]
    pub fn temperature(&self) -> f64 {
        let capacity = self.heat_capacity();
        if capacity <= 0.0 {
            AMBIENT_TEMPERATURE
        } else {
            self.heat / capacity
        }
    }

    /// The fuel (and waste) tank capacity: 8,000 mB an assembly.
    #[must_use]
    pub fn fuel_capacity(&self) -> i32 {
        self.assemblies
            .saturating_mul(FISSION_MAX_FUEL_PER_ASSEMBLY)
    }

    /// The waste tank's capacity, the fuel tank's (`fuelCapacitySupplier`).
    #[must_use]
    pub fn waste_capacity(&self) -> i64 {
        i64::from(self.fuel_capacity())
    }

    /// The water tank's capacity: 100,000 mB a shell block.
    #[must_use]
    pub fn coolant_capacity(&self) -> i64 {
        i64::from(self.volume()) * i64::from(FISSION_COOLED_COOLANT_PER_TANK)
    }

    /// The steam tank's capacity: 1,000,000 mB a shell block.
    #[must_use]
    pub fn steam_capacity(&self) -> i64 {
        i64::from(self.volume()) * FISSION_HEATED_COOLANT_PER_TANK
    }

    /// `getBoilEfficiency`: average surface area an assembly against the
    /// target, capped at 1.
    #[must_use]
    pub fn boil_efficiency(&self) -> f64 {
        if self.assemblies == 0 {
            return 0.0;
        }
        let average = f64::from(self.surface_area) / f64::from(self.assemblies);
        (average / FISSION_SURFACE_AREA_TARGET).min(1.0)
    }

    /// `getMaxBurnRate`: one mB/t an assembly.
    #[must_use]
    pub fn max_burn_rate(&self) -> f64 {
        f64::from(self.assemblies) * FISSION_BURN_PER_ASSEMBLY
    }

    /// `setRateLimit`: clamp into the assemblies' range.
    pub fn set_rate(&mut self, rate: f64) {
        if rate.is_finite() {
            self.rate_limit = rate.clamp(0.0, self.max_burn_rate());
        }
    }

    /// Fill the fuel tank, clamped to its capacity.
    pub fn set_fuel(&mut self, mb: i32) {
        self.fuel = mb.clamp(0, self.fuel_capacity());
    }

    /// Add water coolant, clamped to the tank. Answers what fitted.
    pub fn add_coolant(&mut self, mb: i64) -> i64 {
        let added = mb
            .max(0)
            .min((self.coolant_capacity() - self.coolant).max(0));
        self.coolant += added;
        added
    }

    /// `ChemicalUtil.emit` for the heated coolant tank: up to `space` leaves
    /// into one output target. Answers the amount emitted.
    pub fn emit_steam(&mut self, space: i64) -> i64 {
        let emitted = space.max(0).min(self.steam);
        self.steam -= emitted;
        emitted
    }

    /// `ChemicalUtil.emit` for the waste tank. Answers the amount emitted.
    pub fn emit_waste(&mut self, space: i64) -> i64 {
        let emitted = space.max(0).min(self.waste);
        self.waste -= emitted;
        emitted
    }

    /// One server tick: burn, boil, lose heat to the environment, take damage.
    pub fn tick(&mut self, ambient: f64) -> FissionTick {
        if !self.formed {
            self.burn_rate = 0.0;
            self.boil_rate = 0.0;
            return FissionTick::default();
        }
        if self.active {
            self.burn_fuel();
        } else {
            self.burn_rate = 0.0;
        }
        self.handle_coolant();
        self.simulate_environment(ambient);
        self.handle_damage();
        FissionTick {
            burn_rate: self.burn_rate,
            boil_rate: self.boil_rate,
        }
    }

    /// `burnFuel`: the fuel tank and its fractional remainder feed the heat.
    fn burn_fuel(&mut self) {
        let stored = f64::from(self.fuel) + self.burn_remaining;
        let to_burn = self
            .rate_limit
            .min(stored)
            .min(f64::from(self.assemblies) * FISSION_BURN_PER_ASSEMBLY)
            .max(0.0);
        let left = stored - to_burn;
        self.fuel = if left >= f64::from(i32::MAX) {
            i32::MAX
        } else {
            left as i32
        };
        self.burn_remaining = left % 1.0;
        self.heat += to_burn * FISSION_ENERGY_PER_FUEL;
        self.partial_waste += to_burn;
        let whole = self.partial_waste.floor();
        if whole > 0.0 {
            self.partial_waste -= whole;
            let room = (self.waste_capacity() - self.waste).max(0);
            self.waste += (whole as i64).min(room);
        }
        self.burn_rate = to_burn;
    }

    /// `handleCoolant`: the heat above boiling, through water's conductivity,
    /// becomes steam and leaves the capacitor.
    fn handle_coolant(&mut self) {
        let excess =
            self.boil_efficiency() * (self.heat - FISSION_BASE_BOIL_TEMP * self.heat_capacity());
        if self.coolant <= 0 || excess <= 0.0 {
            self.boil_rate = 0.0;
            return;
        }
        let case_heat = excess * FISSION_WATER_CONDUCTIVITY;
        let heated = FISSION_STEAM_ENERGY_EFFICIENCY * case_heat / FISSION_WATER_THERMAL_ENTHALPY;
        let boil = if heated.is_finite() {
            heated.max(0.0).min(self.coolant as f64) as i64
        } else {
            0
        };
        if boil > 0 {
            self.coolant -= boil;
            self.steam = (self.steam + boil).min(self.steam_capacity());
            self.heat -=
                boil as f64 * FISSION_WATER_THERMAL_ENTHALPY / FISSION_STEAM_ENERGY_EFFICIENCY;
            self.boil_rate = boil as f64;
        } else {
            self.boil_rate = 0.0;
        }
    }

    /// `simulateEnvironment`: heat leaks through the reactor's insulation.
    fn simulate_environment(&mut self, ambient: f64) {
        let capacity = self.heat_capacity();
        if capacity <= 0.0 {
            self.environment_loss = 0.0;
            return;
        }
        let inverse = FISSION_AIR_INVERSE_COEFFICIENT
            + (FISSION_INVERSE_INSULATION + FISSION_INVERSE_CONDUCTION);
        let transfer = (self.temperature() - ambient) / inverse;
        self.heat -= transfer * capacity;
        self.environment_loss = transfer.max(0.0);
    }

    /// `handleDamage`: the reactor accumulates damage above 1,200 K and
    /// repairs below it. A meltdown is not ported (no explosion surface).
    fn handle_damage(&mut self) {
        let temperature = self.temperature();
        if temperature > FISSION_MIN_DAMAGE_TEMPERATURE {
            self.damage += temperature.min(FISSION_MAX_DAMAGE_TEMPERATURE)
                / (FISSION_MIN_DAMAGE_TEMPERATURE * 10.0);
        } else {
            self.damage = (self.damage
                - (FISSION_MIN_DAMAGE_TEMPERATURE - temperature)
                    / (FISSION_MIN_DAMAGE_TEMPERATURE * 100.0))
                .max(0.0);
        }
    }

    /// The damage as a percentage of the maximum, `getDamagePercent`.
    #[must_use]
    pub fn damage_percent(&self) -> i64 {
        ((self.damage / FISSION_MAX_DAMAGE) * 100.0).round() as i64
    }
}

/// The fission port's mode (`AttributeStateFissionPortMode.FissionPortMode`):
/// which tank the port handles and which of the reactor's output tanks it
/// drains into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FissionPortMode {
    /// The coolant input: the reactor drains the port's water tank.
    #[default]
    Input,
    /// Emits the reactor's waste tank.
    OutputWaste,
    /// Emits the reactor's heated coolant (steam) tank.
    OutputCoolant,
}

impl FissionPortMode {
    /// The three modes in the jar's declaration order.
    pub const ALL: [Self; 3] = [Self::Input, Self::OutputWaste, Self::OutputCoolant];

    /// The block state's value (`getSerializedName`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::OutputWaste => "output_waste",
            Self::OutputCoolant => "output_coolant",
        }
    }

    /// The mode a block state value names; anything unknown is the default,
    /// [`Input`](Self::Input) (`getDefaultState`).
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        match name {
            "output_waste" => Self::OutputWaste,
            "output_coolant" => Self::OutputCoolant,
            _ => Self::Input,
        }
    }

    /// `getNext()`: the mode after this one, wrapping in declaration order.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Input => Self::OutputWaste,
            Self::OutputWaste => Self::OutputCoolant,
            Self::OutputCoolant => Self::Input,
        }
    }

    /// The jar's display text for the mode (`port_mode_input` and friends).
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Input => "input only",
            Self::OutputWaste => "output waste",
            Self::OutputCoolant => "output coolant",
        }
    }

    /// The fluid this mode emits, [`None`] for the input.
    #[must_use]
    pub fn output_fluid(self) -> Option<&'static str> {
        match self {
            Self::Input => None,
            Self::OutputWaste => Some(FISSION_NUCLEAR_WASTE),
            Self::OutputCoolant => Some(FISSION_STEAM),
        }
    }
}

/// The fission port's output tank (tank 1): what the controller emitted,
/// waiting for the port's push or a neighbour's drain.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FissionPort {
    /// The tank's fluid id, [`None`] when empty.
    pub fluid: Option<String>,
    /// The amount, in mB.
    pub amount: i64,
}

impl FissionPort {
    /// The output tank's capacity, the per-block heated coolant capacity.
    pub const CAPACITY: i64 = FISSION_HEATED_COOLANT_PER_TANK;

    /// An empty port tank.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Put `amount` of `fluid` in: refused while the tank holds another fluid,
    /// clamped to the capacity. Answers what fitted.
    pub fn insert(&mut self, fluid: &str, amount: i64) -> i64 {
        if amount <= 0 || self.fluid.as_deref().is_some_and(|held| held != fluid) {
            return 0;
        }
        let added = amount.min((Self::CAPACITY - self.amount).max(0));
        if added > 0 {
            self.fluid = Some(fluid.to_owned());
            self.amount += added;
        }
        added
    }

    /// Take up to `amount` out: the fluid it held and how much left. The fluid
    /// is forgotten when the tank empties.
    pub fn take(&mut self, amount: i64) -> (Option<String>, i64) {
        let taken = amount.max(0).min(self.amount);
        self.amount -= taken;
        if self.amount == 0 {
            (self.fluid.take(), taken)
        } else {
            (self.fluid.clone(), taken)
        }
    }
}

#[cfg(test)]
mod fission_tests {
    use super::*;
    use std::collections::HashMap;

    /// A cell map for the validator tests: every position in `min..=max` that
    /// is not listed reads as air; the shell positions are casing unless a
    /// test overrides them.
    fn reactor(
        min: [i32; 3],
        max: [i32; 3],
        cells: &[([i32; 3], FissionCell)],
    ) -> impl Fn([i32; 3]) -> FissionCell {
        let mut map: HashMap<[i32; 3], FissionCell> = HashMap::new();
        for x in min[0]..=max[0] {
            for y in min[1]..=max[1] {
                for z in min[2]..=max[2] {
                    let pos = [x, y, z];
                    if fission_is_boundary(min, max, pos) {
                        map.insert(pos, FissionCell::Casing);
                    }
                }
            }
        }
        for (pos, cell) in cells {
            map.insert(*pos, *cell);
        }
        move |pos| map.get(&pos).copied().unwrap_or(FissionCell::Air)
    }

    /// The minimal valid reactor: a 3x4x3 shell with one fuel column (fuel
    /// at y=3, control rod at y=4) inside, from [2,2,2] to [4,5,4].
    fn minimal() -> impl Fn([i32; 3]) -> FissionCell {
        reactor(
            [2, 2, 2],
            [4, 5, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::ControlRod),
            ],
        )
    }

    #[test]
    fn a_valid_minimal_reactor_forms_with_its_shape_and_assembly() {
        let shape = fission_validate([4, 4, 4], minimal()).expect("the minimal reactor forms");
        assert_eq!(shape.min, [2, 2, 2]);
        assert_eq!(shape.max, [4, 5, 4]);
        assert_eq!(shape.size(), [3, 4, 3]);
        assert_eq!(shape.assemblies, 1);
        assert_eq!(shape.surface_area, 6, "one isolated fuel block");
        assert_eq!(
            shape.volume(),
            3 * 4 * 3 - 2,
            "every shell block, the frame and walls alike"
        );
    }

    #[test]
    fn a_hole_in_the_shell_fails() {
        let cells = reactor(
            [2, 2, 2],
            [4, 5, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::ControlRod),
                ([2, 3, 3], FissionCell::Air),
            ],
        );
        assert_eq!(
            fission_validate([4, 4, 4], cells),
            Err(FissionFormationError::NotAShell([2, 3, 3]))
        );
    }

    #[test]
    fn a_foreign_block_in_the_shell_fails() {
        let cells = reactor(
            [2, 2, 2],
            [4, 5, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::ControlRod),
                ([2, 2, 2], FissionCell::Foreign),
            ],
        );
        assert_eq!(
            fission_validate([4, 4, 4], cells),
            Err(FissionFormationError::NotAShell([2, 2, 2]))
        );
    }

    #[test]
    fn a_foreign_block_inside_fails() {
        let cells = reactor(
            [2, 2, 2],
            [4, 5, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::ControlRod),
                ([3, 2, 3], FissionCell::Foreign),
            ],
        );
        // [3,2,3] is on the bottom wall, not inside: use a 3x5x3 shell so the
        // interior is two cells tall and put the foreign block beside the fuel.
        let cells2 = reactor(
            [2, 2, 2],
            [5, 5, 5],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::ControlRod),
                ([4, 3, 3], FissionCell::Foreign),
            ],
        );
        let _ = cells;
        assert_eq!(
            fission_validate([2, 3, 4], cells2),
            Err(FissionFormationError::InvalidInner([4, 3, 3]))
        );
    }

    #[test]
    fn a_missing_control_rod_fails() {
        let cells = reactor(
            [2, 2, 2],
            [4, 5, 4],
            &[([3, 3, 3], FissionCell::FuelAssembly)],
        );
        assert_eq!(
            fission_validate([4, 4, 4], cells),
            Err(FissionFormationError::MissingControlRod { x: 3, z: 3 })
        );
    }

    #[test]
    fn an_extra_control_rod_fails() {
        let cells = reactor(
            [2, 2, 2],
            [4, 6, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::ControlRod),
                ([3, 5, 3], FissionCell::ControlRod),
            ],
        );
        assert_eq!(
            fission_validate([4, 4, 4], cells),
            Err(FissionFormationError::ExtraControlRod([3, 5, 3]))
        );
    }

    #[test]
    fn a_non_contiguous_fuel_column_fails() {
        let cells = reactor(
            [2, 2, 2],
            [4, 7, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 5, 3], FissionCell::FuelAssembly),
                ([3, 6, 3], FissionCell::ControlRod),
            ],
        );
        assert_eq!(
            fission_validate([4, 4, 4], cells),
            Err(FissionFormationError::MalformedFuelAssembly([3, 5, 3]))
        );
    }

    #[test]
    fn a_control_rod_not_on_top_fails() {
        let cells = reactor(
            [2, 2, 2],
            [4, 7, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::FuelAssembly),
                ([3, 6, 3], FissionCell::ControlRod),
            ],
        );
        assert_eq!(
            fission_validate([4, 4, 4], cells),
            Err(FissionFormationError::BadControlRod([3, 6, 3]))
        );
    }

    #[test]
    fn a_shell_smaller_than_three_fails() {
        let cells = reactor([2, 2, 2], [3, 3, 3], &[]);
        assert_eq!(
            fission_validate([2, 2, 2], cells),
            Err(FissionFormationError::TooSmall { size: [2, 2, 2] })
        );
    }

    #[test]
    fn a_shell_larger_than_eighteen_fails() {
        let cells = reactor([0, 0, 0], [18, 18, 18], &[]);
        assert_eq!(
            fission_validate([0, 0, 0], cells),
            Err(FissionFormationError::TooLarge)
        );
    }

    #[test]
    fn the_surface_area_subtracts_shared_faces() {
        let cells = reactor(
            [2, 2, 2],
            [4, 6, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::FuelAssembly),
                ([3, 5, 3], FissionCell::ControlRod),
            ],
        );
        let shape = fission_validate([4, 4, 4], cells).expect("two stacked fuel blocks form");
        assert_eq!(shape.assemblies, 2);
        assert_eq!(
            shape.surface_area,
            12 - 2,
            "two touching blocks share one face"
        );
    }

    #[test]
    fn a_port_is_a_valid_wall_but_not_a_valid_edge() {
        let wall = reactor(
            [2, 2, 2],
            [4, 5, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::ControlRod),
                ([2, 3, 3], FissionCell::Port),
            ],
        );
        assert!(fission_validate([4, 4, 4], wall).is_ok());
        let edge = reactor(
            [2, 2, 2],
            [4, 5, 4],
            &[
                ([3, 3, 3], FissionCell::FuelAssembly),
                ([3, 4, 3], FissionCell::ControlRod),
                ([2, 2, 3], FissionCell::Port),
            ],
        );
        assert_eq!(
            fission_validate([4, 4, 4], edge),
            Err(FissionFormationError::NotAShell([2, 2, 3])),
            "an edge block must be casing"
        );
    }

    #[test]
    fn the_boil_efficiency_is_the_surface_area_ratio() {
        let mut reactor = FissionReactor::new();
        reactor.form(
            FissionShape {
                min: [0, 0, 0],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 2,
            },
            AMBIENT_TEMPERATURE,
        );
        assert_eq!(reactor.boil_efficiency(), 0.5, "2 / 1 / target 4");
        reactor.assemblies = 2;
        reactor.surface_area = 16;
        assert_eq!(reactor.boil_efficiency(), 1.0, "capped at 1");
    }

    #[test]
    fn the_rate_limit_is_clamped_to_the_assemblies() {
        let mut reactor = FissionReactor::new();
        reactor.form(
            FissionShape {
                min: [0, 0, 0],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 6,
            },
            AMBIENT_TEMPERATURE,
        );
        reactor.set_rate(5.0);
        assert_eq!(
            reactor.rate_limit, 1.0,
            "one assembly burns one mB/t at most"
        );
        reactor.set_rate(-1.0);
        assert_eq!(reactor.rate_limit, 0.0);
    }

    #[test]
    fn burning_fuel_raises_the_temperature() {
        let mut reactor = FissionReactor::new();
        reactor.form(
            FissionShape {
                min: [2, 2, 2],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 6,
            },
            AMBIENT_TEMPERATURE,
        );
        assert_eq!(reactor.temperature(), AMBIENT_TEMPERATURE);
        reactor.active = true;
        reactor.set_fuel(100);
        reactor.set_rate(0.1);
        let before = reactor.temperature();
        for _ in 0..100 {
            reactor.tick(AMBIENT_TEMPERATURE);
        }
        assert_eq!(reactor.burn_rate, 0.1);
        let expected = 0.1 * FISSION_ENERGY_PER_FUEL * 100.0 / reactor.heat_capacity();
        let rose = reactor.temperature() - before;
        assert!(
            (rose - expected).abs() < expected * 0.02,
            "rose {rose} K, expected ~{expected} K"
        );
        assert_eq!(reactor.fuel, 90, "0.1 mB/t x 100 ticks");
        assert!(reactor.temperature() > 500.0);
    }

    #[test]
    fn an_unfuelled_reactor_stays_at_ambient() {
        let mut reactor = FissionReactor::new();
        reactor.form(
            FissionShape {
                min: [2, 2, 2],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 6,
            },
            AMBIENT_TEMPERATURE,
        );
        reactor.active = true;
        reactor.set_rate(0.1);
        for _ in 0..100 {
            reactor.tick(AMBIENT_TEMPERATURE);
        }
        assert_eq!(reactor.burn_rate, 0.0);
        assert!((reactor.temperature() - AMBIENT_TEMPERATURE).abs() < 0.001);
    }

    #[test]
    fn water_coolant_boils_into_steam_and_lowers_the_temperature() {
        let mut reactor = FissionReactor::new();
        reactor.form(
            FissionShape {
                min: [2, 2, 2],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 6,
            },
            AMBIENT_TEMPERATURE,
        );
        reactor.active = true;
        reactor.set_fuel(100);
        reactor.set_rate(0.1);
        for _ in 0..200 {
            reactor.tick(AMBIENT_TEMPERATURE);
        }
        let hot = reactor.temperature();
        reactor.add_coolant(100_000);
        for _ in 0..20 {
            reactor.tick(AMBIENT_TEMPERATURE);
        }
        assert!(reactor.steam > 0, "steam made: {}", reactor.steam);
        assert!(reactor.coolant < 100_000, "water was consumed");
        assert!(
            reactor.temperature() < hot,
            "cooling lowered {} K to {} K",
            hot,
            reactor.temperature()
        );
    }

    #[test]
    fn the_port_mode_cycles_in_the_jars_order() {
        // AttributeStateFissionPortMode.FissionPortMode: INPUT, OUTPUT_WASTE,
        // OUTPUT_COOLANT; getNext() wraps.
        assert_eq!(FissionPortMode::ALL.len(), 3);
        assert_eq!(FissionPortMode::default(), FissionPortMode::Input);
        assert_eq!(FissionPortMode::Input.next(), FissionPortMode::OutputWaste);
        assert_eq!(
            FissionPortMode::OutputWaste.next(),
            FissionPortMode::OutputCoolant
        );
        assert_eq!(
            FissionPortMode::OutputCoolant.next(),
            FissionPortMode::Input
        );
        for mode in FissionPortMode::ALL {
            assert_eq!(FissionPortMode::from_name(mode.name()), mode);
        }
        // The block state's default, and any value it does not know.
        assert_eq!(
            FissionPortMode::from_name("nonsense"),
            FissionPortMode::Input
        );
        assert_eq!(FissionPortMode::from_name(""), FissionPortMode::Input);
    }

    #[test]
    fn the_port_mode_names_its_output_fluid() {
        assert_eq!(FissionPortMode::Input.output_fluid(), None);
        assert_eq!(
            FissionPortMode::OutputWaste.output_fluid(),
            Some(FISSION_NUCLEAR_WASTE)
        );
        assert_eq!(
            FissionPortMode::OutputCoolant.output_fluid(),
            Some(FISSION_STEAM)
        );
    }

    #[test]
    fn the_port_buffer_takes_only_its_own_fluid_up_to_its_capacity() {
        let mut port = FissionPort::new();
        assert_eq!(port.amount, 0);
        assert_eq!(port.insert(FISSION_STEAM, 500), 500);
        assert_eq!(port.fluid.as_deref(), Some(FISSION_STEAM));
        // Another fluid is refused while the tank holds one.
        assert_eq!(port.insert("minecraft:water", 500), 0);
        assert_eq!(port.amount, 500);
        // The capacity clamps.
        assert_eq!(
            port.insert(FISSION_STEAM, FissionPort::CAPACITY),
            FissionPort::CAPACITY - 500
        );
        assert_eq!(port.amount, FissionPort::CAPACITY);
        assert_eq!(port.insert(FISSION_STEAM, 1), 0);
        // Taking empties it and clears the fluid.
        let (fluid, took) = port.take(123);
        assert_eq!((fluid.as_deref(), took), (Some(FISSION_STEAM), 123));
        let (fluid, took) = port.take(FissionPort::CAPACITY);
        assert_eq!(
            (fluid.as_deref(), took),
            (Some(FISSION_STEAM), FissionPort::CAPACITY - 123)
        );
        assert_eq!(port, FissionPort::new());
        assert_eq!(port.take(1), (None, 0));
    }

    #[test]
    fn emitting_steam_and_waste_moves_only_what_fits() {
        let mut reactor = FissionReactor::new();
        reactor.form(
            FissionShape {
                min: [2, 2, 2],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 6,
            },
            AMBIENT_TEMPERATURE,
        );
        reactor.steam = 1_000;
        reactor.waste = 400;
        assert_eq!(reactor.emit_steam(0), 0, "no room: nothing leaves");
        assert_eq!(reactor.steam, 1_000);
        assert_eq!(reactor.emit_steam(300), 300);
        assert_eq!(reactor.steam, 700);
        assert_eq!(
            reactor.emit_steam(10_000),
            700,
            "the tank empties, not more"
        );
        assert_eq!(reactor.steam, 0);
        assert_eq!(reactor.emit_waste(100), 100);
        assert_eq!(reactor.waste, 300);
        assert_eq!(reactor.emit_waste(i64::MAX), 300);
        assert_eq!(reactor.waste, 0);
    }

    #[test]
    fn the_environment_loss_steadies_the_temperature() {
        let mut reactor = FissionReactor::new();
        reactor.form(
            FissionShape {
                min: [2, 2, 2],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 6,
            },
            AMBIENT_TEMPERATURE,
        );
        reactor.heat = reactor.heat_capacity() * 2_000.0;
        let hot = reactor.temperature();
        reactor.tick(AMBIENT_TEMPERATURE);
        assert!(reactor.temperature() < hot);
        assert!(reactor.environment_loss > 0.0);
    }

    #[test]
    fn damage_grows_past_the_damage_temperature_and_repairs_below_it() {
        let mut reactor = FissionReactor::new();
        reactor.form(
            FissionShape {
                min: [2, 2, 2],
                max: [4, 5, 4],
                assemblies: 1,
                surface_area: 6,
            },
            AMBIENT_TEMPERATURE,
        );
        reactor.heat = reactor.heat_capacity() * 1_500.0;
        reactor.tick(AMBIENT_TEMPERATURE);
        assert!(reactor.damage > 0.0, "damage at 1500 K: {}", reactor.damage);
        let damaged = reactor.damage;
        reactor.heat = reactor.heat_capacity() * AMBIENT_TEMPERATURE;
        reactor.tick(AMBIENT_TEMPERATURE);
        assert!(reactor.damage < damaged, "it repairs below 1200 K");
    }
}

// ---- Industrial Turbine (the multiblock) ----

/// The smallest turbine footprint along x/z
/// (`TurbineValidator`'s min bounds, `VoxelCuboid(5, 3, 5)`).
pub const TURBINE_MIN_LENGTH: i32 = 5;

/// The smallest turbine height (`TurbineValidator`'s min bounds).
pub const TURBINE_MIN_HEIGHT: i32 = 3;

/// The largest turbine footprint along x/z (`VoxelCuboid(17, 18, 17)`).
pub const TURBINE_MAX_LENGTH: i32 = 17;

/// The largest turbine height.
pub const TURBINE_MAX_HEIGHT: i32 = 18;

/// `TurbineValidator.MAX_BLADES`: the blade count the energy multiplier is
/// normalised against.
pub const TURBINE_MAX_BLADES: i32 = 28;

/// `GeneralConfig.maxEnergyPerSteam` default `10`: FE a mB of steam can make
/// at the maximum blade count.
pub const TURBINE_MAX_ENERGY_PER_STEAM: f64 = 10.0;

/// `GeneratorsConfig.turbineBladesPerCoil` default `4`: how many blades one
/// electromagnetic coil supports.
pub const TURBINE_BLADES_PER_COIL: i32 = 4;

/// `GeneratorsConfig.turbineVentChemicalFlow` default `32,000` mB/t: the
/// steam one vent can pass.
pub const TURBINE_VENT_CHEMICAL_FLOW: f64 = 32_000.0;

/// `GeneratorsConfig.turbineDisperserChemicalFlow` default `1,280` mB/t: the
/// steam one disperser can spread.
pub const TURBINE_DISPERSER_CHEMICAL_FLOW: f64 = 1_280.0;

/// `GeneratorsConfig.turbineChemicalPerTank` default `64,000` mB: steam
/// capacity a block of the lower volume contributes.
pub const TURBINE_CHEMICAL_PER_TANK: i64 = 64_000;

/// `GeneratorsConfig.turbineEnergyCapacityPerVolume` default `16,000,000`
/// FE: energy capacity a shell block contributes.
pub const TURBINE_ENERGY_CAPACITY_PER_VOLUME: i64 = 16_000_000;

/// `GeneratorsConfig.condenserRate` default `64,000` mB/t: the water one
/// saturating condenser returns.
pub const TURBINE_CONDENSER_RATE: i32 = 64_000;

/// The water one vent's block entity tank holds, in mB. Upstream's vent tank
/// is the multiblock's (`condensers x condenserRate`, output-only); the pin's
/// fluid capability is per block, so each vent carries one condenser's share
/// and the controller hands its vent tank over to them every tick.
pub const TURBINE_VENT_TANK: i32 = TURBINE_CONDENSER_RATE;

/// The blades one rotor houses: upstream's `TileEntityTurbineRotor` cap,
/// installed with the Turbine Blade item.
pub const TURBINE_BLADES_PER_ROTOR: i32 = 2;

/// Install one Turbine Blade on a rotor housing `housed`: the new count, or
/// `None` when the rotor already houses [`TURBINE_BLADES_PER_ROTOR`] (the
/// jar's `addBlade` cap; a corrupt saved count past it takes none).
#[must_use]
pub fn blade_install(housed: i32) -> Option<i32> {
    if housed < TURBINE_BLADES_PER_ROTOR {
        Some(housed.clamp(0, TURBINE_BLADES_PER_ROTOR) + 1)
    } else {
        None
    }
}

/// What a click on a rotor holds, as its use rule sees it
/// (`BlockTurbineRotor.useItemOn`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BladeHeld {
    /// An empty hand.
    Empty,
    /// A Turbine Blade stack.
    Blade,
    /// Anything else.
    Other,
}

/// How the rotor was clicked: the use key, or with sneak held
/// (`player.isShiftKeyDown`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotorClick {
    /// A plain right click.
    Use,
    /// A right click with sneak held.
    Sneak,
}

/// What one click on a rotor housing some blades changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BladeChange {
    /// The rotor houses this many blades after the click.
    Install(i32),
    /// The rotor houses this many blades after the click, and one blade
    /// goes back to the clicker.
    Remove(i32),
    /// Nothing changes.
    None,
}

/// The jar's click rule: sneak takes one blade back (with an empty hand or a
/// blade stack), otherwise a blade installs one up to the cap.
#[must_use]
pub fn blade_use(housed: i32, click: RotorClick, held: BladeHeld) -> BladeChange {
    let housed = housed.clamp(0, TURBINE_BLADES_PER_ROTOR);
    match click {
        RotorClick::Sneak => match (housed, held) {
            (housed, BladeHeld::Empty | BladeHeld::Blade) if housed > 0 => {
                BladeChange::Remove(housed - 1)
            }
            _ => BladeChange::None,
        },
        RotorClick::Use => match (blade_install(housed), held) {
            (Some(after), BladeHeld::Blade) => BladeChange::Install(after),
            _ => BladeChange::None,
        },
    }
}

/// The blades a broken rotor gives back: every housed blade, as
/// `TileEntityTurbineRotor.blockRemoved` pops `getHousedBlades()` of the item.
#[must_use]
pub fn blade_drops(housed: i32) -> i32 {
    housed.clamp(0, TURBINE_BLADES_PER_ROTOR)
}

/// `Mth.EPSILON`: below this energy multiplier no steam flows.
pub const TURBINE_ROTATION_EPSILON: f64 = 1.0e-5;

/// The steam fluid id, the one the fission port declares and the turbine
/// valve's inlet tank carries.
pub const STEAM_FLUID: &str = FISSION_STEAM;

/// Whether `fluid` is steam (`TurbineChemicalTank` takes nothing else).
#[must_use]
pub fn is_steam(fluid: &str) -> bool {
    fluid == STEAM_FLUID
}

/// What a tank holding `amount` mB of `fluid` adds to a turbine with
/// `capacity` mB of room: steam only, clamped to the room (a foreign fluid
/// adds nothing, and is not consumed).
#[must_use]
pub fn steam_in(fluid: &str, amount: i64, capacity: i64) -> i64 {
    if is_steam(fluid) {
        amount.clamp(0, capacity.max(0))
    } else {
        0
    }
}

/// One cell of a candidate turbine box, as the validator sees it.
///
/// The pressure disperser is the multiblock's other interior block upstream;
/// this port does not carry it (it is the parent mod's block), so no variant
/// names it (recorded in `notes.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurbineCell {
    /// Nothing (the interior).
    Air,
    /// `mekanismgenerators:turbine_casing`.
    Casing,
    /// `mekanismgenerators:turbine_valve`.
    Valve,
    /// `mekanismgenerators:turbine_vent`.
    Vent,
    /// `mekanismgenerators:turbine_rotor` with the blades its block entity
    /// houses (clamped to the rotor's cap by the validator).
    Rotor {
        /// The blades saved on this rotor (`TileEntityTurbineRotor.blades`).
        blades: i32,
    },
    /// `mekanismgenerators:rotational_complex`.
    Complex,
    /// `mekanismgenerators:electromagnetic_coil`.
    Coil,
    /// `mekanismgenerators:saturating_condenser`.
    Condenser,
    /// Anything else in the level.
    Foreign,
}

impl TurbineCell {
    /// Whether it may be part of the shell: casing, valve or vent
    /// (`getCasingType` FRAME/VALVE/OTHER).
    fn is_shell(self) -> bool {
        matches!(self, Self::Casing | Self::Valve | Self::Vent)
    }

    /// Whether it may be a frame (edge) block: the validator requires edges
    /// to be casing (`StructureRequirement.FRAME`).
    fn is_frame(self) -> bool {
        self == Self::Casing
    }

    /// Whether it may stand inside (`validateInner` minus the disperser this
    /// port does not carry).
    fn is_inner_ok(self) -> bool {
        matches!(
            self,
            Self::Air | Self::Rotor { .. } | Self::Complex | Self::Coil | Self::Condenser
        )
    }
}

/// Whether `pos` lies on the boundary of the box `min..=max` (the shell).
#[must_use]
pub fn turbine_is_boundary(min: [i32; 3], max: [i32; 3], pos: [i32; 3]) -> bool {
    (0..3).any(|axis| pos[axis] == min[axis] || pos[axis] == max[axis])
}

/// Whether `pos` lies on an edge of the box (two or more boundary axes), the
/// frame the validator requires to be casing.
#[must_use]
pub fn turbine_is_edge(min: [i32; 3], max: [i32; 3], pos: [i32; 3]) -> bool {
    (0..3)
        .filter(|&axis| pos[axis] == min[axis] || pos[axis] == max[axis])
        .count()
        >= 2
}

/// Why a candidate turbine did not form, mirroring the jar's turbine lang
/// keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurbineFormationError {
    /// The connected shell is smaller than 5x3x5.
    TooSmall { size: [i32; 3] },
    /// The connected shell is larger than 17x18x17.
    TooLarge,
    /// A boundary position is not a shell block (casing/valve/vent), or an
    /// edge is not casing.
    NotAShell([i32; 3]),
    /// An interior position is neither air nor a turbine machine block.
    InvalidInner([i32; 3]),
    /// The length or the width is even.
    EvenLength,
    /// A rotational complex is off the centre or there is more than one.
    BadComplex([i32; 3]),
    /// No rotational complex at all.
    MissingComplex,
    /// The structure is too narrow for the rotor span.
    TooNarrow,
    /// No electromagnetic coil.
    MissingCoils,
    /// A turbine rotor is off the centre line.
    BadRotor([i32; 3]),
    /// A gap in the rotor stack under the complex.
    RotorsNotContiguous([i32; 3]),
    /// The rotor stack houses no blades.
    NoBlades,
    /// A rotor outside the contiguous stack under the complex.
    BadRotors([i32; 3]),
    /// Coils that are not connected to the complex.
    MalformedCoils,
    /// A vent below the complex.
    VentBelowComplex([i32; 3]),
    /// No vent at all.
    MissingVents,
    /// A saturating condenser at or below the rotational complex.
    CondenserBelowComplex([i32; 3]),
}

impl TurbineFormationError {
    /// The line the controller's readout prints, in the jar's wording.
    #[must_use]
    pub fn reason(&self) -> String {
        match *self {
            Self::TooSmall { size } => format!(
                "Couldn't form, the structure is smaller than 5x3x5: {}x{}x{}.",
                size[0], size[1], size[2]
            ),
            Self::TooLarge => "Couldn't form, the structure is larger than 17x18x17.".to_owned(),
            Self::NotAShell([x, y, z]) => {
                format!("Couldn't form, invalid frame or wall block at {x},{y},{z}.")
            }
            Self::InvalidInner([x, y, z]) => {
                format!("Couldn't form, invalid inner block at {x},{y},{z}.")
            }
            Self::EvenLength => {
                "Couldn't form, width and length of structure must be odd.".to_owned()
            }
            Self::BadComplex([x, y, z]) => format!(
                "Couldn't form, found improperly placed Rotational Complex at {x}, {y}, {z}. \
                 Complex must be centered above Turbine Rotors."
            ),
            Self::MissingComplex => "Couldn't form, no Rotational Complex present.".to_owned(),
            Self::TooNarrow => {
                "Couldn't form, structure is too narrow to support turbine size.".to_owned()
            }
            Self::MissingCoils => "Couldn't form, no Electromagnetic Coils present.".to_owned(),
            Self::BadRotor([x, y, z]) => format!(
                "Couldn't form, found invalid Turbine Rotor at {x}, {y}, {z}. Turbine Rotors \
                 must be centered below Rotational Complex."
            ),
            Self::RotorsNotContiguous([x, y, z]) => {
                format!("Couldn't form, rotors are invalid (non-contiguous) at {x},{y},{z}.")
            }
            Self::NoBlades => {
                "Couldn't form, no blades are present on the Turbine Rotor.".to_owned()
            }
            Self::BadRotors([x, y, z]) => {
                format!("Couldn't form, invalid Turbine Rotor arrangement at {x},{y},{z}.")
            }
            Self::MalformedCoils => "Couldn't form, Electromagnetic Coil arrangement is \
                 malformed. Coils must be connected to Rotational Complex and adjacently \
                 connected."
                .to_owned(),
            Self::VentBelowComplex([x, y, z]) => format!(
                "Couldn't form, found a Turbine Vent below Pressure Disperser layer at \
                 {x}, {y}, {z}. Vents must be at or above vertical position of disperser layer."
            ),
            Self::MissingVents => "Couldn't form, no Turbine Vents present.".to_owned(),
            Self::CondenserBelowComplex([x, y, z]) => format!(
                "Couldn't form, found improperly placed Saturating Condenser at {x}, {y}, {z}. \
                 Saturating Condensers must be above Pressure Disperser layer."
            ),
        }
    }
}

/// A formed turbine's measured shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurbineShape {
    /// The lowest corner of the cuboid.
    pub min: [i32; 3],
    /// The highest corner of the cuboid.
    pub max: [i32; 3],
    /// The rotational complex's position (centred in x/z).
    pub complex: [i32; 3],
    /// Blades housed on the rotor stack.
    pub blades: i32,
    /// Connected electromagnetic coils.
    pub coils: i32,
    /// Turbine vents on the shell.
    pub vents: i32,
    /// Saturating condensers counted in the scan.
    pub condensers: i32,
    /// `length x width x rotor height`, the steam tank's volume base.
    pub lower_volume: i32,
}

impl TurbineShape {
    /// The cuboid's size along each axis.
    #[must_use]
    pub fn size(&self) -> [i32; 3] {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// The structure's length (x).
    #[must_use]
    pub fn length(&self) -> i32 {
        self.size()[0]
    }

    /// The structure's width (z).
    #[must_use]
    pub fn width(&self) -> i32 {
        self.size()[2]
    }

    /// The multiblock's volume: every shell block (`locations.size()`).
    #[must_use]
    pub fn volume(&self) -> i32 {
        let [x, y, z] = self.size();
        x * y * z - (x - 2) * (y - 2) * (z - 2)
    }

    /// `getDispersers`: the geometric disperser count of the plane at the
    /// complex's height, `(length - 2) x (width - 2) - 1`.
    #[must_use]
    pub fn dispersers(&self) -> i32 {
        (self.length() - 2) * (self.width() - 2) - 1
    }
}

/// The six axis directions, in vanilla's enumeration order.
const TURBINE_DIRECTIONS: [[i32; 3]; 6] = [
    [-1, 0, 0],
    [1, 0, 0],
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
];

/// Validate a candidate industrial turbine around `origin` (the clicked
/// casing).
///
/// The port's own formation protocol: the connected shell of casing/valve/vent
/// blocks is flooded from `origin`, its bounding box must be 5..17 along x/z
/// and 3..18 along y, every boundary position must be a shell block (edges
/// casing), every interior position air or a turbine machine block, and
/// `TurbineValidator.postcheck`'s rules then hold: odd length and width, one
/// rotational complex centred in x/z, a contiguous rotor stack under it, coils
/// connected to it, vents at or above it.
///
/// The pressure-disperser plane is not part of this port (the disperser is
/// the parent mod's block, which this package cannot register); its rule is
/// recorded as a gap in `notes.md`. The saturating condensers are counted and
/// each must sit above the rotational complex, as upstream.
///
/// # Errors
///
/// Every rule above has its own [`TurbineFormationError`].
pub fn turbine_validate<F>(origin: [i32; 3], at: F) -> Result<TurbineShape, TurbineFormationError>
where
    F: FnMut([i32; 3]) -> TurbineCell,
{
    let mut at = at;
    let mut seen: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::new();
    let mut queue: std::collections::VecDeque<[i32; 3]> = std::collections::VecDeque::new();
    if !at(origin).is_shell() {
        return Err(TurbineFormationError::NotAShell(origin));
    }
    seen.insert(origin);
    queue.push_back(origin);
    let mut min = origin;
    let mut max = origin;
    while let Some(pos) = queue.pop_front() {
        for [dx, dy, dz] in TURBINE_DIRECTIONS {
            let next = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
            if seen.contains(&next) || !at(next).is_shell() {
                continue;
            }
            let mut next_min = min;
            let mut next_max = max;
            for axis in 0..3 {
                next_min[axis] = min[axis].min(next[axis]);
                next_max[axis] = max[axis].max(next[axis]);
                let limit = if axis == 1 {
                    TURBINE_MAX_HEIGHT
                } else {
                    TURBINE_MAX_LENGTH
                };
                if next_max[axis] - next_min[axis] + 1 > limit {
                    return Err(TurbineFormationError::TooLarge);
                }
            }
            seen.insert(next);
            queue.push_back(next);
            min = next_min;
            max = next_max;
        }
        if seen.len() > (TURBINE_MAX_LENGTH * TURBINE_MAX_LENGTH * TURBINE_MAX_HEIGHT) as usize {
            return Err(TurbineFormationError::TooLarge);
        }
    }
    let size = [
        max[0] - min[0] + 1,
        max[1] - min[1] + 1,
        max[2] - min[2] + 1,
    ];
    if size[0] < TURBINE_MIN_LENGTH || size[2] < TURBINE_MIN_LENGTH || size[1] < TURBINE_MIN_HEIGHT
    {
        return Err(TurbineFormationError::TooSmall { size });
    }
    let mut complexes: Vec<[i32; 3]> = Vec::new();
    let mut rotors: std::collections::BTreeMap<[i32; 3], i32> = std::collections::BTreeMap::new();
    let mut coils: std::collections::BTreeSet<[i32; 3]> = std::collections::BTreeSet::new();
    let mut vents: Vec<[i32; 3]> = Vec::new();
    let mut condensers: Vec<[i32; 3]> = Vec::new();
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                let cell = at(pos);
                if turbine_is_boundary(min, max, pos) {
                    let ok = if turbine_is_edge(min, max, pos) {
                        cell.is_frame()
                    } else {
                        cell.is_shell()
                    };
                    if !ok {
                        return Err(TurbineFormationError::NotAShell(pos));
                    }
                    if cell == TurbineCell::Vent {
                        vents.push(pos);
                    }
                } else {
                    if !cell.is_inner_ok() {
                        return Err(TurbineFormationError::InvalidInner(pos));
                    }
                    match cell {
                        TurbineCell::Rotor { blades } => {
                            rotors.insert(pos, blades.clamp(0, TURBINE_BLADES_PER_ROTOR));
                        }
                        TurbineCell::Complex => complexes.push(pos),
                        TurbineCell::Coil => {
                            coils.insert(pos);
                        }
                        TurbineCell::Condenser => condensers.push(pos),
                        _ => {}
                    }
                }
            }
        }
    }
    let length = size[0];
    let width = size[2];
    if length % 2 == 0 || width % 2 == 0 {
        return Err(TurbineFormationError::EvenLength);
    }
    let center_x = min[0] + (length - 1) / 2;
    let center_z = min[2] + (width - 1) / 2;
    let complex = match complexes.as_slice() {
        [one] if one[0] == center_x && one[2] == center_z => *one,
        [one, ..] => return Err(TurbineFormationError::BadComplex(*one)),
        [] => return Err(TurbineFormationError::MissingComplex),
    };
    if let Some(rotor) = rotors
        .keys()
        .find(|pos| pos[0] != center_x || pos[2] != center_z)
    {
        return Err(TurbineFormationError::BadRotor(*rotor));
    }
    let rotor_span = complex[1] - min[1] + 1;
    let inner_radius = (length.min(width) - 3) / 2;
    if inner_radius < rotor_span / 4 {
        return Err(TurbineFormationError::TooNarrow);
    }
    if coils.is_empty() {
        return Err(TurbineFormationError::MissingCoils);
    }
    // Every saturating condenser is above the complex (upstream allows them at
    // the complex's height or higher; `<=` fails).
    for &pos in &condensers {
        if pos[1] <= complex[1] {
            return Err(TurbineFormationError::CondenserBelowComplex(pos));
        }
    }
    let mut turbine_height = 0_i32;
    let mut blades = 0_i32;
    let mut y = complex[1] - 1;
    while y > min[1] {
        let pos = [center_x, y, center_z];
        let Some(housed) = rotors.remove(&pos) else {
            return Err(TurbineFormationError::RotorsNotContiguous(pos));
        };
        turbine_height += 1;
        blades += housed;
        y -= 1;
    }
    if let Some(left) = rotors.keys().next() {
        return Err(TurbineFormationError::BadRotors(*left));
    }
    if blades == 0 {
        return Err(TurbineFormationError::NoBlades);
    }
    let connected = explore_coils(complex, min, max, &mut at);
    let coils_found = i32::try_from(coils.len()).unwrap_or(i32::MAX);
    if coils_found > connected {
        return Err(TurbineFormationError::MalformedCoils);
    }
    if vents.is_empty() {
        return Err(TurbineFormationError::MissingVents);
    }
    if let Some(below) = vents.iter().find(|pos| pos[1] < complex[1]) {
        return Err(TurbineFormationError::VentBelowComplex(*below));
    }
    let vents_found = i32::try_from(vents.len()).unwrap_or(i32::MAX);
    let condensers_found = i32::try_from(condensers.len()).unwrap_or(i32::MAX);
    Ok(TurbineShape {
        min,
        max,
        complex,
        blades,
        coils: connected,
        vents: vents_found,
        condensers: condensers_found,
        lower_volume: length * width * turbine_height,
    })
}

/// `FormationProtocol.explore` from the cell above the complex: the connected
/// component of electromagnetic coils, bounded by the turbine box.
fn explore_coils<F>(complex: [i32; 3], min: [i32; 3], max: [i32; 3], at: &mut F) -> i32
where
    F: FnMut([i32; 3]) -> TurbineCell,
{
    let start = [complex[0], complex[1] + 1, complex[2]];
    if at(start) != TurbineCell::Coil {
        return 0;
    }
    let mut seen: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::new();
    let mut queue: std::collections::VecDeque<[i32; 3]> = std::collections::VecDeque::new();
    seen.insert(start);
    queue.push_back(start);
    while let Some(pos) = queue.pop_front() {
        for [dx, dy, dz] in TURBINE_DIRECTIONS {
            let next = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
            if next[0] < min[0]
                || next[0] > max[0]
                || next[1] < min[1]
                || next[1] > max[1]
                || next[2] < min[2]
                || next[2] > max[2]
            {
                continue;
            }
            if seen.contains(&next) || at(next) != TurbineCell::Coil {
                continue;
            }
            seen.insert(next);
            queue.push_back(next);
        }
    }
    i32::try_from(seen.len()).unwrap_or(i32::MAX)
}

/// What one turbine tick measured, for the readout.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TurbineTick {
    /// Steam spent this tick (mB), upstream's `clientFlow`.
    pub flow: i64,
    /// FE made this tick, upstream's inserted `energyMultiplier x rate`.
    pub production: i64,
    /// Water returned to the vent tank this tick (0 without condensers).
    pub water: i64,
}

/// A formed turbine's saved state (the controller's multiblock data).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Turbine {
    /// Whether a formation scan last succeeded.
    pub formed: bool,
    /// The formed cuboid's corners.
    pub min: [i32; 3],
    pub max: [i32; 3],
    /// The rotational complex's position.
    pub complex: [i32; 3],
    /// Blades, coils, vents and condensers from the scan.
    pub blades: i32,
    pub coils: i32,
    pub vents: i32,
    pub condensers: i32,
    /// The volume base of the steam tank.
    pub lower_volume: i32,
    /// Steam (mB), upstream's chemical tank.
    pub steam: i64,
    /// Stored FE, upstream's energy container.
    pub energy: i64,
    /// Water in the vent tank (mB).
    pub water: i64,
    /// The last tick's flow and production.
    pub flow: i64,
    pub production: i64,
}

impl Turbine {
    /// An unformed turbine.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adopt a formed shape: the shell count sets the energy capacity and the
    /// lower volume the steam capacity; contents are clamped into them.
    pub fn form(&mut self, shape: TurbineShape) {
        self.formed = true;
        self.min = shape.min;
        self.max = shape.max;
        self.complex = shape.complex;
        self.blades = shape.blades;
        self.coils = shape.coils;
        self.vents = shape.vents;
        self.condensers = shape.condensers;
        self.lower_volume = shape.lower_volume;
        self.steam = self.steam.clamp(0, self.steam_capacity());
        self.energy = self.energy.clamp(0, self.energy_capacity());
        self.water = self.water.clamp(0, self.vent_capacity());
    }

    /// Lose the structure: no more conversion until it forms again.
    pub fn unform(&mut self) {
        self.formed = false;
        self.flow = 0;
        self.production = 0;
    }

    /// The formed size along each axis, or zero when unformed.
    #[must_use]
    pub fn size(&self) -> [i32; 3] {
        if !self.formed {
            return [0; 3];
        }
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// The structure's length (x) and width (z).
    #[must_use]
    pub fn length(&self) -> i32 {
        self.size()[0]
    }

    #[must_use]
    pub fn width(&self) -> i32 {
        self.size()[2]
    }

    /// The shell block count, `locations.size()`.
    #[must_use]
    pub fn volume(&self) -> i32 {
        if !self.formed {
            return 0;
        }
        let [x, y, z] = self.size();
        x * y * z - (x - 2) * (y - 2) * (z - 2)
    }

    /// `getDispersers`: `(length - 2) x (width - 2) - 1`, 0 when unformed
    /// (upstream only asks a formed multiblock).
    #[must_use]
    pub fn dispersers(&self) -> i32 {
        if !self.formed {
            return 0;
        }
        (self.length() - 2) * (self.width() - 2) - 1
    }

    /// `getSteamCapacity`: `lowerVolume x chemicalPerTank`.
    #[must_use]
    pub fn steam_capacity(&self) -> i64 {
        i64::from(self.lower_volume) * TURBINE_CHEMICAL_PER_TANK
    }

    /// `getEnergyCapacity`: `volume x energyCapacityPerVolume`.
    #[must_use]
    pub fn energy_capacity(&self) -> i64 {
        i64::from(self.volume()) * TURBINE_ENERGY_CAPACITY_PER_VOLUME
    }

    /// The vent tank's capacity: `condensers x condenserRate` when formed.
    #[must_use]
    pub fn vent_capacity(&self) -> i64 {
        i64::from(self.condensers) * i64::from(TURBINE_CONDENSER_RATE)
    }

    /// The FE a mB of steam makes:
    /// `(maxEnergyPerSteam / MAX_BLADES) x min(blades, coils x bladesPerCoil)`.
    #[must_use]
    pub fn energy_multiplier(&self) -> f64 {
        (TURBINE_MAX_ENERGY_PER_STEAM / f64::from(TURBINE_MAX_BLADES))
            * f64::from(
                self.blades
                    .min(self.coils.saturating_mul(TURBINE_BLADES_PER_COIL)),
            )
    }

    /// The steam rate the structure can pass at full steam:
    /// `min(lowerVolume x dispersers x disperserFlow, vents x ventFlow)`.
    #[must_use]
    pub fn max_flow_rate(&self) -> f64 {
        (f64::from(self.lower_volume)
            * f64::from(self.dispersers())
            * TURBINE_DISPERSER_CHEMICAL_FLOW)
            .min(f64::from(self.vents) * TURBINE_VENT_CHEMICAL_FLOW)
    }

    /// The FE a tick could make at full steam and an empty buffer.
    #[must_use]
    pub fn max_production(&self) -> i64 {
        (self.energy_multiplier() * self.max_flow_rate()) as i64
    }

    /// Fill the steam tank, clamped to its capacity. Answers what is stored.
    pub fn set_steam(&mut self, mb: i64) -> i64 {
        self.steam = mb.clamp(0, self.steam_capacity());
        self.steam
    }

    /// Move the vent tank's water into one vent's tank, up to `room` mB (the
    /// room that vent block entity has). Answers what moved.
    ///
    /// Upstream's vents expose the multiblock's one vent tank to pipes. Here
    /// each vent is its own tank, so the controller hands its water over every
    /// tick and the vent emits it; a negative room moves nothing.
    pub fn vent_out(&mut self, room: i64) -> i64 {
        let moved = self.water.clamp(0, room.max(0));
        self.water -= moved;
        moved
    }

    /// One server tick: the jar's `TurbineMultiblockData.tick` conversion.
    ///
    /// Upstream's chemical and energy containers are the saved `steam` and
    /// `energy` here; the vent tank's water is `water` (0 without condensers).
    pub fn tick(&mut self) -> TurbineTick {
        if !self.formed {
            self.flow = 0;
            self.production = 0;
            return TurbineTick::default();
        }
        let energy_needed = self.energy_capacity() - self.energy;
        let stored = self.steam;
        let mut flow = 0_i64;
        let mut production = 0_i64;
        let mut water = 0_i64;
        if stored > 0 && energy_needed > 0 {
            let multiplier = self.energy_multiplier();
            if multiplier >= TURBINE_ROTATION_EPSILON {
                let capacity = self.steam_capacity();
                let proportion = if capacity > 0 {
                    stored as f64 / capacity as f64
                } else {
                    0.0
                };
                let rate_cap = self.max_flow_rate();
                let rate = (stored as f64)
                    .min(rate_cap)
                    .min(energy_needed as f64 / multiplier)
                    * proportion;
                flow = rate as i64;
                if flow > 0 {
                    production = ((multiplier * rate) as i64).min(energy_needed);
                    self.energy += production;
                    self.steam -= flow;
                    let vent_room = self.vent_capacity();
                    let room = vent_room.saturating_sub(self.water);
                    water = (rate as i64).clamp(0, vent_room).min(room);
                    self.water += water;
                }
            }
        }
        self.flow = flow;
        self.production = production;
        TurbineTick {
            flow,
            production,
            water,
        }
    }
}

// ---- Fusion Reactor (the multiblock) ----

/// The fusion reactor's fixed edge: `FusionReactorValidator`'s minimum and
/// maximum bounds are both `VoxelCuboid(5, 5, 5)`.
pub const FUSION_SIZE: i32 = 5;

/// The controller's offset from the cuboid's minimum corner: the top face
/// centre (`(min.x + 2, max.y, min.z + 2)` in the validator).
pub const FUSION_CONTROLLER_OFFSET: [i32; 3] = [2, 4, 2];

/// `FusionReactorMultiblockData.burnTemperature`: the plasma must reach this
/// before D-T fuel burns.
pub const FUSION_BURN_TEMPERATURE: f64 = 100_000_000.0;

/// `burnRatio` (1).
pub const FUSION_BURN_RATIO: f64 = 1.0;

/// `plasmaHeatCapacity` (100).
pub const FUSION_PLASMA_HEAT_CAPACITY: f64 = 100.0;

/// `plasmaCaseConductivity` (0.2).
pub const FUSION_PLASMA_CASE_CONDUCTIVITY: f64 = 0.2;

/// `energyPerFusionFuel` default `10,000,000` J a mB.
pub const FUSION_ENERGY_PER_FUEL: f64 = 10_000_000.0;

/// `fusionThermocoupleEfficiency` default `0.05`: the share of the casing's
/// air heat that becomes FE.
pub const FUSION_THERMOCOUPLE_EFFICIENCY: f64 = 0.05;

/// `fusionCasingThermalConductivity` default `0.1`.
pub const FUSION_CASING_THERMAL_CONDUCTIVITY: f64 = 0.1;

/// `fusionWaterHeatingRatio` default `0.3`.
pub const FUSION_WATER_HEATING_RATIO: f64 = 0.3;

/// `fusionFuelCapacity` default `1,000` mB for each chemical tank.
pub const FUSION_FUEL_CAPACITY: i64 = 1_000;

/// `fusionEnergyCapacity` default `1,000,000,000` FE.
pub const FUSION_ENERGY_CAPACITY: i64 = 1_000_000_000;

/// `fusionWaterPerInjection` default `1,000,000` mB: water capacity a unit of
/// injection rate adds.
pub const FUSION_WATER_PER_INJECTION: i64 = 1_000_000;

/// `fusionSteamPerInjection` default `100,000,000` mB.
pub const FUSION_STEAM_PER_INJECTION: i64 = 100_000_000;

/// `injectionRate` default `2`.
pub const FUSION_DEFAULT_INJECTION_RATE: i32 = 2;

/// `FusionReactorMultiblockData.MAX_INJECTION`: the GUI's cap on the rate.
pub const FUSION_MAX_INJECTION: i32 = 98;

/// `HeatUtils.getSteamEnergyEfficiency()` (0.2).
pub const FUSION_STEAM_ENERGY_EFFICIENCY: f64 = 0.2;

/// `HeatUtils.getWaterThermalEnthalpy()`: `maxEnergyPerSteam`, default 10.
pub const FUSION_WATER_THERMAL_ENTHALPY: f64 = 10.0;

/// `Mth.EPSILON`: heat transfers below this are skipped and the pending heat
/// carries to the next tick (`BasicHeatCapacitor.update`).
pub const FUSION_EPSILON: f64 = 1.0e-5;

/// The per-face 5x5 wall grid (`FusionReactorValidator.ALLOWED_GRID`):
/// 0 = IGNORED, 1 = FRAME, 2 = OTHER (any casing).
const FUSION_ALLOWED_GRID: [[u8; 5]; 5] = [
    [0, 0, 1, 0, 0],
    [0, 1, 2, 1, 0],
    [1, 2, 2, 2, 1],
    [0, 1, 2, 1, 0],
    [0, 0, 1, 0, 0],
];

/// One cell of a candidate fusion reactor, as the validator sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FusionCell {
    /// Nothing (the interior).
    Air,
    /// `mekanismgenerators:fusion_reactor_frame`.
    Frame,
    /// `mekanismgenerators:fusion_reactor_port`.
    Port,
    /// `mekanismgenerators:fusion_reactor_controller`.
    Controller,
    /// `mekanismgenerators:laser_focus_matrix`.
    Laser,
    /// Anything else in the level.
    Foreign,
}

impl FusionCell {
    /// Whether it is one of the reactor's own shell blocks (`getCasingType`
    /// FRAME/VALVE/OTHER).
    fn is_shell(self) -> bool {
        matches!(
            self,
            Self::Frame | Self::Port | Self::Controller | Self::Laser
        )
    }

    /// Whether it may stand where the grid requires a frame
    /// (`StructureRequirement.FRAME`).
    fn is_frame(self) -> bool {
        self == Self::Frame
    }
}

/// Why a candidate fusion reactor did not form, mirroring the jar's multiblock
/// lang keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FusionFormationError {
    /// The connected shell is not exactly 5x5x5.
    WrongSize { size: [i32; 3] },
    /// A wall block where the grid requires a casing.
    NotAShell([i32; 3]),
    /// A wall block where the grid requires the frame.
    InvalidFrame([i32; 3]),
    /// A position inside the box that is not air.
    InvalidInner([i32; 3]),
    /// No controller at the top face centre.
    NoController,
    /// A controller away from the top face centre.
    ControllerConflict([i32; 3]),
}

impl FusionFormationError {
    /// The line the controller's readout prints, in the jar's wording.
    #[must_use]
    pub fn reason(&self) -> String {
        match *self {
            Self::WrongSize { size } => format!(
                "Couldn't form, the Fusion Reactor must be exactly 5x5x5: {}x{}x{}.",
                size[0], size[1], size[2]
            ),
            Self::NotAShell([x, y, z]) | Self::InvalidFrame([x, y, z]) => {
                format!("Couldn't create frame, invalid block at {x},{y},{z}.")
            }
            Self::InvalidInner([x, y, z]) => {
                format!("Inner structure contains an illegal block located at {x},{y},{z}.")
            }
            Self::NoController => "Couldn't form, no controller found.".to_owned(),
            Self::ControllerConflict([x, y, z]) => {
                format!("Controller conflict: found extra controller at {x},{y},{z}.")
            }
        }
    }
}

/// A formed fusion reactor's measured shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FusionShape {
    /// The lowest corner of the cuboid.
    pub min: [i32; 3],
    /// The highest corner of the cuboid.
    pub max: [i32; 3],
    /// The controller's position (the top face centre).
    pub controller: [i32; 3],
    /// Port blocks on the shell.
    pub ports: i32,
    /// Laser focus matrix blocks on the shell.
    pub lasers: i32,
}

impl FusionShape {
    /// The cuboid's size along each axis.
    #[must_use]
    pub fn size(&self) -> [i32; 3] {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// The multiblock's volume: every shell block (`locations.size()`).
    #[must_use]
    pub fn volume(&self) -> i32 {
        let [x, y, z] = self.size();
        x * y * z - (x - 2) * (y - 2) * (z - 2)
    }
}

/// The six axis directions, in vanilla's enumeration order.
const FUSION_DIRECTIONS: [[i32; 3]; 6] = [
    [-1, 0, 0],
    [1, 0, 0],
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
];

/// The wall requirement for `pos` on the shell of the box starting at `min`,
/// following upstream's side priority (x, then z, then y) and the h/v mapping
/// of `Structure.Axis`.
fn fusion_wall_requirement(min: [i32; 3], pos: [i32; 3]) -> u8 {
    let last = FUSION_SIZE - 1;
    let (h, v) = if pos[0] == min[0] || pos[0] == min[0] + last {
        // X axis: horizontal z, vertical y.
        (pos[2] - min[2], pos[1] - min[1])
    } else if pos[2] == min[2] || pos[2] == min[2] + last {
        // Z axis: horizontal x, vertical y.
        (pos[0] - min[0], pos[1] - min[1])
    } else {
        // Y axis: horizontal x, vertical z.
        (pos[0] - min[0], pos[2] - min[2])
    };
    FUSION_ALLOWED_GRID[h as usize][v as usize]
}

/// Validate a candidate fusion reactor around `origin` (the clicked shell
/// block).
///
/// The port's own formation protocol: the connected shell of the reactor's
/// blocks is flooded from `origin`, its bounding box must be exactly 5x5x5,
/// every boundary position must satisfy the per-face wall grid (frame,
/// casing or ignored), the top face centre must be the only controller, and
/// the interior must be air (`FusionReactorValidator`).
///
/// # Errors
///
/// Every rule above has its own [`FusionFormationError`].
pub fn fusion_validate<F>(origin: [i32; 3], at: F) -> Result<FusionShape, FusionFormationError>
where
    F: Fn([i32; 3]) -> FusionCell,
{
    use std::collections::{HashSet, VecDeque};
    if !at(origin).is_shell() {
        return Err(FusionFormationError::NotAShell(origin));
    }
    let mut seen: HashSet<[i32; 3]> = HashSet::new();
    let mut queue: VecDeque<[i32; 3]> = VecDeque::new();
    seen.insert(origin);
    queue.push_back(origin);
    let (mut min, mut max) = (origin, origin);
    while let Some(pos) = queue.pop_front() {
        for [dx, dy, dz] in FUSION_DIRECTIONS {
            let next = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
            if seen.contains(&next) || !at(next).is_shell() {
                continue;
            }
            let mut next_min = min;
            let mut next_max = max;
            for axis in 0..3 {
                next_min[axis] = min[axis].min(next[axis]);
                next_max[axis] = max[axis].max(next[axis]);
                let size = [
                    next_max[0] - next_min[0] + 1,
                    next_max[1] - next_min[1] + 1,
                    next_max[2] - next_min[2] + 1,
                ];
                if next_max[axis] - next_min[axis] + 1 > FUSION_SIZE {
                    return Err(FusionFormationError::WrongSize { size });
                }
            }
            seen.insert(next);
            queue.push_back(next);
            min = next_min;
            max = next_max;
        }
    }
    let size = [
        max[0] - min[0] + 1,
        max[1] - min[1] + 1,
        max[2] - min[2] + 1,
    ];
    if size != [FUSION_SIZE; 3] {
        return Err(FusionFormationError::WrongSize { size });
    }
    let expected_controller = [
        min[0] + FUSION_CONTROLLER_OFFSET[0],
        max[1],
        min[2] + FUSION_CONTROLLER_OFFSET[2],
    ];
    let mut ports = 0;
    let mut lasers = 0;
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                let cell = at(pos);
                let boundary = (0..3).any(|axis| pos[axis] == min[axis] || pos[axis] == max[axis]);
                if !boundary {
                    if cell != FusionCell::Air {
                        return Err(FusionFormationError::InvalidInner(pos));
                    }
                    continue;
                }
                // Upstream's controller checks run before the casing-type one,
                // for every shell position: a missing controller at the
                // expected spot, or any controller elsewhere, is the failure.
                if pos == expected_controller {
                    if cell != FusionCell::Controller {
                        return Err(FusionFormationError::NoController);
                    }
                } else if cell == FusionCell::Controller {
                    return Err(FusionFormationError::ControllerConflict(pos));
                }
                match fusion_wall_requirement(min, pos) {
                    0 => {}
                    1 => {
                        if !cell.is_frame() {
                            return Err(FusionFormationError::InvalidFrame(pos));
                        }
                    }
                    _ => {
                        if !cell.is_shell() {
                            return Err(FusionFormationError::NotAShell(pos));
                        }
                    }
                }
                match cell {
                    FusionCell::Port => ports += 1,
                    FusionCell::Laser => lasers += 1,
                    _ => {}
                }
            }
        }
    }
    Ok(FusionShape {
        min,
        max,
        controller: expected_controller,
        ports,
        lasers,
    })
}

/// What one fusion tick measured, for the readout.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FusionTick {
    /// D-T fuel burned this tick (mB).
    pub burned: i64,
    /// Steam made this tick (mB).
    pub steam: i64,
    /// FE made by the thermocouple this tick.
    pub energy: i64,
}

/// A formed fusion reactor's saved state (the controller's multiblock data).
///
/// The chemical tanks (deuterium, tritium, D-T fuel, steam) are saved values
/// (the pin has no chemical capability), the water tank is the port block's
/// real `horizon:fluids` tank, and the heat is upstream's plasma and casing
/// temperatures as saved doubles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fusion {
    /// Whether a formation scan last succeeded.
    pub formed: bool,
    /// The formed cuboid's corners.
    pub min: [i32; 3],
    pub max: [i32; 3],
    /// The controller's position.
    pub controller: [i32; 3],
    /// Ports and laser focus matrices from the scan.
    pub ports: i32,
    pub lasers: i32,
    /// The plasma temperature (K), upstream's `plasmaTemperature`.
    pub plasma: f64,
    /// The casing temperature (K), the heat capacitor's temperature.
    pub case: f64,
    /// The temperatures the previous tick ended at (`lastPlasmaTemperature`,
    /// `lastCaseTemperature`).
    pub last_plasma: f64,
    pub last_case: f64,
    /// Heat queued on the casing capacitor, applied once it exceeds
    /// `FUSION_EPSILON` (`BasicHeatCapacitor.heatToHandle`).
    pub case_pending: f64,
    /// Whether D-T fuel is reacting.
    pub burning: bool,
    /// Injection rate (even, 0..=98).
    pub rate: i32,
    /// Deuterium, tritium and D-T fuel tanks (mB).
    pub deuterium: i64,
    pub tritium: i64,
    pub fuel: i64,
    /// Steam made (mB).
    pub steam: i64,
    /// Water in the reactor's tank (mB), drained from the ports.
    pub water: i64,
    /// Stored FE.
    pub energy: i64,
    /// The last tick's burned fuel.
    pub last_burned: i64,
    /// The last tick's measurements, for the readout.
    pub burn_tick: i64,
    pub steam_tick: i64,
    pub energy_tick: i64,
}

impl Default for Fusion {
    fn default() -> Self {
        Self {
            formed: false,
            min: [0; 3],
            max: [0; 3],
            controller: [0; 3],
            ports: 0,
            lasers: 0,
            plasma: AMBIENT_TEMPERATURE,
            case: AMBIENT_TEMPERATURE,
            last_plasma: AMBIENT_TEMPERATURE,
            last_case: AMBIENT_TEMPERATURE,
            case_pending: 0.0,
            burning: false,
            rate: FUSION_DEFAULT_INJECTION_RATE,
            deuterium: 0,
            tritium: 0,
            fuel: 0,
            steam: 0,
            water: 0,
            energy: 0,
            last_burned: 0,
            burn_tick: 0,
            steam_tick: 0,
            energy_tick: 0,
        }
    }
}

impl Fusion {
    /// An unformed reactor at ambient temperature.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adopt a formed shape; contents are clamped into their capacities.
    pub fn form(&mut self, shape: FusionShape) {
        self.formed = true;
        self.min = shape.min;
        self.max = shape.max;
        self.controller = shape.controller;
        self.ports = shape.ports;
        self.lasers = shape.lasers;
        self.fuel = self.fuel.clamp(0, FUSION_FUEL_CAPACITY);
        self.water = self.water.clamp(0, self.max_water());
        self.steam = self.steam.clamp(0, self.max_steam());
        self.energy = self.energy.clamp(0, FUSION_ENERGY_CAPACITY);
    }

    /// Lose the structure: the reaction stops until it forms again.
    pub fn unform(&mut self) {
        self.formed = false;
        self.burning = false;
        self.burn_tick = 0;
        self.steam_tick = 0;
        self.energy_tick = 0;
    }

    /// The formed size along each axis, or zero when unformed.
    #[must_use]
    pub fn size(&self) -> [i32; 3] {
        if !self.formed {
            return [0; 3];
        }
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// The reactor's water capacity: `injectionRate x waterPerInjection`.
    #[must_use]
    pub fn max_water(&self) -> i64 {
        i64::from(self.rate) * FUSION_WATER_PER_INJECTION
    }

    /// The steam tank's capacity: `injectionRate x steamPerInjection`.
    #[must_use]
    pub fn max_steam(&self) -> i64 {
        i64::from(self.rate) * FUSION_STEAM_PER_INJECTION
    }

    /// Set the injection rate, clamped even into `0..=MAX_INJECTION`
    /// (`setInjectionRate` through the packet's clamp), and re-clamp the tanks
    /// it sizes. Answers the rate now set.
    pub fn set_rate(&mut self, rate: i32) -> i32 {
        let clamped = rate.clamp(0, FUSION_MAX_INJECTION);
        self.rate = clamped - clamped.rem_euclid(2);
        self.water = self.water.clamp(0, self.max_water());
        self.steam = self.steam.clamp(0, self.max_steam());
        self.rate
    }

    /// `addTemperatureFromEnergyInput`: the laser focus matrix's energy heats
    /// the plasma by `energy / 100`, tenfold while the reaction is not running.
    pub fn add_laser_energy(&mut self, energy: i64) {
        let factor = if self.burning { 1.0 } else { 10.0 };
        self.plasma += energy as f64 / FUSION_PLASMA_HEAT_CAPACITY * factor;
    }

    /// The hohlraum's effect (`vaporiseHohlraum`): only above the burn
    /// temperature, insert D-T fuel and start the reaction. Answers whether it
    /// ignited.
    pub fn ignite(&mut self, amount: i64) -> bool {
        if self.plasma < FUSION_BURN_TEMPERATURE {
            return false;
        }
        self.fuel = (self.fuel + amount).clamp(0, FUSION_FUEL_CAPACITY);
        self.burning = true;
        true
    }

    /// Add water to the reactor's tank, clamped to its capacity. Answers the
    /// amount now stored.
    pub fn add_water(&mut self, amount: i64) -> i64 {
        self.water = (self.water + amount).clamp(0, self.max_water());
        self.water
    }

    /// One server tick: upstream's `FusionReactorMultiblockData.tick` order.
    pub fn tick(&mut self, ambient: f64) -> FusionTick {
        if !self.formed {
            self.burn_tick = 0;
            self.steam_tick = 0;
            self.energy_tick = 0;
            return FusionTick::default();
        }
        let mut fuel_burned = 0;
        if self.plasma >= FUSION_BURN_TEMPERATURE {
            if self.burning {
                self.inject_fuel();
                fuel_burned = self.burn_fuel();
                if fuel_burned == 0 {
                    self.burning = false;
                }
            }
        } else {
            self.burning = false;
        }
        self.last_burned = fuel_burned;
        let (steam, energy) = self.transfer_heat(ambient);
        self.last_plasma = self.plasma;
        self.last_case = self.case;
        self.burn_tick = fuel_burned;
        self.steam_tick = steam;
        self.energy_tick = energy;
        FusionTick {
            burned: fuel_burned,
            steam,
            energy,
        }
    }

    /// `injectFuel`: turn deuterium and tritium into D-T fuel, an even amount
    /// bounded by the fuel tank's room, the tanks and the injection rate.
    fn inject_fuel(&mut self) {
        let needed = FUSION_FUEL_CAPACITY - self.fuel;
        let available = 2 * self.deuterium.min(self.tritium);
        let mut to_inject = needed.min(available).min(i64::from(self.rate));
        to_inject -= to_inject.rem_euclid(2);
        let injecting = to_inject / 2;
        self.deuterium -= injecting;
        self.tritium -= injecting;
        self.fuel += to_inject;
    }

    /// `burnFuel`: burn as much fuel as the plasma last read above the burn
    /// temperature, and feed the plasma `energyPerFusionFuel` a mB.
    fn burn_fuel(&mut self) -> i64 {
        let burned = ((self.last_plasma - FUSION_BURN_TEMPERATURE) * FUSION_BURN_RATIO)
            .clamp(0.0, self.fuel as f64) as i64;
        self.fuel -= burned;
        self.plasma += FUSION_ENERGY_PER_FUEL * burned as f64 / FUSION_PLASMA_HEAT_CAPACITY;
        burned
    }

    /// `transferHeat`: plasma to casing, casing to water (steam), casing to
    /// air (the thermocouple's FE). The ports' heat handlers are not carried
    /// (no heat capability), so upstream's environment loss through them is 0.
    fn transfer_heat(&mut self, ambient: f64) -> (i64, i64) {
        let last_plasma = self.last_plasma;
        let last_case = self.last_case;
        let mut queued = 0.0;
        let plasma_case = FUSION_PLASMA_CASE_CONDUCTIVITY * (last_plasma - last_case);
        if plasma_case.abs() > FUSION_EPSILON {
            self.plasma -= plasma_case / FUSION_PLASMA_HEAT_CAPACITY;
            queued += plasma_case;
        }
        let mut steam = 0;
        let case_water = FUSION_WATER_HEATING_RATIO * (last_case - ambient);
        if case_water.abs() > FUSION_EPSILON {
            let mut vaporize = (FUSION_STEAM_ENERGY_EFFICIENCY * case_water
                / FUSION_WATER_THERMAL_ENTHALPY) as i64;
            vaporize = vaporize.min(self.water).min(self.max_steam() - self.steam);
            if vaporize > 0 {
                self.water -= vaporize;
                self.steam += vaporize;
                steam = vaporize;
                queued -= vaporize as f64 * FUSION_WATER_THERMAL_ENTHALPY
                    / FUSION_STEAM_ENERGY_EFFICIENCY;
            }
        }
        let case_air = FUSION_CASING_THERMAL_CONDUCTIVITY * (last_case - ambient);
        let mut energy = 0;
        if case_air.abs() > FUSION_EPSILON {
            queued -= case_air;
            let made = (case_air * FUSION_THERMOCOUPLE_EFFICIENCY) as i64;
            if made > 0 {
                energy = made.min(FUSION_ENERGY_CAPACITY - self.energy).max(0);
                self.energy += energy;
            }
        }
        // BasicHeatCapacitor.update: the queued heat is applied only once it
        // exceeds the epsilon, otherwise it carries to the next tick.
        self.case_pending += queued;
        if self.case_pending != 0.0 && self.case_pending.abs() > FUSION_EPSILON {
            self.case += self.case_pending;
            self.case_pending = 0.0;
        }
        (steam, energy)
    }
}

#[cfg(test)]
mod turbine_tests {
    use super::*;
    use std::collections::HashMap;

    /// A cell map for the validator tests: every boundary position of
    /// `min..=max` is casing unless a test overrides it; unlisted positions
    /// read as air.
    fn turbine(
        min: [i32; 3],
        max: [i32; 3],
        cells: &[([i32; 3], TurbineCell)],
    ) -> impl Fn([i32; 3]) -> TurbineCell + use<> {
        let mut map: HashMap<[i32; 3], TurbineCell> = HashMap::new();
        for x in min[0]..=max[0] {
            for y in min[1]..=max[1] {
                for z in min[2]..=max[2] {
                    let pos = [x, y, z];
                    if turbine_is_boundary(min, max, pos) {
                        map.insert(pos, TurbineCell::Casing);
                    }
                }
            }
        }
        for (pos, cell) in cells {
            map.insert(*pos, *cell);
        }
        move |pos| map.get(&pos).copied().unwrap_or(TurbineCell::Air)
    }

    /// The minimal valid turbine: a 5x5x5 shell from [0,0,0] to [4,4,4], the
    /// rotational complex at the centre [2,2,2], one rotor under it, one coil
    /// over it and a vent on a wall at the complex's height, plus the test's
    /// extra cells (a condenser, a misplaced machine block).
    fn minimal_with(extra: &[([i32; 3], TurbineCell)]) -> impl Fn([i32; 3]) -> TurbineCell + use<> {
        let mut cells = vec![
            ([2, 2, 2], TurbineCell::Complex),
            ([2, 1, 2], TurbineCell::Rotor { blades: 2 }),
            ([2, 3, 2], TurbineCell::Coil),
            ([0, 2, 2], TurbineCell::Vent),
        ];
        cells.extend_from_slice(extra);
        turbine([0, 0, 0], [4, 4, 4], &cells)
    }

    /// The minimal valid turbine with no extra cells.
    fn minimal() -> impl Fn([i32; 3]) -> TurbineCell {
        minimal_with(&[])
    }

    #[test]
    fn a_valid_minimal_turbine_forms_with_its_shape_and_parts() {
        let shape = turbine_validate([0, 0, 0], minimal()).expect("the minimal turbine forms");
        assert_eq!(shape.min, [0, 0, 0]);
        assert_eq!(shape.max, [4, 4, 4]);
        assert_eq!(shape.size(), [5, 5, 5]);
        assert_eq!(shape.complex, [2, 2, 2]);
        assert_eq!(shape.blades, 2, "one rotor houses two blades");
        assert_eq!(shape.coils, 1);
        assert_eq!(shape.vents, 1);
        assert_eq!(shape.lower_volume, 25, "5 x 5 x one rotor high");
        assert_eq!(shape.dispersers(), 8, "(5-2) x (5-2) - 1");
        assert_eq!(shape.volume(), 98, "the shell, frame and walls alike");
    }

    #[test]
    fn a_saturating_condenser_is_counted_in_the_scan() {
        let cells = minimal_with(&[([1, 3, 1], TurbineCell::Condenser)]);
        let shape = turbine_validate([0, 0, 0], cells)
            .expect("a condenser above the rotational complex forms");
        assert_eq!(shape.condensers, 1);
        assert_eq!(shape.vents, 1, "the shell is unchanged");
    }

    #[test]
    fn a_condenser_below_the_complex_is_refused() {
        let cells = minimal_with(&[([1, 1, 1], TurbineCell::Condenser)]);
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::CondenserBelowComplex([1, 1, 1]))
        );
        let reason = TurbineFormationError::CondenserBelowComplex([1, 1, 1]).reason();
        assert!(
            reason.contains("Saturating Condensers must be above Pressure Disperser layer"),
            "the refusal is the jar's wording"
        );
    }

    #[test]
    fn an_even_width_or_length_fails() {
        let cells = turbine([0, 0, 0], [5, 4, 4], &[]);
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::EvenLength)
        );
    }

    #[test]
    fn a_missing_rotational_complex_fails() {
        let cells = turbine([0, 0, 0], [4, 4, 4], &[]);
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::MissingComplex)
        );
    }

    #[test]
    fn a_rotor_off_the_centre_fails() {
        let cells = turbine(
            [0, 0, 0],
            [4, 4, 4],
            &[
                ([2, 2, 2], TurbineCell::Complex),
                ([3, 1, 2], TurbineCell::Rotor { blades: 2 }),
                ([2, 3, 2], TurbineCell::Coil),
                ([0, 2, 2], TurbineCell::Vent),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::BadRotor([3, 1, 2]))
        );
    }

    #[test]
    fn a_vent_below_the_complex_fails() {
        let cells = turbine(
            [0, 0, 0],
            [4, 4, 4],
            &[
                ([2, 2, 2], TurbineCell::Complex),
                ([2, 1, 2], TurbineCell::Rotor { blades: 2 }),
                ([2, 3, 2], TurbineCell::Coil),
                ([0, 1, 2], TurbineCell::Vent),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::VentBelowComplex([0, 1, 2]))
        );
    }

    #[test]
    fn a_missing_vent_fails() {
        let cells = turbine(
            [0, 0, 0],
            [4, 4, 4],
            &[
                ([2, 2, 2], TurbineCell::Complex),
                ([2, 1, 2], TurbineCell::Rotor { blades: 2 }),
                ([2, 3, 2], TurbineCell::Coil),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::MissingVents)
        );
    }

    #[test]
    fn a_missing_coil_fails() {
        let cells = turbine(
            [0, 0, 0],
            [4, 4, 4],
            &[
                ([2, 2, 2], TurbineCell::Complex),
                ([2, 1, 2], TurbineCell::Rotor { blades: 2 }),
                ([0, 2, 2], TurbineCell::Vent),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::MissingCoils)
        );
    }

    #[test]
    fn a_gap_in_the_rotor_stack_fails() {
        let cells = turbine(
            [0, 0, 0],
            [4, 8, 4],
            &[
                ([2, 5, 2], TurbineCell::Complex),
                ([2, 4, 2], TurbineCell::Rotor { blades: 2 }),
                ([2, 2, 2], TurbineCell::Rotor { blades: 2 }),
                ([2, 6, 2], TurbineCell::Coil),
                ([0, 5, 2], TurbineCell::Vent),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::RotorsNotContiguous([2, 3, 2]))
        );
    }

    #[test]
    fn a_turbine_without_blades_fails() {
        let cells = turbine(
            [0, 0, 0],
            [4, 4, 4],
            &[
                ([2, 1, 2], TurbineCell::Complex),
                ([2, 2, 2], TurbineCell::Coil),
                ([0, 2, 2], TurbineCell::Vent),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::NoBlades)
        );
    }

    #[test]
    fn the_rotor_stack_sums_the_housed_blades() {
        let cells = turbine(
            [0, 0, 0],
            [4, 5, 4],
            &[
                ([2, 3, 2], TurbineCell::Complex),
                ([2, 2, 2], TurbineCell::Rotor { blades: 2 }),
                ([2, 1, 2], TurbineCell::Rotor { blades: 1 }),
                ([2, 4, 2], TurbineCell::Coil),
                ([0, 3, 2], TurbineCell::Vent),
            ],
        );
        let shape = turbine_validate([0, 0, 0], cells).expect("two housed rotors form");
        assert_eq!(shape.blades, 3, "2 blades on one rotor + 1 on the other");
    }

    #[test]
    fn a_rotor_housing_no_blades_counts_as_none() {
        let cells = turbine(
            [0, 0, 0],
            [4, 4, 4],
            &[
                ([2, 2, 2], TurbineCell::Complex),
                ([2, 1, 2], TurbineCell::Rotor { blades: 0 }),
                ([2, 3, 2], TurbineCell::Coil),
                ([0, 2, 2], TurbineCell::Vent),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::NoBlades),
            "a rotor without blades is the jar's no-blades refusal"
        );
    }

    #[test]
    fn installing_a_blade_stops_at_the_rotor_cap() {
        assert_eq!(blade_install(0), Some(1), "an empty rotor takes one");
        assert_eq!(
            blade_install(1),
            Some(2),
            "a one-blade rotor takes the second"
        );
        assert_eq!(blade_install(2), None, "a rotor houses two blades");
        assert_eq!(
            blade_install(7),
            None,
            "a saved count past the cap takes none"
        );
    }

    #[test]
    fn a_sneak_click_takes_one_blade_back_into_the_hand() {
        assert_eq!(
            blade_use(2, RotorClick::Sneak, BladeHeld::Empty),
            BladeChange::Remove(1),
            "a bladed rotor gives one back to an empty hand"
        );
        assert_eq!(
            blade_use(2, RotorClick::Sneak, BladeHeld::Blade),
            BladeChange::Remove(1),
            "a blade stack in the hand takes one back too"
        );
        assert_eq!(
            blade_use(1, RotorClick::Sneak, BladeHeld::Empty),
            BladeChange::Remove(0),
            "the last blade comes off"
        );
        assert_eq!(
            blade_use(0, RotorClick::Sneak, BladeHeld::Empty),
            BladeChange::None,
            "an empty rotor has nothing to take"
        );
        assert_eq!(
            blade_use(2, RotorClick::Sneak, BladeHeld::Other),
            BladeChange::None,
            "another item in the hand is not the take-back branch"
        );
        assert_eq!(
            blade_use(9, RotorClick::Sneak, BladeHeld::Empty),
            BladeChange::Remove(1),
            "a corrupt saved count clamps to the cap before one comes off"
        );
    }

    #[test]
    fn a_plain_click_installs_a_blade_up_to_the_cap() {
        assert_eq!(
            blade_use(0, RotorClick::Use, BladeHeld::Blade),
            BladeChange::Install(1)
        );
        assert_eq!(
            blade_use(1, RotorClick::Use, BladeHeld::Blade),
            BladeChange::Install(2)
        );
        assert_eq!(
            blade_use(2, RotorClick::Use, BladeHeld::Blade),
            BladeChange::None,
            "the cap refuses the third"
        );
        assert_eq!(
            blade_use(0, RotorClick::Use, BladeHeld::Empty),
            BladeChange::None
        );
        assert_eq!(
            blade_use(0, RotorClick::Use, BladeHeld::Other),
            BladeChange::None
        );
    }

    #[test]
    fn a_broken_rotor_gives_back_every_housed_blade() {
        assert_eq!(blade_drops(0), 0);
        assert_eq!(blade_drops(1), 1);
        assert_eq!(blade_drops(2), 2);
        assert_eq!(blade_drops(9), 2, "a corrupt saved count drops the cap");
    }

    #[test]
    fn a_turbine_too_narrow_for_its_rotor_span_fails() {
        let cells = turbine(
            [0, 0, 0],
            [4, 10, 4],
            &[
                ([2, 8, 2], TurbineCell::Complex),
                ([2, 9, 2], TurbineCell::Coil),
                ([0, 8, 2], TurbineCell::Vent),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::TooNarrow)
        );
    }

    #[test]
    fn a_disconnected_coil_fails() {
        // Two coils, only the one over the complex connected to it.
        let cells = turbine(
            [0, 0, 0],
            [4, 4, 4],
            &[
                ([2, 2, 2], TurbineCell::Complex),
                ([2, 1, 2], TurbineCell::Rotor { blades: 2 }),
                ([2, 3, 2], TurbineCell::Coil),
                ([1, 1, 1], TurbineCell::Coil),
                ([0, 2, 2], TurbineCell::Vent),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::MalformedCoils)
        );
    }

    #[test]
    fn a_foreign_inner_block_fails() {
        let cells = turbine(
            [0, 0, 0],
            [4, 4, 4],
            &[
                ([2, 2, 2], TurbineCell::Complex),
                ([2, 1, 2], TurbineCell::Rotor { blades: 2 }),
                ([2, 3, 2], TurbineCell::Coil),
                ([0, 2, 2], TurbineCell::Vent),
                ([1, 1, 1], TurbineCell::Foreign),
            ],
        );
        assert_eq!(
            turbine_validate([0, 0, 0], cells),
            Err(TurbineFormationError::InvalidInner([1, 1, 1]))
        );
    }

    /// The minimal formed turbine, for the tick tests.
    fn formed_with(condensers: i32) -> Turbine {
        let mut turbine = Turbine::new();
        turbine.form(TurbineShape {
            min: [0, 0, 0],
            max: [4, 4, 4],
            complex: [2, 2, 2],
            blades: 2,
            coils: 1,
            vents: 1,
            condensers,
            lower_volume: 25,
        });
        turbine
    }

    /// The minimal formed turbine with no saturating condenser.
    fn formed() -> Turbine {
        formed_with(0)
    }

    #[test]
    fn the_capacities_and_maxima_follow_the_jar_formulas() {
        assert_eq!(Turbine::new().dispersers(), 0, "nothing is formed yet");
        let turbine = formed();
        assert_eq!(turbine.steam_capacity(), 25 * 64_000);
        assert_eq!(turbine.energy_capacity(), 98 * 16_000_000);
        assert_eq!(turbine.dispersers(), 8);
        assert_eq!(turbine.max_flow_rate(), 32_000.0, "capped by one vent");
        // (10 / 28) x min(2 blades, 1 coil x 4) = 5/7; x 32,000 = 22,857.14.
        assert_eq!(turbine.max_production(), 22_857);
    }

    #[test]
    fn a_full_steam_tank_makes_the_exact_jar_energy() {
        let mut turbine = formed();
        turbine.set_steam(1_600_000);
        let tick = turbine.tick();
        assert_eq!(tick.flow, 32_000, "the vent-capped rate at full steam");
        assert_eq!(tick.production, 22_857, "trunc(5/7 x 32,000)");
        assert_eq!(turbine.steam, 1_568_000);
        assert_eq!(turbine.energy, 22_857);
    }

    #[test]
    fn half_steam_makes_half_the_rate() {
        let mut turbine = formed();
        turbine.set_steam(800_000);
        let tick = turbine.tick();
        assert_eq!(tick.flow, 16_000, "the proportion halves the rate");
        assert_eq!(tick.production, 11_428, "trunc(5/7 x 16,000)");
    }

    #[test]
    fn no_steam_makes_nothing() {
        let mut turbine = formed();
        let tick = turbine.tick();
        assert_eq!(tick.flow, 0);
        assert_eq!(tick.production, 0);
        assert_eq!(turbine.energy, 0);
    }

    #[test]
    fn a_full_energy_buffer_stops_the_turbine() {
        let mut turbine = formed();
        turbine.energy = turbine.energy_capacity();
        turbine.set_steam(1_000_000);
        let tick = turbine.tick();
        assert_eq!(tick.flow, 0, "no room for the FE, so no steam is spent");
        assert_eq!(turbine.steam, 1_000_000);
    }

    #[test]
    fn steam_is_clamped_to_its_capacity() {
        let mut turbine = formed();
        assert_eq!(turbine.set_steam(i64::MAX), 1_600_000);
        assert_eq!(turbine.steam, 1_600_000);
    }

    #[test]
    fn only_steam_fills_the_turbine_steam_tank() {
        assert!(is_steam(STEAM_FLUID));
        assert_eq!(steam_in(STEAM_FLUID, 500_000, 1_600_000), 500_000);
        assert_eq!(steam_in(STEAM_FLUID, 1_700_000, 1_600_000), 1_600_000);
        assert_eq!(steam_in("minecraft:water", 500_000, 1_600_000), 0);
        assert_eq!(steam_in(STEAM_FLUID, -4, 1_600_000), 0);
    }

    #[test]
    fn the_vent_tank_holds_the_condensers_water() {
        let mut dry = formed();
        assert_eq!(dry.vent_capacity(), 0, "no condenser, no vent tank");
        dry.set_steam(1_600_000);
        let tick = dry.tick();
        assert_eq!(tick.water, 0, "without a condenser no water is returned");
        assert_eq!(dry.water, 0);

        let mut wet = formed_with(1);
        assert_eq!(wet.vent_capacity(), 64_000, "condensers x condenserRate");
        wet.set_steam(1_600_000);
        let first = wet.tick();
        assert_eq!(
            first.water, first.flow,
            "the water is the flow, one condenser being far above it"
        );
        for _ in 0..10 {
            wet.tick();
        }
        assert_eq!(wet.water, 64_000, "the vent tank fills to its capacity");
        let last = wet.tick();
        assert_eq!(last.water, 0, "a full vent tank accepts nothing");
        assert_eq!(wet.water, 64_000);
    }

    #[test]
    fn the_vent_tank_moves_into_a_vents_room() {
        let mut turbine = formed_with(1);
        turbine.water = 10_000;
        assert_eq!(turbine.vent_out(64_000), 10_000, "the whole tank fits");
        assert_eq!(turbine.water, 0);
        turbine.water = 5_000;
        assert_eq!(turbine.vent_out(2_000), 2_000, "clamped to the room");
        assert_eq!(turbine.water, 3_000);
        assert_eq!(turbine.vent_out(0), 0, "no room, nothing moves");
        assert_eq!(turbine.water, 3_000);
        assert_eq!(turbine.vent_out(-5), 0, "a negative room is no room");
        assert_eq!(turbine.water, 3_000);
        assert_eq!(turbine.vent_out(64_000), 3_000);
        assert_eq!(turbine.water, 0, "an empty tank moves nothing more");
        assert_eq!(turbine.vent_out(64_000), 0);
    }
}

#[cfg(test)]
mod fusion_tests {
    use super::*;
    use std::collections::HashMap;

    /// A cell map for the validator tests: every boundary position of the
    /// fixed 5x5x5 box is a frame with the controller at the top face centre
    /// unless a test overrides it; unlisted positions read as air.
    fn fusion(cells: &[([i32; 3], FusionCell)]) -> impl Fn([i32; 3]) -> FusionCell {
        let mut map: HashMap<[i32; 3], FusionCell> = HashMap::new();
        for x in 0..=4 {
            for y in 0..=4 {
                for z in 0..=4 {
                    if [x, y, z].iter().any(|&c| c == 0 || c == 4) {
                        map.insert([x, y, z], FusionCell::Frame);
                    }
                }
            }
        }
        map.insert([2, 4, 2], FusionCell::Controller);
        for (pos, cell) in cells {
            map.insert(*pos, *cell);
        }
        move |pos| map.get(&pos).copied().unwrap_or(FusionCell::Air)
    }

    #[test]
    fn the_minimal_fusion_reactor_forms() {
        let shape = fusion_validate([0, 0, 0], fusion(&[]))
            .expect("the frame shell with its controller forms");
        assert_eq!(shape.size(), [5, 5, 5]);
        assert_eq!(shape.controller, [2, 4, 2], "the top face centre");
        assert_eq!(shape.ports, 0);
        assert_eq!(shape.lasers, 0);
        assert_eq!(shape.volume(), 98, "the shell, frame and walls alike");
    }

    #[test]
    fn a_missing_controller_is_refused() {
        let cells = fusion(&[([2, 4, 2], FusionCell::Frame)]);
        assert_eq!(
            fusion_validate([0, 0, 0], cells),
            Err(FusionFormationError::NoController)
        );
    }

    #[test]
    fn a_second_controller_is_a_conflict() {
        let cells = fusion(&[([2, 0, 2], FusionCell::Controller)]);
        assert_eq!(
            fusion_validate([0, 0, 0], cells),
            Err(FusionFormationError::ControllerConflict([2, 0, 2]))
        );
    }

    #[test]
    fn a_frame_position_must_be_frame() {
        // The top face centre of the north wall is a FRAME cell of the grid.
        let cells = fusion(&[([2, 4, 0], FusionCell::Port)]);
        assert_eq!(
            fusion_validate([0, 0, 0], cells),
            Err(FusionFormationError::InvalidFrame([2, 4, 0]))
        );
    }

    #[test]
    fn a_non_shell_wall_is_refused() {
        // The wall centre of the bottom face requires OTHER.
        let cells = fusion(&[([2, 0, 2], FusionCell::Foreign)]);
        assert_eq!(
            fusion_validate([0, 0, 0], cells),
            Err(FusionFormationError::NotAShell([2, 0, 2]))
        );
    }

    #[test]
    fn a_structure_that_is_not_five_cubed_is_refused() {
        // One frame block attached to the shell makes the connected box
        // 5 x 5 x 6.
        let cells = fusion(&[([0, 0, -1], FusionCell::Frame)]);
        assert!(matches!(
            fusion_validate([0, 0, 0], cells),
            Err(FusionFormationError::WrongSize { .. })
        ));
    }

    #[test]
    fn an_occupied_interior_is_refused() {
        let cells = fusion(&[([2, 2, 2], FusionCell::Foreign)]);
        assert_eq!(
            fusion_validate([0, 0, 0], cells),
            Err(FusionFormationError::InvalidInner([2, 2, 2]))
        );
    }

    #[test]
    fn the_ignored_corners_may_be_air() {
        let cells = fusion(&[([0, 0, 0], FusionCell::Air), ([4, 4, 0], FusionCell::Air)]);
        let shape = fusion_validate([2, 0, 0], cells).expect("IGNORED corners are optional");
        assert_eq!(shape.size(), [5, 5, 5]);
    }

    #[test]
    fn the_ports_and_lasers_are_counted() {
        let cells = fusion(&[
            ([0, 2, 2], FusionCell::Port),
            ([4, 2, 2], FusionCell::Port),
            ([2, 2, 0], FusionCell::Laser),
        ]);
        let shape = fusion_validate([0, 2, 2], cells).expect("ports and lasers are wall blocks");
        assert_eq!(shape.ports, 2);
        assert_eq!(shape.lasers, 1);
        assert_eq!(shape.controller, [2, 4, 2]);
    }

    /// The minimal formed reactor, for the tick tests.
    fn formed() -> Fusion {
        let shape = fusion_validate([0, 0, 0], fusion(&[])).expect("forms");
        let mut fusion = Fusion::new();
        fusion.form(shape);
        fusion
    }

    #[test]
    fn the_reactor_starts_at_ambient_with_nothing_stored() {
        let fusion = formed();
        assert_eq!(fusion.plasma, 300.0);
        assert_eq!(fusion.case, 300.0);
        assert!(!fusion.burning);
        assert_eq!(fusion.energy, 0);
        assert_eq!(fusion.rate, 2, "injectionRate's default");
        assert_eq!(fusion.max_water(), 2_000_000, "rate x 1,000,000");
        assert_eq!(fusion.max_steam(), 200_000_000, "rate x 100,000,000");
    }

    #[test]
    fn laser_energy_heats_a_cold_plasma_tenfold() {
        let mut fusion = formed();
        fusion.add_laser_energy(1_000);
        assert_eq!(
            fusion.plasma,
            300.0 + 100.0,
            "energy/100 x 10 while not burning"
        );
        fusion.burning = true;
        fusion.add_laser_energy(1_000);
        assert_eq!(
            fusion.plasma,
            300.0 + 100.0 + 10.0,
            "energy/100 while burning"
        );
    }

    #[test]
    fn igniting_needs_a_plasma_at_the_burn_temperature() {
        let mut fusion = formed();
        assert!(!fusion.ignite(100), "300 K cannot ignite");
        assert_eq!(fusion.fuel, 0);
        assert!(!fusion.burning);
        fusion.plasma = FUSION_BURN_TEMPERATURE;
        assert!(fusion.ignite(100));
        assert_eq!(fusion.fuel, 100);
        assert!(fusion.burning);
    }

    #[test]
    fn injection_turns_deuterium_and_tritium_into_fuel_evenly() {
        let mut fusion = formed();
        fusion.deuterium = 10;
        fusion.tritium = 10;
        fusion.rate = 4;
        fusion.burning = true;
        fusion.plasma = FUSION_BURN_TEMPERATURE;
        fusion.last_plasma = 300.0;
        fusion.tick(300.0);
        assert_eq!(fusion.deuterium, 8, "2 mB injected");
        assert_eq!(fusion.tritium, 8);
        assert_eq!(fusion.fuel, 4);
        assert!(!fusion.burning, "nothing was burned, so the reaction stops");
    }

    #[test]
    fn the_burn_is_clamped_by_the_plasma_and_the_fuel() {
        let mut fusion = formed();
        fusion.fuel = 1_000;
        fusion.last_plasma = FUSION_BURN_TEMPERATURE + 100.0;
        assert_eq!(fusion.burn_fuel(), 100);
        assert_eq!(fusion.fuel, 900);
        assert_eq!(
            fusion.plasma,
            300.0 + FUSION_ENERGY_PER_FUEL * 100.0 / FUSION_PLASMA_HEAT_CAPACITY
        );
        fusion.last_plasma = FUSION_BURN_TEMPERATURE;
        assert_eq!(
            fusion.burn_fuel(),
            0,
            "no plasma above the burn temperature"
        );
    }

    #[test]
    fn the_thermocouple_makes_the_jar_share_of_the_case_air_heat() {
        let mut fusion = formed();
        fusion.plasma = 1_300.0;
        fusion.case = 1_300.0;
        fusion.last_plasma = 1_300.0;
        fusion.last_case = 1_300.0;
        let (steam, energy) = fusion.transfer_heat(300.0);
        assert_eq!(steam, 0, "no water, no steam");
        // case_air = 0.1 x (1,300 - 300) = 100 J; FE = trunc(100 x 0.05) = 5.
        assert_eq!(energy, 5);
        assert_eq!(fusion.energy, 5);
        assert!(
            (fusion.case - 1_200.0).abs() < 1e-9,
            "the case lost its air heat"
        );
    }

    #[test]
    fn water_boils_into_steam_and_removes_the_case_heat() {
        let mut fusion = formed();
        fusion.plasma = 1_300.0;
        fusion.case = 1_300.0;
        fusion.last_plasma = 1_300.0;
        fusion.last_case = 1_300.0;
        fusion.water = 1_000;
        let (steam, _energy) = fusion.transfer_heat(300.0);
        // 0.2 x (0.3 x 1,000) / 10 = 6 mB.
        assert_eq!(steam, 6);
        assert_eq!(fusion.water, 994);
        assert_eq!(fusion.steam, 6);
        assert!(
            (fusion.case - 900.0).abs() < 1e-9,
            "the case lost the water's 300 J on top of the 100 J air: {}",
            fusion.case
        );
    }

    #[test]
    fn a_cold_reactor_makes_nothing() {
        let mut fusion = formed();
        fusion.water = 1_000;
        let tick = fusion.tick(300.0);
        assert_eq!(tick, FusionTick::default());
        assert_eq!(fusion.energy, 0);
        assert_eq!(fusion.steam, 0);
        assert!(!fusion.burning);
    }

    #[test]
    fn the_injection_rate_is_even_and_within_the_jar_limits() {
        let mut fusion = formed();
        assert_eq!(fusion.set_rate(99), 98);
        assert_eq!(fusion.set_rate(3), 2);
        assert_eq!(fusion.set_rate(-5), 0);
        assert_eq!(fusion.rate, 0);
        assert_eq!(fusion.max_water(), 0, "rate x waterPerInjection");
    }
}
