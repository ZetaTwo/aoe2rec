use std::collections::BTreeSet;

use serde::Serialize;

use crate::world::{GameOptions, PlayerInfo, Save};
use crate::{Operation, Savegame};

/// The summary header, the players and every operation: what a match summary needs, without
/// the rest of the world (unit definitions, objects, map), which make up most of a full dump.
#[derive(Serialize, Debug)]
pub struct SavegameDigest<'a> {
    pub header: SummaryHeader<'a>,
    pub players: &'a [PlayerInfo],
    pub operations: Vec<&'a Operation>,
}

#[derive(Serialize, Debug)]
pub struct SavegameSummary<'a> {
    pub header: SummaryHeader<'a>,
    pub duration: u32,
    pub resignations: Vec<u8>,
    pub teams: Vec<GameTeam<'a>>,
}

#[derive(Serialize, Debug)]
pub struct SummaryHeader<'a> {
    pub game: String,
    pub version_minor: u16,
    pub version_major: u16,
    pub build: u32,
    /// When the game was played, in Unix seconds.
    pub timestamp: u32,
    pub game_options: &'a GameOptions,
    pub replay: Replay,
}

impl<'a> SummaryHeader<'a> {
    pub fn from_save(save: &'a Save) -> Self {
        Self {
            game: save.game().into_owned(),
            version_minor: save.version_minor(),
            version_major: save.version_major(),
            build: save.file_header.game_build_number,
            timestamp: save.file_header.date_time_played,
            game_options: save.game_options(),
            replay: Replay::from_save(save),
        }
    }
}

/// The world's clock and session state at the start of the chapter (the start of
/// `BaseWorld`).
#[derive(Serialize, Debug, Clone)]
pub struct Replay {
    pub old_time: u32,
    pub world_time: u32,
    pub old_world_time: u32,
    pub world_time_delta: u32,
    pub world_time_delta_seconds: f32,
    pub timer: f32,
    pub game_speed: f32,
    pub temp_pause: u8,
    pub next_object_id: i32,
    pub next_reusable_object_id: i32,
    pub random_seed: u32,
    pub current_frame_random_seed: u32,
    /// The player who recorded the game.
    pub local_player_index: i16,
    /// The players, gaia included.
    pub num_players: i16,
}

impl Replay {
    pub fn from_save(save: &Save) -> Self {
        let world = &save.world.base_world;
        Self {
            old_time: world.old_time,
            world_time: world.world_time,
            old_world_time: world.old_world_time,
            world_time_delta: world.world_time_delta,
            world_time_delta_seconds: world.world_time_delta_seconds,
            timer: world.timer,
            game_speed: world.game_speed,
            temp_pause: world.temp_pause,
            next_object_id: world.next_object_id,
            next_reusable_object_id: world.next_reusable_object_id,
            random_seed: world.currand,
            current_frame_random_seed: world.current_frame_random_seed,
            local_player_index: world.local_player_index,
            num_players: world.num_players,
        }
    }
}

#[derive(Serialize, Debug)]
pub struct GameTeam<'a> {
    pub players: Vec<TeamPlayer<'a>>,
}

#[derive(Serialize, Debug)]
pub struct TeamPlayer<'a> {
    pub resigned: bool,
    pub info: &'a PlayerInfo,
}

/// A player's team: `resolved_team` 1 is no team, so each such player is a team of its own.
fn team_id(index: usize, player: &PlayerInfo) -> usize {
    match player.resolved_team {
        1 => 9 + index,
        team => team.into(),
    }
}

impl<'a> GameTeam<'_> {
    pub fn from_savegame(savegame: &'a Savegame) -> Vec<GameTeam<'a>> {
        let resignations = savegame.get_resignations();
        let players = savegame.players();
        let teams_ids: BTreeSet<usize> = players
            .iter()
            .enumerate()
            .map(|(index, player)| team_id(index, player))
            .collect();
        teams_ids
            .iter()
            .map(|&team| GameTeam {
                players: players
                    .iter()
                    .enumerate()
                    .filter(|(index, player)| team_id(*index, player) == team)
                    .map(|(_, player)| TeamPlayer {
                        resigned: u8::try_from(player.world_player_array_index_including_gaia)
                            .is_ok_and(|number| resignations.contains(&number)),
                        info: player,
                    })
                    .collect(),
            })
            .collect()
    }
}
