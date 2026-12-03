//! Changing a rec's length by removing or repeating stretches of its operations.
//!
//! In every rec of the corpus a checkpoint follows every 500th sync, and the world times of
//! checkpoints and actions are the sum of the syncs before them (plus a constant in a
//! restored game), as is the post-game `game_length`. A stretch from one checkpoint to the
//! next is a whole number of ticks that ends with a checkpoint, so removing or repeating
//! whole stretches keeps the checkpoints 500 syncs apart; [`retime`] then makes the times
//! add up again. The start (up to the first checkpoint) and the end (from the first
//! resignation, the post-game block or the end marker) are kept as they are.

use crate::{Error, Rng};
use aoe2rec::commands::Command;
use aoe2rec::{Operation, PostGameOperation, Savegame};
use binrw::io::Cursor;
use binrw::BinWrite;
use std::ops::Range;

/// How much larger than the current operations a target may be.
const MAX_GROWTH: u64 = 16;

fn write_size(operation: &Operation, buffer: &mut Cursor<Vec<u8>>) -> Result<u64, Error> {
    buffer.get_mut().clear();
    buffer.set_position(0);
    operation
        .write_le(buffer)
        .map_err(|err| Error::Write(err.to_string()))?;
    Ok(buffer.get_ref().len() as u64)
}

/// The size in bytes of a rec's operations, in all chapters.
pub fn operations_size(save: &Savegame) -> Result<u64, Error> {
    let mut buffer = Cursor::new(Vec::new());
    save.operations()
        .map(|operation| write_size(operation, &mut buffer))
        .sum()
}

fn is_ending(operation: &Operation) -> bool {
    matches!(
        operation,
        Operation::Action {
            command: Command::Resign(_),
            ..
        } | Operation::PostGame(_)
            | Operation::EndOfReplay
    )
}

/// The stretches from after one checkpoint up to and including the next, before the end.
fn stretches(operations: &[Operation]) -> Vec<Range<usize>> {
    let end = operations
        .iter()
        .position(is_ending)
        .unwrap_or(operations.len());
    let checkpoints: Vec<usize> = operations[..end]
        .iter()
        .enumerate()
        .filter(|(_, op)| matches!(op, Operation::Checkpoint { .. }))
        .map(|(index, _)| index)
        .collect();
    checkpoints
        .windows(2)
        .map(|pair| pair[0] + 1..pair[1] + 1)
        .collect()
}

/// Removes or repeats stretches of a one-chapter rec's operations (chosen by `rng`) until
/// their size passes `target` bytes, then [`retime`]s them. Returns the new size, which is
/// within one stretch (500 ticks) of the target: below it when shrinking, above it when
/// growing. At least one stretch stays.
pub fn resize_operations(save: &mut Savegame, target: u64, rng: &mut Rng) -> Result<u64, Error> {
    if save.chapters.len() != 1 {
        return Err(Error::MultipleChapters(save.chapters.len()));
    }
    let operations = &save.chapters[0].operations;
    let mut buffer = Cursor::new(Vec::new());
    let sizes = operations
        .iter()
        .map(|operation| write_size(operation, &mut buffer))
        .collect::<Result<Vec<u64>, Error>>()?;
    let current: u64 = sizes.iter().sum();
    if target == 0 || target > current.saturating_mul(MAX_GROWTH) {
        return Err(Error::TargetOutOfRange { current, target });
    }
    let stretches = stretches(operations);
    if stretches.len() < 2 {
        return Err(Error::TooShort);
    }
    let stretch_sizes: Vec<u64> = stretches
        .iter()
        .map(|range| sizes[range.clone()].iter().sum())
        .collect();

    let mut order: Vec<usize> = (0..stretches.len()).collect();
    let mut total = current;
    while total > target && order.len() > 1 {
        let removed = order.remove(rng.below(order.len()));
        total -= stretch_sizes[removed];
    }
    while total < target {
        let repeated = order[rng.below(order.len())];
        order.insert(rng.below(order.len() + 1), repeated);
        total += stretch_sizes[repeated];
    }

    let start = stretches[0].start;
    let end = stretches[stretches.len() - 1].end;
    let mut resized = Vec::with_capacity(operations.len());
    resized.extend_from_slice(&operations[..start]);
    for stretch in order {
        resized.extend_from_slice(&operations[stretches[stretch].clone()]);
    }
    resized.extend_from_slice(&operations[end..]);
    retime(&mut resized);
    save.chapters[0].operations = resized;
    Ok(total)
}

/// Sets the world times of checkpoints and actions, and the post-game `game_length`, to the
/// sum of the syncs before them plus the offset of the first one (a restored game's start).
pub fn retime(operations: &mut [Operation]) {
    let mut time: u32 = 0;
    let mut offset: Option<u32> = None;
    for operation in operations {
        match operation {
            Operation::Sync { time_increment } => time = time.wrapping_add(*time_increment),
            Operation::Checkpoint { world_time, .. } | Operation::Action { world_time, .. } => {
                let offset = *offset.get_or_insert(world_time.wrapping_sub(time));
                *world_time = offset.wrapping_add(time);
            }
            Operation::PostGame(PostGameOperation { game_length, .. }) => {
                *game_length = offset.unwrap_or(0).wrapping_add(time);
            }
            _ => {}
        }
    }
}
