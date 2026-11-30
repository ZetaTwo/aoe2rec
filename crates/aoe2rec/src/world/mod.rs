//! The chapter header as the game saves it: the save-game file header, then the world (map,
//! players and their objects), to the header's last byte. Save 66.0 and later; see
//! `generated.rs` for where the layout comes from.

pub mod generated;
mod shapes;

pub use generated::{SaveGameFileHeader, World};
pub use shapes::{LenString16, LenString32, LenVec32, Positioned, SigString};

use binrw::binrw;

/// A whole chapter header.
#[binrw]
#[derive(Debug, Clone, PartialEq)]
#[brw(little)]
pub struct Save {
    pub file_header: SaveGameFileHeader,
    #[br(args(file_header.new_save_game_version))]
    pub world: World,
}
