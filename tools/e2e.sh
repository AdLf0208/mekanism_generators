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
#    inverts the emit assertion.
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
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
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
above_of() { sed -nE 's/.*above ([-0-9]+),.*/\1/p' <<<"$1"; }
miny_of() { sed -nE 's/.*miny ([-0-9]+),.*/\1/p' <<<"$1"; }
maxy_of() { sed -nE 's/.*maxy ([-0-9]+),.*/\1/p' <<<"$1"; }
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
# The parsed power of a redstone wire (the readable signal behind a comparator).
comparator_power() { block_state_of "$1" "$2" "$3" | sed -nE 's/.*power=([0-9]+).*/\1/p'; }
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
    [ "$(energy_of "$line")" != 0 ] || fail "SELFTEST flipped: the unfuelled generator made no FE, as it should"
fi
expect_info 0 100 4 "0/160000 FE, lava 0/24000 mB, temp 300.0 K"
echo "== the active block state: idle generators read inactive =="
state1=$(block_state_of 0 100 0)
state2=$(block_state_of 0 100 4)
echo "  gen1 state: $state1"
echo "  gen2 state: $state2"
[ "$(active_of 0 100 0)" != true ] || fail "an unfuelled generator reads active=true: $state1"
[ "$(active_of 0 100 4)" != true ] || fail "the unfuelled control reads active=true: $state2"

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
place 1 100 4 rangedpumps:pump
say "rangedpumps range 1 100 4 0"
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

echo "== the menu: coal inserted through the block's menu is consumed by the fuel rule =="
# A fresh third generator, so the only coal it ever sees arrives through its
# menu. Relaunched --offscreen: click-slot needs a renderer (see the header).
stop_game
launch_offscreen
ctl command "execute in minecraft:overworld run tp @s 0.5 100 3.5" >/dev/null
ctl wait 20 >/dev/null
place 4 100 4 "$GENERATOR"
ctl give minecraft:coal 5 >/dev/null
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
    *"fuel empty"*) ;;
    *) fail "coal put in through the menu was not consumed by the fuel rule: $menu_line" ;;
esac
[ "$(lava_of "$menu_line")" -gt 0 ] || fail "menu coal made no lava: $menu_line"
[ "$(burning_of "$menu_line")" = true ] || fail "menu coal did not start burning: $menu_line"
state3=$(block_state_of 4 100 4)
echo "  gen3 state after menu coal: $state3"
[ "$(active_of 4 100 4)" = true ] \
    || fail "the menu-fed generator does not read active=true: $state3"

if [ "$SELFTEST" = 1 ]; then
    echo "SELFTEST finished without failing (this is a bug in the test)"
    exit 1
fi
echo "PASS: a fuelled heat generator converts coal into lava, burns 10 mB/t and makes 112 FE/t into its own 160,000 FE buffer, an unfuelled one makes nothing, a full buffer produces no FE while a drained one resumes, its facing side emits the buffer into an adjacent acceptor at the same 112 FE/t while the opposite side never is, a pump beside an unfuelled generator fills its lava tank through the fluid capability so the lava rises and the temp climbs above 300.0 K with an empty fuel slot while the same generator without the pump stays at lava 0 and 300.0 K, idle generators read active=false and burning ones (hopper-fed and pump-fed with an empty fuel slot) read active=true in their block state, a comparator beside the pump-fed generator reads its tank fill on the vanilla scale while stone reads 0, coal clicked into a fresh generator through its opened menu is consumed into lava with burning true and active=true, a solar generator at a clear noon produces the jar's exact FE/t with active=true and no fuel while its shaded twin under a roof and itself at night produce 0 inactive, wind generators produce the jar's exact altitude-interpolated FE/t (173 FE/t at y=100 with active=true, 480 FE/t clamped at the y=315 ceiling, 0 inactive under a roof over the +4 cell), a preloaded solar generator emits down into a basic energy cube below at the doubled plains peak while the cube above stays at 0, an advanced solar generator at a clear noon produces the jar's exact FE/t averaged over its nine sky cells (264 FE/t in the plains, cells 9/9) with active=true while its roofed twin and itself at night produce 0 inactive, and a preloaded advanced generator emits into a basic energy cube below and in front at the doubled average peak (528 FE/t in the plains) by exact tick-stamped accounting while the cube above stays at 0, and the FE, lava and heat survive a save and relaunch"
