//! The top of the world: the base world, then `World` itself.

use super::ai_expert::{AiExpertEngine, AiExpertState};
use super::ai_tactical::Path;
use super::groups::{Commands, UnitGroups};
use super::map::RgeMap;
use super::player::Player;
use super::scenario::{RgeVictoryConditions, TribeScenario};
use super::shapes::{Positioned, SigString};
use super::sprites::ParticleSystem;
use super::triggers::TriggerSystem;
use super::xs::BxsRuntime;
use super::{SAVE_66, SAVE_67};
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BaseWorldEntry1 {
    /// game: `&worldPlayerArrayIndex`
    /// read by 0x141507c70, a routine of one read
    pub world_player_array_index: i32,
    /// game: `&humanity`
    /// read by 0x1415080b0, a routine of one read
    pub humanity: i32,
    /// game: `nameSize`
    /// read at 0x14153c254
    pub name_size: i32,
    /// game: `playerName`
    /// helper 0x140938490
    #[br(if(name_size > 0), count = name_size.max(0) as usize)]
    pub player_name: Option<Vec<u8>>,
}

/// Read by `FUN_141537e30` (`BaseWorld.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32))]
pub struct BaseWorld {
    /// game: `&old_time`
    /// helper 0x140b4b760
    pub old_time: u32,
    /// game: `worldTime`
    /// read at 0x141538182
    pub world_time: u32,
    /// game: `old_world_time`
    /// read at 0x141538367
    pub old_world_time: u32,
    /// game: `world_time_delta`
    /// read at 0x141538544
    pub world_time_delta: u32,
    /// game: `world_time_delta_seconds`
    /// read at 0x141538717
    pub world_time_delta_seconds: f32,
    /// game: `timer`
    /// read at 0x14153882d
    pub timer: f32,
    /// game: `game_speed`
    /// read at 0x141538a06
    pub game_speed: f32,
    /// game: `&temp_pause`
    /// read at 0x141538c1a
    pub temp_pause: u8,
    /// game: `mNextObjectId`
    /// read at 0x141538eaf
    pub next_object_id: i32,
    /// game: `next_reusable_object_id`
    /// read at 0x14153907f
    pub next_reusable_object_id: i32,
    /// game: `currand`
    /// read at 0x1415391de
    pub currand: u32,
    /// game: `&mCurrentFrameRandomSeed`
    /// helper 0x140b4b760
    pub current_frame_random_seed: u32,
    /// game: `&mLocalPlayerIndex`
    /// helper 0x141507610
    pub local_player_index: i16,
    /// game: `&numPlayers`
    /// helper 0x141507610
    pub num_players: i16,
    /// game: `temp_byte`
    /// read at 0x1415397f1
    pub temp_byte: u8,
    /// game: `temp_byte`
    /// read at 0x141539951
    pub temp_byte_2: u8,
    /// game: `&tempGameState`
    /// helper 0x1415071d0
    pub temp_game_state: u8,
    /// game: `&campaignIndex`
    /// helper 0x140a91060
    pub campaign_index: i32,
    /// game: `&campaignPlayerIndex`
    /// helper 0x140a91060
    pub campaign_player_index: i32,
    /// game: `&campaignScenarioIndex`
    /// helper 0x140a91060
    pub campaign_scenario_index: i32,
    /// game: `&campaignSection`
    /// helper 0x141507e90
    pub campaign_section: i32,
    /// game: `&campaignSubIndex`
    /// helper 0x140c94e10
    pub campaign_sub_index: u8,
    /// game: `&scenarioSubIndex`
    /// helper 0x140c94e10
    pub scenario_sub_index: u8,
    /// game: `player_turn`
    /// read at 0x14153ac5d
    pub player_turn: i32,
    /// game: `player_time_delta[i]`
    /// read at 0x14153adfc
    #[br(count = num_players.max(0) as usize)]
    pub player_time_delta: Vec<u32>,
    /// read by 0x140f6a610; named by the save's write in the same place (0x141546db0)
    #[br(args(ver))]
    pub map: Positioned<RgeMap>,
    /// read by 0x1413bf460; named by the save's write in the same place (0x141546db0)
    #[br(args(ver))]
    pub particle_system: ParticleSystem,
    /// game: `exe_id`
    /// read at 0x14153b4ac
    pub exe_id: i32,
    /// the player list: one player per `&numPlayers` (the factory WorldPlayerFactory.cpp)
    #[br(count = num_players.max(0) as usize, args { inner: (ver, build, num_players.max(0) as usize,) })]
    pub players: Vec<Positioned<Player>>,
    /// the second pass over the players: each one's RGE_Victory_Conditions (slot 97)
    #[br(count = num_players.max(0) as usize, args { inner: (ver,) })]
    pub victory_conditions: Vec<RgeVictoryConditions>,
    /// unnamed in the binary
    /// read by 0x140ce4640
    #[br(args(ver))]
    pub tribe_scenario: TribeScenario,
    /// game: `difficulty`
    /// read at 0x14153bd7d
    pub difficulty: i32,
    /// game: `allianceLocked`
    /// read at 0x14153bf7c
    pub alliance_locked: i32,
    /// a loop of 4 reads; one entry per player slot (`worldPlayerIndex`, `humanity`, `playerName` for i < 9)
    #[br(count = 9)]
    pub per_player: Vec<BaseWorldEntry1>,
    /// game: `is_resigned`
    /// read at 0x14153c4e7
    #[br(count = 9)]
    pub is_resigned: Vec<u32>,
    /// game: `&num_players`
    /// read by 0x141507830, a routine of one read
    pub num_players_2: i32,
    /// game: `playerGameVersion`
    /// read at 0x14153ce1d
    pub player_game_version: f32,
    /// game: `mBattleRoyalePosition`
    /// read at 0x14153cfc8; named by the save's write in the same place (0x141546db0, write at 0x140c95087)
    pub battle_royale_position: u32,
    /// game: `mBattleRoyaleCommander`
    /// read at 0x14153d178
    pub battle_royale_commander: u32,
    /// game: `mBattleRoyaleTeamRankApplied.number()`
    /// read at 0x14153d337 into the temporary `count`; named by the save's write in the same place (0x141546db0, write at 0x140a913c7)
    pub battle_royale_team_rank_applied_number: i32,
    /// game: `mBattleRoyaleTeamRankApplied[i]`
    /// read at 0x14153d4e7 into the temporary `temp`; named by the save's write in the same place (0x141546db0, write at 0x140a913c7)
    #[br(count = battle_royale_team_rank_applied_number.max(0) as usize)]
    pub battle_royale_team_rank_applied: Vec<i32>,
    /// read by 0x140e6baf0; named by the save's write in the same place (0x141546db0)
    #[br(args(ver))]
    pub commands: Commands,
    /// game: `tempPathCount`
    /// read at 0x14153d837
    pub temp_path_count: i32,
    /// unnamed in the binary
    /// read by 0x140f961e0
    #[br(count = temp_path_count.max(0) as usize, args { inner: (ver,) })]
    pub path: Vec<Path>,
    /// unnamed in the binary
    /// read by 0x141536ef0
    #[br(args(ver))]
    pub unit_groups: UnitGroups,
    /// game: `&colorCorrectionType`
    /// read by 0x1415082d0, a routine of one read
    pub color_correction_kind: SigString,
    /// game: `Game::Get()->IsUnitDeletionAllowed()`
    /// helper 0x140ccd170; read into the temporary `&yes`; named by the save's write in the same place (0x141546db0, write at 0x140ccd2d8)
    pub game_get_is_unit_deletion_allowed: u8,
    /// game: `triggerCount`
    /// helper 0x140a91060; read into the temporary `&count`; named by the save's write in the same place (0x141546db0, write at 0x140a913c7)
    pub trigger_count: i32,
    /// game: `&triggerId`
    /// helper 0x140a91060
    #[br(count = trigger_count.max(0) as usize)]
    pub trigger_id: Vec<i32>,
    /// game: `signalCount`
    /// helper 0x140a91060; read into the temporary `&count`; named by the save's write in the same place (0x141546db0, write at 0x140a913c7)
    pub signal_count: i32,
    /// game: `mMultiplayerAITriggerSignals[i]`
    /// helper 0x140a91060; read into the temporary `&value`; named by the save's write in the same place (0x141546db0, write at 0x140a913c7)
    #[br(count = signal_count.max(0) as usize)]
    pub multiplayer_ai_trigger_signals: Vec<i32>,
    /// game: `&targetColorCorrection`
    /// helper 0x140a91060
    pub target_color_correction: i32,
    /// game: `&colorCorrectionFadeInterval`
    /// helper 0x140a91060
    pub color_correction_fade_interval: i32,
    /// game: `&fadeIntervalStart`
    /// helper 0x140a91160
    pub fade_interval_start: f32,
}

impl Default for BaseWorld {
    fn default() -> Self {
        Self {
            old_time: Default::default(),
            world_time: Default::default(),
            old_world_time: Default::default(),
            world_time_delta: Default::default(),
            world_time_delta_seconds: Default::default(),
            timer: Default::default(),
            game_speed: Default::default(),
            temp_pause: Default::default(),
            next_object_id: Default::default(),
            next_reusable_object_id: Default::default(),
            currand: Default::default(),
            current_frame_random_seed: Default::default(),
            local_player_index: Default::default(),
            num_players: Default::default(),
            temp_byte: Default::default(),
            temp_byte_2: Default::default(),
            temp_game_state: Default::default(),
            campaign_index: Default::default(),
            campaign_player_index: Default::default(),
            campaign_scenario_index: Default::default(),
            campaign_section: Default::default(),
            campaign_sub_index: Default::default(),
            scenario_sub_index: Default::default(),
            player_turn: Default::default(),
            player_time_delta: Default::default(),
            map: Default::default(),
            particle_system: Default::default(),
            exe_id: Default::default(),
            players: Default::default(),
            victory_conditions: Default::default(),
            tribe_scenario: Default::default(),
            difficulty: Default::default(),
            alliance_locked: Default::default(),
            per_player: vec![Default::default(); 9],
            is_resigned: vec![Default::default(); 9],
            num_players_2: Default::default(),
            player_game_version: Default::default(),
            battle_royale_position: Default::default(),
            battle_royale_commander: Default::default(),
            battle_royale_team_rank_applied_number: Default::default(),
            battle_royale_team_rank_applied: Default::default(),
            commands: Default::default(),
            temp_path_count: Default::default(),
            path: Default::default(),
            unit_groups: Default::default(),
            color_correction_kind: Default::default(),
            game_get_is_unit_deletion_allowed: Default::default(),
            trigger_count: Default::default(),
            trigger_id: Default::default(),
            signal_count: Default::default(),
            multiplayer_ai_trigger_signals: Default::default(),
            target_color_correction: Default::default(),
            color_correction_fade_interval: Default::default(),
            fade_interval_start: Default::default(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct WorldEntry1 {
    /// game: `length`
    /// read at 0x1415d4f4f
    pub length: i32,
    /// game: `chat_str`
    /// read at 0x1415d4fd6; named by the save's write in the same place (0x1415e25e0, write at 0x1415e6c63)
    #[br(if(length > 0), count = length.max(0) as usize)]
    pub chat_str: Option<Vec<u8>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct WorldEntry2 {
    /// game: `validTimer`
    /// read at 0x1415d5484
    pub valid_timer: u8,
    /// game: `msg->triggerTimeout`
    /// read at 0x1415d5513
    #[br(if(valid_timer != 0))]
    pub msg_trigger_timeout: Option<u32>,
    /// game: `msg->unit`
    /// read at 0x1415d5567
    #[br(if(valid_timer != 0))]
    pub msg_unit: Option<i32>,
    /// game: `msg->active`
    /// read at 0x1415d55bb
    #[br(if(valid_timer != 0))]
    pub msg_active: Option<u8>,
    /// game: `msg->id`
    /// read at 0x1415d560f
    #[br(if(valid_timer != 0))]
    pub msg_id: Option<i32>,
    /// game: `msg->mResetIfSameId`
    /// read at 0x1415d566f
    #[br(if(valid_timer != 0))]
    pub msg_reset_if_same_id: Option<u8>,
    /// game: `msg->mDisplayTimerTriggered`
    /// read at 0x1415d56d5
    #[br(if(valid_timer != 0))]
    pub msg_display_timer_triggered: Option<u8>,
    /// game: `length`
    /// read at 0x1415d5738
    #[br(if(valid_timer != 0))]
    pub length: Option<i32>,
    /// game: `str`
    /// read at 0x1415d57a1; named by the save's write in the same place (0x1415e25e0, write at 0x141460458)
    #[br(if(valid_timer != 0 && length.unwrap_or_default() > 0), count = length.unwrap_or_default().max(0) as usize)]
    pub str: Option<Vec<u8>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct WorldEntry3 {
    /// game: `stringId`
    /// read at 0x1415d5efe
    pub string_id: i32,
    /// game: `objectId`
    /// read at 0x1415d5f52
    pub object_id: i32,
    /// game: `worldX`
    /// read at 0x1415d5fa6
    pub world_x: f32,
    /// game: `worldY`
    /// read at 0x1415d5ffa
    pub world_y: f32,
    /// game: `hasButton`
    /// read at 0x1415d604f
    pub has_button: u8,
    /// game: `buttonValue`
    /// read at 0x1415d60a3
    pub button_value: i32,
}

/// Read by `FUN_1415d0440` (`World.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32))]
pub struct World {
    /// game: `loadAIRules`
    /// read at 0x1415d0549
    pub load_ai_rules: u32,
    /// the world's AI scripts: `FUN_140aed180` builds an AIExpert from the save ("Creating AIExpert system via load game"), when `load_ai_rules` is not 0
    #[br(if(!(load_ai_rules == 0)), args(ver))]
    pub ai_scripts: Option<Box<AiExpertEngine>>,
    /// the AI state `FUN_140b0e060` loads right after the scripts: the AI version float and the tables it enables
    #[br(if(!(load_ai_rules == 0)), args(ver))]
    pub ai_state: Option<Box<AiExpertState>>,
    /// unnamed in the binary
    /// read by 0x141537e30
    #[br(args(ver, build))]
    pub base_world: BaseWorld,
    /// game: `victory_type`
    /// read at 0x1415d0d9e
    pub victory_kind: i32,
    /// game: `artifact_count`
    /// read at 0x1415d0ece
    pub artifact_count: i32,
    /// game: `ruin_count`
    /// read at 0x1415d101b
    pub ruin_count: i32,
    /// game: `countdown_victory`
    /// read at 0x1415d116d
    pub countdown_victory: u8,
    /// game: `countdown_clock`
    /// read at 0x1415d12bb
    pub countdown_clock: f32,
    /// game: `&mWorldScoreDisplayOn`
    /// read by 0x140ee47f0, a routine of one read
    pub world_score_display_on: u8,
    /// game: `&mWorldTimeDisplayOn`
    /// read by 0x140ee47f0, a routine of one read
    pub world_time_display_on: u8,
    /// game: `&mWorldResearchDisplayOn`
    /// read by 0x141599000, a routine of one read
    pub world_research_display_on: u8,
    /// game: `controllingComputerPlayer`
    /// read at 0x1415d18db
    pub controlling_computer_player: u8,
    /// game: `world_start_default_price`
    /// read at 0x1415d1a2d
    pub world_start_default_price: u32,
    /// game: `world_min_price`
    /// read at 0x1415d1ad0
    pub world_min_price: f32,
    /// game: `world_max_price`
    /// read at 0x1415d1c1d
    pub world_max_price: f32,
    /// game: `world_price_delta`
    /// read at 0x1415d1d3b
    pub world_price_delta: f32,
    /// game: `world_wood_price`
    /// read at 0x1415d1e8b
    pub world_wood_price: f32,
    /// game: `world_food_price`
    /// read at 0x1415d1f9c
    pub world_food_price: f32,
    /// game: `world_stone_price`
    /// read at 0x1415d20eb
    pub world_stone_price: f32,
    /// game: `world_ore_price`
    /// read at 0x1415d223b
    pub world_ore_price: f32,
    /// game: `wood_price_delta`
    /// read at 0x1415d238b
    pub wood_price_delta: f32,
    /// game: `old_wood_price_adj`
    /// read at 0x1415d24db
    pub old_wood_price_adj: f32,
    /// game: `stone_price_delta`
    /// read at 0x1415d262b
    pub stone_price_delta: f32,
    /// game: `old_stone_price_adj`
    /// read at 0x1415d277d
    pub old_stone_price_adj: f32,
    /// game: `food_price_delta`
    /// read at 0x1415d288e
    pub food_price_delta: f32,
    /// game: `old_food_price_adj`
    /// read at 0x1415d29db
    pub old_food_price_adj: f32,
    /// game: `ore_price_delta`
    /// read at 0x1415d2b2b
    pub ore_price_delta: f32,
    /// game: `old_ore_price_adj`
    /// read at 0x1415d2c7d
    pub old_ore_price_adj: f32,
    /// game: `last_trade_update_time`
    /// read at 0x1415d2dcd
    pub last_trade_update_time: u32,
    /// game: `world_wood_inven`
    /// read at 0x1415d2f1b
    pub world_wood_inven: i32,
    /// game: `world_food_inven`
    /// read at 0x1415d304c
    pub world_food_inven: i32,
    /// game: `world_stone_inven`
    /// read at 0x1415d30ff
    pub world_stone_inven: i32,
    /// game: `world_ore_inven`
    /// read at 0x1415d31b2
    pub world_ore_inven: i32,
    /// game: `temp_flag`
    /// read at 0x1415d3276
    pub temp_flag: u8,
    /// game: `temp_flag`
    /// read at 0x1415d3359
    pub temp_flag_2: u8,
    /// game: `relic_hun_bonus`
    /// read at 0x1415d3453
    pub relic_hun_bonus: u8,
    /// game: `relicwarned500years`
    /// read at 0x1415d3520
    pub relicwarned500years: u8,
    /// game: `relicwarned1000years`
    /// read at 0x1415d35d3
    pub relicwarned1000years: u8,
    /// game: `timedwarned500years`
    /// read at 0x1415d36a2
    pub timedwarned500years: u8,
    /// game: `timedwarned1000years`
    /// read at 0x1415d3755
    pub timedwarned1000years: u8,
    /// game: `ruinwarned500years`
    /// read at 0x1415d3824
    pub ruinwarned500years: u8,
    /// game: `ruinwarned1000years`
    /// read at 0x1415d38d7
    pub ruinwarned1000years: u8,
    /// game: `global_ruin_countdown_clock`
    /// read at 0x1415d39a6
    pub global_ruin_countdown_clock: f32,
    /// game: `mCapturedFirstCastle`
    /// read at 0x1415d3a76
    pub captured_first_castle: u8,
    /// game: `mGuardStateIdType`
    /// read at 0x1415d3b40
    pub guard_state_id_kind: i16,
    /// game: `mGuardStateResource`
    /// read at 0x1415d3bf0
    pub guard_state_resource: i16,
    /// game: `mGuardStateDelta`
    /// read at 0x1415d3ca3
    pub guard_state_delta: f32,
    /// game: `mGuardStateFlags`
    /// read at 0x1415d3d53
    pub guard_state_flags: i16,
    /// game: `triggerSystemResult`
    /// read by 0x14156dbc0
    #[br(args(ver))]
    pub trigger_system_result: TriggerSystem,
    /// game: `isXSEnabled`
    /// read at 0x1415d3f55
    pub is_xs_enabled: u8,
    /// read by 0x1415c7950; named by the save's write in the same place (0x1415e25e0)
    #[br(if(is_xs_enabled != 0), args(ver, build))]
    pub scripted_trigger_system: Option<Box<BxsRuntime>>,
    /// game: `size`
    /// read at 0x1415d4035
    pub size: u64,
    /// the XS module filenames of the random map's script system (World::SetupScriptedRandomMapScriptSystem, FUN_14171ab60)
    #[br(count = size as usize)]
    pub rms_module_filenames: Vec<SigString>,
    /// game: `isRMSXSEnabled`
    /// read at 0x1415d4165
    pub is_rmsxs_enabled: u8,
    /// read by 0x1415c72c0; named by the save's write in the same place (0x1415e25e0)
    #[br(if(is_rmsxs_enabled != 0), args(ver, build))]
    pub scripted_rms_system: Option<Box<BxsRuntime>>,
    /// game: `&playerTeams[i]`
    /// read by 0x141310780, a routine of one read
    #[br(count = 8)]
    pub player_teams: Vec<u8>,
    /// game: `vis_set`
    /// read at 0x1415d43a1
    pub vis_set: i32,
    /// game: `fog_set`
    /// read at 0x1415d44d4
    pub fog_set: i32,
    /// game: `map_size`
    /// read at 0x1415d461c
    pub map_size: i32,
    /// game: `pop_limit`
    /// read at 0x1415d46fb
    pub pop_limit: i32,
    /// game: `game_type`
    /// read at 0x1415d47da
    pub game_kind: u8,
    /// game: `teams_locked`
    /// read at 0x1415d48bd
    pub teams_locked: u8,
    /// game: `gbForceNomadTreaty`
    /// read at 0x1415d49a4
    pub gb_force_nomad_treaty: u8,
    /// game: `treatyLength`
    /// read at 0x1415d4a75
    pub treaty_length: u8,
    /// game: `cheatCodesUsed`
    /// read at 0x1415d4cbd
    pub cheat_codes_used: u32,
    /// game: `forbiddenCheatUsed`
    /// read at 0x1415d4d90
    pub forbidden_cheat_used: u32,
    /// game: `number_of_chats`
    /// read at 0x1415d4e63
    pub number_of_chats: i32,
    /// a loop of 2 reads; named after its count `number_of_chats`
    #[br(count = number_of_chats.max(0) as usize)]
    pub chats: Vec<WorldEntry1>,
    /// game: `mSavedSeed`
    /// read at 0x1415d50a4
    pub saved_seed: u32,
    /// game: `mUseFeatureFlags`
    /// read at 0x1415d5279
    pub use_feature_flags: u8,
    /// game: `mCountDownClock`
    /// a loop of 9 reads; named by the save's write in the same place (0x1415e25e0)
    #[br(count = 10)]
    pub count_down_clock: Vec<WorldEntry2>,
    /// game: `tradeObjects`
    /// read at 0x1415d585f
    pub trade_objects: i32,
    /// game: `mTradingObjectIds[i]`
    /// read at 0x1415d5d1f into the temporary `temp`; named by the save's write in the same place (0x1415e25e0, write at 0x1415e724d)
    #[br(count = trade_objects.max(0) as usize)]
    pub trading_object_ids: Vec<i32>,
    /// game: `tutorialPromptCount`
    /// read at 0x1415d5d9d
    pub tutorial_prompt_count: i32,
    /// a loop of 6 reads; named after its count `tutorial_prompt_count`
    #[br(count = tutorial_prompt_count.max(0) as usize)]
    pub tutorial_prompt: Vec<WorldEntry3>,
    /// game: `mWaterDefIndex`
    /// read at 0x1415d6115
    /// Not before 66: the 64.3 header ends after the tutorial prompts.
    #[br(if(ver >= SAVE_66))]
    pub water_def_index: Option<i32>,
    /// From 67 a byte follows the water definition index at the end of the world (0 in the corpus).
    #[br(if(ver >= SAVE_67))]
    pub unknown_67: Option<u8>,
}

impl Default for World {
    fn default() -> Self {
        Self {
            load_ai_rules: Default::default(),
            ai_scripts: Default::default(),
            ai_state: Default::default(),
            base_world: Default::default(),
            victory_kind: Default::default(),
            artifact_count: Default::default(),
            ruin_count: Default::default(),
            countdown_victory: Default::default(),
            countdown_clock: Default::default(),
            world_score_display_on: Default::default(),
            world_time_display_on: Default::default(),
            world_research_display_on: Default::default(),
            controlling_computer_player: Default::default(),
            world_start_default_price: Default::default(),
            world_min_price: Default::default(),
            world_max_price: Default::default(),
            world_price_delta: Default::default(),
            world_wood_price: Default::default(),
            world_food_price: Default::default(),
            world_stone_price: Default::default(),
            world_ore_price: Default::default(),
            wood_price_delta: Default::default(),
            old_wood_price_adj: Default::default(),
            stone_price_delta: Default::default(),
            old_stone_price_adj: Default::default(),
            food_price_delta: Default::default(),
            old_food_price_adj: Default::default(),
            ore_price_delta: Default::default(),
            old_ore_price_adj: Default::default(),
            last_trade_update_time: Default::default(),
            world_wood_inven: Default::default(),
            world_food_inven: Default::default(),
            world_stone_inven: Default::default(),
            world_ore_inven: Default::default(),
            temp_flag: Default::default(),
            temp_flag_2: Default::default(),
            relic_hun_bonus: Default::default(),
            relicwarned500years: Default::default(),
            relicwarned1000years: Default::default(),
            timedwarned500years: Default::default(),
            timedwarned1000years: Default::default(),
            ruinwarned500years: Default::default(),
            ruinwarned1000years: Default::default(),
            global_ruin_countdown_clock: Default::default(),
            captured_first_castle: Default::default(),
            guard_state_id_kind: Default::default(),
            guard_state_resource: Default::default(),
            guard_state_delta: Default::default(),
            guard_state_flags: Default::default(),
            trigger_system_result: Default::default(),
            is_xs_enabled: Default::default(),
            scripted_trigger_system: Default::default(),
            size: Default::default(),
            rms_module_filenames: Default::default(),
            is_rmsxs_enabled: Default::default(),
            scripted_rms_system: Default::default(),
            player_teams: vec![Default::default(); 8],
            vis_set: Default::default(),
            fog_set: Default::default(),
            map_size: Default::default(),
            pop_limit: Default::default(),
            game_kind: Default::default(),
            teams_locked: Default::default(),
            gb_force_nomad_treaty: Default::default(),
            treaty_length: Default::default(),
            cheat_codes_used: Default::default(),
            forbidden_cheat_used: Default::default(),
            number_of_chats: Default::default(),
            chats: Default::default(),
            saved_seed: Default::default(),
            use_feature_flags: Default::default(),
            count_down_clock: vec![Default::default(); 10],
            trade_objects: Default::default(),
            trading_object_ids: Default::default(),
            tutorial_prompt_count: Default::default(),
            tutorial_prompt: Default::default(),
            water_def_index: Default::default(),
            unknown_67: Default::default(),
        }
    }
}
