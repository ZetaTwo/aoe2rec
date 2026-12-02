//! Edits of a parsed rec that keep it consistent with itself: the map, the players'
//! civilizations, when and in which lobby it was played, its chat, and its length.
//!
//! The edits change what parsers and previews read (the game options, the world players'
//! civilizations, the operations). The world itself (terrain, units, tech trees) stays the
//! base game's, so an edited rec is not meant to be watched in the game.

mod civs;
mod operations;

pub use civs::{civ_name, known_civs};
pub use operations::{operations_size, resize_operations, retime};

use aoe2rec::world::player::{Player, WorldPlayerBase};
use aoe2rec::world::{GameOptions, SaveGameFileHeader};
use aoe2rec::{Operation, Savegame};
use std::fmt;

/// An edit that cannot be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No player has this number (the world index, gaia being 0).
    NoSuchPlayer(u32),
    /// The rec saves civilizations by name and this one's is not known.
    UnknownCiv(i32),
    /// The rec's civilization ids are bytes and this one is not.
    CivOutOfRange(i32),
    /// Resizing needs a rec of one chapter.
    MultipleChapters(usize),
    /// The operations have fewer than two checkpoint intervals before the game ends.
    TooShort,
    /// The target is too far from the current size.
    TargetOutOfRange { current: u64, target: u64 },
    /// An operation could not be written.
    Write(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchPlayer(number) => write!(f, "no player {number}"),
            Self::UnknownCiv(civ) => write!(f, "civilization {civ} has no known name"),
            Self::CivOutOfRange(civ) => write!(f, "civilization {civ} does not fit a byte"),
            Self::MultipleChapters(n) => write!(f, "the rec has {n} chapters, not one"),
            Self::TooShort => write!(f, "the game is too short to resize"),
            Self::TargetOutOfRange { current, target } => {
                write!(f, "cannot resize operations of {current} bytes to {target}")
            }
            Self::Write(err) => write!(f, "cannot write an operation: {err}"),
        }
    }
}

impl std::error::Error for Error {}

/// The map id of a custom (random map script) map.
pub const CUSTOM_MAP: i32 = 59;

/// The map file of a built-in map.
pub const NO_MAP_FILE: &str = "NONE:NONE:::false";

/// A map to set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Map {
    /// A built-in map by id (e.g. 9, Arabia).
    Builtin(i32),
    /// A custom map by its file as the game names it, e.g.
    /// `SUBSCRIBEDMODS:RANDOM_MAPS:<name>.rms:<mod id>_<mod name>:false`.
    Custom(String),
}

/// A small deterministic random number generator (SplitMix64), seeded by the caller.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number below `n` (which must not be 0).
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

fn file_headers(save: &mut Savegame) -> impl Iterator<Item = &mut SaveGameFileHeader> {
    save.chapters
        .iter_mut()
        .map(|chapter| &mut chapter.header.file_header)
}

fn options(save: &mut Savegame) -> impl Iterator<Item = &mut GameOptions> {
    file_headers(save).map(|header| &mut header.game_options_read.game_options)
}

/// Sets the map (chosen and resolved) in every chapter.
///
/// A custom map's file CRC stays the base's: nothing that previews a rec checks it.
pub fn set_map(save: &mut Savegame, map: &Map) {
    let (id, file) = match map {
        Map::Builtin(id) => (*id, NO_MAP_FILE),
        Map::Custom(file) => (CUSTOM_MAP, file.as_str()),
    };
    for options in options(save) {
        options.user_chosen_map_kind = id;
        options.resolved_map_kind = id;
        options.custom_random_map_file.path_spec.bytes = file.as_bytes().to_vec();
    }
}

/// Sets the random map seed in every chapter.
pub fn set_random_map_seed(save: &mut Savegame, seed: u32) {
    for options in options(save) {
        options.random_map_seed = seed;
    }
}

/// Sets when the game was played (Unix seconds) in every chapter.
pub fn set_played_at(save: &mut Savegame, time: u32) {
    for header in file_headers(save) {
        header.date_time_played = time;
    }
}

/// Sets the lobby's game and session ids in every chapter.
pub fn set_lobby_ids(save: &mut Savegame, game_id: [u8; 16], game_session_id: [u8; 16]) {
    for options in options(save) {
        options.game_id = game_id;
        options.game_session_id = game_session_id;
    }
}

fn world_player_base(player: &mut Player) -> Option<&mut WorldPlayerBase> {
    if let Some(p) = player.human_or_coop_player.as_deref_mut() {
        return Some(&mut p.world_player_human_or_coop.base);
    }
    if let Some(p) = player.computer_player.as_deref_mut() {
        return Some(&mut p.world_player_computer.base);
    }
    if let Some(p) = player.scenario_editor_phantom_player.as_deref_mut() {
        return Some(&mut p.world_player_scenario_editor_phantom.base);
    }
    player
        .gaia_player
        .as_deref_mut()
        .map(|p| &mut p.world_player_gaia.world_player.base)
}

/// Sets a player's civilization (by the game's id) in every chapter: in the game options and
/// in the world player (by id before 67, by name from 67).
pub fn set_civ(save: &mut Savegame, player: u32, civ: i32) -> Result<(), Error> {
    for chapter in &mut save.chapters {
        let options = &mut chapter.header.file_header.game_options_read.game_options;
        let info = options
            .player_info
            .iter_mut()
            .find(|info| info.world_player_array_index_including_gaia == player)
            .ok_or(Error::NoSuchPlayer(player))?;
        info.civilization_choice.specific_civilization_id = civ;
        let players = &mut chapter.header.world.base_world.players;
        let base = players
            .get_mut(player as usize)
            .and_then(|p| world_player_base(&mut p.val))
            .ok_or(Error::NoSuchPlayer(player))?;
        if let Some(name) = base.civ_name.as_mut() {
            name.bytes = civ_name(civ)
                .ok_or(Error::UnknownCiv(civ))?
                .as_bytes()
                .to_vec();
        }
        if let Some(id) = base.civ_id.as_mut() {
            *id = u8::try_from(civ).map_err(|_| Error::CivOutOfRange(civ))?;
        }
    }
    Ok(())
}

/// Removes the chat messages; returns how many there were.
pub fn remove_chat(save: &mut Savegame) -> usize {
    let mut removed = 0;
    for chapter in &mut save.chapters {
        let before = chapter.operations.len();
        chapter
            .operations
            .retain(|op| !matches!(op, Operation::Chat { .. }));
        removed += before - chapter.operations.len();
    }
    removed
}
