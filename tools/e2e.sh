#!/usr/bin/env bash
# In-game check for Mekanism: Generators slice 1: the Heat Generator on a real
# game, for the flat SDK package (`mekanismgenerators.hmod`).
#
# The arena is a stone floor at y=100 in the Overworld, so every block read and
# command is in the player's own dimension. This package carries the block, its
# item and data AND the Rust that runs it, so the game must be built against it
# by the launcher:
#
#   horizon-launcher native-build . --instance <instance> --trust-native-code
#
# and `GAME` must name that build's client. There is no `--dev-mod` leg: the
# package is compiled in, and a content half loaded beside it would be a second
# copy of the same block.
#
# Run:
#  - control "unmodified game" (CONTROL=1, the default): the same scenario on a
#    launcher build WITHOUT this package — the block id must be unknown and
#    `/mekanismgenerators` must not be a command, so the main run's generator can
#    only come from this package. Set PLAIN_GAME to that build's client; with
#    PLAIN_GAME unset the leg is skipped with a note (CONTROL=0 does the same).
#  - two fresh generators make no FE for 120 ticks and stay at ambient
#    temperature;
#  - 64 coal in one generator's fuel slot (the container path, automation's way
#    in) converts to lava (80 mB a coal, one item a tick) and the generator makes
#    FE, settling at 112 FE/t (200 heat/t through the 0.5 Carnot conversion: a
#    695.3 K capacitor, 0.5685 efficient);
#  - the buffer grows over 100 ticks by about 112 x 100 FE;
#  - control "full buffer": at 160,000 FE it produces nothing, does not burn its
#    lava, and the lava level never falls;
#  - control "drain": with room again, the lava falls 10 mB/t and the buffer
#    grows, so the space is what gates the fuel;
#  - persistence: FE, lava and the capacitor's heat survive save + relaunch;
#  - **the lava tank is a fluid capability**: with a `rangedpumps:pump` beside
#    the unfuelled second generator drawing still lava from below and pushing
#    into every adjacent fluid handler, the generator's `lava` rises with an
#    empty fuel slot and its `temp` climbs above 300.0 K as it burns that lava;
#    before the pump arrives the same generator reads `lava 0`, `temp 300.0 K`.
#    The game must also carry `rangedpumps`. `SELFTEST=tank` inverts this leg.
#  - **the energy slot**: a `mekanism:energy_tablet` clicked into the opened
#    menu's second slot (the energy slot) is charged in place from an energy
#    cube below while the buffer is full (a full buffer preserves it), then the
#    buffer is emptied and the tablet drains completely into it: the buffer
#    gains exactly the charge the tablet read before, on an unfuelled generator
#    whose own production is 0, while an empty-slot generator gains nothing.
#    `SELFTEST=heat-energy` inverts the exact gain.
#  - **the `active` block state follows burning**: idle generators read
#    `active=false` in `ctl block`'s state string, a burning one (hopper-fed
#    or pump-fed, fuel slot empty) reads `active=true`;
#  - **a comparator reads the lava tank**: a vanilla comparator facing the
#    pump-fed generator and a redstone wire behind it read the tank fill on
#    the vanilla scale (`0` empty, else `1 + floor(14 x lava / 24000)`);
#    the same rig on plain stone reads 0. `SELFTEST=gap4` flips the
#    pump-burning `active` assertion (it must FAIL);
#  - **the menu**: using a fresh generator opens its declared vanilla menu
#    (`ctl interact` → `screen == "container"`), and coal clicked from the
#    player's inventory into the menu's fuel slot is consumed by the fuel
#    rule (lava > 0, burning, fuel empty). This leg relaunches `--offscreen`
#    because `ctl click-slot` needs a renderer.
#  - **the Wind Generator follows altitude**: an open-sky wind generator at
#    arena height produces the jar's exact interpolated FE/t for the cell
#    four above it (parsed `above`/`miny`/`maxy` recomputed through
#    `trunc(60 + 420/(maxy-miny) * (above-miny))`) with `active=true`; one
#    near the build ceiling produces the 480 FE/t maximum; a twin whose +4
#    cell is roofed over produces 0 inactive. `SELFTEST=wind` inverts the
#    low-height assertion.
#  - **the Wind Generator emits its doubled maximum, split**: with a preloaded
#    buffer and `mekanism:basic_energy_cube`s on its front and bottom faces,
#    the 2 x 480 FE/t total is split across the two acceptors (480 FE/t each,
#    exact tick-stamped buffer accounting) while a cube behind it stays at 0.
#    `SELFTEST=wind-emit` inverts the gain assertion.
#  - **the Solar Generator follows the sun**: at a clear noon an unfuelled
#    solar generator produces the jar's exact FE/t for that tick (parsed
#    `producing`, `peak` and `day` recomputed through
#    `trunc(50 x brightness x peak)`) and reads `active=true`; at night it
#    produces 0 / `active=false`; a shaded twin under a stone roof makes
#    nothing in daytime. `SELFTEST=solar` inverts the noon assertion.
#  - **the Solar Generator emits down at the doubled peak**: the (preloaded)
#    buffer pushes into a `mekanism:basic_energy_cube` below it at
#    `2 * trunc(50 * peak)` FE/t (88 FE/t in the plains) while a control cube
#    above it stays at 0; `SELFTEST=solar-emit` inverts the gain assertion.
#  - **the Advanced Solar Generator averages nine cells**: at a clear noon
#    it produces the jar's exact `trunc(300 x brightness x average peak)`
#    FE/t (264 FE/t in the plains, `cells 9/9`) with `active=true`; a twin
#    roofed over its nine cells and itself at night produce 0 inactive; a
#    preloaded buffer emits into a cube below and then in front at the
#    doubled average peak (528 FE/t in the plains) by exact tick-stamped
#    accounting while a cube above stays at 0. `SELFTEST=advanced-solar`
#    inverts the production assertion.
#  - **the Advanced Solar Generator splits its doubled maximum**: with front
#    and bottom cubes present at once, the `2 x trunc(300 x average peak)`
#    total is split across the two acceptors (half each), by exact
#    tick-stamped buffer accounting while a cube above stays at 0.
#    `SELFTEST=advanced-emit` inverts the split assertion.
#  - **wind/bio/gas block-entity shapes**: the level's own shape tables answer
#    upstream's `BlockShapes` boxes for the wind (21), bio (6, rotated 180)
#    and gas-burning (23) generators, with their exact union volumes, and a
#    player dropped onto the wind generator stands on its blade at
#    y=101.6875 (the tower's 27-pixel ledge, above the cube's 101.0) while a
#    stone control stops at the cube top. `SELFTEST=wind-shape` inverts it.
#  - **heat-remainder**: an idle heat generator's cell reads block light 0
#    (`ctl light`) and a burning one's reads the jar's 13; a charged
#    generator broken in survival (iron pickaxe) drops an item whose
#    `minecraft:block_entity_data` parses back its exact FE/lava, and
#    placing that carried item restores FE/lava exactly and the heat
#    decayed from its broken value (a reset would read 300.0 K). The GUI
#    leg (offscreen menu launch) reads the opened screen's slots parsed
#    and screenshots the drawn lava gauge/power bar at a near-empty and a
#    half-full buffer; the two frames must differ. `SELFTEST=heat-remainder`
#    flips the restore assertion (it must FAIL).
#  - **the Bio Generator burns the bio fuel tag at the jar's rate**: with
#    `c:fuels/bio` supplied by a harness world datapack (no installed mod ships
#    a bio fuel item in this three-mod game; the package declares no tag of
#    its own), a hopper feeds a tagged item into the generator's container;
#    the parsed info line reads `producing 350 FE/t` (GeneratorsConfig's
#    `bioGeneration`, recomputed from the parsed burning flag), `burning true`,
#    the tank holding bioethanol, the buffer growing by exactly 350 x elapsed
#    ticks, and `active=true`; a stick (not in the tag) never converts, an
#    anode twin with no fuel reads 0 inactive, a comparator beside it reads the
#    tank on the vanilla scale, and a full buffer produces 0 without burning
#    the tank down. `SELFTEST=bio` inverts the production assertion.
#  - **the Gas-Burning Generator burns a ChemicalFuel at the jar's rate**: the
#    tank is fed by the harness command (the chemical item path has no item in
#    this game); the parsed info line reads `rate 705 FE/t` for ethene (the data
#    map's energy, which IS energyPerTick), `producing` = rate x used,
#    `burning true`, `active=true` and block light 13; the tank drains; 100 mB
#    of hydrogen burns out to exactly 20,000 FE (1 burn tick and 200 FE a mB);
#    a full buffer produces 0 without burning the tank down; the comparator
#    reads the tank; the front cube is charged. `SELFTEST=gas` inverts the
#    production identity.
#  - **the Fission Reactor forms, burns and boils**: a 3x4x3 cuboid of the
#    mod's own casing with a port wall and a fuel column forms only with its
#    control rod on top; a fuelled, active reactor's temperature rises by
#    burn x 1,000,000 J/mB over the parsed tick bracket against the 34,000 J/K
#    capacity while an unfuelled one stays at ambient, and water from the port
#    boils into steam and cools it. `SELFTEST=fission` inverts the heating.
#  - **the Fission Reactor Port's output modes**: an empty-hand click cycles
#    the port's `mode` state input -> output_waste -> output_coolant -> input
#    (the jar's getNext order, announced in chat); in OUTPUT_WASTE and
#    OUTPUT_COOLANT the controller's waste and steam tanks reach an adjacent
#    tank through the real fluid capability, conserved, while an
#    INPUT-mode port pushes nothing into it (the differential) and only the
#    INPUT-mode port's water tank is drained by the reactor. `SELFTEST=port`
#    inverts the transfer assertions.
#  - **the Industrial Turbine's saturating condenser**: a condenser placed in
#    the turbine's interior above the rotational complex is counted
#    (`condensers 1`) and the vent tank returns water while steam becomes FE
#    (the parsed `water` rises and the steam/FE/water after state is the jar's
#    tick recurrence); the same turbine without it reads `water 0` (the
#    differential). `SELFTEST=turbine-condenser` inverts the water assertion.
#  - **the Industrial Turbine's vent water output**: the controller hands its
#    vent tank to the vents' real `horizon:fluids` tanks and each vent emits
#    into adjacent fluid handlers, so with a condenser the controller's parsed
#    `water` stays below its 64,000 cap while an adjacent tank's water rises;
#    without a condenser both stay 0 (the control).
#    `SELFTEST=turbine-vent-water` inverts the emission assertion.
#  - **the Industrial Turbine's blades**: a rotor starts with 0 blades, so the
#    casing refuses to form ("no blades"); a Turbine Blade used on the rotor
#    installs one (the rotor's saved count), the turbine forms with the parsed
#    `blades 1` and its steam/FE is the jar's recurrence at the one-blade
#    multiplier; a second install makes `blades 2` and doubles the multiplier,
#    and a third use is refused by the rotor's cap.
#    `SELFTEST=turbine-blades` inverts the install assertion.
#  - **the Industrial Turbine's blades come back and drop**: a sneak-click
#    with an empty hand takes one housed blade into the hand (the rotor's
#    saved count falls 2 -> 1), and breaking the rotor in survival drops its
#    one housed blade, picked up as exactly one `turbine_blade` item.
#    `SELFTEST=turbine-blade-removal` inverts the count.
#  - **the front face emits**: with a `mekanism:basic_energy_cube` (a storage
#    block that takes FE and never pulls) on the generator's `facing` side, the
#    cube is charged at the generator's own rate (~112 FE/t) while the generator
#    holds almost nothing; a cube on the opposite face is never charged; with the
#    front cube removed the generator stores the FE itself again. The game this
#    leg runs on must carry the parent port `mekanism` too.
#
# SELFTEST=1 flips the "no fuel" assertion (it must FAIL), proving the scenario
# can fail. KEEP=1 keeps the scratch folder.
set -euo pipefail
export LC_ALL=C

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/mekanismgenerators
GAME=${GAME:-}                       # a launcher build carrying this package
PLAIN_GAME=${PLAIN_GAME:-}           # a launcher build without it, for the control leg
CTL=${CTL:-${GAME:+${GAME%/*}/horizon-ctl}}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/mekanismgenerators-e2e.sock}
SELFTEST=${SELFTEST:-0}
CONTROL=${CONTROL:-1}
KEEP=${KEEP:-0}
WORLD=MekanismGeneratorsE2E
CONTROL_WORLD=MekanismGeneratorsControl
GENERATOR=mekanismgenerators:heat_generator
CUBE=mekanism:basic_energy_cube
CUBE_RATE=112                        # the generator's settled production, FE/t

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || {
    echo "set GAME to a launcher build carrying ports/mekanismgenerators (and ports/mekanism," >&2
    echo "which supplies the energy cube the emission is proven against):" >&2
    echo "  bash $PORT/tools/build-game.sh build   # then eval \"\$(bash $PORT/tools/build-game.sh env)\"" >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d /tmp/opencode/mekanismgenerators-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
fail() { echo "FAIL: $*" >&2; ctl logs --lines 80 >&2 || true; echo "FAIL: $*" >&2; exit 1; }

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    echo "EXIT:$status"
    exit "$status"
}
trap cleanup EXIT

# info X Y Z: this block's status line, after a fresh reply arrives (the t=
# field makes each reply unique).
info() { # info X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E " at $1,$2,$3:" | head -1)
    say "mekanismgenerators info $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E " at $1,$2,$3:|No block entity" | head -1)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-INFO $(jq -c '{chat,action_bar}' <<<"$out")"
}
# shape_info X Y Z: the block's outline/collision readout (boxes in pixels),
# after a fresh reply arrives (the position makes each reply unique).
shape_info() { # shape_info X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "shape $1,$2,$3 " | head -1)
    say "mekanismgenerators shape $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "shape $1,$2,$3 " | head -1)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-INFO $(jq -c '{chat}' <<<"$out")"
}
# fission_info X Y Z: the fission reactor's (or port's) status line, after a
# fresh reply arrives (its t= field makes each reply unique).
fission_info() { # fission_info X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "fission_reactor.* at $1,$2,$3:" | head -1)
    say "mekanismgenerators fission info $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "fission_reactor.* at $1,$2,$3:" | head -1)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-INFO $(jq -c '{chat}' <<<"$out")"
}
# turbine_info X Y Z: the industrial turbine controller's status line, after a
# fresh reply arrives (its t= field makes each reply unique).
turbine_info() { # turbine_info X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "turbine_casing.* at $1,$2,$3:" | head -1)
    say "mekanismgenerators turbine info $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "turbine_casing.* at $1,$2,$3:|No block entity" | head -1)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-INFO $(jq -c '{chat}' <<<"$out")"
}
# fusion_info X Y Z: the fusion reactor controller's status line, after a
# fresh reply arrives (its t= field makes each reply unique).
fusion_info() { # fusion_info X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "fusion_reactor.* at $1,$2,$3:" | head -1)
    say "mekanismgenerators fusion info $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "fusion_reactor.* at $1,$2,$3:|No block entity" | head -1)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-INFO $(jq -c '{chat}' <<<"$out")"
}
# fusion_cmd X Y Z "ARGS" PATTERN: a fusion harness control, confirmed by its
# own fresh reply (the command's answer, not a read-back).
fusion_cmd() { # fusion_cmd X Y Z "ARGS" PATTERN
    local out
    say "mekanismgenerators fusion $4 $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 20 | jq -r '.chat[]')
        if grep -qE "$5" <<<"$out"; then
            grep -E "$5" <<<"$out" | tail -1
            return
        fi
    done
    fail "no fusion reply matching '$5' from: mekanismgenerators fusion $4 $1 $2 $3"
}

# state for DT ticks: prints "<steam> <energy> <water>" as the recurrence
# predicts. energyMultiplier = (10/28) x min(blades, coils x 4);
# rate = lowerVolume x dispersers x 1,280, capped by vents x 32,000;
# rate = min(min(steam, rate), energyNeeded / multiplier) x steam/steamCapacity;
# steam -= trunc(rate); FE += trunc(multiplier x rate) (clamped to capacity);
# water += min(trunc(rate), condensers x 64,000) (clamped to the vent tank).
expected_turbine() { # STEAM ENERGY WATER DT BLADES COILS VENTS LOWER DISPERSERS VOLUME CONDENSERS
    python3 - "$@" <<'PY'
import sys
steam, energy, water, dt, blades, coils, vents, lower, dispersers, volume, condensers = map(int, sys.argv[1:12])
capacity = lower * 64000
energy_cap = volume * 16000000
vent_cap = condensers * 64000
mult = (10.0 / 28.0) * min(blades, coils * 4)
rate_cap = min(lower * dispersers * 1280.0, vents * 32000.0)
for _ in range(dt):
    needed = energy_cap - energy
    if steam > 0 and needed > 0 and mult >= 1e-5:
        proportion = steam / capacity
        rate = min(min(float(steam), rate_cap), needed / mult) * proportion
        flow = int(rate)
        if flow > 0:
            made = min(int(mult * rate), needed)
            energy += made
            steam -= flow
            water = min(water + min(flow, vent_cap), vent_cap)
print(steam, energy, water)
PY
}
# Use a Turbine Blade on the rotor at 9,101,21 from inside the shell: the
# formed casing wall occludes the rotor from outside, and a player stands
# inside the turbine to reach it (the ray must not be stopped by the shell).
install_blade() {
    # Every step is echoed and none can abort the run: the blade assertion
    # below is what reports, with these replies beside it.
    ctl command "execute in minecraft:overworld run tp @s 8.5 101 21.5" >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null 2>&1 || true
    echo "  blade use: $(ctl interact 9 101 21 2>&1)" || true
    ctl wait 4 >/dev/null 2>&1 || true
    ctl command "execute in minecraft:overworld run tp @s 5.5 100 21.5" >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null 2>&1 || true
}
# The Turbine Blades carried in the player's inventory, summed.
blades_held() { ctl inventory | jq '[.hotbar[]?, .main[]?, .offhand? | select((.item // "") == "mekanismgenerators:turbine_blade") | .count] | add // 0'; }
# The jar's fusion tick (FusionReactorMultiblockData.tick), replayed from a
# parsed controller state for DT ticks: prints
# "<plasma> <case> <fuel> <energy> <steam> <water> <deuterium> <tritium>" with
# %.17g on the two temperatures, so a wrong formula is off by far more than
# rounding. The plasma and case are upstream's current values and the replay
# treats their `last_` copies as equal to them at the start (the info line is
# read between ticks, when updateTemperatures has already synced them).
expected_fusion() { # PLASMA CASE BURNING RATE FUEL ENERGY STEAM WATER DEUT TRIT DT
    python3 - "$@" <<'PY'
import sys
plasma, case = float(sys.argv[1]), float(sys.argv[2])
burning = int(sys.argv[3]) != 0
rate, fuel, energy = int(sys.argv[4]), int(sys.argv[5]), int(sys.argv[6])
steam, water = int(sys.argv[7]), int(sys.argv[8])
deut, trit, dt = int(sys.argv[9]), int(sys.argv[10]), int(sys.argv[11])
last_plasma, last_case = plasma, case
burn_temp, ratio, pcap = 1e8, 1.0, 100.0
energy_per_fuel, thermocouple, casing, water_ratio, p2c = 1e7, 0.05, 0.1, 0.3, 0.2
eff, enthalpy, ambient = 0.2, 10.0, 300.0
fuel_cap = 1000
max_steam = rate * 100_000_000
energy_cap = 1_000_000_000
for _ in range(dt):
    if plasma >= burn_temp:
        if burning:
            needed = fuel_cap - fuel
            avail = 2 * min(deut, trit)
            inj = min(needed, min(avail, rate))
            inj -= inj % 2
            half = inj // 2
            deut -= half
            trit -= half
            fuel += inj
            burned = int(max(0.0, min((last_plasma - burn_temp) * ratio, float(fuel))))
            fuel -= burned
            plasma += energy_per_fuel * burned / pcap
            if burned == 0:
                burning = False
    else:
        burning = False
    queued = 0.0
    pc = p2c * (last_plasma - last_case)
    if abs(pc) > 1e-5:
        plasma -= pc / pcap
        queued += pc
    cw = water_ratio * (last_case - ambient)
    if abs(cw) > 1e-5:
        vap = int(eff * cw / enthalpy)
        vap = min(vap, min(water, max_steam - steam))
        if vap > 0:
            water -= vap
            steam += vap
            queued -= vap * enthalpy / eff
    ca = casing * (last_case - ambient)
    if abs(ca) > 1e-5:
        queued -= ca
        made = int(ca * thermocouple)
        energy = min(energy + max(made, 0), energy_cap)
    case += queued
    last_plasma, last_case = plasma, case
print("%.17g %.17g %d %d %d %d %d %d" % (plasma, case, fuel, energy, steam, water, deut, trit))
PY
}
# fusion_matches WANT AFTER_PLASMA AFTER_CASE AFTER_FUEL AFTER_ENERGY AFTER_STEAM AFTER_WATER AFTER_DEUT AFTER_TRIT:
# MATCH when the parsed after state equals the replay line (the two
# temperatures within 1e-6 relative, every count exactly), else DIFF with both.
fusion_matches() { # WANT AFTER...
    python3 - "$@" <<'PY'
import sys
want = sys.argv[1].split()
got = sys.argv[2:10]
def close(a, b):
    a, b = float(a), float(b)
    return abs(a - b) <= 1e-6 * max(1.0, abs(b))
ok = close(got[0], want[0]) and close(got[1], want[1]) and all(got[i] == want[i] for i in range(2, 8))
print("MATCH" if ok else "DIFF want=" + " ".join(want) + " got=" + " ".join(got))
PY
}
# set_energy X Y Z AMOUNT: the harness control `/mekanismgenerators energy`,
# confirmed by the command's own reply (chat commands are asynchronous, and a
# producing generator gains FE again the tick after a set).
set_energy() { # X Y Z AMOUNT
    local want=$4 out
    say "mekanismgenerators energy $want $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 20 | jq -r '.chat[]')
        if grep -q "Energy set to $want FE." <<<"$out"; then
            echo "  set($1,$2,$3) = $want FE"
            return
        fi
    done
    fail "could not set $1,$2,$3 to $want FE"
}
# set_gas X Y Z AMOUNT [TYPE]: the harness control `/mekanismgenerators gas`,
# confirmed by the command's own reply. The chemical item path does not exist
# in this game, so this is how the gas tank is fed.
set_gas() { # X Y Z AMOUNT [TYPE]
    local want=$4 type=${5:-mekanism:ethene} out
    say "mekanismgenerators gas $want $1 $2 $3 $type"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 20 | jq -r '.chat[]')
        if grep -q "Gas set to $want mB of $type." <<<"$out"; then
            echo "  gas($1,$2,$3) = $want mB of $type"
            return
        fi
    done
    fail "could not set $1,$2,$3 to $want mB of $type"
}
# tablet_read X Y Z: the parent port's `/mekanism tablet read` for the block at
# X Y Z (its energy slot), after a fresh reply arrives. The command has no t=
# field, so freshness is one more matching line in the chat window.
tablet_read() { # tablet_read X Y Z
    fresh_cmd "mekanism tablet read $1 $2 $3" 'energy_tablet holds'
}
# The tablet charge a `tablet_read` line reports.
tablet_of() { sed -nE 's/.*energy_tablet holds ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
# fresh_cmd "COMMAND" PATTERN: send `/COMMAND` in chat and wait until one more
# chat line matches PATTERN than before (these replies have no t= field).
fresh_cmd() { # fresh_cmd "COMMAND" PATTERN
    local before out n line
    before=$(ctl messages 200 | jq -r '.chat[]' | grep -cE "$2" || true)
    ctl chat "/$1" >/dev/null
    for _ in $(seq 1 25); do
        ctl wait 3 >/dev/null
        out=$(ctl messages 200)
        n=$(jq -r '.chat[]' <<<"$out" | grep -cE "$2" || true)
        if [ "$n" -gt "$before" ]; then
            # `minigame messages` is newest first: the newest matching line is head -1.
            line=$(jq -r '.chat[]' <<<"$out" | grep -E "$2" | head -1)
            echo "$line"
            return
        fi
    done
    echo "NO-REPLY($1)"
}
expect_info() { # expect_info X Y Z SUBSTRING
    local line
    line=$(info "$1" "$2" "$3")
    echo "  info($1,$2,$3): $line"
    case "$line" in
        *"$4"*) ;;
        *) fail "expected /mekanismgenerators info to say '$4', got '$line'" ;;
    esac
}

# mek_info X Y Z: the parent port's `/mekanism info` line for the block there.
# That command has no `t=` field, so a fresh reply is proved by counting the
# matching chat lines before and after: the reply must add one.
mek_info() { # X Y Z
    local before out n line
    before=$(ctl messages 200 | jq -r '.chat[]' | grep -c "mekanism:.*: .* FE" || true)
    ctl chat "/mekanism info $1 $2 $3" >/dev/null
    for _ in $(seq 1 25); do
        ctl wait 3 >/dev/null
        out=$(ctl messages 200)
        n=$(jq -r '.chat[]' <<<"$out" | grep -c "mekanism:.*: .* FE" || true)
        if [ "$n" -gt "$before" ]; then
            line=$(jq -r '.chat[]' <<<"$out" | grep "mekanism:.*: .* FE" | head -1)
            echo "$line"
            return
        fi
    done
    echo "NO-INFO"
}

# The FE a `/mekanism info` line reports: the number before "/<capacity> FE".
mek_energy_of() { sed -nE 's/.*: ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }

# The energy in an info line: the number before "/<capacity> FE".
energy_of() { sed -nE 's/.* at [-0-9]+,[-0-9]+,[-0-9]+: ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
lava_of() { sed -nE 's/.*lava ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
temp_of() { sed -nE 's/.*temp ([0-9.]+) K.*/\1/p' <<<"$1"; }
produced_of() { sed -nE 's/.*producing ([0-9]+) FE\/t.*/\1/p' <<<"$1"; }
sees_of() { sed -nE 's/.*sees_sun (true|false).*/\1/p' <<<"$1"; }
peak_of() { sed -nE 's/.*peak ([0-9.]+),.*/\1/p' <<<"$1"; }
day_of() { sed -nE 's/.* day ([0-9]+),.*/\1/p' <<<"$1"; }
t_of() { sed -nE 's/.* t=([0-9]+).*/\1/p' <<<"$1"; }
# The jar's solar production for one tick, recomputed from the info line's
# parsed `peak` and `day`: trunc(50 * sunBrightness(day) * peak), sun
# brightness per WorldUtils.getSunBrightness (partial tick 1.0, clear sky).
expected_solar() { # expected_solar DAY PEAK
    python3 - "$1" "$2" <<'PY'
import math, sys
day, peak = int(sys.argv[1]), float(sys.argv[2])
f = ((day + 1) % 24000) / 24000.0 - 0.25
if f < 0: f += 1.0
b = 1.0 - (math.cos(f * 2 * math.pi) * 2.0 + 0.2)
b = min(1.0, max(0.0, b)); b = 1.0 - b
print(int(50 * (b * 0.8 + 0.2) * peak))
PY
}
cells_of() { sed -nE 's/.*cells ([0-9]+)\/9.*/\1/p' <<<"$1"; }
# The jar's advanced production for one tick, recomputed from the info
# line's parsed average `peak` and `day` (all nine cells seeing the sun):
# trunc(300 * sunBrightness(day) * peak), clear sky.
expected_advanced() { # expected_advanced DAY PEAK
    python3 - "$1" "$2" <<'PY'
import math, sys
day, peak = int(sys.argv[1]), float(sys.argv[2])
f = ((day + 1) % 24000) / 24000.0 - 0.25
if f < 0: f += 1.0
b = 1.0 - (math.cos(f * 2 * math.pi) * 2.0 + 0.2)
b = min(1.0, max(0.0, b)); b = 1.0 - b
print(int(300 * (b * 0.8 + 0.2) * peak))
PY
}
burning_of() { sed -nE 's/.*burning (true|false).*/\1/p' <<<"$1"; }
biofuel_of() { sed -nE 's/.*biofuel ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
fuelmb_of() { sed -nE 's/.*fuel_value ([0-9]+) mB.*/\1/p' <<<"$1"; }
gas_of() { sed -nE 's/.*gas [^ ]+ ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
gastype_of() { sed -nE 's/.*gas ([^ ]+) [0-9]+\/[0-9]+ mB.*/\1/p' <<<"$1"; }
burn_of() { sed -nE 's/.*burn ([0-9]+)\/[0-9]+.*/\1/p' <<<"$1"; }
maxburn_of() { sed -nE 's/.*burn [0-9]+\/([0-9]+).*/\1/p' <<<"$1"; }
rate_of() { sed -nE 's/.*rate ([0-9]+) FE\/t.*/\1/p' <<<"$1"; }
used_of() { sed -nE 's/.*used ([0-9]+).*/\1/p' <<<"$1"; }
above_of() { sed -nE 's/.*above ([-0-9]+),.*/\1/p' <<<"$1"; }
miny_of() { sed -nE 's/.*miny ([-0-9]+),.*/\1/p' <<<"$1"; }
maxy_of() { sed -nE 's/.*maxy ([-0-9]+),.*/\1/p' <<<"$1"; }
# The fission reactor's readout fields.
formed_of() { sed -nE 's/.*formed (true|false).*/\1/p' <<<"$1"; }
size_of() { sed -nE 's/.*formed true ([0-9]+x[0-9]+x[0-9]+),.*/\1/p' <<<"$1"; }
assemblies_of() { sed -nE 's/.*assemblies ([0-9]+),.*/\1/p' <<<"$1"; }
surface_of() { sed -nE 's/.*surface ([0-9]+),.*/\1/p' <<<"$1"; }
fburn_of() { sed -nE 's/.*burn ([0-9.]+)\/[0-9.]+ mB\/t.*/\1/p' <<<"$1"; }
fboil_of() { sed -nE 's/.*boil ([0-9]+) mB\/t.*/\1/p' <<<"$1"; }
ffuel_of() { sed -nE 's/.*fuel ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
fsteam_of() { sed -nE 's/.*steam ([0-9]+) mB.*/\1/p' <<<"$1"; }
fcoolant_of() { sed -nE 's/.*coolant ([0-9]+) mB.*/\1/p' <<<"$1"; }
fwaste_of() { sed -nE 's/.*waste ([0-9]+) mB.*/\1/p' <<<"$1"; }
water_of() { sed -nE 's/.*water ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
# The fission port's readout: mode, tank 0 (input) and tank 1 (output).
pline_mode_of() { sed -nE 's/.*mode ([a-z_]+),.*/\1/p' <<<"$1"; }
pline_room_of() { sed -nE 's/.*room ([0-9]+),.*/\1/p' <<<"$1"; }
# The controller's count of ports in an output mode.
output_ports_of() { sed -nE 's/.*output ([0-9]+) ports.*/\1/p' <<<"$1"; }
pline_in_fluid_of() { sed -nE 's/.*tank0 ([^ ]+) [0-9]+\/[0-9]+ mB.*/\1/p' <<<"$1"; }
pline_in_of() { sed -nE 's/.*tank0 [^ ]+ ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
pline_out_fluid_of() { sed -nE 's/.*tank1 ([^ ]+) [0-9]+\/[0-9]+ mB.*/\1/p' <<<"$1"; }
pline_out_of() { sed -nE 's/.*tank1 [^ ]+ ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
# The industrial turbine's readout fields.
tblades_of() { sed -nE 's/.*blades ([0-9]+),.*/\1/p' <<<"$1"; }
tcoils_of() { sed -nE 's/.*coils ([0-9]+),.*/\1/p' <<<"$1"; }
tvents_of() { sed -nE 's/.*vents ([0-9]+),.*/\1/p' <<<"$1"; }
tcondensers_of() { sed -nE 's/.*condensers ([0-9]+),.*/\1/p' <<<"$1"; }
tdispersers_of() { sed -nE 's/.*dispersers ([0-9]+),.*/\1/p' <<<"$1"; }
tlower_of() { sed -nE 's/.*lower volume ([0-9]+),.*/\1/p' <<<"$1"; }
tvolume_of() { sed -nE 's/.*volume ([0-9]+),.*/\1/p' <<<"$1"; }
tsteam_of() { sed -nE 's/.*steam ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
tflow_of() { sed -nE 's/.*flow ([0-9]+) mB\/t.*/\1/p' <<<"$1"; }
tprod_of() { sed -nE 's/.*production ([0-9]+) FE\/t.*/\1/p' <<<"$1"; }
tenergy_of() { sed -nE 's/.*energy ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
twater_of() { sed -nE 's/.*water ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
tventcap_of() { sed -nE 's/.*water [0-9]+\/([0-9]+) mB.*/\1/p' <<<"$1"; }
# The sum of the vents' own tanks, read live by the info line in the same reply
# as the controller's vent tank (the pin's fluid capability is per block, so
# the jar's one vent tank is split across the controller and its vents).
tventwater_of() { sed -nE 's/.*vent water ([0-9]+) mB.*/\1/p' <<<"$1"; }
# The blades saved in one rotor block entity's `/data get block` line.
rotor_blades_of() { sed -nE 's/.*blades: ([0-9]+).*/\1/p' <<<"$1"; }
# That sum: the jar's single vent tank, at one instant.
twater_total() { echo $(( $(twater_of "$1") + $(tventwater_of "$1") )); }
# The fusion reactor controller's readout fields.
fplasma_of() { sed -nE 's/.*plasma ([^,]+) K,.*/\1/p' <<<"$1"; }
fcase_of() { sed -nE 's/.*case ([^,]+) K,.*/\1/p' <<<"$1"; }
fburning_of() { sed -nE 's/.*burning (true|false),.*/\1/p' <<<"$1"; }
frate_of() { sed -nE 's/.*rate ([0-9]+),.*/\1/p' <<<"$1"; }
fdeut_of() { sed -nE 's/.*deuterium ([0-9]+) mB.*/\1/p' <<<"$1"; }
ftrit_of() { sed -nE 's/.*tritium ([0-9]+) mB.*/\1/p' <<<"$1"; }
fenergy_of() { sed -nE 's/.*energy ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
fburned_of() { sed -nE 's/.*burned ([0-9]+),.*/\1/p' <<<"$1"; }
fports_of() { sed -nE 's/.*ports ([0-9]+),.*/\1/p' <<<"$1"; }
flasers_of() { sed -nE 's/.*lasers ([0-9]+),.*/\1/p' <<<"$1"; }
fcontroller_of() { sed -nE 's/.*controller ([-0-9,]+),.*/\1/p' <<<"$1"; }
# The jar's wind generation for one tick, recomputed from the info line's
# parsed clamped heights: trunc(60 + (480-60)/(maxy-miny) * (above-miny)).
expected_wind() { # expected_wind ABOVE MINY MAXY
    python3 - "$1" "$2" "$3" <<'PY'
import sys
above, miny, maxy = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
print(int(60 + (480 - 60) / (maxy - miny) * (above - miny)))
PY
}
# The full block-state string `ctl block` reports (id plus every property).
block_state_of() { ctl block "$1" "$2" "$3" | jq -r '.state // .name // .block // empty'; }
# The `active` property of that state string.
active_of() { block_state_of "$1" "$2" "$3" | sed -nE 's/.*active=(true|false).*/\1/p'; }
# The `mode` property of a fission reactor port's state string.
port_mode_of() { block_state_of "$1" "$2" "$3" | sed -nE 's/.*mode=([a-z_]+).*/\1/p'; }
# The `/data get block` SNBT reply line for the block at X Y Z.
block_data_line() { # block_data_line X Y Z
    ctl command "data get block $1 $2 $3" >/dev/null
    ctl wait 6 >/dev/null
    ctl messages 8 | jq -r '.chat[]' | grep -m1 'has the following block data' || true
}
# The parsed power of a redstone wire (the readable signal behind a comparator).
comparator_power() { block_state_of "$1" "$2" "$3" | sed -nE 's/.*power=([0-9]+).*/\1/p'; }
# The stored block light of one cell (`ctl light`), parsed from the reply:
# the first number under any key naming the block light. The raw reply is
# echoed so a shape change is visible in the log, not hidden by the parse.
# At pin 7ec3f5b the reply is {"from":…,"to":…,"sky":"e","block":"0"} with
# ONE HEX DIGIT per block (x fastest, then z, then y; "." unloaded), so
# "d" is block light 13 and "e" is sky light 14.
light_block_at() { # light_block_at X Y Z
    local out
    out=$(ctl light "$1" "$2" "$3" "$1" "$2" "$3")
    echo "  light($1,$2,$3): $out" >&2   # diagnostic only: stdout is the parsed number
    python3 - "$out" <<'PY'
import json, sys

def find(o, keypart):
    if isinstance(o, dict):
        for k, v in o.items():
            if keypart in k.lower():
                if isinstance(v, (int, float)):
                    return int(v)
                if isinstance(v, list) and v and isinstance(v[0], (int, float)):
                    return int(v[0])
                if isinstance(v, str):
                    try:  # one hex digit per block at the current pin
                        return int(v, 16)
                    except ValueError:
                        pass
        for v in o.values():
            r = find(v, keypart)
            if r is not None:
                return r
    elif isinstance(o, list):
        for v in o:
            r = find(v, keypart)
            if r is not None:
                return r
    return None

try:
    d = json.loads(sys.argv[1])
except Exception:
    print("")
    sys.exit(0)
v = find(d, "block")
print("" if v is None else v)
PY
}

# A survival break with the iron pickaxe, holding it: the drop path
# (`block_drops`) does not fire for a creative break, so the carry-over leg
# switches to survival first (the rftoolsutility tank leg's shape).
break_block() { # break_block X Y Z TOOL
    local x=$1 y=$2 z=$3 out
    ctl command "execute in minecraft:overworld run tp @s $((x - 2)).5 100 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "item replace entity @s hotbar.0 with $4 1" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    echo "  player before break: $(ctl state | tr -d '\n' | cut -c1-240)" >&2
    echo "  held: $(ctl inventory | jq -c '[.hotbar[] | select(.slot == 0)] | .[0] // empty' 2>/dev/null || true)" >&2
    out=$(ctl break "$x" "$y" "$z" 2>&1) || fail "ctl break at $x,$y,$z failed: $out"
    ctl wait 10 >/dev/null
    local got
    got=$(ctl block "$x" "$y" "$z" | jq -r '.name // .block // ""')
    [ "$got" = "minecraft:air" ] || fail "the block at $x,$y,$z is '$got' after the break, expected air"
}

# Collect the drop, then stand on its cell as the fallback pickup.
pick_up() { # pick_up X Y Z ITEM
    local item=$4
    ctl collect 8 >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    if ! ctl inventory | jq -e "[.hotbar[], .main[] | select(.item == \"$item\")] | length >= 1" >/dev/null; then
        ctl command "execute in minecraft:overworld run tp @s $1.5 100 $3.5" >/dev/null
        ctl wait 20 >/dev/null
    fi
    ctl inventory | jq -e "[.hotbar[], .main[] | select(.item == \"$item\")] | length >= 1" >/dev/null \
        || fail "the broken block's $item item was not picked up: $(ctl inventory | jq -c '{hotbar,main}')"
}

# The `/data get entity @s Inventory` reply line for the carried item: its
# components ride with it in whichever slot the pickup landed in.
held_item_line() { # held_item_line ITEM
    local item=${1:-$GENERATOR} line
    ctl command "data get entity @s Inventory" >/dev/null
    ctl wait 6 >/dev/null
    line=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'has the following entity data' || true)
    if [[ "$line" == *"id: \"$item\""* ]]; then printf '%s\n' "$line"; fi
}

# Move the carried item into the hotbar and place it where the player stands
# facing: never `/item replace` with a fresh copy, which would prove nothing
# about the carried one.
place_kept() { # place_kept X Y Z ITEM
    local x=$1 y=$2 z=$3 item=$4 slot
    ctl command "execute in minecraft:overworld run tp @s $((x - 2)).5 100 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    if ! ctl inventory | jq -e "[.hotbar[] | select(.item == \"$item\")] | length >= 1" >/dev/null 2>&1; then
        slot=$(ctl inventory | jq -r --arg i "$item" '[.main[] | select(.item == $i)][0].slot // empty')
        [ -n "$slot" ] || fail "the carried $item is in no inventory slot: $(ctl inventory | jq -c '{hotbar,main}')"
        ctl command "item replace entity @s hotbar.8 with minecraft:air" >/dev/null
        ctl wait 4 >/dev/null
        ctl command "item replace entity @s hotbar.8 from entity @s container.$slot" >/dev/null
        ctl wait 6 >/dev/null
    fi
    local attempt reply=""
    for attempt in 1 2 3; do
        ctl select "$item" >/dev/null 2>&1 || true
        ctl wait 3 >/dev/null
        ctl look-at-block "$x" "$((y - 1))" "$z" up >/dev/null 2>&1 || true
        ctl wait 1 >/dev/null
        if reply=$(ctl place "$x" "$y" "$z" --item "$item" 2>&1); then
            break
        fi
        echo "  place attempt $attempt refused: $(tr -d '\n' <<<"$reply" | cut -c1-240)" >&2
        ctl command "setblock $x $y $z minecraft:air" >/dev/null
        ctl wait 10 >/dev/null
        [ "$attempt" = 3 ] && fail "ctl place $item at $x,$y,$z was refused three times"
    done
    ctl wait 6 >/dev/null
    local got
    got=$(ctl block "$x" "$y" "$z" | jq -r '.name // .block // ""')
    [ "$got" = "$item" ] || fail "the carried $item did not place at $x,$y,$z (got '$got')"
}

# The tank comparator formula on the vanilla scale: 0 empty, else 1 + 14*lava/24000.
expected_signal() {
    local lava=$1
    if [ "${lava:-0}" -le 0 ]; then echo 0; else echo $((1 + 14 * lava / 24000)); fi
}

launch() { # launch WORLD DIRECTORY GAME
    local world=${1:-$WORLD} dir=${2:-$SCRATCH} game=${3:-$GAME}
    local attempt
    for attempt in 1 2 3; do
        rm -f "$SOCK"
        cd "$dir"
        if "$CTL" --socket "$SOCK" launch --game "$game" --world "$world" --seed 20261105 \
                --creative --headless --wait --resources "$RES" \
                >/dev/null 2>>"$dir/game-stderr.log"; then
            ctl wait-ready 120 >/dev/null
            ctl wait 40 >/dev/null
            return 0
        fi
        echo "  (launch attempt $attempt did not come up; waiting for the world lock)"
        sleep 10
    done
    fail "the game did not launch"
}

stop_game() { ctl quit >/dev/null 2>&1 || true; sleep 2; }

# The menu leg's launch: `--offscreen` instead of `--headless`, because
# `ctl click-slot` needs the rendered screen layout ("no renderer yet"
# under headless). Same world, so the arena and generators persist.
launch_offscreen() {
    local attempt
    for attempt in 1 2 3; do
        rm -f "$SOCK"
        if "$CTL" --socket "$SOCK" launch --game "$GAME" --world "$WORLD" --seed 20261105 \
                --creative --offscreen --wait --resources "$RES" \
                >/dev/null 2>>"$SCRATCH/game-stderr.log"; then
            ctl wait-ready 120 >/dev/null
            ctl wait 40 >/dev/null
            return 0
        fi
        echo "  (offscreen launch attempt $attempt did not come up; waiting for the world lock)"
        sleep 10
    done
    fail "the game did not launch offscreen"
}

# A stone floor at y=99 with clear air above, in the Overworld, and the player
# standing on it at (0.5, 100, 3.5).
arena() {
    ctl tp 0.5 101 3.5 >/dev/null
    ctl wait 20
    ctl command "fill -8 99 -8 24 99 24 minecraft:stone" >/dev/null
    ctl command "fill -8 100 -8 24 110 24 minecraft:air" >/dev/null
    ctl command "kill @e[type=!player]" >/dev/null
    ctl tp 0.5 100 3.5 >/dev/null
    ctl wait 20
    local y feet floor
    y=$(ctl state | jq -r '.player.position[1] // 0')
    feet=$(ctl block 0 100 3 | jq -r '.name // .block // empty')
    floor=$(ctl block 0 99 3 | jq -r '.name // .block // empty')
    echo "  arena: y=$y floor(0,99,3)=$floor feet(0,100,3)=$feet"
    awk -v y="$y" 'BEGIN { exit !(y >= 99.9) }' || fail "the player is not on the arena floor (y=$y)"
    [ "$feet" = "minecraft:air" ] || fail "the arena volume is not clear ($feet at 0,100,3)"
    [ "$floor" = "minecraft:stone" ] || fail "the arena floor is missing ($floor at 0,99,3)"
}

place() { # place X Y Z ID[state]
    ctl command "setblock $1 $2 $3 $4" >/dev/null
    ctl wait 4
    local got want=${4%%\[*}
    got=$(ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty')
    echo "  block($1,$2,$3) = $got"
    [ "$got" = "$want" ] || fail "expected $4 at $1,$2,$3, got '$got'"
}

# The differential: the same scenario on a launcher build without this package.
# Nothing of the mod may exist there — not the block, not the item, not the
# command — so the main run's generator can only come from the package.
control_leg() {
    echo "== control: a launcher build without this package =="
    local dir=$SCRATCH/control
    mkdir -p "$dir"
    (
        export HORIZON_HOME=$dir/game HORIZON_LAUNCHER_HOME=$dir/launcher \
               XDG_DATA_HOME=$dir/data XDG_CONFIG_HOME=$dir/config
        mkdir -p "$XDG_CONFIG_HOME"
        launch "$CONTROL_WORLD" "$dir" "$PLAIN_GAME"
        arena
        ctl command "setblock 0 100 0 $GENERATOR" >/dev/null || true
        ctl command "setblock 0 100 1 mekanismgenerators:solar_generator" >/dev/null || true
        ctl command "setblock 0 100 2 mekanismgenerators:wind_generator" >/dev/null || true
        ctl command "setblock 0 100 5 mekanismgenerators:advanced_solar_generator" >/dev/null || true
        ctl command "setblock 0 100 6 mekanismgenerators:bio_generator" >/dev/null || true
        ctl give "$GENERATOR" 1 >/dev/null 2>&1 || true
        ctl wait 6
        local placed
        placed=$(ctl block 0 100 0 | jq -r '.name // .block // ""')
        echo "  placed block: $placed"
        [ "$placed" = "minecraft:air" ] || fail "the control game holds $placed, so the block id was known"
        placed=$(ctl block 0 100 1 | jq -r '.name // .block // ""')
        echo "  placed solar block: $placed"
        [ "$placed" = "minecraft:air" ] || fail "the control game holds $placed, so the solar block id was known"
        placed=$(ctl block 0 100 2 | jq -r '.name // .block // ""')
        echo "  placed wind block: $placed"
        [ "$placed" = "minecraft:air" ] || fail "the control game holds $placed, so the wind block id was known"
        placed=$(ctl block 0 100 5 | jq -r '.name // .block // ""')
        echo "  placed advanced block: $placed"
        [ "$placed" = "minecraft:air" ] || fail "the control game holds $placed, so the advanced block id was known"
        placed=$(ctl block 0 100 6 | jq -r '.name // .block // ""')
        echo "  placed bio block: $placed"
        [ "$placed" = "minecraft:air" ] || fail "the control game holds $placed, so the bio block id was known"
        ctl command "setblock 0 100 7 mekanismgenerators:turbine_casing" >/dev/null || true
        ctl wait 6
        placed=$(ctl block 0 100 7 | jq -r '.name // .block // ""')
        echo "  placed turbine block: $placed"
        [ "$placed" = "minecraft:air" ] || fail "the control game holds $placed, so the turbine block id was known"
        ctl command "setblock 0 100 8 mekanismgenerators:fusion_reactor_frame" >/dev/null || true
        ctl command "setblock 0 100 9 mekanismgenerators:fusion_reactor_port" >/dev/null || true
        ctl command "setblock 0 100 10 mekanismgenerators:fusion_reactor_controller" >/dev/null || true
        ctl command "setblock 0 100 11 mekanismgenerators:laser_focus_matrix" >/dev/null || true
        ctl wait 6
        for i in 8 9 10 11; do
            placed=$(ctl block 0 100 "$i" | jq -r '.name // .block // ""')
            echo "  placed fusion block($i): $placed"
            [ "$placed" = "minecraft:air" ] || fail "the control game holds $placed, so the fusion block id was known"
        done
        ctl inventory | jq -e --arg item "$GENERATOR" \
            '[(.hotbar // [])[], (.main // [])[] | select(.item == $item)] | length == 0' >/dev/null \
            || fail "the control game gave a heat generator item"
        local line
        line=$(info 0 100 0)
        echo "  native command: $line"
        case "$line" in
            NO-INFO*) ;;
            *) fail "the control game answered /mekanismgenerators (got '$line')" ;;
        esac
        echo "  without the package: no heat generator block, item or command"
        ctl quit >/dev/null 2>&1 || true
    )
    sleep 2
    rm -rf "$dir"
}

if [ "$CONTROL" = 1 ]; then
    if [ -n "$PLAIN_GAME" ]; then
        control_leg
    else
        echo "== control skipped: set PLAIN_GAME to a launcher build without this package =="
    fi
fi

echo "== launch (Overworld arena at y=100, the launcher build carrying this package) =="
launch
arena

echo "== place the generator and an unfuelled control =="
place 0 100 0 "$GENERATOR[facing=north]"
place 0 100 4 mekanismgenerators:heat_generator

echo "== control: no fuel means no FE and no heat =="
line=$(info 0 100 0)
echo "  generator: $line"
[ "$(energy_of "$line")" = 0 ] || fail "a generator with no fuel stored FE: $line"
[ "$(burning_of "$line")" = false ] || fail "a generator with no fuel is burning: $line"
[ "$(produced_of "$line")" = 0 ] || fail "a generator with no fuel is producing: $line"
ctl wait 120
line=$(info 0 100 0)
echo "  after 120 ticks: $line"
[ "$(energy_of "$line")" = 0 ] || fail "a generator with no fuel made FE: $line"
if [ "$SELFTEST" = 1 ]; then
    echo "  SELFTEST: expecting the unfuelled generator to have made FE (this must fail)"
    [ "$(energy_of "$line")" != 0 ] || fail "SELFTEST flipped: the unfuelled generator made no FE, as it should (selftest, must fail)"
fi
expect_info 0 100 4 "0/160000 FE, lava 0/24000 mB, temp 300.0 K"
echo "== the active block state: idle generators read inactive =="
state1=$(block_state_of 0 100 0)
state2=$(block_state_of 0 100 4)
echo "  gen1 state: $state1"
echo "  gen2 state: $state2"
[ "$(active_of 0 100 0)" != true ] || fail "an unfuelled generator reads active=true: $state1"
[ "$(active_of 0 100 4)" != true ] || fail "the unfuelled control reads active=true: $state2"

echo "== the Gas-Burning Generator: a ChemicalFuel burns at the jar's rate =="
# Jar numbers (tag v1.21.1-10.7.19.85): gbgTankCapacity 18,000 mB; the buffer is
# 1_000 x ChemicalUtil.hydrogenEnergyDensity() = 200,000 FE; the fuel comes from
# the parent jar's ChemicalFuel data map: mekanism:ethene burn_time 40 energy
# 705 (the `energy` field IS energyPerTick), mekanism:hydrogen burn_time 1
# energy 200 -> 200. The tank is fed by the harness command (upstream's chemical
# item slot has no item in this three-mod game).
GAS=mekanismgenerators:gas_burning_generator
place 22 100 4 "$GAS[facing=north]"
place 22 100 8 "$GAS[facing=north]"
gas_idle=$(info 22 100 4)
echo "  gas idle: $gas_idle"
[ "$(energy_of "$gas_idle")" = 0 ] || fail "an unfuelled gas generator stored FE: $gas_idle"
[ "$(gas_of "$gas_idle")" = 0 ] || fail "an unfuelled gas generator holds gas: $gas_idle"
[ "$(produced_of "$gas_idle")" = 0 ] || fail "an unfuelled gas generator produces: $gas_idle"
[ "$(active_of 22 100 4)" != true ] || fail "an unfuelled gas generator reads active=true"
# An acceptor in front keeps the 200,000 FE buffer drained while the burning
# facts are read: at 705 FE/t a few chat round trips would otherwise fill it
# and the generator would (correctly) stop burning before the light read.
place 22 100 3 "$CUBE"
set_gas 22 100 4 100
ctl wait 20
gas_line=$(info 22 100 4)
echo "  gas fed: $gas_line"
[ "$(gastype_of "$gas_line")" = mekanism:ethene ] || fail "the gas tank does not hold ethene: $gas_line"
[ "$(burning_of "$gas_line")" = true ] || fail "the gas generator is not burning: $gas_line"
gas_rate=$(rate_of "$gas_line"); gas_used=$(used_of "$gas_line"); gas_made=$(produced_of "$gas_line")
# The data map's ethene entry: `energy` 705 IS energyPerTick (hydrogen's 200 is
# what ChemicalUtil.hydrogenEnergyPerTick returns), with burn_time 40 ticks a mB.
[ "$gas_rate" = 705 ] || fail "the ethene rate is $gas_rate FE/t, the jar's data map says 705: $gas_line"
echo "  jar rate: ethene energyPerTick $gas_rate FE/t (burn_time 40 ticks a mB)"
[ "$gas_made" = $((gas_rate * gas_used)) ] \
    || fail "producing $gas_made is not rate $gas_rate x used $gas_used: $gas_line"
[ "$(active_of 22 100 4)" = true ] || fail "a burning gas generator does not read active=true"
gas_light=$(light_block_at 22 100 4)
echo "  active block light: $gas_light (expect the jar's 13)"
[ "$gas_light" = 13 ] || fail "the burning gas generator's cell reads block light $gas_light, expected 13"
if [ "$SELFTEST" = gas ]; then
    fail "SELFTEST=gas flipped: the gas generator made $gas_made FE at $gas_rate FE/t x $gas_used burn ticks as it should ($gas_line)"
fi
ctl wait 40
gas_line2=$(info 22 100 4)
[ "$(gas_of "$gas_line2")" -lt "$(gas_of "$gas_line")" ] \
    || fail "the gas tank did not drain: $gas_line2"
echo "  tank drained: $(gas_of "$gas_line") -> $(gas_of "$gas_line2") mB"
# Drop the draining acceptor again: the full-buffer control below needs the
# buffer to stay at 200,000.
ctl command "setblock 22 100 3 minecraft:air" >/dev/null

echo "== hydrogen burns out to its exact energy density =="
# 100 mB of hydrogen: burn_time 1 and 200 FE/t, so one mB is exactly one burn
# tick and 200 FE; a completed burn must read exactly 100 x 200 = 20,000 FE.
place 22 100 12 "$GAS[facing=north]"
# The ethene leg may have left the buffer full; reset it BEFORE feeding so no
# hydrogen burn tick is lost to the reset and the exact 100 x 200 accounting
# is read.
set_energy 22 100 12 0
set_gas 22 100 12 100 mekanism:hydrogen
ctl wait 20
h_line=$(info 22 100 12)
echo "  hydrogen: $h_line"
[ "$(rate_of "$h_line")" = 200 ] || fail "the hydrogen rate is not 200 FE/t: $h_line"
h_gas=$(gas_of "$h_line"); h_tries=0
while [ "$h_gas" != 0 ] && [ "$h_tries" -lt 40 ]; do
    ctl wait 10
    h_line=$(info 22 100 12)
    h_gas=$(gas_of "$h_line")
    h_tries=$((h_tries + 1))
done
echo "  hydrogen burned out: $h_line"
[ "$h_gas" = 0 ] || fail "100 mB of hydrogen did not burn out in $h_tries windows: $h_line"
[ "$(energy_of "$h_line")" = 20000 ] \
    || fail "100 mB of hydrogen made $(energy_of "$h_line") FE, not exactly 100 x 200 = 20000: $h_line"

echo "== control: a full gas buffer produces nothing and burns no gas =="
set_energy 22 100 4 200000
ctl wait 20
gas_full=$(info 22 100 4)
gas_full_tank=$(gas_of "$gas_full")
echo "  gas full: $gas_full"
[ "$(energy_of "$gas_full")" = 200000 ] || fail "the gas buffer did not stay full: $gas_full"
[ "$(produced_of "$gas_full")" = 0 ] || fail "a full gas buffer still produced: $gas_full"
[ "$(burning_of "$gas_full")" = false ] || fail "a full gas buffer still burned gas: $gas_full"
ctl wait 100
gas_full2=$(info 22 100 4)
echo "  gas full after 100 ticks: $gas_full2"
[ "$(gas_of "$gas_full2")" = "$gas_full_tank" ] \
    || fail "a full gas buffer burned gas: $(gas_of "$gas_full2") != $gas_full_tank"

echo "== the comparator reads the gas tank, and the front face emits =="
set_energy 22 100 4 0
set_gas 22 100 4 6000
ctl command "setblock 21 100 4 minecraft:comparator[facing=east]" >/dev/null
ctl command "setblock 20 100 4 minecraft:redstone_wire" >/dev/null
ctl wait 20
gas_cmp_line=$(info 22 100 4)
gas_cmp=$(gas_of "$gas_cmp_line")
want_cmp=$((gas_cmp * 15 / 18000))
got_cmp=$(comparator_power 20 100 4)
echo "  gas tank $gas_cmp mB -> comparator wire power $got_cmp (Mth.lerpDiscrete says $want_cmp)"
cmp_diff=$((got_cmp - want_cmp)); [ "$cmp_diff" -lt 0 ] && cmp_diff=$((-cmp_diff))
[ "$cmp_diff" -le 1 ] || fail "the gas comparator reads $got_cmp but $gas_cmp mB says $want_cmp"
place 22 100 3 "$CUBE"
set_energy 22 100 4 0
set_gas 22 100 4 200
front0=$(mek_energy_of "$(mek_info 22 100 3)")
ctl wait 60
front1=$(mek_energy_of "$(mek_info 22 100 3)")
gas_emit_line=$(info 22 100 4)
echo "  front cube: $front0 -> $front1 FE, generator: $gas_emit_line"
[ "$front1" -gt "$front0" ] || fail "the front cube gained nothing: $front0 -> $front1"
# 200 mB of ethene: toUse = ceil(256 x 200 / 18000) = 3, so the emit cap is
# 2 x max(200, 705 x 3) = 4,230 FE/t and the buffer holds at most one tick's
# production between drains. A full-tank feed would fill the 4,000,000 FE cube
# and then hoard at 200,000.
[ "$(energy_of "$gas_emit_line")" -lt 100000 ] \
    || fail "the generator kept its FE with an acceptor in front: $gas_emit_line"
ctl command "setblock 22 100 3 minecraft:air" >/dev/null
ctl command "setblock 21 100 4 minecraft:air" >/dev/null
ctl command "setblock 20 100 4 minecraft:air" >/dev/null
ctl wait 10

echo "== coal through a hopper becomes lava and the generator burns it =="
# The agent's `container` cannot see a native mod block entity's slots at this
# pin ("container is full"), so the fuel comes in through the block's declared
# container capability: a vanilla hopper above pushes one coal at a time, which
# is exactly how a player's automation fills it. A coal is 80 mB (1600 burn
# ticks / 20), i.e. 8 burning ticks; five hopper slots hold 320, about 2,500
# burning ticks, so the feed outlasts every later step.
place 0 101 0 minecraft:hopper
for _ in 1 2 3 4 5; do
    ctl container 0 101 0 minecraft:coal 64 >/dev/null
done
ctl wait 70
# one item became 80 mB on the first tick
line=$(info 0 100 0)
echo "  $line"
lava=$(lava_of "$line")
[ "${lava:-0}" -gt 0 ] || fail "the coal did not become lava: $line"
[ "$(burning_of "$line")" = true ] || fail "the generator is not burning: $line"

echo "== the generator makes FE and settles at its Carnot rate =="
ctl wait 300
line=$(info 0 100 0)
echo "  generator: $line"
energy=$(energy_of "$line")
lava_now=$(lava_of "$line")
produced=$(produced_of "$line")
echo "  energy $energy FE, lava $lava_now mB, producing $produced FE/t"
[ "${energy:-0}" -gt 25000 ] || fail "300 fuelled ticks made only ${energy:-0} FE: $line"
[ "$produced" = 112 ] || fail "the generator should settle at 112 FE/t, got $produced: $line"
state1=$(block_state_of 0 100 0)
echo "  gen1 state while burning: $state1"
[ "$(active_of 0 100 0)" = true ] || fail "a burning generator does not read active=true: $state1"
# A hopper feeding one item at a time keeps the tank nearly empty: the fuel is
# consumed as fast as it arrives, which is the consumption this pins.
[ "$lava_now" -lt 1000 ] || fail "the fuel was not consumed: $line"
[ "$lava_now" -gt 0 ] || fail "the fuel was consumed too fast: $line"
left=$(ctl container 0 101 0 | jq '[.slots[] | select(. != null) | .count] | add // 0')
echo "  coal left in the hopper: $left of 320"
[ "$left" -lt 320 ] || fail "no coal left the hopper: $left"
expect_info 0 100 4 "burning false"

echo "== the buffer grows by about 112 FE/t =="
before=$(energy_of "$(info 0 100 0)")
ctl wait 100
after_line=$(info 0 100 0)
after=$(energy_of "$after_line")
delta=$((after - before))
echo "  $before -> $after FE over ~100 ticks (delta $delta)"
[ "$delta" -ge 9000 ] || fail "the buffer grew only $delta FE in ~100 ticks: $after_line"
[ "$delta" -le 15000 ] || fail "the buffer grew $delta FE in ~100 ticks, faster than 112/t: $after_line"

echo "== the front face emits into an acceptor =="
# `mekanism:basic_energy_cube` is storage: it takes FE on every face and pulls
# from nothing (it has no tick of its own), so any FE it gains came from the
# generator. The block state's `facing` names the emit side (`north` is -z).
expect_info 0 100 0 "facing north"
buffered=$(energy_of "$(info 0 100 0)")
place 0 100 -1 "$CUBE"
place 0 100 1 "$CUBE"
front0=$(mek_energy_of "$(mek_info 0 100 -1)")
back0=$(mek_energy_of "$(mek_info 0 100 1)")
echo "  front cube: $front0 FE, back cube: $back0 FE"
ctl wait 100
front1=$(mek_energy_of "$(mek_info 0 100 -1)")
back1=$(mek_energy_of "$(mek_info 0 100 1)")
line=$(info 0 100 0)
dumped=$((front1 - front0))
echo "  generator held $buffered FE, now: $line"
echo "  front cube: $front0 -> $front1 FE (+$dumped), back cube: $back1 FE"
[ "$dumped" -ge $((buffered * 8 / 10)) ] \
    || fail "the buffered FE did not reach the front cube (+$dumped of $buffered): $line"
[ "$(energy_of "$line")" -lt 2000 ] \
    || fail "the generator kept its FE with an acceptor in front: $line"
[ "$back1" = 0 ] \
    || fail "the cube on the back face was charged ($back1 FE): the emit side is not the facing one"

echo "== the emit rate is the generator's own production =="
set_energy 0 100 0 0
ctl wait 10
rate_before=$(mek_energy_of "$(mek_info 0 100 -1)")
ctl wait 100
rate_after=$(mek_energy_of "$(mek_info 0 100 -1)")
gain=$((rate_after - rate_before))
echo "  front cube: $rate_before -> $rate_after FE over ~100 ticks (gain $gain)"
[ "$gain" -ge 9000 ] || fail "the front cube gained only $gain FE in ~100 ticks, less than ${CUBE_RATE}/t"
[ "$gain" -le 15000 ] || fail "the front cube gained $gain FE in ~100 ticks, faster than ${CUBE_RATE}/t"

echo "== counterfactual: with the front cube gone the generator stores its own FE =="
ctl command "setblock 0 100 -1 minecraft:air" >/dev/null
set_energy 0 100 0 0
ctl wait 100
grown_line=$(info 0 100 0)
grown=$(energy_of "$grown_line")
echo "  $grown_line"
[ "$grown" -ge 9000 ] || fail "with no acceptor the generator stored only $grown FE: $grown_line"
back=$(mek_energy_of "$(mek_info 0 100 1)")
[ "$back" = 0 ] || fail "the back cube was charged ($back FE) after the front one was removed"
ctl command "setblock 0 100 1 minecraft:air" >/dev/null

echo "== the lava tank is a real fluid capability (pump differential) =="
# The second generator at 0,100,4 has never had fuel: with no pump beside it
# it reads lava 0 at ambient (asserted above, restated here as the pump-absent
# half of the differential).
plain_line=$(info 0 100 4)
echo "  pump absent: $plain_line"
[ "$(lava_of "$plain_line")" = 0 ] || fail "the unfuelled generator holds lava with no pump: $plain_line"
[ "$(temp_of "$plain_line")" = "300.0" ] || fail "the unfuelled generator is hot with no pump: $plain_line"
case "$plain_line" in
    *"fuel empty"*) ;;
    *) fail "the second generator's fuel slot is not empty: $plain_line" ;;
esac
# A still-lava column under the pump's east face (the arena floor is carved
# out at x=1,z=4), then the pump itself face-adjacent to the generator, so the
# pump's fill-neighbours push reaches this generator and no other handler.
ctl command "fill 1 99 4 1 99 4 minecraft:air" >/dev/null
ctl command "fill 1 98 4 1 90 4 minecraft:lava" >/dev/null
# The pump needs FE (`rangedpumps` `use_energy` defaults to true) and only
# accepts it through its declared energy buffer: re-face the never-fuelled
# generator east so it pushes its own FE into the pump, then pre-charge it.
# (In slice 3 the pump ran without energy; the current rangedpumps spends
# 100 FE per drained source.)
ctl command "setblock 0 100 4 mekanismgenerators:heat_generator[facing=east]" >/dev/null
set_energy 0 100 4 160000
place 1 100 4 rangedpumps:pump
say "rangedpumps range 1 100 4 0"
say "rangedpumps info 1 100 4"
ctl wait 20 >/dev/null
tank_line=""
tank_lava=0
prev_lava=0
rose=""
for _ in $(seq 1 60); do
    ctl wait 20 >/dev/null
    tank_line=$(info 0 100 4)
    tank_lava=$(lava_of "$tank_line")
    tank_temp=$(temp_of "$tank_line")
    echo "  pump: $tank_line"
    # Rising while the pump supplies: a later reading holds more lava than
    # the previous one (the pump's buckets out-run the 10 mB/t burn).
    if [ "${tank_lava:-0}" -gt "$prev_lava" ] && [ "$prev_lava" -gt 0 ]; then
        rose="$prev_lava -> $tank_lava mB"
    fi
    prev_lava=${tank_lava:-0}
    if [ -n "$rose" ] && awk -v t="${tank_temp:-300.0}" 'BEGIN { exit !(t > 300.0) }'; then
        break
    fi
    tank_line=""
done
[ -n "$rose" ] || fail "the pump never filled the tank: the generator stayed at lava 0 / 300.0 K ($tank_line)"
case "$tank_line" in
    *"fuel empty"*) ;;
    *) fail "lava arrived but the fuel slot is not empty: $tank_line" ;;
esac
if [ "$SELFTEST" = tank ]; then
    fail "SELFTEST=tank flipped: the pump filled the tank as it should ($rose, temp $(temp_of "$tank_line") K)"
fi
echo "  lava rose while the pump supplied it: $rose"
# And it keeps burning that lava with no fuel: temp stays above ambient and
# lava is still in the tank a little later (the column is finite, so the
# level may fall once the pump's sources are gone — that is the burn).
ctl wait 100 >/dev/null
later_line=$(info 0 100 4)
later_lava=$(lava_of "$later_line")
echo "  pump, later: $later_line"
[ "${later_lava:-0}" -gt 0 ] \
    || fail "the filled lava vanished instead of burning down: $later_line"
awk -v t="$(temp_of "$later_line")" 'BEGIN { exit !(t > 300.0) }' \
    || fail "the tank filled but the generator stayed at ambient: $later_line"

echo "== the active block state: pump-burning reads active with an empty fuel slot =="
state2=$(block_state_of 0 100 4)
gen2_active=$(active_of 0 100 4)
echo "  gen2 state while pump-burning: $state2"
if [ "$SELFTEST" = gap4 ]; then
    [ "$gen2_active" = false ] \
        || fail "SELFTEST=gap4 flipped: gen2 reads active=$gen2_active while burning (the real assertion), so the flipped 'inactive' expectation fails as required"
fi
[ "$gen2_active" = true ] \
    || fail "the pump-burning generator does not read active=true: $state2 ($later_line)"

echo "== a comparator reads the lava tank =="
# Comparator facing east at (-1,100,4) reads gen2; its output wire is the
# cell west of it. The stone rig at z=8 is the differential.
ctl command "setblock -1 100 4 minecraft:comparator[facing=east]" >/dev/null
ctl command "setblock -2 100 4 minecraft:redstone_wire" >/dev/null
ctl command "setblock 0 100 8 minecraft:stone" >/dev/null
ctl command "setblock 1 100 8 minecraft:comparator[facing=west]" >/dev/null
ctl command "setblock 2 100 8 minecraft:redstone_wire" >/dev/null
ctl wait 20
comp_line=$(info 0 100 4)
comp_lava=$(lava_of "$comp_line")
want=$(expected_signal "$comp_lava")
got=$(comparator_power -2 100 4)
stone_got=$(comparator_power 2 100 8)
echo "  gen2: $comp_line"
echo "  comparator wire states: gen=$(block_state_of -2 100 4) stone=$(block_state_of 2 100 8)"
echo "  parsed signals: tank=$got (formula from lava ${comp_lava} mB says $want), stone=$stone_got"
[ "$stone_got" = 0 ] || fail "a comparator reading plain stone reads $stone_got"
[ "${want:-0}" -ge 1 ] || fail "the tank is not filled enough for the comparator leg: $comp_line"
diff=$((got - want)); [ "$diff" -lt 0 ] && diff=$((-diff))
[ "$diff" -le 1 ] || fail "the comparator reads $got but lava $comp_lava mB says $want: $comp_line"

echo "== control: a full buffer produces no FE and burns nothing =="
set_energy 0 100 0 160000
ctl wait 20
line=$(info 0 100 0)
full_lava=$(lava_of "$line")
echo "  full: $line"
[ "$(energy_of "$line")" = 160000 ] || fail "the full buffer changed: $line"
[ "$(produced_of "$line")" = 0 ] || fail "a full buffer still produced: $line"
[ "$(burning_of "$line")" = false ] || fail "a full buffer still burned lava: $line"
ctl wait 100
line=$(info 0 100 0)
echo "  after 100 ticks full: $line"
[ "$(energy_of "$line")" = 160000 ] || fail "a full buffer changed: $line"
[ "$(lava_of "$line")" -ge "$full_lava" ] || fail "a full buffer burned lava: $(lava_of "$line") < $full_lava"

echo "== control: with room again the lava falls 10 mB/t and FE grows =="
set_energy 0 100 0 0
ctl wait 60
line=$(info 0 100 0)
echo "  drained: $line"
[ "$(energy_of "$line")" -gt 0 ] || fail "the drained generator made no FE: $line"
[ "$(burning_of "$line")" = true ] || fail "the drained generator did not resume burning: $line"

echo "== persistence: save, quit and relaunch read the block entity back =="
# Remove the feed first, so the saved state is not moving under the comparison.
ctl command "setblock 0 101 0 minecraft:air" >/dev/null
ctl wait 20
before_line=$(info 0 100 0)
echo "  before save: $before_line"
before_energy=$(energy_of "$before_line")
before_lava=$(lava_of "$before_line")
[ "$before_energy" -gt 0 ] || fail "nothing to persist: $before_line"
# The bio leg's harness fixture is written before this save. No installed mod
# provides a bio fuel item in this three-mod game (the parent Mekanism port
# ships no mekanism:bio_fuel), and this package declares no tag of its own, so
# a world datapack supplies the c:fuels/bio tag the Bio Generator's rule reads.
# A /reload did NOT make it visible to the mod tag service (measured on the
# first hosted run: the kelp sat in the slot, fuel_value 0), so it is written
# here and the relaunch below loads it with the world.
BIO_FIXTURE_ITEM=minecraft:kelp
WORLD_DIR=$(find "$SCRATCH" -maxdepth 4 -type d -name "$WORLD" 2>/dev/null | head -1)
[ -n "$WORLD_DIR" ] && [ -d "$WORLD_DIR" ] || fail "the world folder '$WORLD' was not found under $SCRATCH"
mkdir -p "$WORLD_DIR/datapacks/bio-fixture/data/c/tags/item/fuels/block" \
         "$WORLD_DIR/datapacks/bio-fixture/data/c/tags/item/dusts"
# pack.mcmeta is required: a pack folder without it is not discovered at all
# (`FolderRepositorySource`'s required folder metadata; pack_format 121 is
# 26.3's DATA_PACK_FORMAT).
printf '{"pack":{"pack_format":121,"description":"bio fuel tag fixture"}}\n' \
    > "$WORLD_DIR/datapacks/bio-fixture/pack.mcmeta"
printf '{"values":["%s"]}\n' "$BIO_FIXTURE_ITEM" \
    > "$WORLD_DIR/datapacks/bio-fixture/data/c/tags/item/fuels/bio.json"
printf '{"values":["minecraft:redstone"]}\n' \
    > "$WORLD_DIR/datapacks/bio-fixture/data/c/tags/item/dusts/redstone.json"
echo "  harness tag written for the relaunch: $BIO_FIXTURE_ITEM in c:fuels/bio ($WORLD_DIR/datapacks/bio-fixture)"
ctl save | sed 's/^/  /'
stop_game
launch
ctl command "execute in minecraft:overworld run tp @s 0.5 100 3.5" >/dev/null
ctl wait 40 >/dev/null
after_line=$(info 0 100 0)
echo "  after relaunch: $after_line"
after_energy=$(energy_of "$after_line")
after_lava=$(lava_of "$after_line")
# The block keeps ticking between the two readings, so allow it to grow but
# never to lose what it had.
[ "$after_energy" -ge "$before_energy" ] || fail "the saved FE was lost: $before_energy -> $after_energy"
[ "$after_lava" -le "$before_lava" ] || fail "the saved lava was lost: $before_lava -> $after_lava"
echo "  (the saved compound survives: FE $before_energy -> $after_energy, lava $before_lava -> $after_lava)"

echo "== the Solar Generator: sun, shade and night =="
SOLAR=mekanismgenerators:solar_generator
place 8 100 8 "$SOLAR"
place 8 100 12 "$SOLAR"
place 8 101 12 minecraft:stone
ctl command "weather clear" >/dev/null
ctl command "time set 6000" >/dev/null
set_energy 8 100 8 0
set_energy 8 100 12 0
ctl wait 30
solar_line=$(info 8 100 8)
echo "  solar at noon: $solar_line"
[ "$(energy_of "$solar_line")" -gt 0 ] || fail "a solar generator at a clear noon stored no FE: $solar_line"
[ "$(produced_of "$solar_line")" -gt 0 ] || fail "a solar generator at a clear noon produces nothing: $solar_line"
[ "$(sees_of "$solar_line")" = true ] || fail "the noon generator does not see the sun: $solar_line"
want=$(expected_solar "$(day_of "$solar_line")" "$(peak_of "$solar_line")")
echo "  jar production for day $(day_of "$solar_line") at peak $(peak_of "$solar_line"): $want FE/t"
[ "$(produced_of "$solar_line")" = "$want" ] \
    || fail "the noon production is $(produced_of "$solar_line") FE/t, the jar formula says $want: $solar_line"
state_solar=$(block_state_of 8 100 8)
echo "  solar state at noon: $state_solar"
[ "$(active_of 8 100 8)" = true ] || fail "the producing solar generator does not read active=true: $state_solar"
if [ "$SELFTEST" = solar ]; then
    fail "SELFTEST=solar flipped: the noon generator produced $(produced_of "$solar_line") FE/t as it should ($solar_line)"
fi
echo "== the shaded twin makes nothing in daytime =="
shade_line=$(info 8 100 12)
echo "  shaded at noon: $shade_line"
[ "$(produced_of "$shade_line")" = 0 ] || fail "the shaded solar generator produced FE under its roof: $shade_line"
[ "$(sees_of "$shade_line")" = false ] || fail "the shaded generator claims to see the sun: $shade_line"
[ "$(energy_of "$shade_line")" = 0 ] || fail "the shaded generator stored FE: $shade_line"
shade_state=$(block_state_of 8 100 12)
echo "  shaded state: $shade_state"
[ "$(active_of 8 100 12)" != true ] || fail "the shaded generator reads active=true: $shade_state"
echo "== night: the exposed generator stops =="
ctl command "time set 18000" >/dev/null
ctl wait 10 >/dev/null
set_energy 8 100 8 0
ctl wait 30
night_line=$(info 8 100 8)
echo "  solar at night: $night_line"
[ "$(produced_of "$night_line")" = 0 ] || fail "the solar generator produced FE at night: $night_line"
[ "$(energy_of "$night_line")" = 0 ] || fail "the solar generator stored FE at night: $night_line"
night_state=$(block_state_of 8 100 8)
echo "  solar state at night: $night_state"
[ "$(active_of 8 100 8)" != true ] || fail "the night generator reads active=true: $night_state"
ctl command "time set 6000" >/dev/null
ctl wait 20 >/dev/null

echo "== the Solar Generator emits down at the doubled peak into the cube below =="
# Jar rule (slice 5): emission is bottom-only at 2 * trunc(50 * peak) per tick
# (TileEntityGenerator.updateMaxOutputRaw doubles the raw peak). The peak is
# parsed from the generator's own info line BEFORE any cube is placed; the
# expected gain and its tolerance are stated up front, before the wait:
# over ~100 ticks the cube below must gain emit_rate * 100 FE, accepted
# within [80%, 130%] (the window absorbs the chat latency between the two
# cube readings, as the heat leg's 9000-15000 window for 11200 does; a
# merely production-rate push at 44 FE/t would land near 4,400 FE and
# fail). The exact rate proof is tick-stamped: the solar info lines before
# and after carry the buffer and the world time `t=` of the same tick, with
# production 0 throughout (the cube above covers the sky-read cell), so
# the buffer fall between them must equal emit_rate * (t1 - t0) exactly,
# with no latency window at all.
# The buffer is preloaded to 20,000 FE first: noon production is only
# 44 FE/t, so an unpreloaded generator could never fill a cube at 88 FE/t,
# and the control cube above covers the cell the sky read uses, so the
# preloaded drain is what the gain measures either way.
emit_solar_line=$(info 8 100 8)
emit_peak=$(peak_of "$emit_solar_line")
emit_rate=$(python3 - "$emit_peak" <<'PY'
import sys
print(2 * int(50 * float(sys.argv[1])))
PY
)
emit_expected=$((emit_rate * 100))
emit_low=$((emit_expected * 80 / 100))
emit_high=$((emit_expected * 130 / 100))
echo "  solar before cubes: $emit_solar_line"
echo "  derived emit rate: 2 * trunc(50 * peak $emit_peak) = $emit_rate FE/t; expected gain over ~100 ticks = $emit_expected FE, accepted range [$emit_low, $emit_high] (80%-130%)"
[ "$emit_rate" -gt 0 ] || fail "could not derive a positive emit rate from peak '$emit_peak': $emit_solar_line"
place 8 99 8 "$CUBE"
place 8 101 8 "$CUBE"
set_energy 8 100 8 20000
emit_solar_loaded=$(info 8 100 8)
echo "  solar preloaded, cubes in place: $emit_solar_loaded"
below0=$(mek_energy_of "$(mek_info 8 99 8)")
above0=$(mek_energy_of "$(mek_info 8 101 8)")
echo "  cube below: $below0 FE, cube above: $above0 FE (baselines)"
ctl wait 100
below1=$(mek_energy_of "$(mek_info 8 99 8)")
above1=$(mek_energy_of "$(mek_info 8 101 8)")
emit_solar_after=$(info 8 100 8)
emit_gain=$((below1 - below0))
echo "  cube below: $below0 -> $below1 FE (gain $emit_gain over ~100 ticks, expected ~$emit_expected FE in [$emit_low, $emit_high])"
echo "  cube above: $above0 -> $above1 FE"
echo "  solar after: $emit_solar_after"
[ "$above0" = 0 ] || fail "the control cube above did not start at 0 FE ($above0)"
[ "$above1" = 0 ] || fail "the cube above was charged ($above1 FE): the emit side is not bottom-only"
[ "$emit_gain" -ge "$emit_low" ] && [ "$emit_gain" -le "$emit_high" ] \
    || fail "the cube below gained $emit_gain FE in ~100 ticks, expected ~$emit_expected FE (2 * trunc(50 * peak $emit_peak) = $emit_rate FE/t) in [$emit_low, $emit_high]: $emit_solar_after"
# Exact tick-stamped rate proof: both solar lines carry the buffer and the
# world time of the tick that wrote them, and production was 0 at both
# ends (the cube above shades the sky-read cell for the whole window), so
# the buffer fall must be exactly emit_rate per elapsed tick.
emit_b0=$(energy_of "$emit_solar_loaded")
emit_b1=$(energy_of "$emit_solar_after")
emit_t0=$(t_of "$emit_solar_loaded")
emit_t1=$(t_of "$emit_solar_after")
emit_dt=$((emit_t1 - emit_t0))
emit_moved=$((emit_b0 - emit_b1))
emit_exact=$((emit_rate * emit_dt))
echo "  exact accounting: buffer $emit_b0 -> $emit_b1 FE over t=$emit_t0 -> $emit_t1 (${emit_dt} ticks, produced $(produced_of "$emit_solar_loaded") then $(produced_of "$emit_solar_after") FE/t), moved $emit_moved FE = $emit_rate FE/t x $emit_dt ticks = $emit_exact FE"
[ "$(produced_of "$emit_solar_loaded")" = 0 ] || fail "the preloaded generator produced FE under the above cube, so the buffer fall is not emission alone: $emit_solar_loaded"
[ "$(produced_of "$emit_solar_after")" = 0 ] || fail "the generator produced FE during the emit window, so the buffer fall is not emission alone: $emit_solar_after"
[ "$emit_moved" = "$emit_exact" ] \
    || fail "the buffer fell $emit_moved FE in $emit_dt ticks, not exactly $emit_rate FE/t x $emit_dt = $emit_exact FE"
if [ "$SELFTEST" = solar-emit ]; then
    fail "SELFTEST=solar-emit flipped: the cube below gained $emit_gain FE at $emit_rate FE/t as it should (expected ~$emit_expected FE)"
fi
echo "  emit-down proven: below cube gained $emit_gain FE (~$emit_rate FE/t over ~100 ticks), above cube unchanged at 0 FE"

echo "== the Wind Generator: altitude, ceiling clamp and blocked sky =="
WIND=mekanismgenerators:wind_generator
# Low height: the arena floor generator at y=100 reads the cell at y=104.
# The jar interpolates 60..480 FE/t between the effective minY (24) and the
# clamped ceiling; `above`, `miny` and `maxy` are parsed from the info line
# and the expected production is recomputed through the jar formula.
place 12 100 8 "$WIND"
place 12 100 12 "$WIND"
ctl command "fill 11 105 11 13 105 13 minecraft:stone" >/dev/null
set_energy 12 100 8 0
set_energy 12 100 12 0
ctl wait 40
wind_low_line=$(info 12 100 8)
echo "  wind at y=100: $wind_low_line"
[ "$(energy_of "$wind_low_line")" -gt 0 ] || fail "a wind generator at y=100 stored no FE: $wind_low_line"
[ "$(produced_of "$wind_low_line")" -gt 0 ] || fail "a wind generator at y=100 produces nothing: $wind_low_line"
[ "$(above_of "$wind_low_line")" = 104 ] || fail "the low generator did not read y+4: $wind_low_line"
[ "$(miny_of "$wind_low_line")" = 24 ] || fail "the low generator's miny is not the jar config minimum: $wind_low_line"
want_wind=$(expected_wind "$(above_of "$wind_low_line")" "$(miny_of "$wind_low_line")" "$(maxy_of "$wind_low_line")")
echo "  jar production at above $(above_of "$wind_low_line") between miny $(miny_of "$wind_low_line") and maxy $(maxy_of "$wind_low_line"): $want_wind FE/t"
[ "$want_wind" = 173 ] || fail "the parsed heights do not give the jar's y=100 production (173): above=$(above_of "$wind_low_line") miny=$(miny_of "$wind_low_line") maxy=$(maxy_of "$wind_low_line")"
[ "$(produced_of "$wind_low_line")" = "$want_wind" ] \
    || fail "the y=100 production is $(produced_of "$wind_low_line") FE/t, the jar formula says $want_wind: $wind_low_line"
wind_low_state=$(block_state_of 12 100 8)
echo "  wind state at y=100: $wind_low_state"
[ "$(active_of 12 100 8)" = true ] || fail "the producing wind generator does not read active=true: $wind_low_state"
if [ "$SELFTEST" = wind ]; then
    fail "SELFTEST=wind flipped: the y=100 generator produced $(produced_of "$wind_low_line") FE/t as it should ($wind_low_line)"
fi
echo "== the roofed wind twin makes nothing =="
wind_blocked_line=$(info 12 100 12)
echo "  blocked wind: $wind_blocked_line"
[ "$(produced_of "$wind_blocked_line")" = 0 ] || fail "the roofed wind generator produced FE: $wind_blocked_line"
[ "$(energy_of "$wind_blocked_line")" = 0 ] || fail "the roofed wind generator stored FE: $wind_blocked_line"
wind_blocked_state=$(block_state_of 12 100 12)
echo "  blocked wind state: $wind_blocked_state"
[ "$(active_of 12 100 12)" != true ] || fail "the roofed wind generator reads active=true: $wind_blocked_state"
echo "== near the build ceiling the production clamps to the jar maximum =="
ctl tp 12.5 316 10.5 >/dev/null
ctl wait 20
ctl command "fill 10 314 6 14 314 10 minecraft:stone" >/dev/null
ctl wait 20
place 12 315 8 "$WIND"
set_energy 12 315 8 0
ctl wait 60
wind_high_line=$(info 12 315 8)
echo "  wind at y=315: $wind_high_line"
[ "$(energy_of "$wind_high_line")" -gt 0 ] || fail "a wind generator at y=315 stored no FE: $wind_high_line"
[ "$(above_of "$wind_high_line")" = 319 ] || fail "the ceiling generator did not clamp at maxy: $wind_high_line"
[ "$(maxy_of "$wind_high_line")" = 319 ] || fail "the ceiling generator's maxy is not the overworld logical ceiling minus one: $wind_high_line"
want_wind_high=$(expected_wind "$(above_of "$wind_high_line")" "$(miny_of "$wind_high_line")" "$(maxy_of "$wind_high_line")")
echo "  jar production at above $(above_of "$wind_high_line") between miny $(miny_of "$wind_high_line") and maxy $(maxy_of "$wind_high_line"): $want_wind_high FE/t"
[ "$want_wind_high" = 480 ] || fail "the parsed ceiling heights do not give the jar maximum (480): $wind_high_line"
[ "$(produced_of "$wind_high_line")" = "$want_wind_high" ] \
    || fail "the y=315 production is $(produced_of "$wind_high_line") FE/t, the jar formula says $want_wind_high: $wind_high_line"
wind_high_state=$(block_state_of 12 315 8)
echo "  wind state at y=315: $wind_high_state"
[ "$(active_of 12 315 8)" = true ] || fail "the ceiling wind generator does not read active=true: $wind_high_state"
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 10

echo "== the Wind Generator emits its doubled maximum, split across the front and bottom cubes =="
# Jar rule: ENERGY_SIDES = {FRONT, BOTTOM}, and updateMaxOutputRaw doubles the
# constructor supplier, so CableUtils.emit gets maxOutput = 2 x 480 = 960 FE/t
# ONCE for both sides; EmitUtils.sendToAcceptors splits that total fairly among
# the acceptor handlers (480 each when both have room, all 960 when only one
# accepts). The y=315 generator above produced the parsed 480 maximum, so the
# total is derived from a value this run read, not a hardcoded constant.
wind_max_generation=$(produced_of "$wind_high_line")
wind_emit_rate=$((2 * wind_max_generation))
wind_emit_share=$((wind_emit_rate / 2))
wind_emit_expected=$((wind_emit_share * 100))
wind_emit_low=$((wind_emit_expected * 80 / 100))
wind_emit_high=$((wind_emit_expected * 130 / 100))
echo "  derived emit rate: 2 x max generation $wind_max_generation = $wind_emit_rate FE/t TOTAL, split over the two acceptor sides = $wind_emit_share FE/t each; expected gain over ~100 ticks = $wind_emit_expected FE, accepted range [$wind_emit_low, $wind_emit_high] (80%-130%)"
[ "$wind_emit_rate" = 960 ] || fail "the parsed ceiling production '$wind_max_generation' does not give the jar's doubled maximum output (960): $wind_high_line"
# Roof the +4 cell so the emit window is pure emission: production is 0 at both
# bracket infos, which the exact accounting below requires.
ctl command "setblock 12 104 8 minecraft:stone" >/dev/null
place 12 100 7 "$CUBE"
place 12 99 8 "$CUBE"
place 12 100 9 "$CUBE"
set_energy 12 100 8 200000
wind_loaded=$(info 12 100 8)
echo "  wind preloaded, cubes in place: $wind_loaded"
wind_front0=$(mek_energy_of "$(mek_info 12 100 7)")
wind_below0=$(mek_energy_of "$(mek_info 12 99 8)")
wind_back0=$(mek_energy_of "$(mek_info 12 100 9)")
echo "  cube front: $wind_front0 FE, cube below: $wind_below0 FE, cube back: $wind_back0 FE (baselines)"
ctl wait 100
wind_front1=$(mek_energy_of "$(mek_info 12 100 7)")
wind_below1=$(mek_energy_of "$(mek_info 12 99 8)")
wind_back1=$(mek_energy_of "$(mek_info 12 100 9)")
wind_after=$(info 12 100 8)
wind_front_gain=$((wind_front1 - wind_front0))
wind_below_gain=$((wind_below1 - wind_below0))
echo "  cube front: $wind_front0 -> $wind_front1 FE (gain $wind_front_gain over ~100 ticks, expected ~$wind_emit_expected FE in [$wind_emit_low, $wind_emit_high])"
echo "  cube below: $wind_below0 -> $wind_below1 FE (gain $wind_below_gain, expected ~$wind_emit_expected FE in [$wind_emit_low, $wind_emit_high])"
echo "  cube back: $wind_back0 -> $wind_back1 FE"
echo "  wind after: $wind_after"
[ "$wind_back0" = 0 ] || fail "the control cube behind the wind generator did not start at 0 FE ($wind_back0)"
[ "$wind_back1" = 0 ] || fail "the cube behind the wind generator was charged ($wind_back1 FE): the emit sides are not front and bottom only"
[ "$wind_front_gain" -ge "$wind_emit_low" ] && [ "$wind_front_gain" -le "$wind_emit_high" ] \
    || fail "the front cube gained $wind_front_gain FE in ~100 ticks, expected ~$wind_emit_expected FE (half of 2 x $wind_max_generation) in [$wind_emit_low, $wind_emit_high]: $wind_after"
[ "$wind_below_gain" -ge "$wind_emit_low" ] && [ "$wind_below_gain" -le "$wind_emit_high" ] \
    || fail "the cube below gained $wind_below_gain FE in ~100 ticks, expected ~$wind_emit_expected FE in [$wind_emit_low, $wind_emit_high]: $wind_after"
wind_b0=$(energy_of "$wind_loaded")
wind_b1=$(energy_of "$wind_after")
wind_t0=$(t_of "$wind_loaded")
wind_t1=$(t_of "$wind_after")
wind_dt=$((wind_t1 - wind_t0))
wind_moved=$((wind_b0 - wind_b1))
wind_exact=$((wind_emit_rate * wind_dt))
echo "  exact accounting: buffer $wind_b0 -> $wind_b1 FE over t=$wind_t0 -> t=$wind_t1 (${wind_dt} ticks, produced $(produced_of "$wind_loaded") then $(produced_of "$wind_after") FE/t), moved $wind_moved FE = $wind_emit_rate FE/t TOTAL x $wind_dt ticks = $wind_exact FE"
[ "$(produced_of "$wind_loaded")" = 0 ] || fail "the preloaded wind generator produced FE under the roof, so the buffer fall is not emission alone: $wind_loaded"
[ "$(produced_of "$wind_after")" = 0 ] || fail "the wind generator produced FE during the emit window, so the buffer fall is not emission alone: $wind_after"
[ "$wind_moved" = "$wind_exact" ] \
    || fail "the buffer fell $wind_moved FE in $wind_dt ticks, not exactly $wind_emit_rate FE/t total x $wind_dt = $wind_exact FE (a per-side full cap would fall twice that)"
if [ "$SELFTEST" = wind-emit ]; then
    fail "SELFTEST=wind-emit flipped: the front cube gained $wind_front_gain FE and the bottom cube $wind_below_gain FE at $wind_emit_rate FE/t total as they should (expected ~$wind_emit_expected FE each)"
fi
echo "  emit proven: front cube +$wind_front_gain FE, bottom cube +$wind_below_gain FE (~$wind_emit_share FE/t each), back cube unchanged at 0 FE"

echo "== the Advanced Solar Generator: nine cells, noon, shade and night =="
ADVANCED=mekanismgenerators:advanced_solar_generator
place 20 100 8 "$ADVANCED"
place 20 100 12 "$ADVANCED"
ctl command "fill 19 102 11 21 102 13 minecraft:stone" >/dev/null
ctl command "weather clear" >/dev/null
ctl command "time set 6000" >/dev/null
set_energy 20 100 8 0
set_energy 20 100 12 0
ctl wait 30
adv_line=$(info 20 100 8)
echo "  advanced at noon: $adv_line"
[ "$(energy_of "$adv_line")" -gt 0 ] || fail "an advanced solar generator at a clear noon stored no FE: $adv_line"
[ "$(produced_of "$adv_line")" -gt 0 ] || fail "an advanced solar generator at a clear noon produces nothing: $adv_line"
[ "$(sees_of "$adv_line")" = true ] || fail "the noon advanced generator does not see the sun: $adv_line"
[ "$(cells_of "$adv_line")" = 9 ] || fail "the noon advanced generator does not read all nine cells seeing the sun: $adv_line"
want_adv=$(expected_advanced "$(day_of "$adv_line")" "$(peak_of "$adv_line")")
echo "  jar production for day $(day_of "$adv_line") at average peak $(peak_of "$adv_line"): $want_adv FE/t"
[ "$want_adv" = 264 ] || fail "the parsed peak/day do not give the jar's plains-noon production (264): day=$(day_of "$adv_line") peak=$(peak_of "$adv_line")"
[ "$(produced_of "$adv_line")" = "$want_adv" ] \
    || fail "the noon advanced production is $(produced_of "$adv_line") FE/t, the jar formula says $want_adv: $adv_line"
adv_state=$(block_state_of 20 100 8)
echo "  advanced state at noon: $adv_state"
[ "$(active_of 20 100 8)" = true ] || fail "the producing advanced generator does not read active=true: $adv_state"
echo "== the roofed advanced twin makes nothing =="
adv_shade_line=$(info 20 100 12)
echo "  roofed advanced at noon: $adv_shade_line"
[ "$(produced_of "$adv_shade_line")" = 0 ] || fail "the roofed advanced generator produced FE under its roof: $adv_shade_line"
[ "$(sees_of "$adv_shade_line")" = false ] || fail "the roofed advanced generator claims to see the sun: $adv_shade_line"
[ "$(energy_of "$adv_shade_line")" = 0 ] || fail "the roofed advanced generator stored FE: $adv_shade_line"
adv_shade_state=$(block_state_of 20 100 12)
echo "  roofed advanced state: $adv_shade_state"
[ "$(active_of 20 100 12)" != true ] || fail "the roofed advanced generator reads active=true: $adv_shade_state"
echo "== night: the exposed advanced generator stops =="
ctl command "time set 18000" >/dev/null
ctl wait 10 >/dev/null
set_energy 20 100 8 0
ctl wait 30
adv_night_line=$(info 20 100 8)
echo "  advanced at night: $adv_night_line"
[ "$(produced_of "$adv_night_line")" = 0 ] || fail "the advanced generator produced FE at night: $adv_night_line"
[ "$(sees_of "$adv_night_line")" = false ] || fail "the advanced generator claims to see the sun at night: $adv_night_line"
[ "$(energy_of "$adv_night_line")" = 0 ] || fail "the advanced generator stored FE at night: $adv_night_line"
adv_night_state=$(block_state_of 20 100 8)
echo "  advanced state at night: $adv_night_state"
[ "$(active_of 20 100 8)" != true ] || fail "the night advanced generator reads active=true: $adv_night_state"
ctl command "time set 6000" >/dev/null
ctl wait 20 >/dev/null

echo "== the heat generator's block-entity shape is its own drum shape =="
# Upstream: GeneratorsBlockTypes.HEAT_GENERATOR carries
# AttributeCustomShape(BlockShapes.HEAT_GENERATOR) - 16 boxes in pixels,
# rotated per horizontal facing. The port declares shapes_from_block_entity
# on the heat block and its block entity publishes the same boxes;
# /mekanismgenerators shape reads the level's own shape tables.
heat_shape_line=$(shape_info 0 100 0)
echo "  heat shape: $heat_shape_line"
python3 - "$heat_shape_line" <<'PY'
import re, sys
line = sys.argv[1]
m = re.search(r'outline (\d+) (.*); collision (\d+) (.*)$', line)
if not m:
    sys.exit(f"heat shape line does not parse: {line!r}")
def boxes(text):
    return [[float(v) for v in b.split(',')] for b in re.findall(r'\[([^\[\]]+)\]', text)]
def union(bs):
    return [min(b[i] for b in bs) for i in range(3)] + [max(b[i + 3] for b in bs) for i in range(3)]
def inside(bs, p):
    return any(all(p[a] >= b[a] and p[a] <= b[a + 3] for a in range(3)) for b in bs)
def volume(bs):
    xs = sorted({v for b in bs for v in (b[0], b[3])})
    zs = sorted({v for b in bs for v in (b[2], b[5])})
    total = 0.0
    for x0, x1 in zip(xs, xs[1:]):
        for z0, z1 in zip(zs, zs[1:]):
            ys = sorted((b[1], b[4]) for b in bs if b[0] <= x0 and x1 <= b[3] and b[2] <= z0 and z1 <= b[5])
            h, cur = 0.0, None
            for lo, hi in ys:
                if cur is None:
                    cur = [lo, hi]
                elif lo <= cur[1]:
                    cur[1] = max(cur[1], hi)
                else:
                    h += cur[1] - cur[0]
                    cur = [lo, hi]
            if cur:
                h += cur[1] - cur[0]
            total += (x1 - x0) * (z1 - z0) * h
    return total
# Upstream BlockShapes.HEAT_GENERATOR, in pixels, in its own order: drum,
# base, ring1, ring2, back, bar1, bar2, port, fin7, fin8, fin1..fin6.
upstream = [
    [0, 7, 6, 16, 16, 15], [0, 0, 0, 16, 6, 16], [3, 6, 5, 5, 15, 16],
    [11, 6, 5, 13, 15, 16], [0, 6, 2, 16, 16, 5], [3, 6, 1, 5, 15, 2],
    [11, 6, 1, 13, 15, 2], [4, 6, 0, 12, 12, 2], [0, 13, 0, 16, 14, 2],
    [0, 15, 0, 16, 16, 2], [0, 11, 0, 4, 12, 2], [0, 9, 0, 4, 10, 2],
    [0, 7, 0, 4, 8, 2], [12, 11, 0, 16, 12, 2], [12, 9, 0, 16, 10, 2],
    [12, 7, 0, 16, 8, 2]]
outline, collision = boxes(m.group(2)), boxes(m.group(4))
assert int(m.group(1)) == len(outline) and outline, "outline count"
assert int(m.group(3)) == len(collision) and collision, "collision count"
assert len(collision) > 1, f"collision is {len(collision)} box(es): the shape is the template cube, not upstream's"
assert [0, 0, 0, 16, 16, 16] not in collision, "the full cube is in the collision"
want = [0, 0, 0, 16, 16, 16]
for name, bs in (("outline", outline), ("collision", collision)):
    got = union(bs)
    assert all(abs(g - w) < 1e-9 for g, w in zip(got, want)), f"{name} union {got} != {want}"
assert abs(volume(collision) - volume(outline)) < 1e-9, "outline and collision differ"
assert abs(volume(collision) - volume(upstream)) < 1e-9, \
    f"collision volume {volume(collision)} != upstream's {volume(upstream)}"
# Inside/outside probes read by hand from upstream's boxes: the drum, the
# base below it and the back ring are solid; the enclosed gap between the
# base/drum and the back ring is open (a cube would be solid there), and
# nothing stands above the cell.
for p in ([8, 8, 8], [8, 3, 8], [8, 6.5, 3]):
    assert inside(collision, p), f"{p} is not in the collision"
for p in ([8, 6.5, 5.5], [8, 17, 8]):
    assert not inside(collision, p), f"{p} is in the collision"
print(f"  parsed: outline {len(outline)} box(es), collision {len(collision)} box(es), union {want}, volume {volume(collision):.4f} (upstream {volume(upstream):.4f}, cube 4096)")
PY
echo "== the heat generator's top is solid at the cube top =="
ctl tp 0.5 104 0.5
ctl wait 60
heat_y=$(ctl state | jq -r '.player.position[1] // 0')
echo "  player dropped onto the heat generator: y=$heat_y"
place 4 100 0 minecraft:stone
ctl tp 4.5 104 0.5
ctl wait 60
heat_cube_y=$(ctl state | jq -r '.player.position[1] // 0')
echo "  player dropped onto the stone control: y=$heat_cube_y"
awk -v y="$heat_y" 'BEGIN { exit !(y > 100.9 && y < 101.1) }' \
    || fail "the player did not stop at the generator's cube top (y=$heat_y)"
awk -v y="$heat_cube_y" 'BEGIN { exit !(y > 100.9 && y < 101.1) }' \
    || fail "the stone control did not keep the full cube (y=$heat_cube_y, expected 101.0)"
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 4
if [ "$SELFTEST" = shape ]; then
    fail "SELFTEST=shape flipped: the parsed heat collision is upstream's 16-box shape (volume below the cube's) and a dropped player stands at its cube top as it should (selftest: must fail)"
fi

echo "== the solar generator's block-entity shape is its own panel shape =="
# Upstream: GeneratorsBlockTypes.SOLAR_GENERATOR carries
# AttributeCustomShape(BlockShapes.SOLAR_GENERATOR) - 10 boxes in pixels,
# rotated per horizontal facing. The port declares shapes_from_block_entity
# on the solar block and its block entity publishes the same boxes;
# /mekanismgenerators shape reads the level's own shape tables. A fresh block
# at 4,100,8 so nothing stands above it for the drop below.
place 4 100 8 "$SOLAR[facing=north]"
solar_shape_line=$(shape_info 4 100 8)
echo "  solar shape: $solar_shape_line"
python3 - "$solar_shape_line" <<'PY'
import re, sys
line = sys.argv[1]
m = re.search(r'outline (\d+) (.*); collision (\d+) (.*)$', line)
if not m:
    sys.exit(f"solar shape line does not parse: {line!r}")
def boxes(text):
    return [[float(v) for v in b.split(',')] for b in re.findall(r'\[([^\[\]]+)\]', text)]
def union(bs):
    return [min(b[i] for b in bs) for i in range(3)] + [max(b[i + 3] for b in bs) for i in range(3)]
def inside(bs, p):
    return any(all(p[a] >= b[a] and p[a] <= b[a + 3] for a in range(3)) for b in bs)
def volume(bs):
    xs = sorted({v for b in bs for v in (b[0], b[3])})
    zs = sorted({v for b in bs for v in (b[2], b[5])})
    total = 0.0
    for x0, x1 in zip(xs, xs[1:]):
        for z0, z1 in zip(zs, zs[1:]):
            ys = sorted((b[1], b[4]) for b in bs if b[0] <= x0 and x1 <= b[3] and b[2] <= z0 and z1 <= b[5])
            h, cur = 0.0, None
            for lo, hi in ys:
                if cur is None:
                    cur = [lo, hi]
                elif lo <= cur[1]:
                    cur[1] = max(cur[1], hi)
                else:
                    h += cur[1] - cur[0]
                    cur = [lo, hi]
            if cur:
                h += cur[1] - cur[0]
            total += (x1 - x0) * (z1 - z0) * h
    return total
# Upstream BlockShapes.SOLAR_GENERATOR, in pixels, in its own order: the
# panel, port, connector, rod1, rod2, rod3 (east), rod3 (west), rod4, pipe
# base and bottom plate.
upstream = [
    [0, 6, 0, 16, 8, 16], [4, 0, 4, 12, 1, 12], [6, 4, 6, 10, 6, 10],
    [7, 2, 7, 9, 4, 9], [5, 1, 5, 6, 5, 6], [10, 1, 5, 11, 5, 6],
    [5, 1, 10, 6, 5, 11], [10, 1, 10, 11, 5, 11], [6, 1, 6, 10, 2, 10],
    [1, 5, 1, 15, 6, 15]]
outline, collision = boxes(m.group(2)), boxes(m.group(4))
assert int(m.group(1)) == len(outline) and outline, "outline count"
assert int(m.group(3)) == len(collision) and collision, "collision count"
assert len(collision) > 1, f"collision is {len(collision)} box(es): the shape is the template cube, not upstream's"
assert [0, 0, 0, 16, 16, 16] not in collision, "the full cube is in the collision"
want = [0, 0, 0, 16, 8, 16]
for name, bs in (("outline", outline), ("collision", collision)):
    got = union(bs)
    assert all(abs(g - w) < 1e-9 for g, w in zip(got, want)), f"{name} union {got} != {want}"
assert abs(volume(collision) - volume(outline)) < 1e-9, "outline and collision differ"
assert abs(volume(collision) - volume(upstream)) < 1e-9, \
    f"collision volume {volume(collision)} != upstream's {volume(upstream)}"
assert volume(collision) < 4096 - 1e-9, "the shape fills the cube"
# Inside/outside probes read by hand from upstream's boxes: the panel, the
# port under it and the bottom plate are solid; the cell above the panel and
# the space between the port and the rods are open (a cube is solid there).
for p in ([8, 7, 8], [8, 0.5, 8], [8, 5.5, 1.5]):
    assert inside(collision, p), f"{p} is not in the collision"
for p in ([8, 12, 8], [8, 3.2, 3.2]):
    assert not inside(collision, p), f"{p} is in the collision"
print(f"  parsed: outline {len(outline)} box(es), collision {len(collision)} box(es), union {want}, volume {volume(collision):.4f} (upstream {volume(upstream):.4f}, cube 4096)")
PY
echo "== the solar panel top is half a block up; the stone cube keeps the cube top =="
ctl tp 4.5 104 8.5
ctl wait 60
solar_y=$(ctl state | jq -r '.player.position[1] // 0')
echo "  player dropped onto the solar generator: y=$solar_y"
place 4 100 4 minecraft:stone
ctl tp 4.5 104 4.5
ctl wait 60
solar_cube_y=$(ctl state | jq -r '.player.position[1] // 0')
echo "  player dropped onto the stone control: y=$solar_cube_y"
awk -v y="$solar_y" 'BEGIN { exit !(y > 100.4 && y < 100.6) }' \
    || fail "the player did not stop on the solar panel's half-block top (y=$solar_y, expected 100.5)"
awk -v y="$solar_cube_y" 'BEGIN { exit !(y > 100.9 && y < 101.1) }' \
    || fail "the stone control did not keep the full cube (y=$solar_cube_y, expected 101.0)"
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 4
if [ "$SELFTEST" = solar-shape ]; then
    fail "SELFTEST=solar-shape flipped: the parsed solar collision is upstream's 10-box shape (volume below the cube's, the panel top half a block up) and a dropped player stands at 100.5 as it should (selftest: must fail)"
fi

echo "== the advanced solar generator's block-entity shape is its tall model shape =="
# Upstream: GeneratorsBlockTypes.ADVANCED_SOLAR_GENERATOR carries
# AttributeCustomShape(BlockShapes.ADVANCED_SOLAR_GENERATOR) - 17 boxes in
# pixels, .move(0, 1, 0), rotated per horizontal facing - and the block is a
# bounding block whose model spans three blocks. The port declares
# shapes_from_block_entity and its block entity publishes the same boxes;
# /mekanismgenerators shape reads the level's own shape tables.
shape_line=$(shape_info 20 100 8)
echo "  shape: $shape_line"
python3 - "$shape_line" <<'PY'
import re, sys
line = sys.argv[1]
m = re.search(r'outline (\d+) (.*); collision (\d+) (.*)$', line)
if not m:
    sys.exit(f"shape line does not parse: {line!r}")
def boxes(text):
    return [[float(v) for v in b.split(',')] for b in re.findall(r'\[([^\[\]]+)\]', text)]
def union(bs):
    return [min(b[i] for b in bs) for i in range(3)] + [max(b[i + 3] for b in bs) for i in range(3)]
def inside(bs, p):
    return any(all(p[a] >= b[a] and p[a] <= b[a + 3] for a in range(3)) for b in bs)
def volume(bs):
    xs = sorted({v for b in bs for v in (b[0], b[3])})
    zs = sorted({v for b in bs for v in (b[2], b[5])})
    total = 0.0
    for x0, x1 in zip(xs, xs[1:]):
        for z0, z1 in zip(zs, zs[1:]):
            ys = sorted((b[1], b[4]) for b in bs if b[0] <= x0 and x1 <= b[3] and b[2] <= z0 and z1 <= b[5])
            h, cur = 0.0, None
            for lo, hi in ys:
                if cur is None:
                    cur = [lo, hi]
                elif lo <= cur[1]:
                    cur[1] = max(cur[1], hi)
                else:
                    h += cur[1] - cur[0]
                    cur = [lo, hi]
            if cur:
                h += cur[1] - cur[0]
            total += (x1 - x0) * (z1 - z0) * h
    return total
outline, collision = boxes(m.group(2)), boxes(m.group(4))
assert int(m.group(1)) == len(outline) and outline, "outline count"
assert int(m.group(3)) == len(collision) and collision, "collision count"
assert len(collision) > 1, f"collision is {len(collision)} box(es): the shape is the template cube, not the model's"
assert [0, 0, 0, 16, 16, 16] not in collision, "the full cube is in the collision"
want = [-16, -15, -16, 32, 33, 32]
for name, bs in (("outline", outline), ("collision", collision)):
    got = union(bs)
    assert all(abs(g - w) < 1e-9 for g, w in zip(got, want)), f"{name} union {got} != {want}"
assert abs(volume(collision) - volume(outline)) < 1e-9, "outline and collision differ"
# Inside/outside probes read by hand from upstream's boxes: the pole and
# barrel in the cell above, both solar panels, the base below the cell; and
# two points no box covers.
for p in ([8, 24, 8], [8, 31.5, 8], [24, 31.5, 0], [-8, 31.5, 0], [8, -8, 8]):
    assert inside(collision, p), f"{p} is not in the collision"
for p in ([8, 32.9, 8], [0.5, 24, 0.5]):
    assert not inside(collision, p), f"{p} is in the collision"
print(f"  parsed: outline {len(outline)} box(es), collision {len(collision)} box(es), union {want}, volume {volume(collision):.4f}")
PY
echo "== the tall collision stops a falling player above the cell; a stone cube does not =="
ctl tp 20.5 104 8.5
ctl wait 60
tall_y=$(ctl state | jq -r '.player.position[1] // 0')
echo "  player dropped onto the advanced generator: y=$tall_y"
place 24 100 8 minecraft:stone
ctl tp 24.5 104 8.5
ctl wait 60
cube_y=$(ctl state | jq -r '.player.position[1] // 0')
echo "  player dropped onto the stone control: y=$cube_y"
awk -v y="$tall_y" 'BEGIN { exit !(y > 101.5) }' \
    || fail "the player did not stop on the tall shape (y=$tall_y): a full cube would stop them at 101.0"
awk -v y="$cube_y" 'BEGIN { exit !(y > 100.9 && y < 101.1) }' \
    || fail "the stone control did not keep the full cube (y=$cube_y, expected 101.0)"
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 4
if [ "$SELFTEST" = shape ]; then
    fail "SELFTEST=shape flipped: the player stands at $tall_y on the advanced generator's tall collision as it should (a full cube would stop them at 101.0) (selftest: must fail)"
fi

echo "== the wind, bio and gas generators' block-entity shapes are their own model shapes =="
# Upstream: GeneratorsBlockTypes carries AttributeCustomShape(BlockShapes.<ID>)
# for each: WIND_GENERATOR 21 boxes (reaching y=75.5 px), BIO_GENERATOR 6
# boxes rotated CLOCKWISE_180, GAS_BURNING_GENERATOR 23 boxes (reaching
# y=18.0858 px). The port declares shapes_from_block_entity on all three
# blocks and publishes the same boxes from their block entities; /mekanismgenerators
# shape reads the level's own shape tables. Clear cells so the drop below is clean.
place 16 100 20 "mekanismgenerators:wind_generator[facing=north]"
place 18 100 20 "mekanismgenerators:bio_generator[facing=north]"
place 20 100 20 "mekanismgenerators:gas_burning_generator[facing=north]"
wind_shape_line=$(shape_info 16 100 20)
bio_shape_line=$(shape_info 18 100 20)
gas_shape_line=$(shape_info 20 100 20)
echo "  wind shape: $wind_shape_line"
echo "  bio shape: $bio_shape_line"
echo "  gas shape: $gas_shape_line"
python3 - "$wind_shape_line" "$bio_shape_line" "$gas_shape_line" <<'PY'
import re, sys
def parse(line, label):
    m = re.search(r'outline (\d+) (.*); collision (\d+) (.*)$', line)
    if not m:
        sys.exit(f"{label} shape line does not parse: {line!r}")
    boxes = lambda t: [[float(v) for v in b.split(',')] for b in re.findall(r'\[([^\[\]]+)\]', t)]
    return boxes(m.group(2)), boxes(m.group(4))
def union(bs):
    return [min(b[i] for b in bs) for i in range(3)] + [max(b[i + 3] for b in bs) for i in range(3)]
def inside(bs, p):
    return any(all(p[a] >= b[a] and p[a] <= b[a + 3] for a in range(3)) for b in bs)
def volume(bs):
    xs = sorted({v for b in bs for v in (b[0], b[3])})
    zs = sorted({v for b in bs for v in (b[2], b[5])})
    total = 0.0
    for x0, x1 in zip(xs, xs[1:]):
        for z0, z1 in zip(zs, zs[1:]):
            ys = sorted((b[1], b[4]) for b in bs if b[0] <= x0 and x1 <= b[3] and b[2] <= z0 and z1 <= b[5])
            h, cur = 0.0, None
            for lo, hi in ys:
                if cur is None:
                    cur = [lo, hi]
                elif lo <= cur[1]:
                    cur[1] = max(cur[1], hi)
                else:
                    h += cur[1] - cur[0]
                    cur = [lo, hi]
            if cur:
                h += cur[1] - cur[0]
            total += (x1 - x0) * (z1 - z0) * h
    return total
# Upstream BlockShapes.WIND_GENERATOR, in pixels, in its own order.
wind = [
    [4.5, 68.5, 4, 11.5, 75.5, 13], [5, 5, 1, 11, 11, 11], [6, 3, 2.5, 10, 5, 4.5],
    [4, 4, 0, 12, 12, 1], [2, 1, 2, 14, 3, 14], [0, 0, 0, 16, 2, 16],
    [5.5, 68.5, 13, 10.5, 74.82, 14.3], [5.5, 68.75, 14.3, 10.5, 74.1, 14.9],
    [6.5, 68.8, 14.9, 9.5, 73.8, 15.3], [6.5, 69, 15.3, 9.5, 72, 15.6],
    [6.5, 69, 15.6, 9.5, 70.3, 16], [5.25, 67, 5.25, 10.75, 70, 10.75],
    [5, 59, 5, 11, 67, 11], [4.75, 51, 4.75, 11.25, 59, 11.25],
    [4.5, 43, 4.5, 11.5, 51, 11.5], [4.25, 35, 4.25, 11.75, 43, 11.75],
    [4, 27, 4, 12, 35, 12], [3.75, 19, 3.75, 12.25, 27, 12.25],
    [3.5, 11, 3.5, 12.5, 19, 12.5], [3.25, 15, 3.25, 12.75, 19, 12.75],
    [3, 3, 3, 13, 15, 13]]
# Upstream BlockShapes.BIO_GENERATOR after Rotation.CLOCKWISE_180, in pixels.
bio = [
    [0, 0, 0, 16, 7, 16], [3, 14.01, 0.99, 13, 15.01, 1.99],
    [13, 7, 0, 16, 16, 8], [0, 7, 0, 3, 16, 8],
    [0, 7, 8, 16, 16, 16], [2, 7, 1, 14, 15, 8]]
# Upstream BlockShapes.GAS_BURNING_GENERATOR, in pixels, in its own order.
gas = [
    [4, 12, 13, 12, 13, 14], [4, 11.3536, 12.6464, 12, 12.8536, 13.6464],
    [0.5, 12, 4, 2, 13, 12], [2, 12, 4, 3, 13, 12],
    [1, 5, 4, 2, 5, 12], [4, 5, 14, 12, 5, 15],
    [14, 5, 4, 15, 5, 12], [4, 5, 1, 12, 5, 2],
    [4, 12, 2, 12, 13, 3], [4, 10.6464, 2.0607, 12, 12.1464, 3.0607],
    [12.8431, 17.0858, 4, 14.3431, 18.0858, 12], [13, 12, 4, 14, 13, 12],
    [3, 6, 3, 13, 16, 13], [12, 5, 1, 15, 14, 4],
    [1, 5, 1, 4, 14, 4], [1, 5, 12, 4, 14, 15], [12, 5, 12, 15, 14, 15],
    [0, 0, 0, 16, 4, 16], [2, 4, 2, 14, 5, 14],
    [4, 4, 0, 12, 12, 1], [15, 4, 4, 16, 12, 12],
    [4, 4, 15, 12, 12, 16], [0, 4, 4, 1, 12, 12]]
expect = [
    ("wind", parse(sys.argv[1], "wind"), wind, [0, 0, 0, 16, 75.5, 16], 5468.765,
     ([8, 0.8, 8], [8, 40, 8], [8, 72, 14]), ([1.6, 40, 1.6], [8, 78.4, 8])),
    ("bio", parse(sys.argv[2], "bio"), bio, [0, 0, 0, 16, 16, 16], 3936.199,
     ([8, 3.2, 8], [8, 11.2, 12], [14.4, 11.2, 4]), ([8, 15.36, 1.6], [8, 15.5, 4])),
    ("gas", parse(sys.argv[3], "gas"), gas, [0, 0, 0, 16, 18.0858, 16], 2785.51415552,
     ([8, 1.6, 8], [8, 11.2, 8], [13.6, 17.6, 8]), ([8, 17.6, 8], [8, 12.5, 0.48]))]
for name, (outline, collision), upstream, want_union, want_vol, ins, outs in expect:
    assert int(len(outline)) == len(outline) and outline, f"{name} outline count"
    assert len(collision) > 1, f"{name} collision is {len(collision)} box(es): the template cube, not upstream's"
    assert [0, 0, 0, 16, 16, 16] not in collision, f"{name} has the full cube in its collision"
    for kind, bs in (("outline", outline), ("collision", collision)):
        got = union(bs)
        assert all(abs(g - w) < 1e-6 for g, w in zip(got, want_union)), f"{name} {kind} union {got} != {want_union}"
    assert abs(volume(collision) - volume(outline)) < 1e-6, f"{name} outline and collision differ"
    assert abs(volume(collision) - volume(upstream)) < 1e-6, \
        f"{name} collision volume {volume(collision)} != upstream's {volume(upstream)}"
    assert abs(volume(collision) - want_vol) < 1e-6, f"{name} volume {volume(collision)} != {want_vol}"
    for p in ins:
        assert inside(collision, p), f"{name}: {p} is not in the collision"
    for p in outs:
        assert not inside(collision, p), f"{name}: {p} is in the collision"
    print(f"  parsed {name}: outline {len(outline)} box(es), collision {len(collision)} box(es), union {want_union}, volume {volume(collision):.6f} (upstream {want_vol}, cube 4096)")
PY
echo "== the wind collision stops a falling player above the cube; a stone cube does not =="
# The tower segments above y=27 px are 8 px wide, narrower than the player's
# 0.6-block (9.6 px) horizontal box, so a player centred on the tower stops on
# the widest ledge at y=27 px (101.6875), above the full cube's 101.0. The
# blade top at y=75.5 px is proved by the parsed box set and probes above.
ctl tp 16.5 109 20.5
ctl wait 80
wind_y=$(ctl state | jq -r '.player.position[1] // 0')
echo "  player dropped onto the wind generator: y=$wind_y"
place 16 100 24 minecraft:stone
ctl tp 16.5 109 24.5
ctl wait 80
wind_cube_y=$(ctl state | jq -r '.player.position[1] // 0')
echo "  player dropped onto the stone control: y=$wind_cube_y"
awk -v y="$wind_y" 'BEGIN { exit !(y > 101.6 && y < 101.8) }' \
    || fail "the player did not stop on the wind generator's 27-px tower ledge (y=$wind_y, expected ~101.6875)"
awk -v y="$wind_cube_y" 'BEGIN { exit !(y > 100.9 && y < 101.1) }' \
    || fail "the stone control did not keep the full cube (y=$wind_cube_y, expected 101.0)"
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 4
if [ "$SELFTEST" = wind-shape ]; then
    fail "SELFTEST=wind-shape flipped: the parsed wind/bio/gas collisions are upstream's own box shapes (volumes 5468.765/3936.199/2785.51415552) and a dropped player stands at $wind_y on the wind tower ledge as it should (selftest: must fail)"
fi


echo "== the Advanced Solar Generator emits down and front at the doubled average peak =="
# Jar rule (this slice): ENERGY_SIDES = {FRONT, BOTTOM} at
# 2 * trunc(300 * average peak) FE/t per side (TileEntityGenerator.
# updateMaxOutputRaw doubles the raw average peak). The average peak is
# parsed from the generator's own info line BEFORE any cube or roof is
# placed; the expected gain and tolerance are stated up front, before
# the wait: over ~100 ticks the acceptor must gain emit_rate * 100 FE,
# accepted within [80%, 130%] (chat latency, as the solar-emit leg). The
# exact proof is tick-stamped: with the nine cells roofed over at y=102
# production is 0 at both bracket infos, so the buffer fall between
# their `t=` ticks must equal emit_rate * dt exactly. A merely
# production-rate push (264 FE/t) would land near half the window's
# centre and fail the exact equality.
adv_emit_line=$(info 20 100 8)
adv_emit_peak=$(peak_of "$adv_emit_line")
adv_emit_rate=$(python3 - "$adv_emit_peak" <<'PY'
import sys
print(2 * int(300 * float(sys.argv[1])))
PY
)
adv_emit_expected=$((adv_emit_rate * 100))
adv_emit_low=$((adv_emit_expected * 80 / 100))
adv_emit_high=$((adv_emit_expected * 130 / 100))
echo "  advanced before cubes: $adv_emit_line"
echo "  derived emit rate: 2 * trunc(300 * average peak $adv_emit_peak) = $adv_emit_rate FE/t; expected gain over ~100 ticks = $adv_emit_expected FE, accepted range [$adv_emit_low, $adv_emit_high] (80%-130%)"
[ "$adv_emit_rate" -gt 0 ] || fail "could not derive a positive emit rate from peak '$adv_emit_peak': $adv_emit_line"
place 20 99 8 "$CUBE"
place 20 101 8 "$CUBE"
ctl command "fill 19 102 7 21 102 9 minecraft:stone" >/dev/null
set_energy 20 100 8 120000
adv_loaded=$(info 20 100 8)
echo "  advanced preloaded, cubes and roof in place: $adv_loaded"
adv_below0=$(mek_energy_of "$(mek_info 20 99 8)")
adv_above0=$(mek_energy_of "$(mek_info 20 101 8)")
echo "  cube below: $adv_below0 FE, cube above: $adv_above0 FE (baselines)"
ctl wait 100
adv_below1=$(mek_energy_of "$(mek_info 20 99 8)")
adv_above1=$(mek_energy_of "$(mek_info 20 101 8)")
adv_after=$(info 20 100 8)
adv_gain=$((adv_below1 - adv_below0))
echo "  cube below: $adv_below0 -> $adv_below1 FE (gain $adv_gain over ~100 ticks, expected ~$adv_emit_expected FE in [$adv_emit_low, $adv_emit_high])"
echo "  cube above: $adv_above0 -> $adv_above1 FE"
echo "  advanced after: $adv_after"
[ "$adv_above0" = 0 ] || fail "the control cube above did not start at 0 FE ($adv_above0)"
[ "$adv_above1" = 0 ] || fail "the cube above was charged ($adv_above1 FE): the advanced emit sides are not front and bottom only"
[ "$adv_gain" -ge "$adv_emit_low" ] && [ "$adv_gain" -le "$adv_emit_high" ] \
    || fail "the cube below gained $adv_gain FE in ~100 ticks, expected ~$adv_emit_expected FE (2 * trunc(300 * average peak $adv_emit_peak) = $adv_emit_rate FE/t) in [$adv_emit_low, $adv_emit_high]: $adv_after"
adv_b0=$(energy_of "$adv_loaded")
adv_b1=$(energy_of "$adv_after")
adv_t0=$(t_of "$adv_loaded")
adv_t1=$(t_of "$adv_after")
adv_dt=$((adv_t1 - adv_t0))
adv_moved=$((adv_b0 - adv_b1))
adv_exact=$((adv_emit_rate * adv_dt))
echo "  exact accounting (below): buffer $adv_b0 -> $adv_b1 FE over t=$adv_t0 -> $adv_t1 (${adv_dt} ticks, produced $(produced_of "$adv_loaded") then $(produced_of "$adv_after") FE/t), moved $adv_moved FE = $adv_emit_rate FE/t x $adv_dt ticks = $adv_exact FE"
[ "$(produced_of "$adv_loaded")" = 0 ] || fail "the preloaded advanced generator produced FE under the cell roof, so the buffer fall is not emission alone: $adv_loaded"
[ "$(produced_of "$adv_after")" = 0 ] || fail "the advanced generator produced FE during the emit window, so the buffer fall is not emission alone: $adv_after"
[ "$adv_moved" = "$adv_exact" ] \
    || fail "the buffer fell $adv_moved FE in $adv_dt ticks, not exactly $adv_emit_rate FE/t x $adv_dt = $adv_exact FE"
echo "  emit-down proven: below cube gained $adv_gain FE (~$adv_emit_rate FE/t over ~100 ticks), above cube unchanged at 0 FE"
echo "== the advanced front face emits, the cube below gone =="
ctl command "setblock 20 99 8 minecraft:stone" >/dev/null
place 20 100 7 "$CUBE"
set_energy 20 100 8 120000
adv_front_loaded=$(info 20 100 8)
echo "  advanced preloaded for the front leg: $adv_front_loaded"
adv_front0=$(mek_energy_of "$(mek_info 20 100 7)")
adv_above0b=$(mek_energy_of "$(mek_info 20 101 8)")
echo "  cube in front: $adv_front0 FE, cube above: $adv_above0b FE (baselines)"
ctl wait 100
adv_front1=$(mek_energy_of "$(mek_info 20 100 7)")
adv_above1b=$(mek_energy_of "$(mek_info 20 101 8)")
adv_front_after=$(info 20 100 8)
adv_front_gain=$((adv_front1 - adv_front0))
echo "  cube in front: $adv_front0 -> $adv_front1 FE (gain $adv_front_gain over ~100 ticks, expected ~$adv_emit_expected FE in [$adv_emit_low, $adv_emit_high])"
echo "  cube above: $adv_above0b -> $adv_above1b FE"
echo "  advanced after the front leg: $adv_front_after"
[ "$adv_above1b" = 0 ] || fail "the cube above was charged in the front leg ($adv_above1b FE)"
[ "$adv_front_gain" -ge "$adv_emit_low" ] && [ "$adv_front_gain" -le "$adv_emit_high" ] \
    || fail "the cube in front gained $adv_front_gain FE in ~100 ticks, expected ~$adv_emit_expected FE in [$adv_emit_low, $adv_emit_high]: $adv_front_after"
adv_fb0=$(energy_of "$adv_front_loaded")
adv_fb1=$(energy_of "$adv_front_after")
adv_ft0=$(t_of "$adv_front_loaded")
adv_ft1=$(t_of "$adv_front_after")
adv_fdt=$((adv_ft1 - adv_ft0))
adv_fmoved=$((adv_fb0 - adv_fb1))
adv_fexact=$((adv_emit_rate * adv_fdt))
echo "  exact accounting (front): buffer $adv_fb0 -> $adv_fb1 FE over t=$adv_ft0 -> $adv_ft1 (${adv_fdt} ticks, produced $(produced_of "$adv_front_loaded") then $(produced_of "$adv_front_after") FE/t), moved $adv_fmoved FE = $adv_emit_rate FE/t x $adv_fdt ticks = $adv_fexact FE"
[ "$(produced_of "$adv_front_loaded")" = 0 ] || fail "the advanced generator produced FE in the front leg, so the buffer fall is not emission alone: $adv_front_loaded"
[ "$(produced_of "$adv_front_after")" = 0 ] || fail "the advanced generator produced FE during the front window: $adv_front_after"
[ "$adv_fmoved" = "$adv_fexact" ] \
    || fail "the buffer fell $adv_fmoved FE in $adv_fdt ticks in the front leg, not exactly $adv_emit_rate FE/t x $adv_fdt = $adv_fexact FE"
if [ "$SELFTEST" = advanced-solar ]; then
    fail "SELFTEST=advanced-solar flipped: the cube below gained $adv_gain FE and the cube in front $adv_front_gain FE at $adv_emit_rate FE/t as they should (expected ~$adv_emit_expected FE)"
fi
echo "  emit-front proven: front cube gained $adv_front_gain FE (~$adv_emit_rate FE/t over ~100 ticks), above cube unchanged at 0 FE"

echo "== the advanced solar generator splits its doubled maximum across the front and bottom cubes at once =="
# Jar rule: ENERGY_SIDES = {FRONT, BOTTOM}, and TileEntityGenerator.onUpdateServer
# hands CableUtils.emit the doubled average peak ONCE; EmitUtils.sendToAcceptors
# splits that total fairly across the acceptor handlers (half each when both
# have room, the whole when one does, the excess moving when one has less room).
# adv_emit_rate was derived above from this run's own parsed average peak.
place 20 99 8 "$CUBE"
set_energy 20 100 8 120000
adv_pair_loaded=$(info 20 100 8)
echo "  advanced preloaded, both cubes in place: $adv_pair_loaded"
adv_front2_0=$(mek_energy_of "$(mek_info 20 100 7)")
adv_below2_0=$(mek_energy_of "$(mek_info 20 99 8)")
adv_above2_0=$(mek_energy_of "$(mek_info 20 101 8)")
echo "  cube front: $adv_front2_0 FE, cube below: $adv_below2_0 FE, cube above: $adv_above2_0 FE (baselines)"
ctl wait 100
adv_front2_1=$(mek_energy_of "$(mek_info 20 100 7)")
adv_below2_1=$(mek_energy_of "$(mek_info 20 99 8)")
adv_above2_1=$(mek_energy_of "$(mek_info 20 101 8)")
adv_pair_after=$(info 20 100 8)
adv_front2_gain=$((adv_front2_1 - adv_front2_0))
adv_below2_gain=$((adv_below2_1 - adv_below2_0))
adv_pair_expected=$((adv_emit_rate * 100 / 2))
adv_pair_low=$((adv_pair_expected * 80 / 100))
adv_pair_high=$((adv_pair_expected * 130 / 100))
echo "  cube front: $adv_front2_0 -> $adv_front2_1 FE (gain $adv_front2_gain over ~100 ticks, expected ~$adv_pair_expected FE in [$adv_pair_low, $adv_pair_high])"
echo "  cube below: $adv_below2_0 -> $adv_below2_1 FE (gain $adv_below2_gain, expected ~$adv_pair_expected FE in [$adv_pair_low, $adv_pair_high])"
echo "  cube above: $adv_above2_0 -> $adv_above2_1 FE"
echo "  advanced after the pair leg: $adv_pair_after"
[ "$adv_above2_0" = 0 ] || fail "the control cube above did not start at 0 FE in the pair leg ($adv_above2_0)"
[ "$adv_above2_1" = 0 ] || fail "the cube above was charged in the pair leg ($adv_above2_1 FE): the advanced emit sides are not front and bottom only"
[ "$adv_front2_gain" -ge "$adv_pair_low" ] && [ "$adv_front2_gain" -le "$adv_pair_high" ] \
    || fail "the front cube gained $adv_front2_gain FE in ~100 ticks with both acceptors, expected ~$adv_pair_expected FE (half of 2 * trunc(300 * average peak $adv_emit_peak) = $adv_emit_rate) in [$adv_pair_low, $adv_pair_high]: $adv_pair_after"
[ "$adv_below2_gain" -ge "$adv_pair_low" ] && [ "$adv_below2_gain" -le "$adv_pair_high" ] \
    || fail "the bottom cube gained $adv_below2_gain FE in ~100 ticks with both acceptors, expected ~$adv_pair_expected FE in [$adv_pair_low, $adv_pair_high]: $adv_pair_after"
adv_pb0=$(energy_of "$adv_pair_loaded")
adv_pb1=$(energy_of "$adv_pair_after")
adv_pt0=$(t_of "$adv_pair_loaded")
adv_pt1=$(t_of "$adv_pair_after")
adv_pdt=$((adv_pt1 - adv_pt0))
adv_pmoved=$((adv_pb0 - adv_pb1))
adv_pexact=$((adv_emit_rate * adv_pdt))
echo "  exact accounting (pair): buffer $adv_pb0 -> $adv_pb1 FE over t=$adv_pt0 -> t=$adv_pt1 (${adv_pdt} ticks, produced $(produced_of "$adv_pair_loaded") then $(produced_of "$adv_pair_after") FE/t), moved $adv_pmoved FE = $adv_emit_rate FE/t TOTAL x $adv_pdt ticks = $adv_pexact FE"
[ "$(produced_of "$adv_pair_loaded")" = 0 ] || fail "the preloaded advanced generator produced FE under the cell roof, so the buffer fall is not emission alone: $adv_pair_loaded"
[ "$(produced_of "$adv_pair_after")" = 0 ] || fail "the advanced generator produced FE during the pair window, so the buffer fall is not emission alone: $adv_pair_after"
[ "$adv_pmoved" = "$adv_pexact" ] \
    || fail "the buffer fell $adv_pmoved FE in $adv_pdt ticks with both acceptors, not exactly $adv_emit_rate FE/t TOTAL x $adv_pdt = $adv_pexact FE (a per-side full cap falls twice that)"
if [ "$SELFTEST" = advanced-emit ]; then
    fail "SELFTEST=advanced-emit flipped: the front cube gained $adv_front2_gain FE and the bottom cube $adv_below2_gain FE at $adv_emit_rate FE/t total as they should (expected ~$adv_pair_expected FE each) (selftest: must fail)"
fi
echo "  emit-pair proven: front cube +$adv_front2_gain FE, bottom cube +$adv_below2_gain FE (~$((adv_emit_rate / 2)) FE/t each), above cube unchanged at 0 FE"

echo "== the Bio Generator: the bio fuel tag becomes bioethanol, burned at the jar's 350 FE/t =="
# Jar numbers (tag v1.21.1-10.7.19.85): GeneratorsConfig.bioGeneration default
# 350L, bioTankCapacity 24,000 mB, storage.bioGenerator 160,000 FE,
# FluidFuelInventorySlot 200 mB per c:fuels/bio item (1,800 per block), and one
# mB burned a tick for 350 FE. The harness supplies the c:fuels/bio tag in a
# world datapack written before the persistence relaunch above: no installed
# mod provides a bio fuel item in this three-mod game, and the shipped package
# declares no tag of its own.
BIO=mekanismgenerators:bio_generator
BIO_GENERATION=350
place 16 100 4 "$BIO[facing=north]"
place 16 100 8 "$BIO[facing=north]"
bio_idle=$(info 16 100 4)
echo "  bio idle: $bio_idle"
[ "$(energy_of "$bio_idle")" = 0 ] || fail "an unfuelled bio generator stored FE: $bio_idle"
[ "$(biofuel_of "$bio_idle")" = 0 ] || fail "an unfuelled bio generator holds bioethanol: $bio_idle"
[ "$(produced_of "$bio_idle")" = 0 ] || fail "an unfuelled bio generator produces: $bio_idle"
[ "$(active_of 16 100 4)" != true ] || fail "an unfuelled bio generator reads active=true"
place 16 101 4 minecraft:hopper
for _ in 1 2 3 4 5; do
    ctl container 16 101 4 "$BIO_FIXTURE_ITEM" 64 >/dev/null
done
ctl wait 60
bio_line=$(info 16 100 4)
echo "  bio fed: $bio_line"
[ "$(biofuel_of "$bio_line")" -gt 0 ] || fail "the tagged item did not become bioethanol: $bio_line"
[ "$(burning_of "$bio_line")" = true ] || fail "the bio generator is not burning with fuel: $bio_line"
want_bio=$([ "$(burning_of "$bio_line")" = true ] && echo "$BIO_GENERATION" || echo 0)
echo "  jar production: burning -> $want_bio FE/t (bioGeneration $BIO_GENERATION)"
[ "$(produced_of "$bio_line")" = "$want_bio" ] \
    || fail "the bio production is $(produced_of "$bio_line") FE/t, the jar's burning value is $want_bio: $bio_line"
[ "$(active_of 16 100 4)" = true ] || fail "a burning bio generator does not read active=true"
# Exact buffer growth: no acceptor in front, so every elapsed tick added
# exactly bioGeneration, measured by the info line's own `t=`.
bio_b0=$(energy_of "$bio_line"); bio_t0=$(t_of "$bio_line")
ctl wait 100
bio_line2=$(info 16 100 4)
bio_b1=$(energy_of "$bio_line2"); bio_t1=$(t_of "$bio_line2")
bio_dt=$((bio_t1 - bio_t0)); bio_moved=$((bio_b1 - bio_b0)); bio_exact=$((BIO_GENERATION * bio_dt))
echo "  exact accounting: buffer $bio_b0 -> $bio_b1 FE over t=$bio_t0 -> $bio_t1 (${bio_dt} ticks), moved $bio_moved FE = $BIO_GENERATION FE/t x $bio_dt ticks = $bio_exact FE"
[ "$bio_moved" = "$bio_exact" ] \
    || fail "the buffer grew $bio_moved FE in $bio_dt ticks, not exactly $BIO_GENERATION x $bio_dt = $bio_exact: $bio_line2"
if [ "$SELFTEST" = bio ]; then
    fail "SELFTEST=bio flipped: the bio generator made $bio_moved FE at $BIO_GENERATION FE/t as it should ($bio_line2)"
fi
echo "== the comparator reads the bioethanol tank, and a non-tagged item never converts =="
ctl command "setblock 15 100 4 minecraft:comparator[facing=east]" >/dev/null
ctl command "setblock 14 100 4 minecraft:redstone_wire" >/dev/null
ctl wait 20
bio_cmp_line=$(info 16 100 4)
bio_cmp=$(biofuel_of "$bio_cmp_line")
want_cmp=$((bio_cmp * 15 / 24000))
got_cmp=$(comparator_power 14 100 4)
echo "  bio tank $bio_cmp mB -> comparator wire power $got_cmp (Mth.lerpDiscrete says $want_cmp)"
cmp_diff=$((got_cmp - want_cmp)); [ "$cmp_diff" -lt 0 ] && cmp_diff=$((-cmp_diff))
[ "$cmp_diff" -le 1 ] || fail "the bio comparator reads $got_cmp but $bio_cmp mB says $want_cmp"
place 16 101 8 minecraft:hopper
for _ in 1 2 3; do
    ctl container 16 101 8 minecraft:stick 64 >/dev/null
done
ctl wait 60
stick_line=$(info 16 100 8)
echo "  non-tagged twin: $stick_line"
[ "$(fuelmb_of "$stick_line")" = 0 ] || fail "a stick reads fuel_value $(fuelmb_of "$stick_line"), expected 0: $stick_line"
[ "$(biofuel_of "$stick_line")" = 0 ] || fail "a stick became bioethanol: $stick_line"
[ "$(produced_of "$stick_line")" = 0 ] || fail "a stick produced FE: $stick_line"
[ "$(active_of 16 100 8)" != true ] || fail "the non-tagged twin reads active=true"
echo "== control: a full bio buffer produces nothing and burns no bioethanol =="
ctl command "setblock 16 101 4 minecraft:air" >/dev/null
ctl wait 40
set_energy 16 100 4 160000
ctl wait 20
bio_full=$(info 16 100 4)
bio_full_tank=$(biofuel_of "$bio_full")
echo "  bio full: $bio_full"
[ "$(energy_of "$bio_full")" = 160000 ] || fail "the bio buffer did not stay full: $bio_full"
[ "$(produced_of "$bio_full")" = 0 ] || fail "a full bio buffer still produced: $bio_full"
[ "$(burning_of "$bio_full")" = false ] || fail "a full bio buffer still burned bioethanol: $bio_full"
ctl wait 100
bio_full2=$(info 16 100 4)
echo "  bio full after 100 ticks: $bio_full2"
[ "$(biofuel_of "$bio_full2")" = "$bio_full_tank" ] \
    || fail "a full bio buffer burned bioethanol: $(biofuel_of "$bio_full2") != $bio_full_tank"
[ "$(energy_of "$bio_full2")" = 160000 ] || fail "the full bio buffer changed: $bio_full2"
ctl command "setblock 16 100 8 minecraft:air" >/dev/null
ctl command "setblock 16 101 8 minecraft:air" >/dev/null
ctl command "setblock 15 100 4 minecraft:air" >/dev/null
ctl command "setblock 14 100 4 minecraft:air" >/dev/null
ctl wait 10

echo "== heat-remainder: active light 13, then break carry-over restores FE/lava/heat =="
# A fresh generator of its own at (6,100,10). Idle first: its cell's stored
# block light with `active=false` must read ~0 (the `state_light` default),
# then burning it must read the jar's light 13 at its own cell.
place 6 100 10 "$GENERATOR[facing=north]"
ctl wait 20 >/dev/null
idle_light=$(light_block_at 6 100 10)
echo "  idle block light: $idle_light (expect 0)"
[ -n "$idle_light" ] || fail "ctl light gave no parseable block light for the idle generator"
[ "$idle_light" -le 1 ] || fail "the idle generator emits block light $idle_light, expected 0"
place 6 101 10 minecraft:hopper
for _ in 1 2 3 4 5; do
    ctl container 6 101 10 minecraft:coal 64 >/dev/null
done
ctl wait 120
carry_line=$(info 6 100 10)
echo "  fuelled: $carry_line"
[ "$(burning_of "$carry_line")" = true ] || fail "the carry-over generator is not burning: $carry_line"
cb_lava0=$(lava_of "$carry_line")
awk -v t="$(temp_of "$carry_line")" 'BEGIN { exit !(t > 500.0) }' \
    || fail "the carry-over generator did not settle hot: $carry_line"
ctl wait 20 >/dev/null
active_light=$(light_block_at 6 100 10)
echo "  active block light: $active_light (expect the jar's 13)"
[ "$active_light" = 13 ] \
    || fail "the burning generator's cell reads block light $active_light, expected 13: $carry_line"
# Freeze FE and lava at known values: a full buffer burns nothing, so the
# lava is static from here and the energy stays 160,000. Heat decays while
# placed (no burn to replace the loss), so the before-reading is taken at
# once and the after-reading's tolerance is stated below.
ctl command "setblock 6 101 10 minecraft:air" >/dev/null
set_energy 6 100 10 160000
carry_before=$(info 6 100 10)
echo "  before break: $carry_before"
cb_energy=$(energy_of "$carry_before")
cb_lava=$(lava_of "$carry_before")
cb_temp=$(temp_of "$carry_before")
[ "$cb_energy" = 160000 ] || fail "the buffer did not freeze full before the break: $carry_before"
[ "${cb_lava:-0}" -gt 0 ] || fail "no lava to carry: $carry_before"
awk -v t="$cb_temp" 'BEGIN { exit !(t > 480.0) }' \
    || fail "the capacitor was not hot before the break (reset reads 300.0): $carry_before"
# The survival break and the pickup: the dropped item must carry the saved
# compound, parsed out of its own SNBT (exact ints, not a range).
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
break_block 6 100 10 minecraft:iron_pickaxe
pick_up 6 100 10 "$GENERATOR"
drop_line=$(held_item_line "$GENERATOR")
[ -n "$drop_line" ] || fail "no /data get reply for the picked-up generator: $(ctl messages 8 | jq -c '.chat')"
echo "  dropped item: $drop_line"
case "$drop_line" in
    *"minecraft:block_entity_data"*) ;;
    *) fail "the dropped generator carries no block-entity data: $drop_line" ;;
esac
grep -Eq 'energy: ?160000' <<<"$drop_line" \
    || fail "the dropped item does not carry energy:160000: $drop_line"
# The item's SNBT prints `key: value` with a space at this pin.
drop_lava=$(grep -oE 'lava: ?[0-9]+' <<<"$drop_line" | head -1 | grep -oE '[0-9]+')
[ "$drop_lava" = "$cb_lava" ] \
    || fail "the dropped item carries lava $drop_lava, expected the broken generator's $cb_lava mB: $drop_line"
echo "  the picked-up item carries energy:160000 and lava:$cb_lava"
# Place the carried item back at the same cell and read it back: FE and lava
# exact (a full buffer burns nothing while placed either), heat decayed only
# by the ticks it has been placed again — a reset would read temp 300.0 K.
# The carried heat is read from the drop's own SNBT (the capacitor cools
# between the pre-break reading and the break, so the item, not the reading,
# is what the restore must reproduce).
drop_heat=$(grep -oE 'heat: ?[0-9.]+' <<<"$drop_line" | head -1 | grep -oE '[0-9.]+')
[ -n "$drop_heat" ] || fail "the dropped item carries no heat: $drop_line"
carried_temp=$(python3 -c "print(round(float('$drop_heat') / 10.0, 1))")
place_kept 6 100 10 "$GENERATOR"
ctl command "gamemode creative" >/dev/null
ctl wait 2 >/dev/null
carry_after=$(info 6 100 10)
echo "  after placing the carried item back: $carry_after"
[ "$(energy_of "$carry_after")" = 160000 ] \
    || fail "the restored generator lost its FE (${cb_energy} -> $(energy_of "$carry_after")): $carry_after"
[ "$(lava_of "$carry_after")" = "$cb_lava" ] \
    || fail "the restored generator lost its lava (${cb_lava} -> $(lava_of "$carry_after")): $carry_after"
ca_temp=$(temp_of "$carry_after")
awk -v a="$ca_temp" -v b="$carried_temp" 'BEGIN { exit !((a > 302.0) && (a <= b + 1.0)) }' \
    || fail "the restored heat $ca_temp K is not the carried ${carried_temp} K decayed (a reset reads 300.0): $carry_after"
echo "  restore proven: FE ${cb_energy}->$(energy_of "$carry_after"), lava ${cb_lava}->$(lava_of "$carry_after"), temp carried ${carried_temp}->${ca_temp} K (decay while placed, reset would be 300.0)"
if [ "$SELFTEST" = heat-remainder ]; then
    fail "SELFTEST=heat-remainder flipped: the restored generator read back FE/lava/heat as it should (FE ${cb_energy}->$(energy_of "$carry_after"), lava ${cb_lava}->$(lava_of "$carry_after"), temp carried ${carried_temp}->${ca_temp} K)"
fi

echo "== the menu: coal inserted through the block's menu is consumed by the fuel rule =="
# A fresh third generator, so the only coal it ever sees arrives through its
# menu. Relaunched --offscreen: click-slot needs a renderer (see the header).
# The whole stack is 64 coal (5,120 mB = 512 burn ticks) rather than 5: the
# chat round trip is 20-40 ticks and the burn is 10 mB/t, so a 5-coal read
# races the tank to empty (measured: 30 mB left one run, 0 the next). The
# inserted stack is what makes `lava > 0`, `burning true` and `active=true`
# deterministic at the reading.
stop_game
launch_offscreen
ctl command "execute in minecraft:overworld run tp @s 0.5 100 3.5" >/dev/null
ctl wait 20 >/dev/null
place 4 100 4 "$GENERATOR"
ctl give minecraft:coal 64 >/dev/null
ctl wait 6
ctl command "execute in minecraft:overworld run tp @s 4.5 100 5.5" >/dev/null
ctl wait 6
state=$(ctl interact 4 100 4)
echo "  interact(4,100,4): $state"
jq -e '.ok == true and .screen == "container"' <<<"$state" >/dev/null \
    || fail "using the generator did not open its container menu: $state"
ctl wait 6
screen=$(ctl screen)
echo "  screen slots: $(jq -c '[.slots[] | {slot, item, count}]' <<<"$screen" 2>/dev/null || echo "$screen")"
coal_slot=$(jq -r '[.slots[] | select(.item == "minecraft:coal")] | .[0].slot // empty' <<<"$screen")
cslot=$(jq -r '[.slots[].slot | select(. >= 300)] | .[0] // empty' <<<"$screen")
[ -n "$cslot" ] || cslot=$(jq -r '[.slots[].slot | select(. < 9)] | .[0] // empty' <<<"$screen")
echo "  menu slots: coal at $coal_slot, first container slot at $cslot"
[ -n "$coal_slot" ] || fail "the open menu shows no coal in the player's slots: $screen"
[ -n "$cslot" ] || fail "the open menu shows no container slot: $screen"
ctl click-slot "$coal_slot" >/dev/null || fail "click-slot $coal_slot (pick up coal) was refused"
ctl wait 4
ctl click-slot "$cslot" >/dev/null || fail "click-slot $cslot (put coal in the menu) was refused"
ctl wait 6
ctl close >/dev/null 2>&1 || true
ctl wait 24
menu_line=$(info 4 100 4)
echo "  menu-fed generator: $menu_line"
case "$menu_line" in
    *"fuel minecraft:coal"*) ;;
    *) fail "the menu coal is not in the generator's fuel slot: $menu_line" ;;
esac
[ "$(lava_of "$menu_line")" -gt 0 ] || fail "menu coal made no lava: $menu_line"
[ "$(burning_of "$menu_line")" = true ] || fail "menu coal did not start burning: $menu_line"
state3=$(block_state_of 4 100 4)
echo "  gen3 state after menu coal: $state3"
[ "$(active_of 4 100 4)" = true ] \
    || fail "the menu-fed generator does not read active=true: $state3"

echo "== heat-remainder GUI: the opened screen lays out the slots and draws the gauges =="
# The same offscreen launch (the client copy ticks here: its hum starts
# while gen3 reads active — muted by HORIZON_NO_AUDIO=1 in this harness, so
# the sound is exercised, never heard or claimed heard). Open gen3, read
# the screen's slots parsed, screenshot the drawn gauges; preload the
# buffer to half and screenshot again: the power bar must move.
ctl command "execute in minecraft:overworld run tp @s 4.5 100 5.5" >/dev/null
ctl wait 6 >/dev/null
state=$(ctl interact 4 100 4)
echo "  interact(4,100,4) for the gauge leg: $state"
jq -e '.ok == true and .screen == "container"' <<<"$state" >/dev/null \
    || fail "using gen3 did not reopen its container menu: $state"
ctl wait 10 >/dev/null
screen=$(ctl screen)
echo "  gen3 screen slots: $(jq -c '[.slots[] | {slot, item, count}]' <<<"$screen" 2>/dev/null || echo "$screen")"
jq -e '[.slots[].slot | select(. >= 300)] | length >= 1' <<<"$screen" >/dev/null \
    || fail "the custom screen layout shows no container slot: $screen"
gui_line=$(info 4 100 4)
echo "  gen3 at the first screenshot: $gui_line"
shot_dir=${SHOT_DIR:-$CLONE/ports/_shared/evidence/mekanismgenerators-e2e}
mkdir -p "$shot_dir"
ctl screenshot "$shot_dir/heat-remainder-gui-before.png" >/dev/null \
    || fail "the first GUI screenshot was refused"
ctl close >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
set_energy 4 100 4 80000
ctl wait 30 >/dev/null
gui_line2=$(info 4 100 4)
echo "  gen3 preloaded to half: $gui_line2"
# The upper bound allows the generator's own production during the 20-60
# tick chat round trip (112 FE/t, measured 4,703 FE over 42 ticks) when its
# tank still holds lava; the bar stays just over half either way.
[ "$(energy_of "$gui_line2")" -ge 79000 ] && [ "$(energy_of "$gui_line2")" -le 88000 ] \
    || fail "gen3 is not near half buffer for the gauge leg: $gui_line2"
state=$(ctl interact 4 100 4)
echo "  interact(4,100,4) for the half-full screenshot: $state"
jq -e '.ok == true and .screen == "container"' <<<"$state" >/dev/null \
    || fail "using gen3 did not reopen its menu for the half-full screenshot: $state"
ctl wait 10 >/dev/null
ctl screenshot "$shot_dir/heat-remainder-gui-after.png" >/dev/null \
    || fail "the second GUI screenshot was refused"
ctl close >/dev/null 2>&1 || true
[ -s "$shot_dir/heat-remainder-gui-before.png" ] || fail "the before screenshot is missing or empty"
[ -s "$shot_dir/heat-remainder-gui-after.png" ] || fail "the after screenshot is missing or empty"
if cmp -s "$shot_dir/heat-remainder-gui-before.png" "$shot_dir/heat-remainder-gui-after.png"; then
    fail "the half-full screenshot is byte-identical to the first: the drawn gauges did not move"
fi
echo "  screenshots differ (gauges drawn): before=$(stat -c%s "$shot_dir/heat-remainder-gui-before.png") B, after=$(stat -c%s "$shot_dir/heat-remainder-gui-after.png") B"

echo "== the energy slot: a chargeable item in the menu's second slot tops the buffer up =="
# Upstream's EnergyInventorySlot (the GUI's second slot) drains a chargeable
# item into the machine's FE buffer every tick, before the generator's own
# update. The slot is menu slot 301 (container slot 1). The tablet is charged
# in place from an energy cube below it (/mekanism tablet charge, the parent
# port's control) while the buffer is full - a full buffer asks for no room,
# so the tablet is preserved (getNeeded() == 0) - and then the buffer is
# emptied: the tablet drains completely and the buffer gains exactly the
# charge the tablet read before, on an unfuelled generator whose own
# production is 0. SELFTEST=heat-energy inverts the exact gain.
place 8 100 4 "$GENERATOR[facing=north]"
place 8 100 8 "$GENERATOR[facing=north]"
place 8 99 4 "$CUBE"
# The world persists between legs and runs: a tablet from an earlier run would
# sit in the energy slot (and a second one would make the stack un-drainable).
ctl command "item replace block 8 100 4 container.1 with minecraft:air" >/dev/null
ctl wait 4
set_energy 8 100 4 160000
set_energy 8 100 8 0
ctl command "execute in minecraft:overworld run tp @s 8.5 100 5.5" >/dev/null
ctl wait 6
ctl give mekanism:energy_tablet 1 >/dev/null
ctl wait 6
state=$(ctl interact 8 100 4)
echo "  interact(8,100,4): $state"
jq -e '.ok == true and .screen == "container"' <<<"$state" >/dev/null \
    || fail "using the generator did not open its container menu for the energy slot: $state"
ctl wait 6
screen=$(ctl screen)
tablet_slot=$(jq -r '[.slots[] | select(.item == "mekanism:energy_tablet")] | .[0].slot // empty' <<<"$screen")
eslot=$(jq -r '[.slots[].slot | select(. >= 300)] | .[1] // empty' <<<"$screen")
echo "  menu slots: tablet at $tablet_slot, energy slot at $eslot"
[ -n "$tablet_slot" ] || fail "the open menu shows no energy tablet in the player's slots: $screen"
[ -n "$eslot" ] || fail "the open menu shows no second container slot: $screen"
ctl click-slot "$tablet_slot" >/dev/null || fail "click-slot $tablet_slot (pick up the tablet) was refused"
ctl wait 4
ctl click-slot "$eslot" >/dev/null || fail "click-slot $eslot (put the tablet in the energy slot) was refused"
ctl wait 6
after_click=$(ctl screen)
jq -e --argjson s "$eslot" '[.slots[] | select(.slot == $s and .item == "mekanism:energy_tablet")] | length == 1' <<<"$after_click" >/dev/null \
    || fail "the tablet is not in the energy slot $eslot after the click: $after_click"
ctl screenshot "$shot_dir/heat-energy-slot.png" >/dev/null \
    || fail "the energy-slot screenshot was refused"
[ -s "$shot_dir/heat-energy-slot.png" ] || fail "the energy-slot screenshot is missing or empty"
echo "  energy-slot screenshot: $(stat -c%s "$shot_dir/heat-energy-slot.png") B"
ctl close >/dev/null 2>&1 || true
ctl wait 10
line=$(tablet_read 8 100 4)
echo "  tablet in the energy slot: $line"
[ "$(tablet_of "$line")" = 0 ] || fail "the inserted tablet is not empty: $line"
# Differential: an empty energy slot gains only its own production, which is 0
# on an unfuelled generator.
b0=$(info 8 100 8)
ctl wait 40
b1=$(info 8 100 8)
echo "  empty-slot differential: FE $(energy_of "$b0") -> $(energy_of "$b1") over t=$(t_of "$b0")..$(t_of "$b1") (own production 0: unfuelled)"
[ "$(energy_of "$b0")" = 0 ] && [ "$(energy_of "$b1")" = 0 ] \
    || fail "an empty energy slot changed the buffer: $b0 -> $b1"
# Charge the tablet in place from the cube below (each call moves what the cube
# gives and the tablet takes, capped by both).
line=$(fresh_cmd "mekanism energy 15000 8 99 4" "Energy set to 15000 FE.")
echo "  cube below: $line"
case "$line" in
    *"Energy set to 15000 FE."*) ;;
    *) fail "the energy cube below the generator was not charged to 15,000 FE: $line" ;;
esac
charged_total=0
for _ in 1 2 3; do
    line=$(fresh_cmd "mekanism tablet charge 15000 8 100 4" "charged [0-9]+ FE into the energy_tablet")
    echo "  $line"
    moved=$(sed -nE 's/.*charged ([0-9]+) FE into the energy_tablet.*/\1/p' <<<"$line")
    [ -n "$moved" ] && [ "$moved" -gt 0 ] || fail "the tablet took no charge: $line"
    charged_total=$((charged_total + moved))
done
t_before_line=$(tablet_read 8 100 4)
t_before=$(tablet_of "$t_before_line")
e_before_line=$(info 8 100 4)
echo "  charged: $t_before_line; buffer: $e_before_line"
[ "$t_before" = "$charged_total" ] \
    || fail "the tablet reads $t_before, not the $charged_total charged (a full buffer preserves it): $t_before_line"
[ "$t_before" -gt 0 ] || fail "the tablet charged to nothing: $t_before_line"
[ "$(energy_of "$e_before_line")" = 160000 ] || fail "the buffer is not full at the charge read: $e_before_line"
# A full buffer preserves the tablet: read again after a wait.
ctl wait 40
t_full_line=$(tablet_read 8 100 4)
echo "  full buffer preserves the tablet: $(tablet_of "$t_before_line") -> $(tablet_of "$t_full_line")"
[ "$(tablet_of "$t_full_line")" = "$t_before" ] \
    || fail "the full buffer drained the tablet: $t_before_line -> $t_full_line"
# Empty the buffer: the tablet drains completely into it.
set_energy 8 100 4 0
t_after=1
t_after_line=""
for _ in $(seq 1 10); do
    t_after_line=$(tablet_read 8 100 4)
    t_after=$(tablet_of "$t_after_line")
    [ "$t_after" = 0 ] && break
    ctl wait 5
done
[ "$t_after" = 0 ] || fail "the charged tablet did not drain into the generator: $t_after_line"
e_after_line=$(info 8 100 4)
echo "  tablet drained: $t_before -> 0 FE; generator: $(energy_of "$e_before_line") -> $(energy_of "$e_after_line") FE over t=$(t_of "$e_before_line")..$(t_of "$e_after_line")"
[ "$(t_of "$e_after_line")" -gt "$(t_of "$e_before_line")" ] \
    || fail "the after read is not a later tick than the before read: $e_before_line -> $e_after_line"
[ "$(produced_of "$e_after_line")" = 0 ] \
    || fail "the generator produced FE of its own during the drain: $e_after_line"
[ "$(energy_of "$e_after_line")" = "$t_before" ] \
    || fail "the buffer gained $(energy_of "$e_after_line") FE, not exactly the tablet's $t_before: $e_after_line"
if [ "$SELFTEST" = heat-energy ]; then
    fail "SELFTEST=heat-energy flipped: the energy slot drained the tablet into the buffer as it should (tablet $t_before -> 0, FE $(energy_of "$e_before_line") -> $(energy_of "$e_after_line")) (selftest: must fail)"
fi

echo "== the Fission Reactor: forms from its own blocks, burns fuel into heat, boils water =="
# Jar rules (tag v1.21.1-10.7.19.85, FissionReactorValidator and
# FissionReactorMultiblockData): the cuboid is 3..18 on every axis; edges are
# casing, walls casing/port, the interior air or fuel/control assemblies, and
# every contiguous fuel column needs exactly one control rod directly on top.
# burnFuel burns min(rate, fuel, assemblies x burnPerAssembly) mB a tick at
# 1,000,000 J/mB into the heat capacitor (1,000 J/K per shell block); water
# coolant boils through 0.5 conductivity, 0.2 steam efficiency and 10 J/mB.
FR=mekanismgenerators:fission_reactor_casing
FP=mekanismgenerators:fission_reactor_port
FF=mekanismgenerators:fission_fuel_assembly
FC=mekanismgenerators:control_rod_assembly
# A 3x4x3 shell at (12..14, 100..103, 20..22): casing everywhere, one port on
# the west wall (12,101,21), a fuel column at (13,101,21) with its control rod
# to be added above. Shell volume 34 -> heat capacity 34,000 J/K.
ctl command "fill 12 100 20 14 103 22 $FR" >/dev/null
ctl command "fill 13 101 21 13 102 21 minecraft:air" >/dev/null
ctl command "setblock 12 101 21 $FP" >/dev/null
ctl command "setblock 13 101 21 $FF" >/dev/null
ctl wait 10
for p in "12 100 20:$FR" "12 101 21:$FP" "13 101 21:$FF"; do
    at=${p%%:*}; want=${p#*:}; set -- $at
    got=$(ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty')
    echo "  block($1,$2,$3) = $got"
    [ "$got" = "$want" ] || fail "expected $want at $1,$2,$3, got '$got'"
done
# The controller's block entity is what the formation writes into; a missing
# one is the first thing to see in a bad run (data get block). A heat
# generator in the same chunk is the control: when it reads too, the session
# cannot see mod block entities at all; when only the fission one is refused,
# the type's data is the problem.
ctl command "data get block 12 100 20" >/dev/null
ctl wait 6
echo "  data get block 12,100,20: $(ctl messages 8 | jq -r '.chat[]' | grep -m1 'has the following block data' | cut -c1-200)"
ctl command "setblock 15 100 20 mekanismgenerators:heat_generator" >/dev/null
ctl wait 6
sibling=$(info 15 100 20)
echo "  sibling heat generator at 15,100,20: $sibling"
ctl command "setblock 15 100 20 minecraft:air" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s 10.5 100 20.5" >/dev/null
ctl wait 10
# Read the controller before any click: its block entity must exist already
# (a missing one here is a placement/content problem, not a formation one).
pre=$(fission_info 12 100 20)
echo "  before forming: $pre"
# The wrong shape first: a fuel column without its control rod must not form.
ctl interact 12 100 20 >/dev/null || true
ctl wait 6
line=$(fission_info 12 100 20)
echo "  no control rod: $line"
[ "$(formed_of "$line")" = false ] || fail "a reactor without a control rod formed: $line"
case "$line" in
    *"missing control rod"*) ;;
    *) fail "the refusal does not name the missing control rod: $line" ;;
esac
# Add the control rod and click again: the same shell now forms.
ctl command "setblock 13 102 21 $FC" >/dev/null
ctl wait 6
ctl interact 12 100 20 >/dev/null || true
ctl wait 6
line=$(fission_info 12 100 20)
echo "  formed: $line"
[ "$(formed_of "$line")" = true ] || fail "the 3x4x3 reactor did not form: $line"
[ "$(size_of "$line")" = "3x4x3" ] || fail "the formed size is not 3x4x3: $line"
[ "$(assemblies_of "$line")" = 1 ] || fail "the reactor counted no single assembly: $line"
[ "$(surface_of "$line")" = 6 ] || fail "one isolated fuel block is surface 6: $line"
# The unfuelled control: active but no fuel means no burn and no heat.
say "mekanismgenerators fission active 1 12 100 20"
ctl wait 10
cold=$(fission_info 12 100 20)
echo "  active, unfuelled: $cold"
[ "$(fburn_of "$cold")" = "0.00" ] || fail "an unfuelled reactor burned: $cold"
awk -v t="$(temp_of "$cold")" 'BEGIN { exit !(t > 299.0 && t < 301.0) }' \
    || fail "an unfuelled reactor is not at ambient: $cold"
ctl wait 60
cold2=$(fission_info 12 100 20)
echo "  after 60 unfuelled ticks: $cold2"
awk -v t="$(temp_of "$cold2")" 'BEGIN { exit !(t > 299.0 && t < 301.0) }' \
    || fail "an unfuelled reactor heated up: $cold2"
# The fuelled leg: 0.1 mB/t x 1,000,000 J/mB over the info bracket's ticks,
# against the 34,000 J/K capacity.
say "mekanismgenerators fission rate 0.1 12 100 20"
say "mekanismgenerators fission fuel 100 12 100 20"
ctl wait 10
before=$(fission_info 12 100 20)
echo "  fuelled before: $before"
ctl wait 100
after=$(fission_info 12 100 20)
echo "  fuelled after: $after"
burn=$(fburn_of "$after")
[ "$burn" = "0.10" ] || fail "the burn rate is not the 0.1 mB/t limit: $after"
[ "$(ffuel_of "$after")" -lt 100 ] || fail "the fuel did not fall: $after"
dt=$(( $(t_of "$after") - $(t_of "$before") ))
rise=$(awk -v a="$(temp_of "$after")" -v b="$(temp_of "$before")" 'BEGIN { print a - b }')
expected=$(awk -v dt="$dt" 'BEGIN { print 0.1 * 1000000 * dt / 34000 }')
echo "  exact heating: $dt ticks at 0.1 mB/t x 1,000,000 J/mB / 34,000 J/K = expected ~$expected K, measured $rise K"
awk -v r="$rise" -v e="$expected" 'BEGIN { exit !(r > e * 0.93 && r < e * 1.03) }' \
    || fail "the temperature rose $rise K, expected ~$expected K over $dt ticks: $after"
# The coolant leg: water in the port boils into steam and removes heat. The
# water is consumed within a tick or two, so comparing with the raw before
# reading would race the reactor's own heating: instead the dry heating that the
# elapsed ticks would have added is computed and the measured temperature must
# fall at least 50 K short of it (the steam's 50 J/mB is removed from the core).
hot=$(temp_of "$after")
say "mekanismgenerators fission water 100000 12 101 21"
ctl wait 6
cooled=$(fission_info 12 100 20)
echo "  after water: $cooled"
steam=$(fsteam_of "$cooled")
[ "$steam" -gt 0 ] || fail "water did not boil into steam: $cooled"
[ "$(fcoolant_of "$cooled")" -lt 100000 ] || fail "the coolant was not consumed: $cooled"
dtc=$(( $(t_of "$cooled") - $(t_of "$after") ))
dry=$(awk -v t="$hot" -v dt="$dtc" 'BEGIN { print t + 0.1 * 1000000 * dt / 34000 }')
echo "  cooling: $steam mB of steam removed ${steam}x50 J; dry heating over $dtc ticks would read ~$dry K, measured $(temp_of "$cooled") K"
awk -v a="$(temp_of "$cooled")" -v b="$dry" 'BEGIN { exit !(a < b - 50) }' \
    || fail "water did not cool the core ($hot K + dry heating ~$dry K expected, measured $(temp_of "$cooled") K): $cooled"
portline=$(fission_info 12 101 21)
echo "  port after boiling: $portline"
[ "$(pline_in_of "$portline")" = 0 ] || fail "the port still holds water the reactor did not take: $portline"
say "mekanismgenerators fission active 0 12 100 20"
ctl wait 6
if [ "$SELFTEST" = fission ]; then
    fail "SELFTEST=fission flipped: the reactor rose from $(temp_of "$before") K to $hot K at burn $burn mB/t over $dt ticks and $steam mB of steam then cooled it below the dry expectation, as it should (selftest: must fail)"
fi

echo "== the Fission Reactor Port's output modes: mode property, steam and waste into an adjacent tank =="
# Jar rules (tag v1.21.1-10.7.19.85): AttributeStateFissionPortMode's `mode`
# (INPUT, OUTPUT_WASTE, OUTPUT_COOLANT, cycled by TileEntityFissionReactorPort's
# sneak-click), the coolant fluid tank exposed only in INPUT mode, and
# FissionReactorMultiblockData.tick emitting the heated coolant and waste tanks
# into the ports whose mode matches (ChemicalUtil.emit). The adjacent tank is a
# fusion reactor port outside the shell: another block id, so the fission
# shell scan stops at it, and it owns a real horizon:fluids tank the output
# port pushes into.
ctl command "clear @s" >/dev/null
TP=mekanismgenerators:fusion_reactor_port
shot_dir=${SHOT_DIR:-$CLONE/ports/_shared/evidence/mekanismgenerators-e2e}
mkdir -p "$shot_dir"
m0=$(port_mode_of 12 101 21)
echo "  port mode: $m0"
[ "$m0" = input ] || fail "the port does not start in input mode: $(block_state_of 12 101 21)"
# The adjacent tank: a fresh fusion port outside the shell.
ctl command "setblock 11 101 21 $TP" >/dev/null
ctl wait 6
adj=$(fusion_info 11 101 21)
echo "  adjacent tank: $adj"
[ "$(water_of "$adj")" = 0 ] || fail "the adjacent tank starts non-empty: $adj"
# Differential: in INPUT mode nothing is pushed into it.
ctl wait 30
adj=$(fusion_info 11 101 21)
echo "  input mode, 30 ticks later: $adj"
[ "$(water_of "$adj")" = 0 ] || fail "an input-mode port pushed into the adjacent tank: $adj"
# OUTPUT_WASTE: the controller's waste tank reaches the adjacent tank. The
# baseline counts every place waste sits (the controller and the port), and
# the adjacent tank is removed for the click - it would block the player's
# line of sight - and put back after.
ctl command "setblock 11 101 21 minecraft:air" >/dev/null
ctl wait 4
w0=$(( $(fwaste_of "$(fission_info 12 100 20)") + $(pline_out_of "$(fission_info 12 101 21)") ))
echo "  waste before: $w0 mB in the controller and the port"
ctl interact 12 101 21 --sneak >/dev/null || true
ctl wait 6
[ "$(port_mode_of 12 101 21)" = output_waste ] || fail "the port is not in output_waste mode"
aline=$(fission_info 12 101 21)
echo "  output_waste port: $aline"
[ "$(pline_mode_of "$aline")" = output_waste ] \
    || fail "the server reads the port mode as '$(pline_mode_of "$aline")', not output_waste"
[ "$(pline_room_of "$aline")" -gt 0 ] || fail "the port's output tank reports no room: $aline"
[ "$(output_ports_of "$(fission_info 12 100 20)")" = 1 ] \
    || fail "the controller counts no output port: $(fission_info 12 100 20)"
ctl command "setblock 11 101 21 $TP" >/dev/null
ctl wait 40
waste_ctrl=$(fwaste_of "$(fission_info 12 100 20)")
aline=$(fission_info 12 101 21)
bline=$(fusion_info 11 101 21)
waste_port=$(pline_out_of "$aline")
waste_tank=$(water_of "$bline")
waste_fluid=$(block_data_line 11 101 21)
echo "  waste after: controller $waste_ctrl, port out $waste_port, tank $waste_tank"
case "$waste_fluid" in
    *mekanismgenerators:nuclear_waste*) ;;
    *) fail "the adjacent tank holds no nuclear_waste: $waste_fluid" ;;
esac
[ $(( waste_tank )) -gt 0 ] || fail "no waste reached the adjacent tank"
[ $(( waste_ctrl + waste_port + waste_tank )) = $(( w0 )) ] \
    || fail "waste is not conserved: $w0 before, $waste_ctrl + $waste_port + $waste_tank after"
# OUTPUT_COOLANT: the boil's steam reaches a fresh adjacent tank, from a
# baseline read before the switch (the boiler is inert: coolant 0).
ctl command "setblock 11 101 21 minecraft:air" >/dev/null
ctl wait 4
for _ in $(seq 1 40); do
    [ "$(fcoolant_of "$(fission_info 12 100 20)")" = 0 ] && break
    ctl wait 5
done
[ "$(fcoolant_of "$(fission_info 12 100 20)")" = 0 ] \
    || fail "the reactor still holds coolant: the steam window would race the boiler"
s0=$(fsteam_of "$(fission_info 12 100 20)")
echo "  steam before: $s0 mB in the controller"
ctl interact 12 101 21 --sneak >/dev/null || true
ctl wait 6
[ "$(port_mode_of 12 101 21)" = output_coolant ] || fail "the port is not in output_coolant mode"
# The mode's model, seen (the same offscreen e2e leg as the turbine frame).
ctl look-at-block 12 101 21 east >/dev/null 2>&1 || true
ctl wait 2 >/dev/null
ctl screenshot "$shot_dir/fission-port-output-coolant.png" >/dev/null \
    || fail "the port screenshot was refused"
[ -s "$shot_dir/fission-port-output-coolant.png" ] || fail "the port screenshot is missing or empty"
echo "  port screenshot: $(stat -c%s "$shot_dir/fission-port-output-coolant.png") B"
ctl command "setblock 11 101 21 $TP" >/dev/null
ctl wait 60
s1=$(fsteam_of "$(fission_info 12 100 20)")
aline=$(fission_info 12 101 21)
bline=$(fusion_info 11 101 21)
steam_port=$(pline_out_of "$aline")
steam_tank=$(water_of "$bline")
steam_fluid=$(block_data_line 11 101 21)
echo "  steam after: controller $s1, port out $steam_port, tank $steam_tank"
case "$steam_fluid" in
    *mekanismgenerators:steam*) ;;
    *) fail "the adjacent tank holds no steam: $steam_fluid" ;;
esac
[ $(( steam_tank )) -gt 0 ] || fail "no steam reached the adjacent tank"
[ "$s1" = 0 ] || fail "the controller still holds steam with an output_coolant port: $s1"
[ $(( steam_port + steam_tank )) = $(( s0 )) ] \
    || fail "steam is not conserved: $s0 left the controller, $(( steam_port + steam_tank )) arrived"
# The coolant tank is exposed only in INPUT mode: the same water is drained
# there and not in an output mode. The adjacent tank goes first (it would
# block the click).
ctl command "setblock 11 101 21 minecraft:air" >/dev/null
ctl wait 4
say "mekanismgenerators fission water 50000 12 101 21"
ctl wait 20
out_water=$(fission_info 12 101 21)
echo "  output_coolant mode, water: $out_water"
[ "$(pline_in_of "$out_water")" = 50000 ] || fail "an output-mode port drained its water tank: $out_water"
ctl interact 12 101 21 --sneak >/dev/null || true
ctl wait 6
[ "$(port_mode_of 12 101 21)" = input ] || fail "the port is not back in input mode"
ctl wait 20
in_water=$(fission_info 12 101 21)
echo "  input mode, water: $in_water"
[ "$(pline_in_of "$in_water")" -lt 50000 ] || fail "an input-mode port kept its water: $in_water"
# The full mode cycle, last (its brief output ticks have no tank to disturb
# now): getNext order input -> output_waste -> output_coolant -> input, each
# announced in chat.
for want in output_waste output_coolant input; do
    ctl interact 12 101 21 --sneak >/dev/null || true
    ctl wait 6
    got=$(port_mode_of 12 101 21)
    echo "  click: mode $got"
    [ "$got" = "$want" ] || fail "the mode after a click is '$got', not '$want' (the jar's getNext order)"
done
chat=$(ctl messages 40 | jq -r '.chat[]')
grep -q "Port mode changed to: output coolant" <<<"$chat" \
    || fail "the mode change was not announced in chat"
if [ "$SELFTEST" = port ]; then
    fail "SELFTEST=port flipped: the port passed $steam_tank mB of steam and $waste_tank mB of waste into the adjacent tank while the input mode kept its water, as it should (selftest: must fail)"
fi

echo "== the Industrial Turbine: forms from its own blocks, turns steam into FE, emits it =="
# Jar rules (tag v1.21.1-10.7.19.85, TurbineValidator and
# TurbineMultiblockData): the cuboid is 5..17 wide and long and 3..18 tall;
# edges casing, walls casing/valve/vent, the interior air or rotor/complex/
# coil; length and width odd; exactly one complex centred in x/z, a
# contiguous rotor stack under it, connected coils above it, vents at or
# above the complex. rate = min(lowerVolume x dispersers x 1,280,
# vents x 32,000) x steam/steamCapacity, FE = trunc((10/28) x min(blades,
# coils x 4) x rate). The steam tank is the valve's real horizon:fluids
# tank (upstream's valve exposes the multiblock tank): the fission port
# across the west wall pushes steam into it and the controller drains it.
TB=mekanismgenerators:turbine_casing
TV=mekanismgenerators:turbine_valve
TN=mekanismgenerators:turbine_vent
TR=mekanismgenerators:turbine_rotor
TC=mekanismgenerators:rotational_complex
TE=mekanismgenerators:electromagnetic_coil
# A 5x5x5 shell on the arena floor at (7..11, 100..104, 19..23): casing
# everywhere, interior carved to air, the valve on the east wall beside the
# fission port (11,101,21), a vent on the west wall, the complex at the centre
# (9,102,21), one rotor under it and one coil over it. Shell volume 98 ->
# energy capacity 1,568,000,000 FE; lower volume 5 x 5 x 1 = 25 -> 1,600,000
# mB of steam; dispersers (5-2)(5-2)-1 = 8.
ctl command "fill 6 100 18 11 105 24 minecraft:air" >/dev/null
ctl command "fill 7 100 19 11 104 23 $TB" >/dev/null
ctl command "fill 8 101 20 10 103 22 minecraft:air" >/dev/null
ctl command "setblock 11 101 21 $TV" >/dev/null
ctl command "setblock 7 102 21 $TN" >/dev/null
ctl command "setblock 9 101 21 $TR" >/dev/null
ctl command "setblock 9 103 21 $TE" >/dev/null
ctl wait 10
for p in "7 100 19:$TB" "11 101 21:$TV" "7 102 21:$TN" "9 101 21:$TR" "9 103 21:$TE"; do
    at=${p%%:*}; want=${p#*:}; set -- $at
    got=$(ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty')
    echo "  block($1,$2,$3) = $got"
    [ "$got" = "$want" ] || fail "expected $want at $1,$2,$3, got '$got'"
done
ctl command "execute in minecraft:overworld run tp @s 5.5 100 21.5" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 10
pre=$(turbine_info 7 100 19)
echo "  before forming: $pre"
# The wrong shape first: the complex is missing.
interact=$(ctl interact 7 101 21 2>&1) || true
echo "  interact(7,101,21): $interact"
ctl wait 6
# A failed formation reports on the casing that was clicked (upstream keeps
# one multiblock data per member tile; here each casing has its own).
line=$(turbine_info 7 101 21)
echo "  no complex: $line"
[ "$(formed_of "$line")" = false ] || fail "a turbine without its rotational complex formed: $line"
case "$line" in
    *"no Rotational Complex"*) ;;
    *) fail "the refusal does not name the missing complex: $line" ;;
esac
# Place the complex and click again: the rotor is still empty, so the same
# shell is refused for its blades (upstream: TileEntityTurbineRotor starts at
# 0 blades and TurbineValidator requires the stack's blades > 0).
ctl command "setblock 9 102 21 $TC" >/dev/null
ctl wait 6
ctl interact 7 101 21 >/dev/null || true
ctl wait 6
line=$(turbine_info 7 101 21)
echo "  no blades: $line"
[ "$(formed_of "$line")" = false ] || fail "a turbine whose rotor has no blades formed: $line"
case "$line" in
    *"no blades"*) ;;
    *) fail "the refusal does not name the missing blades: $line" ;;
esac
# Install one Turbine Blade on the rotor (upstream BlockTurbineRotor.addBlade):
# the rotor block entity saves the count and the validator reads it.
given=$(ctl give mekanismgenerators:turbine_blade 2 2>&1) || true
echo "  give blade: $given"
ctl command "item replace entity @s hotbar.0 with mekanismgenerators:turbine_blade 2" >/dev/null 2>&1 || true
ctl select 1 >/dev/null 2>&1 || true
blade_line=$(block_data_line 9 101 21) || true
echo "  rotor before any blade: $blade_line"
install_blade
blade_line=$(block_data_line 9 101 21) || true
echo "  rotor after one blade: $blade_line"
[ "$(rotor_blades_of "$blade_line")" = 1 ] || fail "the rotor did not house one blade: $blade_line"
# The casing needs an empty hand for its form click; the blades stay on the rotor.
ctl command "clear @s" >/dev/null
ctl interact 7 101 21 >/dev/null || true
ctl wait 6
line=$(turbine_info 7 100 19)
echo "  formed with one blade: $line"
[ "$(formed_of "$line")" = true ] || fail "the 5x5x5 turbine did not form with one blade: $line"
[ "$(size_of "$line")" = "5x5x5" ] || fail "the formed size is not 5x5x5: $line"
[ "$(tblades_of "$line")" = 1 ] || fail "the one-blade rotor did not count one blade: $line"
[ "$(tcoils_of "$line")" = 1 ] || fail "the turbine counted no single coil: $line"
[ "$(tvents_of "$line")" = 1 ] || fail "the turbine counted no single vent: $line"
[ "$(tdispersers_of "$line")" = 8 ] || fail "the geometric disperser count is not 8: $line"
[ "$(tlower_of "$line")" = 25 ] || fail "the lower volume is not 25: $line"
[ "$(tvolume_of "$line")" = 98 ] || fail "the shell volume is not 98: $line"
# The formed structure, seen: the game is the menu leg's offscreen launch here,
# so the frame is part of this same run and read-opened afterwards.
shot_dir=${SHOT_DIR:-$CLONE/ports/_shared/evidence/mekanismgenerators-e2e}
mkdir -p "$shot_dir"
ctl look-at-block 9 102 21 up >/dev/null 2>&1 || true
ctl wait 2 >/dev/null
ctl screenshot "$shot_dir/turbine-formed.png" >/dev/null || fail "the turbine screenshot was refused"
[ -s "$shot_dir/turbine-formed.png" ] || fail "the turbine screenshot is missing or empty"
echo "  turbine screenshot: $(stat -c%s "$shot_dir/turbine-formed.png") B"
# The unfed control: the fission port is still in INPUT mode (the port
# leg's last click), so nothing reaches the valve and the turbine has no
# flow and no FE.
ctl wait 60
cold=$(turbine_info 7 100 19)
echo "  unfed after 60 ticks: $cold"
[ "$(tsteam_of "$cold")" = 0 ] || fail "an unfed turbine holds steam: $cold"
[ "$(tenergy_of "$cold")" = 0 ] || fail "an unfed turbine made FE: $cold"
[ "$(tflow_of "$cold")" = 0 ] || fail "an unfed turbine has a flow: $cold"
case "$(block_data_line 11 101 21)" in
    *mekanismgenerators:steam*) fail "an unfed valve tank holds steam" ;;
    *) ;;
esac
# The blade multiplier: with one blade the jar's multiplier is
# (10/28) x min(1, coils x 4), half of the two-blade value, and the exact
# steam/FE recurrence from the parsed before state must reproduce the
# measured after state at the bracket's own tick count.
say "mekanismgenerators turbine steam 1600000 7 100 19"
b1=$(turbine_info 7 100 19)
echo "  one blade before: $b1"
ctl wait 100
a1=$(turbine_info 7 100 19)
echo "  one blade after: $a1"
dt1=$(( $(t_of "$a1") - $(t_of "$b1") ))
m1=""
for cand in $((dt1 - 1)) "$dt1" $((dt1 + 1)); do
    [ "$cand" -ge 0 ] || continue
    want=$(expected_turbine "$(tsteam_of "$b1")" "$(tenergy_of "$b1")" "$(twater_of "$b1")" "$cand" "$(tblades_of "$a1")" "$(tcoils_of "$a1")" "$(tvents_of "$a1")" "$(tlower_of "$a1")" "$(tdispersers_of "$a1")" "$(tvolume_of "$a1")" "$(tcondensers_of "$a1")")
    echo "  one-blade recurrence, $cand ticks: steam/energy/water $want"
    [ "$want" = "$(tsteam_of "$a1") $(tenergy_of "$a1") $(twater_of "$a1")" ] && m1=$cand
done
echo "  one-blade accounting matched at ${m1:-none} ticks"
[ -n "$m1" ] || fail "the one-blade steam/FE is not the jar's recurrence: $a1"
# Install the second blade: the rotor now houses two, so the multiplier
# doubles.
ctl command "item replace entity @s hotbar.0 with mekanismgenerators:turbine_blade 1" >/dev/null 2>&1 || true
ctl select 1 >/dev/null 2>&1 || true
install_blade
blade_line=$(block_data_line 9 101 21) || true
echo "  rotor after two blades: $blade_line"
[ "$(rotor_blades_of "$blade_line")" = 2 ] || fail "the rotor did not house two blades: $blade_line"
ctl command "clear @s" >/dev/null
ctl interact 7 101 21 >/dev/null || true
ctl wait 6
line=$(turbine_info 7 100 19)
echo "  formed with two blades: $line"
[ "$(formed_of "$line")" = true ] || fail "the turbine did not re-form with two blades: $line"
[ "$(tblades_of "$line")" = 2 ] || fail "the two-blade rotor did not count two blades: $line"
say "mekanismgenerators turbine steam 1600000 7 100 19"
b2=$(turbine_info 7 100 19)
echo "  two blades before: $b2"
ctl wait 100
a2=$(turbine_info 7 100 19)
echo "  two blades after: $a2"
dt2=$(( $(t_of "$a2") - $(t_of "$b2") ))
m2=""
for cand in $((dt2 - 1)) "$dt2" $((dt2 + 1)); do
    [ "$cand" -ge 0 ] || continue
    want=$(expected_turbine "$(tsteam_of "$b2")" "$(tenergy_of "$b2")" "$(twater_of "$b2")" "$cand" "$(tblades_of "$a2")" "$(tcoils_of "$a2")" "$(tvents_of "$a2")" "$(tlower_of "$a2")" "$(tdispersers_of "$a2")" "$(tvolume_of "$a2")" "$(tcondensers_of "$a2")")
    echo "  two-blade recurrence, $cand ticks: steam/energy/water $want"
    [ "$want" = "$(tsteam_of "$a2") $(tenergy_of "$a2") $(twater_of "$a2")" ] && m2=$cand
done
echo "  two-blade accounting matched at ${m2:-none} ticks"
[ -n "$m2" ] || fail "the two-blade steam/FE is not the jar's recurrence: $a2"
# A third blade is refused by the rotor's own cap: the saved count stays 2.
ctl command "item replace entity @s hotbar.0 with mekanismgenerators:turbine_blade 1" >/dev/null 2>&1 || true
ctl select 1 >/dev/null 2>&1 || true
install_blade
blade_line=$(block_data_line 9 101 21) || true
echo "  rotor after a third use: $blade_line"
[ "$(rotor_blades_of "$blade_line")" = 2 ] || fail "a third blade went onto the rotor: $blade_line"
ctl command "clear @s" >/dev/null
if [ "$SELFTEST" = turbine-blades ]; then
    fail "SELFTEST=turbine-blades flipped: the blade installed on the rotor (saved blades $(rotor_blades_of "$blade_line")) and the turbine formed with it as it should (selftest: must fail)"
fi
# Drain the controller's steam: the blade brackets above seeded it, and the
# valve leg's positive assertions (steam, flow, production) must not be
# satisfied by leftovers.
say "mekanismgenerators turbine steam 0 7 100 19"
ctl wait 10
# The tank leg: the port's mode is flipped in its block state (the click
# path was proven in the port leg; the shell now blocks the click), the
# controller is seeded, and the steam crosses the wall into the valve's real
# horizon:fluids tank, which the turbine controller drains - nothing here is
# the harness feed into the turbine's own store.
ctl command "setblock 12 101 21 $FP[mode=output_coolant]" >/dev/null
ctl wait 6
say "mekanismgenerators fission steam 1000000 12 100 20"
ctl wait 10
valve=$(block_data_line 11 101 21)
echo "  valve tank: $valve"
tank=$(turbine_info 7 100 19)
echo "  tank-fed: $tank"
[ "$(tsteam_of "$tank")" -gt 0 ] || fail "the turbine took no steam from its valve tank: $tank"
[ "$(tflow_of "$tank")" -gt 0 ] || fail "the tank-fed turbine has no flow: $tank"
[ "$(tprod_of "$tank")" -gt 0 ] || fail "the tank-fed turbine makes no FE: $tank"
if [ "$SELFTEST" = turbine-steam ]; then
    fail "SELFTEST=turbine-steam flipped: the valve tank fed the turbine (steam $(tsteam_of "$tank") mB, flow $(tflow_of "$tank") mB/t) as it should (selftest: must fail)"
fi
# The port empties and the valve drains: no more inflow, so the bracket below
# is the jar's recurrence alone. Two consecutive quiet reads (the reactor's
# own boil could add a last burst) before the bracket.
say "mekanismgenerators fission steam 0 12 100 20"
quiet=0
for _ in $(seq 1 20); do
    case "$(block_data_line 11 101 21)" in
        *mekanismgenerators:steam*) quiet=0 ;;
        *)
            out=$(pline_out_of "$(fission_info 12 101 21)")
            if [ "$out" = 0 ]; then
                quiet=$((quiet + 1))
                if [ "$quiet" -ge 2 ]; then break; fi
            else
                quiet=0
            fi
            ;;
    esac
    ctl wait 5
done
before=$(turbine_info 7 100 19)
echo "  steam-fed before: $before"
ctl wait 100
after=$(turbine_info 7 100 19)
echo "  steam-fed after: $after"
[ "$(tflow_of "$after")" -gt 0 ] || fail "the fed turbine has no flow: $after"
[ "$(tsteam_of "$after")" -lt "$(tsteam_of "$before")" ] || fail "the steam did not fall: $before -> $after"
[ "$(tenergy_of "$after")" -gt "$(tenergy_of "$before")" ] || fail "the FE buffer did not rise: $before -> $after"
dt=$(( $(t_of "$after") - $(t_of "$before") ))
# The vent tank is the condenser differential: no condenser on this turbine,
# so no water is returned while it turns steam into FE.
[ "$(twater_of "$before")" = 0 ] || fail "a turbine without a condenser holds water: $before"
[ "$(twater_of "$after")" = 0 ] || fail "a turbine without a condenser returned water: $after"
# The chat round trip can land before or after a tick, so the exact recurrence
# is accepted at dt-1, dt or dt+1; the matched value is printed.
measured="$(tsteam_of "$after") $(tenergy_of "$after") $(twater_of "$after")"
matched=""
for cand in $((dt - 1)) "$dt" $((dt + 1)); do
    [ "$cand" -ge 0 ] || continue
    want=$(expected_turbine "$(tsteam_of "$before")" "$(tenergy_of "$before")" "$(twater_of "$before")" "$cand" "$(tblades_of "$after")" "$(tcoils_of "$after")" "$(tvents_of "$after")" "$(tlower_of "$after")" "$(tdispersers_of "$after")" "$(tvolume_of "$after")" "$(tcondensers_of "$after")")
    echo "  jar recurrence from the before state, $cand ticks: steam/energy/water $want"
    [ "$want" = "$measured" ] && matched=$cand
done
echo "  exact tick accounting: measured steam/energy/water $measured over the $dt-tick stamp bracket; matched at ${matched:-none} ticks"
[ -n "$matched" ] || fail "the steam/FE after the $dt-tick bracket is not the jar's recurrence: $after"
# The saturating condenser (TurbineValidator: an interior block, each one at
# or above the complex; TurbineMultiblockData: the vent tank holds
# condensers x 64,000 mB and each tick inserts min(trunc(rate), that)).
TCN=mekanismgenerators:saturating_condenser
ctl command "setblock 8 103 20 $TCN" >/dev/null
ctl wait 6
got=$(ctl block 8 103 20 | jq -r '.name // .block // empty')
echo "  block(8,103,20) = $got"
[ "$got" = "$TCN" ] || fail "expected $TCN at 8,103,20, got '$got'"
ctl interact 7 101 21 >/dev/null || true
ctl wait 6
condline=$(turbine_info 7 100 19)
echo "  condenser formed: $condline"
[ "$(formed_of "$condline")" = true ] || fail "the turbine with a condenser did not form: $condline"
[ "$(tcondensers_of "$condline")" = 1 ] || fail "the condenser was not counted: $condline"
[ "$(tventcap_of "$condline")" = 64000 ] \
    || fail "the vent tank capacity is not condensers x 64,000: $condline"
say "mekanismgenerators turbine steam 16000 7 100 19"
wbefore=$(turbine_info 7 100 19)
echo "  condenser before: $wbefore"
ctl wait 100
wafter=$(turbine_info 7 100 19)
echo "  condenser after: $wafter"
[ "$(twater_total "$wafter")" -gt "$(twater_total "$wbefore")" ] \
    || fail "the condenser returned no water: water+vents $(twater_total "$wbefore") -> $(twater_total "$wafter")"
[ "$(twater_total "$wafter")" -gt 0 ] || fail "the vent tank is empty with a condenser: $wafter"
wdt=$(( $(t_of "$wafter") - $(t_of "$wbefore") ))
wmeasured="$(tsteam_of "$wafter") $(tenergy_of "$wafter") $(twater_total "$wafter")"
wmatched=""
for cand in $((wdt - 1)) "$wdt" $((wdt + 1)); do
    [ "$cand" -ge 0 ] || continue
    want=$(expected_turbine "$(tsteam_of "$wbefore")" "$(tenergy_of "$wbefore")" "$(twater_total "$wbefore")" "$cand" "$(tblades_of "$wafter")" "$(tcoils_of "$wafter")" "$(tvents_of "$wafter")" "$(tlower_of "$wafter")" "$(tdispersers_of "$wafter")" "$(tvolume_of "$wafter")" "$(tcondensers_of "$wafter")")
    echo "  jar recurrence with a condenser, $cand ticks: steam/energy/water $want"
    [ "$want" = "$wmeasured" ] && wmatched=$cand
done
echo "  condenser accounting: measured steam/energy/water $wmeasured over the $wdt-tick bracket; matched at ${wmatched:-none} ticks"
[ -n "$wmatched" ] || fail "the steam/FE/water after the $wdt-tick bracket is not the jar's recurrence: $wafter"
if [ "$SELFTEST" = turbine-condenser ]; then
    fail "SELFTEST=turbine-condenser flipped: the condenser returned water to the vent tank (water+vents $(twater_total "$wbefore") -> $(twater_total "$wafter"), flow $(tflow_of "$wafter") mB/t) as it should (selftest: must fail)"
fi

echo "== the Industrial Turbine's vent water: the vent tank emits into an adjacent tank =="
# Jar rules: the vents extract the multiblock vent tank (`FluidUtils.emit`).
# The pin's fluid capability is per block, so the controller hands its vent
# tank to the vents' own horizon:fluids tanks and each vent emits into adjacent
# fluid handlers. The adjacent tank is a fusion port outside the shell (the
# fission port leg's pattern).
# The no-condenser control: no condenser means no water at all, so neither the
# controller's vent tank nor the adjacent tank may gain any. The condenser goes
# first and the turbine re-forms, which clamps the controller's tank to 0; then
# the vent is recreated (a fresh block entity, so its tank starts empty).
ctl command "setblock 8 103 20 minecraft:air" >/dev/null
ctl wait 6
ctl interact 7 101 21 >/dev/null || true
ctl wait 6
ctl command "setblock 7 102 21 minecraft:air" >/dev/null
ctl wait 4
ctl command "setblock 7 102 21 $TN" >/dev/null
ctl command "setblock 6 102 21 $TP" >/dev/null
ctl wait 6
ctl interact 7 101 21 >/dev/null || true
ctl wait 6
dryline=$(turbine_info 7 100 19)
echo "  no condenser: $dryline"
[ "$(formed_of "$dryline")" = true ] || fail "the turbine did not re-form without the condenser: $dryline"
[ "$(tcondensers_of "$dryline")" = 0 ] || fail "the condenser was still counted: $dryline"
say "mekanismgenerators turbine steam 16000 7 100 19"
ctl wait 80
dryline=$(turbine_info 7 100 19)
dryport=$(fusion_info 6 102 21)
echo "  no condenser after 80 ticks: $dryline"
echo "  adjacent tank: $dryport"
[ "$(twater_of "$dryline")" = 0 ] || fail "a turbine without a condenser holds water: $dryline"
[ "$(tventwater_of "$dryline")" = 0 ] || fail "a vent of a turbine without a condenser holds water: $dryline"
[ "$(water_of "$dryport")" = 0 ] || fail "a vent of a turbine without a condenser emitted water: $dryport"
# With the condenser back the vent tank fills and the vents emit: the
# controller's own tank stays below its 64,000 cap while the adjacent tank rises.
ctl command "setblock 8 103 20 $TCN" >/dev/null
ctl wait 6
ctl interact 7 101 21 >/dev/null || true
ctl wait 6
wetline=$(turbine_info 7 100 19)
echo "  condenser back: $wetline"
[ "$(formed_of "$wetline")" = true ] || fail "the turbine with its condenser did not form: $wetline"
[ "$(tcondensers_of "$wetline")" = 1 ] || fail "the condenser was not counted again: $wetline"
[ "$(tventcap_of "$wetline")" = 64000 ] || fail "the vent tank capacity is not 64,000: $wetline"
port0=$(water_of "$(fusion_info 6 102 21)")
say "mekanismgenerators turbine steam 16000 7 100 19"
ctl wait 100
wetline=$(turbine_info 7 100 19)
wetport=$(fusion_info 6 102 21)
echo "  with condenser after 100 ticks: $wetline"
echo "  adjacent tank: $wetport"
[ "$(twater_of "$wetline")" -lt "$(tventcap_of "$wetline")" ] \
    || fail "the controller's vent tank sits at its cap: it did not hand water to the vents: $wetline"
[ "$(water_of "$wetport")" -gt "$port0" ] \
    || fail "the adjacent tank gained no water from the vent: $port0 -> $(water_of "$wetport")"
if [ "$SELFTEST" = turbine-vent-water ]; then
    fail "SELFTEST=turbine-vent-water flipped: the vent emitted its water into the adjacent tank ($port0 -> $(water_of "$wetport") mB) as it should (selftest: must fail)"
fi

# Energy out: a cube beside the controller is charged.
place 6 100 19 "$CUBE"
cube0=$(mek_energy_of "$(mek_info 6 100 19)")
[ -n "$cube0" ] || fail "the adjacent energy cube has no parseable FE line"
ctl wait 100
cube1=$(mek_energy_of "$(mek_info 6 100 19)")
[ -n "$cube1" ] || fail "the adjacent energy cube lost its FE line"
echo "  energy cube: $cube0 -> $cube1 FE"
[ "$cube1" -gt "$cube0" ] || fail "the adjacent cube gained no FE: $cube0 -> $cube1"
if [ "$SELFTEST" = turbine ]; then
    fail "SELFTEST=turbine flipped: the turbine formed and turned steam into FE (steam $(tsteam_of "$before") -> $(tsteam_of "$after"), FE $(tenergy_of "$before") -> $(tenergy_of "$after"), cube $cube0 -> $cube1) as it should (selftest: must fail)"
fi

echo "== the Industrial Turbine's blades come back off the rotor, and a broken rotor drops them =="
# Jar rules: BlockTurbineRotor.useItemOn's sneak branch takes one blade back
# into the clicker's hand (with an empty hand or a blade stack), and
# TileEntityTurbineRotor.blockRemoved pops getHousedBlades() of the blade item
# when the rotor breaks (slice 23's gaps 1-2).
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s 8.5 101 21.5" >/dev/null
ctl wait 6
take0=$(block_data_line 9 101 21)
echo "  rotor before the take-back: $take0"
[ "$(rotor_blades_of "$take0")" = 2 ] || fail "the rotor does not house the two installed blades: $take0"
take_reply=$(ctl interact 9 101 21 --sneak 2>&1) || true
echo "  sneak use: $take_reply"
ctl wait 4
take1=$(block_data_line 9 101 21)
echo "  rotor after the take-back: $take1"
[ "$(rotor_blades_of "$take1")" = 1 ] || fail "the sneak click took no blade back: $take1"
hand=$(blades_held)
echo "  blades in hand: $hand"
[ "$hand" = 1 ] || fail "the taken blade is not in the hand: $hand"
# Break the rotor in survival: its one housed blade must come back as an item.
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl select 1 >/dev/null
ctl wait 4
break_reply=$(ctl break 9 101 21 2>&1) || fail "ctl break at 9,101,21 failed: $break_reply"
echo "  break reply: $break_reply"
ctl wait 10
gone=$(ctl block 9 101 21 | jq -r '.name // .block // ""')
echo "  block(9,101,21) after the break = $gone"
[ "$gone" = "minecraft:air" ] || fail "the rotor is still '$gone' after the survival break"
ctl collect 8 >/dev/null 2>&1 || true
ctl wait 10
inv_line=$(ctl inventory | jq -c '{hotbar, main, offhand}')
echo "  inventory after the break: $inv_line"
in_inventory=$(blades_held)
on_ground=$(jq -r '(.drops // {})["mekanismgenerators:turbine_blade"] // 0' <<<"$break_reply" 2>/dev/null || echo 0)
echo "  blades: seen on the ground $on_ground, in the inventory $in_inventory"
[ "$on_ground" -le 1 ] || fail "the broken rotor gave back more than its one housed blade: $break_reply"
[ "$in_inventory" -le 1 ] || fail "the broken rotor gave back more than its one housed blade: $inv_line"
[ "$on_ground" -ge 1 ] || [ "$in_inventory" -ge 1 ] \
    || fail "the broken rotor gave back no blade (ground $on_ground, inventory $in_inventory): $break_reply"
if [ "$SELFTEST" = turbine-blade-removal ]; then
    fail "SELFTEST=turbine-blade-removal flipped: the sneak click took a blade back (hand $hand) and the broken rotor gave one back (ground $on_ground, inventory $in_inventory) as it should (selftest: must fail)"
fi
ctl command "gamemode creative" >/dev/null
ctl wait 2

echo "== the Fusion Reactor: forms at 5x5x5 from its own blocks, burns D-T into plasma, makes FE and steam =="
# Jar rules (tag v1.21.1-10.7.19.85, FusionReactorValidator and
# FusionReactorMultiblockData): the structure is exactly 5x5x5 (min and max
# bounds are both VoxelCuboid(5,5,5)); the controller is the top face centre;
# the per-face 5x5 ALLOWED_GRID wants FRAME at the edge middles and OTHER (any
# casing) at the face centres; the interior is air. Burning needs the plasma at
# 100,000,000 K: burned = clamp(lastPlasma - 1e8, 0, fuel), plasma +=
# 1e7 x burned / 100. Heat: plasma->case 0.2 x (lastPlasma - lastCase);
# case->water 0.3 x (lastCase - 300) boiled at 0.2 efficiency / 10 J a mB;
# case->air 0.1 x (lastCase - 300), 0.05 of it into FE.
FB=mekanismgenerators:fusion_reactor_frame
FP=mekanismgenerators:fusion_reactor_port
FC=mekanismgenerators:fusion_reactor_controller
FL=mekanismgenerators:laser_focus_matrix
# A 5x5x5 shell at (2..6, 100..104, 16..20): frame everywhere, interior air,
# the controller at the top face centre (4,104,18), a port on the west wall
# (2,102,18) and a laser focus matrix on the north wall (4,102,16).
ctl command "fill 1 100 15 7 105 21 minecraft:air" >/dev/null
ctl command "fill 2 100 16 6 104 20 $FB" >/dev/null
ctl command "fill 3 101 17 5 103 19 minecraft:air" >/dev/null
ctl command "setblock 2 102 18 $FP" >/dev/null
ctl command "setblock 4 102 16 $FL" >/dev/null
ctl command "setblock 4 104 18 $FC" >/dev/null
ctl wait 10
for p in "2 100 16:$FB" "2 102 18:$FP" "4 102 16:$FL" "4 104 18:$FC"; do
    at=${p%%:*}; want=${p#*:}; set -- $at
    got=$(ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty')
    echo "  block($1,$2,$3) = $got"
    [ "$got" = "$want" ] || fail "expected $want at $1,$2,$3, got '$got'"
done
ctl command "execute in minecraft:overworld run tp @s 4.5 105 18.5" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 10
pre=$(fusion_info 4 104 18)
echo "  before forming: $pre"
[ "$(formed_of "$pre")" = false ] || fail "a fresh controller reads formed: $pre"
# The wrong shapes first; each refusal is read from the controller that was
# clicked (the multiblock state lives on the controller).
ctl command "setblock 4 102 18 minecraft:stone" >/dev/null
ctl wait 6
ctl interact 4 104 18 >/dev/null || true
ctl wait 6
line=$(fusion_info 4 104 18)
echo "  occupied interior: $line"
[ "$(formed_of "$line")" = false ] || fail "a reactor with a stone interior formed: $line"
case "$line" in
    *"illegal block"*) ;;
    *) fail "the refusal does not name the illegal inner block: $line" ;;
esac
ctl command "setblock 4 102 18 minecraft:air" >/dev/null
ctl command "setblock 4 104 16 minecraft:air" >/dev/null
ctl wait 6
ctl interact 4 104 18 >/dev/null || true
ctl wait 6
line=$(fusion_info 4 104 18)
echo "  missing frame: $line"
[ "$(formed_of "$line")" = false ] || fail "a reactor with a hole in its frame formed: $line"
case "$line" in
    *"invalid block"*) ;;
    *) fail "the refusal does not name the invalid frame: $line" ;;
esac
ctl command "setblock 4 104 16 $FB" >/dev/null
ctl command "setblock 4 100 18 $FC" >/dev/null
ctl wait 6
ctl interact 4 104 18 >/dev/null || true
ctl wait 6
line=$(fusion_info 4 104 18)
echo "  second controller: $line"
[ "$(formed_of "$line")" = false ] || fail "a reactor with two controllers formed: $line"
case "$line" in
    *"Controller conflict"*) ;;
    *) fail "the refusal does not name the controller conflict: $line" ;;
esac
ctl command "setblock 4 100 18 $FB" >/dev/null
ctl wait 6
ctl interact 4 104 18 >/dev/null || true
ctl wait 6
line=$(fusion_info 4 104 18)
echo "  formed: $line"
[ "$(formed_of "$line")" = true ] || fail "the 5x5x5 fusion reactor did not form: $line"
[ "$(size_of "$line")" = "5x5x5" ] || fail "the formed size is not 5x5x5: $line"
[ "$(fcontroller_of "$line")" = "4,104,18" ] || fail "the controller is not the top face centre: $line"
[ "$(fports_of "$line")" = 1 ] || fail "the reactor counted no single port: $line"
[ "$(flasers_of "$line")" = 1 ] || fail "the reactor counted no single laser focus matrix: $line"
# The formed structure, seen: the game is the menu leg's offscreen launch here,
# so the frame is part of this same run and read-opened afterwards.
shot_dir=${SHOT_DIR:-$CLONE/ports/_shared/evidence/mekanismgenerators-e2e}
mkdir -p "$shot_dir"
ctl look-at-block 4 104 18 down >/dev/null 2>&1 || true
ctl wait 2 >/dev/null
ctl screenshot "$shot_dir/fusion-formed.png" >/dev/null || fail "the fusion screenshot was refused"
[ -s "$shot_dir/fusion-formed.png" ] || fail "the fusion screenshot is missing or empty"
echo "  fusion screenshot: $(stat -c%s "$shot_dir/fusion-formed.png") B"
# The unignited control: ambient plasma, nothing burning, nothing stored.
ctl wait 60
cold=$(fusion_info 4 104 18)
echo "  unignited after 60 ticks: $cold"
awk -v p="$(fplasma_of "$cold")" 'BEGIN { exit !(p > 299.9 && p < 300.1) }' \
    || fail "an unheated reactor's plasma is not at ambient: $cold"
[ "$(fburning_of "$cold")" = false ] || fail "an unheated reactor burns: $cold"
[ "$(fenergy_of "$cold")" = 0 ] || fail "an unheated reactor made FE: $cold"
# Ignition needs 100,000,000 K: refused at ambient, accepted after the laser.
fusion_cmd 4 104 18 "ignite 100" 'it ignites at' >/dev/null
line=$(fusion_info 4 104 18)
[ "$(ffuel_of "$line")" = 0 ] || fail "a refused ignite inserted fuel: $line"
[ "$(fburning_of "$line")" = false ] || fail "a refused ignite set burning: $line"
# One chat burst: the 2 GJ laser charge (energy/10 while not burning), then a
# few ticks so last_plasma catches up with the charged plasma (the jar's burn
# reads lastPlasmaTemperature, which updateTemperatures syncs at each tick's
# end), then the ignition. The laser reply carries the exact post-charge plasma
# (an info line would already show it cooled by the heat transfer those ticks
# ran).
say "mekanismgenerators fusion laser 2000000000 4 104 18"
replies=""
for _ in $(seq 1 20); do
    ctl wait 2 >/dev/null
    replies=$(ctl messages 20 | jq -r '.chat[]' | grep -E 'Laser energy')
    [ -n "$replies" ] && break
done
echo "  laser: $(tr '\n' '|' <<<"$replies")"
laser_now=$(sed -nE 's/.*Laser energy [0-9]+ J: plasma now ([^ ]+) K.*/\1/p' <<<"$replies" | head -1)
[ -n "$laser_now" ] || fail "no laser reply: $replies"
awk -v p="$laser_now" 'BEGIN { exit !(p > 200000300 - 1e-6 && p < 200000300 + 1e-6) }' \
    || fail "2 GJ of laser energy did not heat the cold plasma by energy/10 to 200000300 K: $laser_now"
ctl wait 3
line=$(fusion_cmd 4 104 18 "ignite 1000" 'Ignited')
echo "  ignite: $line"
line=$(fusion_info 4 104 18)
echo "  ignited: $line"
[ "$(ffuel_of "$line")" -lt 1000 ] || fail "no D-T fuel was burned after ignition: $line"
# The dry burn window: the whole plasma/case/fuel/energy recurrence replayed
# from the parsed before state over the info bracket's own t= ticks.
before=$(fusion_info 4 104 18)
ctl wait 60
after=$(fusion_info 4 104 18)
echo "  burning before: $before"
echo "  burning after: $after"
dt=$(( $(t_of "$after") - $(t_of "$before") ))
matched=""
for cand in $((dt - 1)) "$dt" $((dt + 1)); do
    [ "$cand" -ge 0 ] || continue
    want=$(expected_fusion "$(fplasma_of "$before")" "$(fcase_of "$before")" \
        "$( [ "$(fburning_of "$before")" = true ] && echo 1 || echo 0)" "$(frate_of "$before")" \
        "$(ffuel_of "$before")" "$(fenergy_of "$before")" "$(fsteam_of "$before")" "$(water_of "$before")" \
        "$(fdeut_of "$before")" "$(ftrit_of "$before")" "$cand")
    verdict=$(fusion_matches "$want" "$(fplasma_of "$after")" "$(fcase_of "$after")" "$(ffuel_of "$after")" \
        "$(fenergy_of "$after")" "$(fsteam_of "$after")" "$(water_of "$after")" "$(fdeut_of "$after")" "$(ftrit_of "$after")")
    echo "  jar recurrence from the before state, $cand ticks: $verdict"
    [ "$verdict" = MATCH ] && matched=$cand
done
echo "  exact tick accounting: plasma/case/fuel/energy over the $dt-tick stamp bracket; matched at ${matched:-none} ticks"
[ -n "$matched" ] || fail "the plasma/case/fuel/energy after the $dt-tick bracket is not the jar's recurrence: $after"
# Water cooling: the port's tank feeds the reactor; the fed water becomes
# steam one for one (plus what is left in the tanks), and the case ends below
# where the same recurrence with no water would have put it.
bw=$(fusion_info 4 104 18)
fusion_cmd 2 102 18 "water 2000000" 'Water set to' >/dev/null
ctl wait 40
aw=$(fusion_info 4 104 18)
p1=$(fusion_info 2 102 18)
echo "  water-fed before: $bw"
echo "  water-fed after: $aw"
echo "  port after: $(water_of "$p1") mB of its 2000000"
fed=2000000
kept=$(( $(fsteam_of "$aw") - $(fsteam_of "$bw") + $(water_of "$aw") + $(water_of "$p1") ))
echo "  water accounting: $fed mB fed = $kept mB as steam + tanks"
[ "$kept" = "$fed" ] || fail "the fed water is not the steam made plus what is left: $bw -> $aw, port $p1"
dtw=$(( $(t_of "$aw") - $(t_of "$bw") ))
dry=$(expected_fusion "$(fplasma_of "$bw")" "$(fcase_of "$bw")" \
    "$( [ "$(fburning_of "$bw")" = true ] && echo 1 || echo 0)" "$(frate_of "$bw")" \
    "$(ffuel_of "$bw")" "$(fenergy_of "$bw")" "$(fsteam_of "$bw")" 0 \
    "$(fdeut_of "$bw")" "$(ftrit_of "$bw")" "$dtw")
dry_case=$(awk '{ print $2 }' <<<"$dry")
echo "  cooling: steam $(fsteam_of "$bw") -> $(fsteam_of "$aw") mB; with no water the case would read $dry_case, measured $(fcase_of "$aw") K"
awk -v a="$(fcase_of "$aw")" -v b="$dry_case" 'BEGIN { exit !(a < b) }' \
    || fail "water did not cool the case below the dry expectation ($dry_case K): $aw"
# Energy out: a cube above the controller is charged.
ctl command "execute in minecraft:overworld run tp @s 0.5 100 3.5" >/dev/null
ctl wait 6
place 4 105 18 "$CUBE"
cube0=$(mek_energy_of "$(mek_info 4 105 18)")
[ -n "$cube0" ] || fail "the energy cube above the controller has no parseable FE line"
ctl wait 100
cube1=$(mek_energy_of "$(mek_info 4 105 18)")
[ -n "$cube1" ] || fail "the energy cube above the controller lost its FE line"
echo "  fusion energy cube: $cube0 -> $cube1 FE"
[ "$cube1" -gt "$cube0" ] || fail "the cube above the controller gained no FE: $cube0 -> $cube1"
if [ "$SELFTEST" = fusion ]; then
    fail "SELFTEST=fusion flipped: the reactor ignited at $(fplasma_of "$before") K, burned into a case of $(fcase_of "$after") K, made $(fenergy_of "$after") FE and charged the cube $cube0 -> $cube1 as it should (selftest: must fail)"
fi

if [ "$SELFTEST" = 1 ]; then
    echo "SELFTEST finished without failing (this is a bug in the test)"
    exit 1
fi
echo "PASS: a fuelled heat generator converts coal into lava, burns 10 mB/t and makes 112 FE/t into its own 160,000 FE buffer, an unfuelled one makes nothing, a full buffer produces no FE while a drained one resumes, its facing side emits the buffer into an adjacent acceptor at the same 112 FE/t while the opposite side never is, a pump beside an unfuelled generator fills its lava tank through the fluid capability so the lava rises and the temp climbs above 300.0 K with an empty fuel slot while the same generator without the pump stays at lava 0 and 300.0 K, idle generators read active=false and burning ones (hopper-fed and pump-fed with an empty fuel slot) read active=true in their block state, a comparator beside the pump-fed generator reads its tank fill on the vanilla scale while stone reads 0, coal clicked into a fresh generator through its opened menu is consumed into lava with burning true and active=true, a solar generator at a clear noon produces the jar's exact FE/t with active=true and no fuel while its shaded twin under a roof and itself at night produce 0 inactive, wind generators produce the jar's exact altitude-interpolated FE/t (173 FE/t at y=100 with active=true, 480 FE/t clamped at the y=315 ceiling, 0 inactive under a roof over the +4 cell), a preloaded solar generator emits down into a basic energy cube below at the doubled plains peak while the cube above stays at 0, an advanced solar generator at a clear noon produces the jar's exact FE/t averaged over its nine sky cells (264 FE/t in the plains, cells 9/9) with active=true while its roofed twin and itself at night produce 0 inactive, and a preloaded advanced generator emits into a basic energy cube below and in front at the doubled average peak (528 FE/t in the plains) by exact tick-stamped accounting while the cube above stays at 0, and with cubes on both emit faces at once the doubled average peak is one total split between them by exact tick-stamped accounting, and the FE, lava and heat survive a save and relaunch, an idle heat generator emits no block light while a burning one's cell reads the jar's light 13, a charged heat generator broken in survival drops an item carrying its exact FE and lava (parsed from its own block-entity data) and placing that item restores the FE and lava exactly with the heat decayed from its broken value rather than reset to ambient, and its opened menu lays out the container slots with the lava gauge and power bar drawn from the published data (half-buffer screenshot differs from the first), and a bio generator fed a c:fuels/bio item through its container burns it into bioethanol at the jar's exact 350 FE/t with active=true and a 350 x elapsed-ticks buffer growth, a non-tagged item never converts, its comparator reads the tank on the vanilla scale, and a full buffer produces nothing without burning the tank down, and a gas generator fed ethene through its chemical tank burns it at the jar's data-map 705 FE/t with active=true and block light 13, its tank draining, its comparator reading the tank and its front cube charged while a full buffer burns nothing, and 100 mB of hydrogen burning out to exactly 20,000 FE, and a preloaded wind generator emits its doubled 960 FE/t maximum split across basic energy cubes on its front and bottom faces (480 FE/t each by exact tick-stamped accounting) while a cube behind it stays at 0, and a fission reactor built from the mod's own casing, port, fuel and control-rod blocks forms only when every fuel column has its control rod directly on top (the refusal names it otherwise), a fuelled active reactor heats by its parsed burn rate x 1,000,000 J/mB over the parsed tick bracket against its casing heat capacity while an unfuelled one stays at ambient, and water fed to the port boils into steam and cools the core, and its port's mode state cycles input -> output_waste -> output_coolant -> input by a click, an output_coolant port passing the controller's whole steam (and an output_waste port its waste) into an adjacent tank conserved with the controller drained to zero, while an input-mode port pushes nothing into it and only the input-mode port's water is drained by the reactor, and a fusion reactor built from the mod's own frame, port, controller and laser focus matrix blocks forms at exactly 5x5x5 with the controller at the top face centre only when the face grid and interior are valid (the refusals name the illegal inner block, the invalid frame and a controller conflict), a 2 GJ laser charge heats its plasma by energy/10 to 200,000,300 K from cold, a 1,000 mB D-T charge ignites only above 100,000,000 K, and the whole plasma/case/fuel/energy recurrence over the parsed tick bracket replays exactly from the before state while water fed to the port boils into steam and cools the case below the dry expectation and a cube above the controller is charged, and a chargeable tablet in the heat generator's opened-menu energy slot keeps its charge while the buffer is full and drains completely into it when the buffer is emptied, the buffer gaining exactly the charge the tablet lost while an empty-slot generator gains nothing of its own, and a turbine rotor starts empty so the casing refuses to form until Turbine Blades are installed on it (one blade forms with the halved multiplier and the jar's exact recurrence, the second doubles it, and a third use is refused by the rotor's cap, a sneak-click then takes one housed blade back into the hand (the rotor's saved count 2 -> 1) and a rotor broken in survival in the same leg drops exactly its one housed blade as a picked-up turbine_blade item, the solar generator's block entity publishes its ten-box panel shape as both outline and collision (the level reads upstream's boxes with the panel top half a block up, not the template cube) so a player dropped onto it stops at 100.5 while the same drop onto a stone cube stops at the cube's top, and the advanced solar generator's block entity publishes its tall three-block model shape as both outline and collision (the level reads boxes spanning three blocks, not the template cube) so a player dropped onto it stops above its own cell while the same drop onto a stone cube stops at the cube's top, and the wind, bio and gas generators' block entities publish their own upstream shapes (21, 6 and 23 boxes with volumes 5468.765, 3936.199 and 2785.51415552, not the template cube) so a player dropped onto the wind generator stands on its 27-px tower ledge at y=101.6875 while the same drop onto a stone cube stops at the cube top)"
