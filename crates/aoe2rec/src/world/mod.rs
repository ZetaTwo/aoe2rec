//! The chapter header as the game saves it: the save-game file header, then the world (map,
//! players and their objects), to the header's last byte. Each chapter of a rec has one,
//! compressed with raw deflate.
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
pub use header::{GameOptions, PlayerInfo, SaveGameFileHeader};
pub use shapes::{
    buffer_text, LenString16, LenString32, LenVec32, NulString32, NulString8, NulStringI32,
    Positioned, SigString,
};

use binrw::io::NoSeek;
use binrw::{binrw, BinRead, BinResult, BinWrite};
use serde::Serialize;
use std::borrow::Cow;

// Save versions as the 16.16 `ver` the gates compare.
const SAVE_63: u32 = 63 << 16;
const SAVE_64: u32 = 64 << 16;
const SAVE_66: u32 = 66 << 16;
/// 66.6: the fraction is stored as 39321 / 65536.
const SAVE_66_6: u32 = (66 << 16) | 39321;
const SAVE_67: u32 = 67 << 16;
const SAVE_68: u32 = 68 << 16;
/// 68.9: the fraction is stored as 58982 / 65536.
const SAVE_68_9: u32 = (68 << 16) | 58982;

// Game builds, for differences within a save version (the `build` some structs import).
const BUILD_188329: u32 = 188329;

/// A whole chapter header.
///
/// aoe2rec: not in genie, which reads the file header and the world separately; the
/// world takes the version and build from the file header.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
pub struct Save {
    pub file_header: SaveGameFileHeader,
    #[br(args(file_header.new_save_game_version, file_header.game_build_number))]
    #[bw(args(file_header.new_save_game_version, file_header.game_build_number))]
    pub world: World,
}

impl Save {
    /// The game string, such as `VER 9.4`.
    pub fn game(&self) -> Cow<'_, str> {
        let bytes = &self.file_header.game_version;
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        String::from_utf8_lossy(&bytes[..end])
    }

    /// The save version's major part (the 16.16 `new_save_game_version`'s upper half).
    pub fn version_major(&self) -> u16 {
        (self.file_header.new_save_game_version >> 16) as u16
    }

    /// The save version's minor part. Stored as a fraction of 65536 that the game rounds
    /// inconsistently (3 is 19661, 6 is 39321), so it is rounded back here.
    pub fn version_minor(&self) -> u16 {
        let fraction = self.file_header.new_save_game_version & 0xffff;
        (fraction as f32 / 6553.6).round() as u16
    }

    /// The save version as `major.minor`, such as `64.3`.
    pub fn save_version(&self) -> String {
        format!("{}.{}", self.version_major(), self.version_minor())
    }

    /// The lobby settings.
    pub fn game_options(&self) -> &GameOptions {
        &self.file_header.game_options_read.game_options
    }

    /// The lobby's players: the first `num_players_excluding_gaia` of its slots.
    pub fn players(&self) -> &[PlayerInfo] {
        let options = self.game_options();
        let count = (options.num_players_excluding_gaia as usize).min(options.player_info.len());
        &options.player_info[..count]
    }
}

/// The reader every chapter header is parsed from. Each reader type compiles another copy
/// of the header's parsers, so the full parse and the summary both use this one.
pub(crate) type HeaderReader<'a> =
    NoSeek<std::io::BufReader<flate2::read::DeflateDecoder<&'a [u8]>>>;

/// Inflates a raw-deflate compressed chapter header as it is read.
pub(crate) fn header_reader(compressed: &[u8]) -> HeaderReader<'_> {
    NoSeek::new(std::io::BufReader::new(flate2::read::DeflateDecoder::new(
        compressed,
    )))
}

/// Parses a raw-deflate compressed chapter header. It is inflated whole first: parsing
/// field by field from a slice is much cheaper than through the decoder's buffered reader.
pub fn decompress(compressed: Vec<u8>) -> BinResult<Save> {
    let mut plain = Vec::with_capacity(compressed.len().saturating_mul(5));
    std::io::Read::read_to_end(
        &mut flate2::read::DeflateDecoder::new(&compressed[..]),
        &mut plain,
    )?;
    drop(compressed);
    Save::read(&mut crate::RecReader::new(&plain[..])).map_err(crate::without_rewinds)
}

/// Serializes and raw-deflate compresses a chapter header.
pub fn compress(save: &Save) -> BinResult<Vec<u8>> {
    let mut encoder =
        flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    save.write(&mut NoSeek::new(&mut encoder))?;
    Ok(encoder.finish()?)
}
