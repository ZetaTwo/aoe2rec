//! The chapter header as the game saves it: the save-game file header, then the world (map,
//! players and their objects), to the header's last byte.
//!
//! The layout started as a one-time port of genie-save's `src/generated/world.rs`
//! (https://github.com/librematch/genie, commit c3672cd, GPL-3.0), which genie generates from
//! build 158041's load routines. It is maintained by hand here since; see AGENT.md. Docs such
//! as "read by `FUN_…`" and "game: `&name`" are the build's routines and names.

// The expressions are genie's as generated (gates such as `!(n < 1)`, casts in the
// `args_iter` closures), so the layout dumps (`dump-layout`) compare line by line;
// binrw passes `()` arguments to `parse_with` helpers.
#![allow(
    clippy::identity_op,
    clippy::neg_cmp_op_on_partial_ord,
    clippy::unit_arg,
    clippy::unnecessary_cast
)]

pub mod actions;
pub mod ai;
pub mod ai_expert;
pub mod ai_information;
pub mod ai_tactical;
pub mod base;
pub mod definitions;
pub mod groups;
pub mod header;
pub mod history;
pub mod map;
pub mod objects;
pub mod own_definitions;
pub mod player;
pub mod scenario;
mod shapes;
pub mod sprites;
pub mod tech;
pub mod triggers;
pub mod unit_ai;
pub mod xs;

pub use base::World;
pub use header::SaveGameFileHeader;
pub use shapes::{LenString16, LenString32, LenVec32, Positioned, SigString};

use binrw::binrw;

// Save versions as the 16.16 `ver` the gates compare.
const SAVE_64: u32 = 64 << 16;
const SAVE_66: u32 = 66 << 16;
/// 66.6: the fraction is stored as 39321 / 65536.
const SAVE_66_6: u32 = (66 << 16) | 39321;
const SAVE_67: u32 = 67 << 16;
const SAVE_68: u32 = 68 << 16;
/// 68.9: the fraction is stored as 58982 / 65536.
const SAVE_68_9: u32 = (68 << 16) | 58982;

/// A whole chapter header.
#[binrw]
#[derive(Debug, Clone, PartialEq)]
#[brw(little)]
pub struct Save {
    pub file_header: SaveGameFileHeader,
    #[br(args(file_header.new_save_game_version))]
    pub world: World,
}
