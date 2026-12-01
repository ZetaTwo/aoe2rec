// `#[wasm_bindgen(getter_with_clone)]` generates `.clone()` for every field, Copy ones too.
#![allow(clippy::clone_on_copy)]

mod utils;

use aoe2rec::Savegame;

use js_sys::Uint8Array;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[wasm_bindgen]
pub fn parse_rec(buffer: js_sys::ArrayBuffer) -> JsValue {
    utils::set_panic_hook();

    let input_rec = Uint8Array::new(&buffer).to_vec();
    let rec = Savegame::from_slice(&input_rec).unwrap();
    serde_wasm_bindgen::to_value(&rec).unwrap()
}

#[wasm_bindgen]
pub fn parse_rec_summary(buffer: js_sys::ArrayBuffer) -> SavegameSummary {
    utils::set_panic_hook();

    let input_rec = Uint8Array::new(&buffer).to_vec();
    let rec = Savegame::from_slice(&input_rec).unwrap();
    SavegameSummary::from(rec.get_summary())
}

#[wasm_bindgen(getter_with_clone)]
pub struct SavegameSummary {
    pub header: SavegameHeader,
    pub teams: Vec<Team>,
    pub duration: u32,
}

impl From<aoe2rec::summary::SavegameSummary<'_>> for SavegameSummary {
    fn from(summary: aoe2rec::summary::SavegameSummary) -> SavegameSummary {
        SavegameSummary {
            header: SavegameHeader {
                game_string: summary.header.game.clone(),
                version_major: summary.header.version_major,
                version_minor: summary.header.version_minor,
                build: summary.header.build,
                timestamp: summary.header.timestamp,
                game_settings: GameSettings::from(&summary),
                replay: Replay::from(&summary),
            },
            teams: summary.teams.iter().map(|team| team.into()).collect(),
            duration: summary.duration,
        }
    }
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone)]
pub struct SavegameHeader {
    pub game_string: String,
    pub version_major: u16,
    pub version_minor: u16,
    pub build: u32,
    pub timestamp: u32,
    pub game_settings: GameSettings,
    pub replay: Replay,
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone)]
pub struct GameSettings {
    pub difficulty: u32,
    pub map_size: u32,
    pub selected_map_id: i32,
    pub resolved_map_id: i32,
    pub reveal_map: i32,
    pub victory_type_id: i32,
    pub starting_resources_id: i32,
    pub starting_age_id: i32,
    pub ending_age_id: i32,
    pub game_type: i32,
    pub speed: f32,
    pub treaty_length: u32,
    pub population_limit: u32,
    pub n_players: u32,
    pub victory_amount: u32,
    pub trade_enabled: bool,
    pub team_bonus_disabled: bool,
    pub random_positions: bool,
    pub all_techs: bool,
    pub num_starting_units: u8,
    pub lock_teams: bool,
    pub lock_speed: bool,
    pub multiplayer: bool,
    pub cheats: bool,
    pub record_game: bool,
    pub shared_exploration: bool,
    pub team_positions: bool,
    pub sub_game_mode: i32,
    pub battle_royale_time: i32,
    pub handicap: bool,
    pub fog_of_war: bool,
    pub ranked: bool,
    pub allow_specs: bool,
    pub lobby_visibility: u32,
    pub hidden_civs: bool,
    pub matchmaking: bool,
    pub spec_delay: u32,
    pub scenario_civ: bool,
    /// The custom scenario, random map and random map scenario files.
    pub rms_strings: Vec<String>,
    pub lobby_name: String,
    pub modded_dataset: String,
}

impl From<&aoe2rec::summary::SavegameSummary<'_>> for GameSettings {
    fn from(summary: &aoe2rec::summary::SavegameSummary) -> GameSettings {
        let gs = summary.header.game_options;
        GameSettings {
            difficulty: gs.difficulty,
            map_size: gs.map_size,
            selected_map_id: gs.user_chosen_map_kind,
            resolved_map_id: gs.resolved_map_kind,
            reveal_map: gs.visibility_kind,
            victory_type_id: gs.victory_get_kind,
            starting_resources_id: gs.resource_level,
            starting_age_id: gs.starting_age,
            ending_age_id: gs.ending_age,
            game_type: gs.game_mode,
            speed: gs.game_speed,
            treaty_length: gs.treaty_length,
            population_limit: gs.population_limit,
            n_players: gs.num_players_excluding_gaia,
            victory_amount: gs.victory_get_amount,
            trade_enabled: gs.trading_enabled != 0,
            team_bonus_disabled: gs.team_bonuses_disabled != 0,
            random_positions: gs.randomize_positions != 0,
            all_techs: gs.full_tech_tree_enabled != 0,
            num_starting_units: gs.number_of_starting_units,
            lock_teams: gs.teams_locked != 0,
            lock_speed: gs.speed_locked != 0,
            multiplayer: gs.is_multi_player != 0,
            cheats: gs.cheats_enabled != 0,
            record_game: gs.record_game_enabled != 0,
            shared_exploration: gs.shared_exploration != 0,
            team_positions: gs.team_positions != 0,
            sub_game_mode: gs.sub_game_mode_flag,
            battle_royale_time: gs.battle_royale_time,
            handicap: gs.handicap != 0,
            fog_of_war: gs.fog_of_war_enabled != 0,
            ranked: gs.is_ranked != 0,
            allow_specs: gs.allow_spectators != 0,
            lobby_visibility: gs.lobby_visibility,
            hidden_civs: gs.hide_civ_names != 0,
            matchmaking: gs.is_automatch != 0,
            spec_delay: gs.spectator_delay,
            scenario_civ: gs.is_using_scenario_civ != 0,
            rms_strings: [
                &gs.custom_scenario_or_campaign_file,
                &gs.custom_random_map_file,
                &gs.custom_random_map_scenario_file,
            ]
            .iter()
            .map(|file| file.path_spec.text().into_owned())
            .collect(),
            lobby_name: gs.game_title.text().into_owned(),
            modded_dataset: gs.modded_dataset_title.text().into_owned(),
        }
    }
}

/// The world's clock and session state at the start of the rec.
#[wasm_bindgen(getter_with_clone)]
#[derive(Clone)]
pub struct Replay {
    pub old_time: u32,
    pub world_time: u32,
    pub old_world_time: u32,
    pub world_time_delta: u32,
    pub world_time_delta_seconds: f32,
    pub timer: f32,
    pub game_speed: f32,
    pub temp_pause: bool,
    pub random_seed: u32,
    pub current_frame_random_seed: u32,
    /// The player who recorded the game.
    pub rec_player: i16,
    /// The players, gaia included.
    pub num_players: i16,
}

impl From<&aoe2rec::summary::SavegameSummary<'_>> for Replay {
    fn from(summary: &aoe2rec::summary::SavegameSummary) -> Replay {
        let r = &summary.header.replay;
        Replay {
            old_time: r.old_time,
            world_time: r.world_time,
            old_world_time: r.old_world_time,
            world_time_delta: r.world_time_delta,
            world_time_delta_seconds: r.world_time_delta_seconds,
            timer: r.timer,
            game_speed: r.game_speed,
            temp_pause: r.temp_pause != 0,
            random_seed: r.random_seed,
            current_frame_random_seed: r.current_frame_random_seed,
            rec_player: r.local_player_index,
            num_players: r.num_players,
        }
    }
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone)]
pub struct Team {
    pub winner: bool,
    pub players: Vec<Player>,
}

impl From<&aoe2rec::summary::GameTeam<'_>> for Team {
    fn from(team: &aoe2rec::summary::GameTeam<'_>) -> Self {
        Self {
            winner: team.players.iter().any(|player| !player.resigned),
            players: team.players.iter().map(|player| player.into()).collect(),
        }
    }
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone)]
pub struct Player {
    pub name: String,
    /// genie: `scenario_player_index`; the player's color in the corpus.
    pub color_id: u32,
    pub selected_color: u8,
    pub selected_team_id: u8,
    pub resolved_team_id: u8,
    pub civ_id: i32,
    /// The starred civilizations, for a random civilization choice.
    pub custom_civ_ids: Vec<u32>,
    /// 2 for a human player.
    pub player_type: u32,
    pub profile_id: u64,
    pub player_number: u32,
    pub prefer_random: bool,
    pub resigned: bool,
}

impl From<&aoe2rec::summary::TeamPlayer<'_>> for Player {
    fn from(player: &aoe2rec::summary::TeamPlayer<'_>) -> Self {
        let info = player.info;
        Self {
            name: info.human_unsanitized_player_name.text().into_owned(),
            color_id: info.scenario_player_index,
            selected_color: info.override_scenario_color_table_id,
            selected_team_id: info.user_chosen_team,
            resolved_team_id: info.resolved_team,
            civ_id: info.civilization_choice.specific_civilization_id,
            custom_civ_ids: info
                .civilization_choice
                .starred_civilizations_ids
                .item
                .clone(),
            player_type: info.humanity,
            profile_id: info.rl_profile_id,
            player_number: info.world_player_array_index_including_gaia,
            prefer_random: info.prefers_random_civs != 0,
            resigned: player.resigned,
        }
    }
}
