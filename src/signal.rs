//! The comparator mirror the generators share: the last strength each block
//! reported, keyed by dimension id and position.
//!
//! The pin's `analog_output` hook gets a `&dyn LevelHost`, which cannot
//! resolve a block entity from a position, so a generator's own tick mirrors
//! the strength here and its `BlockPart::analog_output` reads the mirror (the
//! actuallyadditions / ironfurnaces pattern). A change is published with one
//! `OutputSignal` neighbour update; an equal value costs nothing.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{LevelRef, NeighbourUpdate, ServerHost};

type SignalCache = HashMap<(String, [i32; 3]), i32>;

static SIGNALS: LazyLock<Mutex<SignalCache>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn signals() -> MutexGuard<'static, SignalCache> {
    SIGNALS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The mirrored strength at `pos` in `dimension`, or 0 for a block that has
/// not ticked there yet.
pub(crate) fn signal_at(dimension: &str, pos: [i32; 3]) -> i32 {
    signals()
        .get(&(dimension.to_owned(), pos))
        .copied()
        .unwrap_or(0)
        .clamp(0, 15)
}

/// Mirror `strength` for `pos` and wake the neighbours when it changed, so a
/// comparator beside the block re-reads it.
pub(crate) fn publish(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], strength: i32) {
    let changed = signals().insert((host.dimension().to_owned(), pos), strength) != Some(strength);
    if changed && let Some(state) = level.block_state(&*host, pos) {
        let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::OutputSignal);
    }
}
