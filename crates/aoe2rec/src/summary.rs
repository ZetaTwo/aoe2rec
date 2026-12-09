//! A match summary read without the full model: the lobby settings and players from the
//! start of the first chapter header, the start time from the start of the world, and from
//! the operations only what a result needs (time, chat, resignations, action counts, the
//! post-game leaderboard). The rest of each header is skipped without inflating it.
//!
//! With the `python` and `js` features, the summary types are Python and JavaScript classes
//! (the `aoe2rec-py` and `aoe2rec-js` bindings enable them).

// `wasm_bindgen(getter_with_clone)` clones every field in its getters, `Copy` ones too.
#![cfg_attr(feature = "js", allow(clippy::clone_on_copy))]

use std::collections::BTreeMap;
use std::error::Error;
use std::io::{self, Read, Seek};

use binrw::io::NoSeek;
use binrw::{binread, BinRead, Endian};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::commands::Resign;
use crate::world::ai_expert::{AiExpertEngine, AiExpertState};
use crate::world::{buffer_text, header_reader, PlayerInfo, SaveGameFileHeader, SigString};
use crate::{
    ChatOperation, Leaderboard, PostGameOperation, PregameOperation, RecReader,
    TriggerSyncOperation, END_OF_REPLAY_TYPE,
};

#[cfg(feature = "js")]
use wasm_bindgen::prelude::wasm_bindgen;

/// The result and settings of a recorded game.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(get_all, frozen, skip_from_py_object, module = "aoe2rec_py")
)]
#[cfg_attr(feature = "js", wasm_bindgen(getter_with_clone))]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct MatchSummary {
    /// The game string, such as `VER 9.4`.
    pub game: String,
    pub version_major: u16,
    pub version_minor: u16,
    pub build: u32,
    /// When the game was played, in Unix seconds.
    pub played_at: u32,
    /// The game time (ms) the rec starts at: above 0 for a restored game.
    pub start_time: u32,
    /// The game time (ms) the rec ends at.
    pub duration: u32,
    pub restored: bool,
    /// The chapters (a rec gets one more each time the game is saved).
    pub chapters: u32,
    /// Whether the rec has the post-game data, written when the game ends.
    pub completed: bool,
    /// The number of the player who recorded the game.
    pub rec_player: i16,
    pub settings: Settings,
    pub lobby: Lobby,
    pub players: Vec<Player>,
    pub teams: Vec<Team>,
    /// `1v1`, `TG` (two teams), `FFA` or `Other`.
    pub diplomacy: String,
    /// The team sizes, such as `2v2`, or `FFA`.
    pub team_sizes: String,
    pub chat: Vec<Chat>,
    /// The leaderboard of the post-game Elo and rank, if any.
    pub leaderboard_id: Option<u32>,
}

/// The game settings chosen in the lobby. The ids are the game's own.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(get_all, frozen, skip_from_py_object, module = "aoe2rec_py")
)]
#[cfg_attr(feature = "js", wasm_bindgen(getter_with_clone))]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Settings {
    pub game_type: i32,
    pub difficulty: u32,
    pub map_size: u32,
    pub selected_map: i32,
    pub resolved_map: i32,
    pub reveal_map: i32,
    pub victory_type: i32,
    pub victory_amount: u32,
    pub starting_resources: i32,
    pub starting_age: i32,
    pub ending_age: i32,
    pub speed: f32,
    pub treaty_length: u32,
    pub population_limit: u32,
    pub starting_units: u8,
    pub cheats: bool,
    pub lock_teams: bool,
    pub lock_speed: bool,
    pub team_positions: bool,
    pub random_positions: bool,
    pub all_techs: bool,
    pub team_bonuses_disabled: bool,
    pub shared_exploration: bool,
    pub turbo: bool,
    pub handicap: bool,
    pub fog_of_war: bool,
    pub hidden_civs: bool,
    pub random_map_seed: u32,
    /// The custom random map, such as
    /// `SUBSCRIBEDMODS:RANDOM_MAPS:W4 - Stone Rush.rms:330589_Warlords IV, Map Pack:false`.
    pub random_map_file: String,
    pub scenario_file: String,
    pub modded_dataset: String,
    pub modded_dataset_workshop_id: u64,
    pub official_dataset: bool,
}

/// The lobby the game was played from.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(get_all, frozen, skip_from_py_object, module = "aoe2rec_py")
)]
#[cfg_attr(feature = "js", wasm_bindgen(getter_with_clone))]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Lobby {
    pub name: String,
    /// The match id, a GUID.
    pub game_id: String,
    pub game_session_id: String,
    pub ranked: bool,
    pub automatch: bool,
    pub multiplayer: bool,
    /// 2 for a private lobby.
    pub visibility: u32,
    pub spectators_allowed: bool,
    pub spectator_delay: u32,
}

/// A player of the game.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(get_all, frozen, skip_from_py_object, module = "aoe2rec_py")
)]
#[cfg_attr(feature = "js", wasm_bindgen(getter_with_clone))]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Player {
    /// The player number (1 to 8), as in the operations and chat.
    pub number: u32,
    pub name: String,
    /// The name as shown to others, when the game changed it.
    pub sanitized_name: Option<String>,
    pub civ: i32,
    pub color: u32,
    /// 1 for no team.
    pub team: u8,
    pub selected_team: u8,
    pub human: bool,
    /// The AI script, for a computer player.
    pub ai_name: Option<String>,
    /// The player's profile id; none for an empty slot (stored as -1).
    pub profile_id: Option<u64>,
    pub prefers_random: bool,
    pub handicap: i32,
    pub platform: Option<u32>,
    /// The game time (ms) the player resigned at.
    pub resign_time: Option<u32>,
    pub elo: Option<i32>,
    pub rank: Option<i32>,
    /// The player's actions (command packets).
    pub actions: u32,
    /// Actions per minute of game time.
    pub eapm: u32,
}

/// A team: its players' numbers.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(get_all, frozen, skip_from_py_object, module = "aoe2rec_py")
)]
#[cfg_attr(feature = "js", wasm_bindgen(getter_with_clone))]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Team {
    pub players: Vec<u32>,
    /// Some player of the team did not resign.
    pub winner: bool,
}

/// A chat message.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(get_all, frozen, skip_from_py_object, module = "aoe2rec_py")
)]
#[cfg_attr(feature = "js", wasm_bindgen(getter_with_clone))]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Chat {
    /// The game time (ms).
    pub time: u32,
    /// The sender's player number.
    pub player: i32,
    pub channel: i32,
    pub message: String,
}

/// The chat operation's JSON text.
#[derive(Deserialize)]
struct ChatJson {
    #[serde(default)]
    player: i32,
    #[serde(default)]
    channel: i32,
    #[serde(default)]
    message: String,
}

/// The start of the world, up to the recording player. The AI scripts, when the game has
/// AI players, come first. The fields after them restate the start of `BaseWorld` (a full
/// `BaseWorld` read would go on into the map); keep the two in step.
#[binread]
#[br(little, import(ver: u32))]
struct WorldStart {
    #[br(temp)]
    load_ai_rules: u32,
    #[br(temp, if(load_ai_rules != 0), args(ver))]
    _ai_scripts: Option<AiExpertEngine>,
    #[br(temp, if(load_ai_rules != 0), args(ver))]
    _ai_state: Option<AiExpertState>,
    #[br(temp)]
    _old_time: u32,
    world_time: u32,
    #[br(temp)]
    _old_world_time: u32,
    #[br(temp)]
    _world_time_delta: u32,
    #[br(temp)]
    _world_time_delta_seconds: f32,
    #[br(temp)]
    _timer: f32,
    #[br(temp)]
    _game_speed: f32,
    #[br(temp)]
    _temp_pause: u8,
    #[br(temp)]
    _next_object_id: i32,
    #[br(temp)]
    _next_reusable_object_id: i32,
    #[br(temp)]
    _currand: u32,
    #[br(temp)]
    _current_frame_random_seed: u32,
    local_player_index: i16,
}

/// The start of the first chapter header.
#[binread]
#[br(little)]
struct HeaderStart {
    file_header: SaveGameFileHeader,
    #[br(args(file_header.new_save_game_version))]
    world: WorldStart,
}

/// What the operations add to the header's data.
#[derive(Default)]
struct Events {
    time: u32,
    actions: BTreeMap<u8, u32>,
    resignations: BTreeMap<u8, u32>,
    chat: Vec<Chat>,
    leaderboard: Option<Leaderboard>,
    post_game: bool,
    chapters: u32,
}

fn read_u32(reader: &mut RecReader) -> binrw::BinResult<u32> {
    u32::read_le(reader)
}

/// Skips `len` bytes. Not `io::copy` into a sink: that clears an 8 KiB buffer on every call,
/// which cost 70% of the summary when called for each 12-byte sync operation.
fn skip(reader: &mut RecReader, mut len: u64) -> io::Result<()> {
    let mut scratch = [0u8; 512];
    while len > 0 {
        let n = len.min(scratch.len() as u64) as usize;
        reader.read_exact(&mut scratch[..n])?;
        len -= n as u64;
    }
    Ok(())
}

impl MatchSummary {
    /// Reads the summary of a rec, reading all of `reader` first.
    pub fn from_reader<R: Read>(mut reader: R) -> Result<MatchSummary, Box<dyn Error>> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data)?;
        Self::from_slice(&data)
    }

    /// Reads the summary of a rec. Like [`crate::Savegame::from_slice`], it never seeks.
    pub fn from_slice(data: &[u8]) -> Result<MatchSummary, Box<dyn Error>> {
        let mut reader: RecReader = NoSeek::new(data);
        let mut header: Option<HeaderStart> = None;
        let mut events = Events::default();
        loop {
            let header_end = u64::from(read_u32(&mut reader)?);
            let next_chapter = read_u32(&mut reader)?;
            let start = reader.stream_position()?;
            let compressed_len = header_end
                .checked_sub(start)
                .ok_or("chapter header ends before it starts")?;
            if header.is_none() {
                let compressed = data
                    .get(start as usize..header_end as usize)
                    .ok_or(io::Error::from(io::ErrorKind::UnexpectedEof))?;
                header = Some(
                    HeaderStart::read(&mut header_reader(compressed))
                        .map_err(crate::without_rewinds)?,
                );
            }
            skip(&mut reader, compressed_len)?;
            events.chapters += 1;
            let ver = header
                .as_ref()
                .map_or(0, |h| h.file_header.new_save_game_version);
            let first_chapter = events.chapters == 1;
            if read_operations(
                &mut reader,
                next_chapter,
                (ver >> 16) as u16,
                first_chapter,
                &mut events,
            )? {
                break;
            }
        }
        let header = header.ok_or("no chapter")?;
        Ok(Self::new(&header, events))
    }

    fn new(header: &HeaderStart, events: Events) -> Self {
        let file_header = &header.file_header;
        let options = &file_header.game_options_read.game_options;
        let ver = file_header.new_save_game_version;
        let start_time = header.world.world_time;
        let duration = start_time + events.time;
        let ratings: BTreeMap<u32, (i32, i32)> = events
            .leaderboard
            .iter()
            .flat_map(|board| &board.players)
            .filter_map(|p| Some((u32::try_from(p.player_number + 1).ok()?, (p.elo, p.rank))))
            .collect();
        let count = (options.num_players_excluding_gaia as usize).min(options.player_info.len());
        let players: Vec<Player> = options.player_info[..count]
            .iter()
            .map(|info| {
                let number = info.world_player_array_index_including_gaia;
                let byte = u8::try_from(number).ok();
                player(
                    info,
                    byte.and_then(|b| events.resignations.get(&b)).copied(),
                    ratings.get(&number).copied(),
                    byte.and_then(|b| events.actions.get(&b))
                        .copied()
                        .unwrap_or(0),
                    duration,
                )
            })
            .collect();
        let teams = teams(&players);
        let (diplomacy, team_sizes) = diplomacy(&teams, players.len());
        let text = |s: &SigString| s.text().into_owned();
        Self {
            game: buffer_text(&file_header.game_version).into_owned(),
            version_major: (ver >> 16) as u16,
            version_minor: ((ver & 0xffff) as f32 / 6553.6).round() as u16,
            build: file_header.game_build_number,
            played_at: file_header.date_time_played,
            start_time,
            duration,
            restored: start_time > 0,
            chapters: events.chapters,
            completed: events.post_game,
            rec_player: header.world.local_player_index,
            settings: Settings {
                game_type: options.game_mode,
                difficulty: options.difficulty,
                map_size: options.map_size,
                selected_map: options.user_chosen_map_kind,
                resolved_map: options.resolved_map_kind,
                reveal_map: options.visibility_kind,
                victory_type: options.victory_get_kind,
                victory_amount: options.victory_get_amount,
                starting_resources: options.resource_level,
                starting_age: options.starting_age,
                ending_age: options.ending_age,
                speed: options.game_speed,
                treaty_length: options.treaty_length,
                population_limit: options.population_limit,
                starting_units: options.number_of_starting_units,
                cheats: options.cheats_enabled != 0,
                lock_teams: options.teams_locked != 0,
                lock_speed: options.speed_locked != 0,
                team_positions: options.team_positions != 0,
                random_positions: options.randomize_positions != 0,
                all_techs: options.full_tech_tree_enabled != 0,
                team_bonuses_disabled: options.team_bonuses_disabled != 0,
                shared_exploration: options.shared_exploration != 0,
                turbo: options.turbo_enabled != 0,
                handicap: options.handicap != 0,
                fog_of_war: options.fog_of_war_enabled != 0,
                hidden_civs: options.hide_civ_names != 0,
                random_map_seed: options.random_map_seed,
                random_map_file: text(&options.custom_random_map_file.path_spec),
                scenario_file: text(&options.custom_scenario_or_campaign_file.path_spec),
                modded_dataset: text(&options.modded_dataset_title),
                modded_dataset_workshop_id: options.modded_dataset_workshop_id,
                official_dataset: options.dataset_is_official != 0,
            },
            lobby: Lobby {
                name: text(&options.game_title),
                game_id: guid(&options.game_id),
                game_session_id: guid(&options.game_session_id),
                ranked: options.is_ranked != 0,
                automatch: options.is_automatch != 0,
                multiplayer: options.is_multi_player != 0,
                visibility: options.lobby_visibility,
                spectators_allowed: options.allow_spectators != 0,
                spectator_delay: options.spectator_delay,
            },
            players,
            teams,
            diplomacy,
            team_sizes,
            chat: events.chat,
            leaderboard_id: events.leaderboard.map(|board| board.id),
        }
    }
}

/// Reads one chapter's operations; true when the rec ends (the end marker, or the end of
/// the data for recs without it), false when another chapter follows.
fn read_operations(
    reader: &mut RecReader,
    next_chapter: u32,
    major: u16,
    first_chapter: bool,
    events: &mut Events,
) -> Result<bool, Box<dyn Error>> {
    let mut first = first_chapter;
    loop {
        if next_chapter != 0 && reader.stream_position()? >= u64::from(next_chapter) {
            return Ok(false);
        }
        let kind = match read_u32(reader) {
            Ok(kind) => kind,
            Err(err) if err.is_eof() => return Ok(true),
            Err(err) => return Err(err.into()),
        };
        let first = std::mem::replace(&mut first, false);
        match kind {
            0 => skip(reader, 356)?,
            1 => {
                let length = read_u32(reader)?;
                let mut packet = vec![0; length as usize];
                reader.read_exact(&mut packet)?;
                let world_time = read_u32(reader)?;
                if let [command, player, ..] = packet[..] {
                    *events.actions.entry(player).or_default() += 1;
                    if command == 0x0b && packet.len() == Resign::FIXED {
                        events.resignations.entry(player).or_insert(world_time);
                    }
                }
            }
            2 => events.time += read_u32(reader)?,
            3 => skip(reader, 12)?,
            END_OF_REPLAY_TYPE => {
                skip(reader, 4)?;
                return Ok(true);
            }
            // Read on their own: `Operation` would bring in the actions' commands.
            4 => {
                let ChatOperation { text, .. } =
                    ChatOperation::read_options(reader, Endian::Little, (major,))?;
                if let Ok(chat) = serde_json::from_str::<ChatJson>(&text.text()) {
                    events.chat.push(Chat {
                        time: events.time,
                        player: chat.player,
                        channel: chat.channel,
                        message: chat.message,
                    });
                }
            }
            5 if first => {
                PregameOperation::read_le(reader)?;
            }
            5 => {
                TriggerSyncOperation::read_le(reader)?;
            }
            6 => {
                let PostGameOperation { leaderboards, .. } = PostGameOperation::read_le(reader)?;
                events.post_game = true;
                events.leaderboard = leaderboards.into_iter().next();
            }
            kind => return Err(format!("unknown operation type {kind:#x}").into()),
        }
    }
}

fn player(
    info: &PlayerInfo,
    resign_time: Option<u32>,
    rating: Option<(i32, i32)>,
    actions: u32,
    duration: u32,
) -> Player {
    let name = info.human_unsanitized_player_name.text().into_owned();
    let sanitized_name = info
        .human_sanitized_player_name
        .as_ref()
        .map(|s| s.text().into_owned())
        .filter(|s| !s.is_empty() && *s != name);
    let human = info.humanity == 2;
    let ai_name = info.ai_player_name.text().into_owned();
    Player {
        number: info.world_player_array_index_including_gaia,
        name,
        sanitized_name,
        civ: info.civilization_choice.specific_civilization_id,
        color: info.scenario_player_index,
        team: info.resolved_team,
        selected_team: info.user_chosen_team,
        human,
        ai_name: (!human && !ai_name.is_empty()).then_some(ai_name),
        profile_id: u64::try_from(info.rl_profile_id).ok(),
        prefers_random: info.prefers_random_civs != 0,
        handicap: info.handicap,
        platform: info.player_platform,
        resign_time,
        elo: rating.map(|(elo, _)| elo),
        rank: rating.map(|(_, rank)| rank),
        actions,
        eapm: if duration == 0 {
            0
        } else {
            (f64::from(actions) * 60_000.0 / f64::from(duration)).round() as u32
        },
    }
}

/// Teams by `team`, in team order: 1 is no team, so each such player is a team of its own.
fn teams(players: &[Player]) -> Vec<Team> {
    let mut by_team: BTreeMap<u32, Vec<&Player>> = BTreeMap::new();
    for player in players {
        let key = match player.team {
            1 => 100 + player.number,
            team => team.into(),
        };
        by_team.entry(key).or_default().push(player);
    }
    by_team
        .into_values()
        .map(|members| Team {
            players: members.iter().map(|p| p.number).collect(),
            winner: members.iter().any(|p| p.resign_time.is_none()),
        })
        .collect()
}

fn diplomacy(teams: &[Team], players: usize) -> (String, String) {
    let kind = if teams.len() == 2 && players > 2 {
        "TG"
    } else if players == 2 {
        "1v1"
    } else if teams.len() == players || (teams.len() == 1 && players > 2) {
        "FFA"
    } else {
        "Other"
    };
    let sizes = match kind {
        "FFA" => kind.to_string(),
        _ => teams
            .iter()
            .map(|team| team.players.len().to_string())
            .collect::<Vec<_>>()
            .join("v"),
    };
    (kind.to_string(), sizes)
}

/// A GUID as `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`. The game stores it Windows-style (the
/// first three fields little-endian): read that way, the ids are version 4 UUIDs.
fn guid(bytes: &[u8; 16]) -> String {
    Uuid::from_bytes_le(*bytes).hyphenated().to_string()
}
