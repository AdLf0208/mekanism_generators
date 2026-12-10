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

    /// Take the FE the acceptor accepted out of the buffer.
    pub fn emit(&mut self, accepted: i32) -> i32 {
        let moved = accepted.clamp(0, self.energy.max(0));
        self.energy -= moved;
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One tick with no lava beside the block and a 300 K ambient.
    fn plain() -> Environment {
        Environment::default()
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
}
