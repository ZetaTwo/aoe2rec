//! Players: the world player, its visible map and resources, its objects and the
//! player kinds.

use super::ai::{TribeInformationAiModule, TribeMainDecisionAi};
use super::definitions::Master;
use super::history::History;
use super::objects::ObjectList;
use super::shapes::{LenString16, LenString32, LenVec32, SigString};
use super::tech::{TechTree, TribePlayerTech};
use super::xs::BxsRuntime;
use super::{SAVE_67, SAVE_68, SAVE_68_9};
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct WorldPlayerEntry1 {
    /// game: `diplomacy[i]`
    /// read at 0x1415f21be; named by the save's write in the same place (0x141631420, write at 0x1416332f8)
    pub diplomacy: u8,
    /// game: `intelligence[i]`
    /// read at 0x1415f2290; named by the save's write in the same place (0x141631420, write at 0x14163335e)
    pub intelligence: u8,
    /// game: `trade[i]`
    /// read at 0x1415f2362; named by the save's write in the same place (0x141631420, write at 0x1416333c4)
    pub trade: u8,
    /// game: `(offer[i].sequence)`
    /// read at 0x1415f2439; named by the save's write in the same place (0x141631420, write at 0x141633432)
    pub offer_sequence: u8,
    /// game: `(offer[i].started_by)`
    /// read at 0x1415f2507; named by the save's write in the same place (0x141631420, write at 0x141633498)
    pub offer_started_by: u8,
    /// game: `(offer[i].game_time)`
    /// read at 0x1415f25d5; named by the save's write in the same place (0x141631420, write at 0x1416334fe)
    pub offer_game_time: u32,
    /// game: `(offer[i].declare)`
    /// read at 0x1415f26a3; named by the save's write in the same place (0x141631420, write at 0x141633564)
    pub offer_declare: u8,
    /// game: `(offer[i].old_diplomacy)`
    /// read at 0x1415f2771; named by the save's write in the same place (0x141631420, write at 0x1416335be)
    pub offer_old_diplomacy: u8,
    /// game: `(offer[i].new_diplomacy)`
    /// read at 0x1415f283f; named by the save's write in the same place (0x141631420, write at 0x141633618)
    pub offer_new_diplomacy: u8,
    /// game: `(offer[i].old_intelligence)`
    /// read at 0x1415f28de; named by the save's write in the same place (0x141631420, write at 0x141633672)
    pub offer_old_intelligence: u8,
    /// game: `(offer[i].new_intelligence)`
    /// read at 0x1415f2941; named by the save's write in the same place (0x141631420, write at 0x1416336cc)
    pub offer_new_intelligence: u8,
    /// game: `(offer[i].old_trade)`
    /// read at 0x1415f299e; named by the save's write in the same place (0x141631420, write at 0x141633726)
    pub offer_old_trade: u8,
    /// game: `(offer[i].new_trade)`
    /// read at 0x1415f29fb; named by the save's write in the same place (0x141631420, write at 0x141633780)
    pub offer_new_trade: u8,
    /// game: `(offer[i].demand)`
    /// read at 0x1415f2a58; named by the save's write in the same place (0x141631420, write at 0x1416337da)
    pub offer_demand: u8,
    /// game: `(offer[i].gold)`
    /// read at 0x1415f2ab8; named by the save's write in the same place (0x141631420, write at 0x141633834)
    pub offer_gold: u32,
    /// game: `temp_len`
    /// read at 0x1415f2b18; named by the save's write in the same place (0x141631420, write at 0x1416338a2)
    #[br(temp)]
    #[bw(try_calc = u8::try_from(offer_message.len()))]
    temp_len: u8,
    /// game: `offer[i].message`
    /// read at 0x1415f2b86; named by the save's write in the same place (0x141631420, write at 0x141633900)
    #[br(count = temp_len as usize)]
    pub offer_message: Vec<u8>,
    /// game: `(offer[i].status)`
    /// read at 0x1415f2c03; named by the save's write in the same place (0x141631420, write at 0x14163395e)
    pub offer_status: u8,
    /// From 68 each entry is a byte longer (position within the entry unconfirmed).
    #[br(if(ver >= SAVE_68))]
    #[bw(assert(unknown_68.is_some() == (ver >= SAVE_68)))]
    pub unknown_68: Option<u8>,
}

/// Read by `FUN_1415f1160` (`WorldPlayer.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32, num_players: usize))]
#[bw(import(ver: u32, build: u32, num_players: usize))]
pub struct WorldPlayer {
    /// the base player load FUN_14163e970 (WorldPlayerBase.cpp)
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub base: WorldPlayerBase,
    #[serde(skip_serializing)]
    pub unknown_before_kind: [u8; 1],
    /// game: `&type`
    /// helper 0x1415073f0
    pub kind: u8,
    /// game: `update_count`
    /// read at 0x1415f1514; named by the save's write of this member at 0x141631947
    pub update_count: i32,
    /// game: `updateCountNeedHelp`
    /// read at 0x1415f15b8; named by the save's write of this member at 0x141631ae7
    pub update_count_need_help: i32,
    /// game: `enemy_alert_count`
    /// read at 0x1415f1643; named by the save's write of this member at 0x141631c8d
    pub enemy_alert_count: i32,
    /// game: `regular_attack_count`
    /// read at 0x1415f16bb; named by the save's write of this member at 0x141631e3e
    pub regular_attack_count: i32,
    /// game: `regular_attack_flag`
    /// read at 0x1415f1730; named by the save's write of this member at 0x141631ff8
    pub regular_attack_flag: u8,
    /// game: `regular_attack_x`
    /// read at 0x1415f17ab; named by the save's write of this member at 0x1416321b8
    pub regular_attack_x: f32,
    /// game: `regular_attack_y`
    /// read at 0x1415f1826; named by the save's write of this member at 0x141632378
    pub regular_attack_y: f32,
    /// game: `town_attack_count`
    /// read at 0x1415f18a1; named by the save's write of this member at 0x1416324c6
    pub town_attack_count: i32,
    /// game: `town_attack_flag`
    /// read at 0x1415f191c; named by the save's write of this member at 0x141632616
    pub town_attack_flag: u8,
    /// game: `town_attack_x`
    /// read at 0x1415f1997; named by the save's write of this member at 0x141632766
    pub town_attack_x: f32,
    /// game: `town_attack_y`
    /// read at 0x1415f1a12; named by the save's write of this member at 0x141632897
    pub town_attack_y: f32,
    /// game: `fog_update`
    /// read at 0x1415f1a8d; named by the save's write of this member at 0x1416329c7
    pub fog_update: i32,
    /// game: `mUpdateTime`
    /// read at 0x1415f1b08; named by the save's write of this member at 0x141632b16
    pub update_time: f32,
    /// read by 0x1413c2a40; named by the save's write in the same place (0x141631420)
    #[br(args(ver))]
    #[bw(args(ver))]
    pub tech_tree: TribePlayerTech,
    /// game: `update_history_count`
    /// read at 0x1415f1c65; named by the save's write of this member at 0x141632d57
    pub update_history_count: i32,
    /// read by 0x1415541b0; named by the save's write in the same place (0x141631420)
    #[br(args(ver))]
    pub history: History,
    /// game: `ruin_held_time`
    /// read at 0x1415f1fcf; named by the save's write of this member at 0x141632fd6
    pub ruin_held_time: f32,
    /// game: `artifact_held_time`
    /// read at 0x1415f204a; named by the save's write of this member at 0x141633126
    pub artifact_held_time: f32,
    #[serde(skip_serializing)]
    pub unknown_before_per_player: [u8; 1],
    /// a loop of 18 reads; one entry per player slot (`diplomacy[i]`, `trade[i]`, `offer[i]` for i < 9: arrays of 9 bytes at +0xe12, +0xe1b, +0xe24)
    #[br(args(ver))]
    #[bw(args(ver))]
    pub per_player: [WorldPlayerEntry1; 9],
    /// game: `fealty`
    /// read at 0x1415f2c69; named by the save's write in the same place (0x141631420, write at 0x1416339c0)
    pub fealty: u16,
    #[serde(skip_serializing)]
    pub unknown_before_offboard_trade_route_explored: [u8; 1],
    /// game: `offboard_trade_route_explored`
    /// read at 0x1415f2d4f; named by the save's write in the same place (0x141631420, write at 0x141633bd1)
    pub offboard_trade_route_explored: [u8; 20],
    /// game: `offboard_trade_route_being_explored`
    /// read at 0x1415f2dbd; named by the save's write in the same place (0x141631420, write at 0x141633d16)
    pub offboard_trade_route_being_explored: [u8; 20],
    #[serde(skip_serializing)]
    pub unknown_before_max_trade_amount: [u8; 1],
    /// game: `max_trade_amount`
    /// read at 0x1415f2e76; named by the save's write of this member at 0x141633ed6
    pub max_trade_amount: i32,
    /// game: `old_max_trade_amount`
    /// read at 0x1415f2eb6; named by the save's write of this member at 0x141634026
    pub old_max_trade_amount: i32,
    /// game: `max_trade_limit`
    /// read at 0x1415f2ef6; named by the save's write of this member at 0x141634176
    pub max_trade_limit: i32,
    /// game: `current_wood_limit`
    /// read at 0x1415f2f36; named by the save's write of this member at 0x141634224
    pub current_wood_limit: i32,
    /// game: `current_food_limit`
    /// read at 0x1415f2f76; named by the save's write of this member at 0x1416342d2
    pub current_food_limit: i32,
    /// game: `current_stone_limit`
    /// read at 0x1415f2fb6; named by the save's write of this member at 0x141634380
    pub current_stone_limit: i32,
    /// game: `current_ore_limit`
    /// read at 0x1415f2ff6; named by the save's write of this member at 0x14163442e
    pub current_ore_limit: i32,
    /// game: `commodity_volumn_delta`
    /// read at 0x1415f3036; named by the save's write of this member at 0x1416344dc
    pub commodity_volumn_delta: i32,
    /// game: `trade_vig_rate`
    /// read at 0x1415f3076; named by the save's write of this member at 0x14163458a
    pub trade_vig_rate: f32,
    /// game: `trade_refresh_timer`
    /// read at 0x1415f30b6; named by the save's write of this member at 0x141634638
    pub trade_refresh_timer: i32,
    /// game: `trade_refresh_rate`
    /// read at 0x1415f30f6; named by the save's write of this member at 0x1416346e6
    pub trade_refresh_rate: i32,
    /// game: `prod_queue_on`
    /// read at 0x1415f31b2; named by the save's write of this member at 0x141634794
    pub prod_queue_on: u8,
    /// game: `chance_to_dodge_missiles`
    /// read at 0x1415f320b; named by the save's write of this member at 0x141634842
    pub chance_to_dodge_missiles: u8,
    /// game: `chance_for_archers_to_maintain_distance`
    /// read at 0x1415f324b; named by the save's write of this member at 0x1416348f0
    pub chance_for_archers_to_maintain_distance: u8,
    /// game: `open_gates_for_pathing_count`
    /// read at 0x1415f32a2; named by the save's write of this member at 0x14163499e
    pub open_gates_for_pathing_count: i32,
    /// game: `farm_queue_count`
    /// read at 0x1415f32f7; named by the save's write of this member at 0x141634a4c
    pub farm_queue_count: i32,
    /// game: `autoFarmQueue`
    /// read at 0x1415f334c; named by the save's write of this member at 0x141634afa
    pub auto_farm_queue: u8,
    /// game: `fishTrapQueueCount`
    /// read at 0x1415f33a5; named by the save's write of this member at 0x141634ba8
    pub fish_trap_queue_count: i32,
    /// game: `autoFishTrapQueue`
    /// read at 0x1415f33e5; named by the save's write of this member at 0x141634c56
    pub auto_fish_trap_queue: u8,
    /// game: `cp_nomad_tc_build_lock`
    /// read at 0x1415f3441; named by the save's write of this member at 0x141634d04
    pub cp_nomad_tc_build_lock: u32,
    #[serde(skip_serializing)]
    pub unknown_before_sudden_death_can_be_eliminated: [u8; 1],
    /// game: `mSuddenDeathCanBeEliminated`
    /// read at 0x1415f34e1; named by the save's write of this member at 0x141634e22
    pub sudden_death_can_be_eliminated: u8,
    /// game: `mTCFlared[i]`
    /// read at 0x1415f358a; named by the save's write in the same place (0x141631420, write at 0x140ccd2d8)
    #[br(count = num_players)]
    #[bw(assert(tc_flared.len() == num_players))]
    pub tc_flared: Vec<u8>,
    /// game: `old_kills`
    /// read at 0x1415f363f; named by the save's write of this member at 0x141634fa3
    pub old_kills: i32,
    /// game: `old_razings`
    /// read at 0x1415f367f; named by the save's write of this member at 0x1416350b0
    pub old_razings: i32,
    /// game: `battle_flag`
    /// read at 0x1415f36bf; named by the save's write of this member at 0x14163515e
    pub battle_flag: u32,
    /// game: `razings_flag`
    /// read at 0x1415f36ff; named by the save's write of this member at 0x14163520c
    pub razings_flag: u32,
    /// game: `total_kills`
    /// read at 0x1415f373f; named by the save's write of this member at 0x1416352ba
    pub total_kills: i32,
    /// game: `total_razings`
    /// read at 0x1415f377f; named by the save's write of this member at 0x141635358
    pub total_razings: i32,
    /// game: `old_hit_points`
    /// read at 0x1415f37f5; named by the save's write of this member at 0x141635406
    pub old_hit_points: i32,
    /// game: `total_hit_points`
    /// read at 0x1415f3835; named by the save's write of this member at 0x1416354b4
    pub total_hit_points: i32,
    /// game: `&old_player_kills[i]`
    /// helper 0x140a91060
    pub old_player_kills: [i32; 9],
    /// read by 0x1413d5390; named by the save's write in the same place (0x141631420)
    #[br(args(ver))]
    #[bw(args(ver))]
    pub tech_tree_help: TechTree,
    /// game: `&mIsScoutMapEnabled`
    /// helper 0x140a91060
    #[br(if(kind == 1))]
    #[bw(assert(is_scout_map_enabled.is_some() == ((*kind) == 1)))]
    pub is_scout_map_enabled: Option<i32>,
    /// read by 0x140f4c080; named by the save's write in the same place (0x141631420)
    #[br(if(kind == 1 && is_scout_map_enabled.unwrap_or_default() != 0), args(ver))]
    #[bw(assert(scout_map.is_some() == ((*kind) == 1 && (*is_scout_map_enabled).unwrap_or_default() != 0)))]
    pub scout_map: Option<Box<TribeInformationAiModule>>,
    /// game: `&mFinalBattleRoyalePosition`
    /// helper 0x140b4b760
    pub final_battle_royale_position: u32,
    /// game: `&mSharingIsCaring`
    /// helper 0x140ccd170
    pub sharing_is_caring: u8,
    /// game: `&mIsFirstUpdate`
    /// helper 0x140ccd170
    pub is_first_update: u8,
    /// game: `&mD3KTMilitaryUnitBuilt`
    /// helper 0x140ccd170
    pub d3_kt_military_unit_built: u8,
    /// unnamed in the binary
    /// a marker the game checks
    pub marker: [u8; 1],
    /// game: `temp`
    /// read at 0x1415f3df2; named by the save's write in the same place (0x141631420, write at 0x141635b45)
    #[br(if(kind == 3))]
    #[bw(assert(temp.is_some() == ((*kind) == 3)))]
    pub temp: Option<i32>,
    /// read by 0x140b9cae0
    #[br(if(kind == 3 && !(temp.unwrap_or_default() != 1)), args(ver, num_players))]
    #[bw(assert(tribe_main_decision_ai_module.is_some() == ((*kind) == 3 && !((*temp).unwrap_or_default() != 1))))]
    #[bw(args(ver, num_players))]
    pub tribe_main_decision_ai_module: Option<Box<TribeMainDecisionAi>>,
    /// game: `usingXS`
    /// read at 0x1415f3f03; named by the save's write in the same place (0x141631420, write at 0x141635c9a)
    #[br(if(kind == 3 && !(temp.unwrap_or_default() != 1)))]
    #[bw(assert(using_xs.is_some() == ((*kind) == 3 && !((*temp).unwrap_or_default() != 1))))]
    pub using_xs: Option<u8>,
    /// unnamed in the binary
    /// read by 0x141613020
    #[br(if(kind == 3 && !(temp.unwrap_or_default() != 1) && using_xs.unwrap_or_default() != 0), args(ver, build))]
    #[bw(assert(bxs_runtime.is_some() == ((*kind) == 3 && !((*temp).unwrap_or_default() != 1) && (*using_xs).unwrap_or_default() != 0)))]
    #[bw(args(build))]
    pub bxs_runtime: Option<Box<BxsRuntime>>,
    /// unnamed in the binary
    /// the routine's closing marker
    /// From 68.9, 8 bytes before the end marker (zero in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    #[bw(assert(unknown_68_9.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9: Option<[u8; 8]>,
    pub end_marker: [u8; 1],
    /// From 68.9, 4 bytes after the end marker (zero in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    #[bw(assert(unknown_68_9_end.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9_end: Option<[u8; 4]>,
}

impl Default for WorldPlayer {
    fn default() -> Self {
        Self {
            base: Default::default(),
            unknown_before_kind: *b"\x0b",
            kind: Default::default(),
            update_count: Default::default(),
            update_count_need_help: Default::default(),
            enemy_alert_count: Default::default(),
            regular_attack_count: Default::default(),
            regular_attack_flag: Default::default(),
            regular_attack_x: Default::default(),
            regular_attack_y: Default::default(),
            town_attack_count: Default::default(),
            town_attack_flag: Default::default(),
            town_attack_x: Default::default(),
            town_attack_y: Default::default(),
            fog_update: Default::default(),
            update_time: Default::default(),
            tech_tree: Default::default(),
            update_history_count: Default::default(),
            history: Default::default(),
            ruin_held_time: Default::default(),
            artifact_held_time: Default::default(),
            unknown_before_per_player: *b"\x0b",
            per_player: Default::default(),
            fealty: Default::default(),
            unknown_before_offboard_trade_route_explored: *b"\x0b",
            offboard_trade_route_explored: Default::default(),
            offboard_trade_route_being_explored: Default::default(),
            unknown_before_max_trade_amount: *b"\x0b",
            max_trade_amount: Default::default(),
            old_max_trade_amount: Default::default(),
            max_trade_limit: Default::default(),
            current_wood_limit: Default::default(),
            current_food_limit: Default::default(),
            current_stone_limit: Default::default(),
            current_ore_limit: Default::default(),
            commodity_volumn_delta: Default::default(),
            trade_vig_rate: Default::default(),
            trade_refresh_timer: Default::default(),
            trade_refresh_rate: Default::default(),
            prod_queue_on: Default::default(),
            chance_to_dodge_missiles: Default::default(),
            chance_for_archers_to_maintain_distance: Default::default(),
            open_gates_for_pathing_count: Default::default(),
            farm_queue_count: Default::default(),
            auto_farm_queue: Default::default(),
            fish_trap_queue_count: Default::default(),
            auto_fish_trap_queue: Default::default(),
            cp_nomad_tc_build_lock: Default::default(),
            unknown_before_sudden_death_can_be_eliminated: *b"\x0b",
            sudden_death_can_be_eliminated: Default::default(),
            tc_flared: Default::default(),
            old_kills: Default::default(),
            old_razings: Default::default(),
            battle_flag: Default::default(),
            razings_flag: Default::default(),
            total_kills: Default::default(),
            total_razings: Default::default(),
            old_hit_points: Default::default(),
            total_hit_points: Default::default(),
            old_player_kills: Default::default(),
            tech_tree_help: Default::default(),
            is_scout_map_enabled: Default::default(),
            scout_map: Default::default(),
            final_battle_royale_position: Default::default(),
            sharing_is_caring: Default::default(),
            is_first_update: Default::default(),
            d3_kt_military_unit_built: Default::default(),
            marker: *b"\x0b",
            temp: Default::default(),
            tribe_main_decision_ai_module: Default::default(),
            using_xs: Default::default(),
            bxs_runtime: Default::default(),
            unknown_68_9: Default::default(),
            end_marker: *b"\x0b",
            unknown_68_9_end: Default::default(),
        }
    }
}

/// Read by `FUN_141282780` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct RgeVisibleMap {
    /// game: `widthValue`
    /// read at 0x1412827e6; named by the save's write of this member at 0x14128661e
    pub width_value: i32,
    /// game: `heightValue`
    /// read at 0x141282884; named by the save's write of this member at 0x1412867bf
    pub height_value: i32,
    /// game: `numberTilesExploredValue`
    /// read at 0x14128292d; named by the save's write of this member at 0x141286961
    pub number_tiles_explored_value: i32,
    /// game: `player->getId()`
    /// read at 0x1412829a8; named by the save's write in the same place (0x1412865c0, write at 0x141286b11)
    pub player_get_id: u16,
    /// HD RGE_Visible_Map::visible_map (int16 per tile)
    #[br(if(!((width_value < 1) || (height_value < 1))), count = (width_value.max(0) as usize) * (height_value.max(0) as usize))]
    #[bw(assert(visible_map.as_ref().is_none_or(|v| v.len() == ((*width_value).max(0) as usize) * ((*height_value).max(0) as usize))))]
    #[bw(assert(visible_map.is_some() == (!(((*width_value) < 1) || ((*height_value) < 1)))))]
    pub visible_map: Option<Vec<i16>>,
}

/// Read by `FUN_141289120` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct VisibleResourceRec {
    /// `VISIBLE_RESOURCE_REC: Invalid struct ID` unless 0x56524543
    pub struct_id: u32,
    /// `Invalid struct version` unless 1
    pub struct_version: u32,
    /// HD VISIBLE_RESOURCE_REC::object_id, stored at +0xc
    pub object_id: i32,
    /// HD VISIBLE_RESOURCE_REC::distance, stored as a float at +0x10
    pub distance: f32,
    /// HD VISIBLE_RESOURCE_REC::zone, stored at +0x14
    pub zone: u8,
    /// HD VISIBLE_RESOURCE_REC::pos_x, stored as a float at +0x18
    pub pos_x: f32,
    /// HD VISIBLE_RESOURCE_REC::pos_y, stored as a float at +0x1c
    pub pos_y: f32,
}

impl Default for VisibleResourceRec {
    fn default() -> Self {
        Self {
            struct_id: 1448232259,
            struct_version: 1,
            object_id: Default::default(),
            distance: Default::default(),
            zone: Default::default(),
            pos_x: Default::default(),
            pos_y: Default::default(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct VisibleResourceListSize {
    /// HD Visible_Resource_Manager::VR_ListSize\[i\]
    pub vr_list_size: i32,
    /// HD Visible_Resource_Manager::VR_ListUsed\[i\]
    pub vr_list_used: i32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, vr_list_used: i32))]
pub struct VisibleResourceList {
    /// unnamed in the binary
    /// read by 0x141289120
    #[br(count = vr_list_used.max(0) as usize, args { inner: (ver,) })]
    pub visible_resource_rec: Vec<VisibleResourceRec>,
}

/// Read by `FUN_141287720` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct VisibleResourceManager {
    /// HD Visible_Resource_Manager::num_visible_resource_lists
    pub num_visible_resource_lists: i32,
    /// size and used count per list
    #[br(if(!(num_visible_resource_lists < 1) && num_visible_resource_lists > 0), count = num_visible_resource_lists.max(0) as usize)]
    #[bw(assert(list_sizes.as_ref().is_none_or(|v| v.len() == (*num_visible_resource_lists).max(0) as usize)))]
    #[bw(assert(list_sizes.is_some() == (!((*num_visible_resource_lists) < 1) && (*num_visible_resource_lists) > 0)))]
    pub list_sizes: Option<Vec<VisibleResourceListSize>>,
    /// the used records per list
    #[br(if(!(num_visible_resource_lists < 1) && num_visible_resource_lists > 0), parse_with = binrw::helpers::args_iter(list_sizes.iter().flatten().map(|sizes| sizes.vr_list_used.max(0)).map(|value| (ver, value as i32,)).collect::<Vec<_>>()))]
    #[bw(assert(lists.as_ref().is_none_or(|lists| lists.len() == list_sizes.iter().flatten().count() && lists.iter().zip(list_sizes.iter().flatten()).all(|(l, s)| l.visible_resource_rec.len() == s.vr_list_used.max(0) as usize))))]
    #[bw(assert(lists.is_some() == (!((*num_visible_resource_lists) < 1) && (*num_visible_resource_lists) > 0)))]
    pub lists: Option<Vec<VisibleResourceList>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct PlayerMaster {
    #[serde(skip_serializing)]
    pub unknown_before_master_kind: [u8; 1],
    /// game: `obj_type`
    /// the type the master factory (param_5) switches on
    pub master_kind: u8,
    /// unnamed in the binary
    /// read by 0x14162bef0
    #[br(args(ver, master_kind))]
    #[bw(args(ver, (*master_kind)))]
    pub master: Master,
    /// unnamed in the binary
    /// the entry's closing marker
    pub end_marker: [u8; 1],
}

/// Read by `FUN_1416267a0` (`WorldPlayer.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct PlayerObjects {
    #[serde(skip_serializing)]
    pub unknown_before_master_object_num: [u8; 1],
    /// game: `master_object_num`
    /// read at 0x1416269ed
    pub master_object_num: i32,
    /// one flag per master; the loop below reads the enabled ones
    #[br(count = master_object_num.max(0) as usize)]
    #[bw(assert(enabled.len() == (*master_object_num).max(0) as usize))]
    pub enabled: Vec<u32>,
    /// unnamed in the binary
    /// a marker the game checks
    #[br(if(!(master_object_num < 1)))]
    #[bw(assert(marker.is_some() == (!((*master_object_num) < 1))))]
    pub marker: Option<[u8; 1]>,
    /// an enabled master: marker, type, the master, marker
    #[br(if(!(master_object_num < 1) && master_object_num > 0), count = enabled.iter().filter(|&&flag| flag != 0).count() as usize, args { inner: (ver,) })]
    #[bw(assert(masters.as_ref().is_none_or(|v| v.len() == (*enabled).iter().filter(|&& flag| flag != 0).count() as usize)))]
    #[bw(assert(masters.is_some() == (!((*master_object_num) < 1) && (*master_object_num) > 0)))]
    #[bw(args(ver))]
    pub masters: Option<Vec<PlayerMaster>>,
    #[serde(skip_serializing)]
    pub unknown_before_rge_visible_map: [u8; 1],
    /// unnamed in the binary
    /// read by 0x141282780
    #[br(args(ver))]
    pub rge_visible_map: RgeVisibleMap,
    /// unnamed in the binary
    /// read by 0x141287720
    #[br(args(ver))]
    pub visible_resource_manager: VisibleResourceManager,
    #[serde(skip_serializing)]
    pub unknown_before_objects: [u8; 1],
    /// HD RGE_Player::objects, the live objects
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub objects: ObjectList,
    #[serde(skip_serializing)]
    pub unknown_before_sleeping_objects: [u8; 1],
    /// HD RGE_Player::sleeping_objects
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub sleeping_objects: ObjectList,
    #[serde(skip_serializing)]
    pub unknown_before_doppleganger_objects: [u8; 1],
    /// HD RGE_Player::doppleganger_objects
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub doppleganger_objects: ObjectList,
    #[serde(skip_serializing)]
    pub unknown_before_have_stat_modifiers: [u8; 1],
    /// game: `&haveStatModifiers`
    /// helper 0x140ccd170
    pub have_stat_modifiers: u8,
    /// game: `&mStatModifiers->mWorkRate`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_work_rate.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_work_rate: Option<f32>,
    /// game: `&mStatModifiers->mCarryCapacity`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_carry_capacity.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_carry_capacity: Option<f32>,
    /// game: `&mStatModifiers->mStartingResources`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_starting_resources.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_starting_resources: Option<f32>,
    /// game: `&mStatModifiers->mVillagerHP`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_villager_hp.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_villager_hp: Option<f32>,
    /// game: `&mStatModifiers->mBuildingHP`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_building_hp.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_building_hp: Option<f32>,
    /// game: `&mStatModifiers->mCounterUnitDamage`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_counter_unit_damage.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_counter_unit_damage: Option<f32>,
    /// game: `&mStatModifiers->mMilitaryBuildingWorkRate`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_military_building_work_rate.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_military_building_work_rate: Option<f32>,
    /// game: `&mStatModifiers->mArmor`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_armor.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_armor: Option<f32>,
    /// game: `&mStatModifiers->mHeroRegenerationRate`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_hero_regeneration_rate.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_hero_regeneration_rate: Option<f32>,
    /// game: `&mStatModifiers->mMonkConvertRate`
    /// helper 0x140a91160
    #[br(if(!(have_stat_modifiers == 0)))]
    #[bw(assert(stat_modifiers_monk_convert_rate.is_some() == (!((*have_stat_modifiers) == 0))))]
    pub stat_modifiers_monk_convert_rate: Option<f32>,
    #[serde(skip_serializing)]
    pub unknown_before_preset_mask: [u8; 1],
    /// game: `&presetMask`
    /// helper 0x140b4b760
    pub preset_mask: u32,
    /// game: `&activePreset`
    /// helper 0x140a91060
    pub active_preset: i32,
    /// game: `&autoFarms`
    /// helper 0x140ccd170
    pub auto_farms: u8,
    /// game: `&wood`
    /// helper 0x140a91060
    pub wood: i32,
    /// game: `&food`
    /// helper 0x140a91060
    pub food: i32,
    /// game: `&gold`
    /// helper 0x140a91060
    pub gold: i32,
    /// game: `&stone`
    /// helper 0x140a91060
    pub stone: i32,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 1],
}

/// Read by `FUN_14167b2d0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32, num_players: usize))]
#[bw(import(ver: u32, build: u32, num_players: usize))]
pub struct ScenarioEditorPhantomPlayer {
    /// read by 0x141681e80
    #[br(args(ver, build, num_players))]
    #[bw(args(ver, build, num_players))]
    pub world_player_scenario_editor_phantom: WorldPlayer,
    /// unnamed in the binary
    /// read by 0x1416267a0
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub player_objects: PlayerObjects,
}

/// Read by `FUN_14167aca0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32, num_players: usize))]
#[bw(import(ver: u32, build: u32, num_players: usize))]
pub struct HumanOrCoopPlayer {
    /// read by 0x141681d10
    #[br(args(ver, build, num_players))]
    #[bw(args(ver, build, num_players))]
    pub world_player_human_or_coop: WorldPlayer,
    /// unnamed in the binary
    /// read by 0x1416267a0
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub player_objects: PlayerObjects,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct WorldPlayerGaiaEntry1 {
    /// game: `(creatures[index].growth_rate)`
    /// read at 0x14167c329; named by the save's write in the same place (0x14167fc40, write at 0x141680176)
    pub creatures_growth_rate: u32,
    /// game: `(creatures[index].remainder)`
    /// read at 0x14167c3db; named by the save's write in the same place (0x14167fc40, write at 0x14168020b)
    pub creatures_remainder: u32,
    /// game: `(creatures[index].max)`
    /// read at 0x14167c491; named by the save's write in the same place (0x14167fc40, write at 0x1416802a0)
    pub creatures_max: u32,
}

/// Read by `FUN_14167be80` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32, num_players: usize))]
#[bw(import(ver: u32, build: u32, num_players: usize))]
pub struct WorldPlayerGaia {
    /// read by 0x1415f1160
    #[br(args(ver, build, num_players))]
    #[bw(args(ver, build, num_players))]
    pub world_player: WorldPlayer,
    /// game: `update_time`
    /// read at 0x14167c082; named by the save's write of this member at 0x14167fe2e
    pub update_time: f32,
    /// game: `update_nature`
    /// read at 0x14167c117; named by the save's write of this member at 0x14167ffbd
    pub update_nature: i32,
    /// game: `creatures`
    /// a loop of 3 reads; named by the save's write in the same place (0x14167fc40)
    pub creatures: [WorldPlayerGaiaEntry1; 5],
    /// game: `(mNextWolfAttackUpdateTime)`
    /// read at 0x14167c57b; named by the save's write in the same place (0x14167fc40, write at 0x14168033e)
    pub next_wolf_attack_update_time: u32,
    /// game: `(mWolfAttackUpdateInterval)`
    /// read at 0x14167c616; named by the save's write in the same place (0x14167fc40, write at 0x1416804dd)
    pub wolf_attack_update_interval: u32,
    /// game: `(mWolfAttackStopTime)`
    /// read at 0x14167c68c; named by the save's write in the same place (0x14167fc40, write at 0x14168067d)
    pub wolf_attack_stop_time: u32,
    /// game: `(mMinVillagerDistance)`
    /// read at 0x14167c702; named by the save's write in the same place (0x14167fc40, write at 0x141680813)
    pub min_villager_distance: u32,
    /// game: `mTcPositionX`
    /// read at 0x14167c778; named by the save's write in the same place (0x14167fc40, write at 0x1416809b2)
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub tc_position_x: [u8; 36],
    /// game: `mTcPositionY`
    /// read at 0x14167c7ee; named by the save's write in the same place (0x14167fc40, write at 0x141680b60)
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub tc_position_y: [u8; 36],
    /// game: `mWolfCurrentPlayer`
    /// read at 0x14167c89e; named by the save's write in the same place (0x14167fc40, write at 0x141680d21)
    pub wolf_current_player: u32,
    /// game: `mWolfCurrentVillagerList`
    /// read at 0x14167c914; named by the save's write in the same place (0x14167fc40, write at 0x141680ed0)
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub wolf_current_villager_list: [u8; 40],
    /// game: `mWolfCurrentVillager`
    /// read at 0x14167c989; named by the save's write in the same place (0x14167fc40, write at 0x14168109e)
    pub wolf_current_villager: u32,
    /// game: `mWolfVillagerCount`
    /// read at 0x14167c9ff; named by the save's write in the same place (0x14167fc40, write at 0x14168124e)
    pub wolf_villager_count: u32,
    /// game: `mWolfList`
    /// read at 0x14167ca75; named by the save's write in the same place (0x14167fc40, write at 0x1416813fe)
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub wolf_list: [u8; 200],
    /// game: `mCurrentWolf`
    /// read at 0x14167caea; named by the save's write in the same place (0x14167fc40, write at 0x1416815ce)
    pub current_wolf: u32,
    /// game: `mWolfCount`
    /// read at 0x14167cb5d; named by the save's write in the same place (0x14167fc40, write at 0x14168177e)
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub wolf_count: [u8; 40],
}

impl Default for WorldPlayerGaia {
    fn default() -> Self {
        Self {
            world_player: Default::default(),
            update_time: Default::default(),
            update_nature: Default::default(),
            creatures: Default::default(),
            next_wolf_attack_update_time: Default::default(),
            wolf_attack_update_interval: Default::default(),
            wolf_attack_stop_time: Default::default(),
            min_villager_distance: Default::default(),
            tc_position_x: [Default::default(); 36],
            tc_position_y: [Default::default(); 36],
            wolf_current_player: Default::default(),
            wolf_current_villager_list: [Default::default(); 40],
            wolf_current_villager: Default::default(),
            wolf_villager_count: Default::default(),
            wolf_list: [Default::default(); 200],
            current_wolf: Default::default(),
            wolf_count: [Default::default(); 40],
        }
    }
}

/// Read by `FUN_14167a670` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32, num_players: usize))]
#[bw(import(ver: u32, build: u32, num_players: usize))]
pub struct GaiaPlayer {
    /// read by 0x14167be80
    #[br(args(ver, build, num_players))]
    #[bw(args(ver, build, num_players))]
    pub world_player_gaia: WorldPlayerGaia,
    /// unnamed in the binary
    /// read by 0x1416267a0
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub player_objects: PlayerObjects,
}

/// Read by `FUN_14167a040` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32, num_players: usize))]
#[bw(import(ver: u32, build: u32, num_players: usize))]
pub struct ComputerPlayer {
    /// read by 0x141677a40
    #[br(args(ver, build, num_players))]
    #[bw(args(ver, build, num_players))]
    pub world_player_computer: WorldPlayer,
    /// unnamed in the binary
    /// read by 0x1416267a0
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub player_objects: PlayerObjects,
}

/// Read by `FUN_14167b900` (`WorldPlayerFactory.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32, num_players: usize))]
#[bw(import(ver: u32, build: u32, num_players: usize))]
pub struct Player {
    /// game: `&type`
    /// helper 0x1415073f0
    pub kind: u8,
    /// unnamed in the binary
    /// read by 0x14167b2d0; the creator FUN_141679be0 registers for the type; its vtable slot 1 constructs the player
    #[br(if(kind == 0), args(ver, build, num_players))]
    #[bw(assert(scenario_editor_phantom_player.is_some() == ((*kind) == 0)))]
    #[bw(args(ver, build, num_players))]
    pub scenario_editor_phantom_player: Option<Box<ScenarioEditorPhantomPlayer>>,
    /// unnamed in the binary
    /// read by 0x14167aca0; the creator FUN_141679be0 registers for the type; its vtable slot 1 constructs the player
    #[br(if(kind == 1), args(ver, build, num_players))]
    #[bw(assert(human_or_coop_player.is_some() == ((*kind) == 1)))]
    #[bw(args(ver, build, num_players))]
    pub human_or_coop_player: Option<Box<HumanOrCoopPlayer>>,
    /// unnamed in the binary
    /// read by 0x14167a670; the creator FUN_141679be0 registers for the type; its vtable slot 1 constructs the player
    #[br(if(kind == 2), args(ver, build, num_players))]
    #[bw(assert(gaia_player.is_some() == ((*kind) == 2)))]
    #[bw(args(ver, build, num_players))]
    pub gaia_player: Option<Box<GaiaPlayer>>,
    /// unnamed in the binary
    /// read by 0x14167a040; the creator FUN_141679be0 registers for the type; its vtable slot 1 constructs the player
    #[br(if(kind == 3), args(ver, build, num_players))]
    #[bw(assert(computer_player.is_some() == ((*kind) == 3)))]
    #[bw(args(ver, build, num_players))]
    pub computer_player: Option<Box<ComputerPlayer>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct SavedView {
    /// HD RGE_View_Stack entry, first float
    pub x: f32,
    /// HD RGE_View_Stack entry, second float
    pub y: f32,
}

/// Read by `FUN_14163e970` (`WorldPlayerBase.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct WorldPlayerBase {
    #[serde(skip_serializing)]
    pub unknown_before_relation: [u8; 1],
    /// game: `&relation`
    /// read at 0x14163f09e
    #[br(count = num_players)]
    #[bw(assert(relation.len() == num_players))]
    pub relation: Vec<u8>,
    /// HD RGE_Player::unitDiplomacy (int32 per player)
    #[br(count = num_players)]
    #[bw(assert(unit_diplomacy.len() == num_players))]
    pub unit_diplomacy: Vec<i32>,
    /// game: `allied_LOS_Enable`
    /// read at 0x14163f391; named by the save's write of this member at 0x14166c02a
    pub allied_los_enable: u32,
    /// game: `allied_victory`
    /// read at 0x14163f42e; named by the save's write of this member at 0x14166c1dc
    pub allied_victory: u8,
    /// HD RGE_Player::name (char*)
    pub name: LenString16,
    #[serde(skip_serializing)]
    pub unknown_before_attribute_num: [u8; 1],
    /// HD RGE_Player::attribute_num (int32), counts the attributes
    pub attribute_num: i32,
    /// unnamed in the binary
    /// a marker the game checks
    pub marker: [u8; 1],
    /// HD RGE_Player::attributes (float*)
    #[br(count = attribute_num.max(0) as usize)]
    #[bw(assert(attributes.len() == (*attribute_num).max(0) as usize))]
    pub attributes: Vec<f32>,
    /// a second attribute array of DE (save > 0x140f5b), unnamed
    #[br(count = attribute_num.max(0) as usize)]
    #[bw(assert(attributes_2.len() == (*attribute_num).max(0) as usize))]
    pub attributes_2: Vec<u32>,
    #[serde(skip_serializing)]
    pub unknown_before_view_x: [u8; 1],
    /// game: `view_x`
    /// read at 0x1416406ee; named by the save's write of this member at 0x14166cd1e
    pub view_x: f32,
    /// game: `view_y`
    /// read at 0x14164072e; named by the save's write of this member at 0x14166ce6b
    pub view_y: f32,
    /// game: `view_stack_size`
    /// read at 0x14164078f; named by the save's write of this member at 0x14166cfbd
    pub view_stack_size: i32,
    /// HD RGE_Player::view_stack: (x, y) per saved view
    #[br(if((1..=10).contains(&view_stack_size)), count = view_stack_size.max(0) as usize)]
    #[bw(assert(views.as_ref().is_none_or(|v| v.len() == (*view_stack_size).max(0) as usize)))]
    #[bw(assert(views.is_some() == ((1..=10).contains(view_stack_size))))]
    pub views: Option<Vec<SavedView>>,
    /// game: `map_x`
    /// read at 0x1416408b4; named by the save's write of this member at 0x14166d212
    pub map_x: i16,
    /// game: `map_y`
    /// read at 0x1416408f4; named by the save's write of this member at 0x14166d54b
    pub map_y: i16,
    /// game: `culture`
    /// read at 0x141640934; named by the save's write of this member at 0x14166d69d
    pub culture: u8,
    /// From 67 the civilization is saved by name (e.g. `KHITANS-CIV`) instead of `civ_id`.
    #[br(if(ver >= SAVE_67))]
    #[bw(assert(civ_name.is_some() == (ver >= SAVE_67)))]
    pub civ_name: Option<SigString>,
    /// game: `&civId`
    /// helper 0x14163c630
    #[br(if(ver < SAVE_67))]
    #[bw(assert(civ_id.is_some() == (ver < SAVE_67)))]
    pub civ_id: Option<u8>,
    /// game: `&mEquippedSkins`
    /// helper 0x140d46ce0
    pub equipped_skins: LenVec32<i64>,
    /// game: `game_status`
    /// read at 0x141640ab5; named by the save's write of this member at 0x14166db4c
    pub game_status: u8,
    /// HD RGE_Player::resigned (uchar), culture + 3
    pub resigned: u8,
    #[serde(skip_serializing)]
    pub unknown_before_color_table_id: [u8; 1],
    /// game: `&colorTableId`
    /// helper 0x140c94e10
    pub color_table_id: u8,
    #[serde(skip_serializing)]
    pub unknown_before_pathing_attempt_cap_value: [u8; 1],
    /// game: `pathingAttemptCapValue`
    /// read at 0x141640c43; named by the save's write of this member at 0x14166e040
    pub pathing_attempt_cap_value: i32,
    /// game: `pathingDelayCapValue`
    /// read at 0x141640c83; named by the save's write of this member at 0x14166e18b
    pub pathing_delay_cap_value: i32,
    /// game: `count`
    /// read at 0x141640e51; named by the save's write in the same place (0x14166b820, write at 0x14166e2e6)
    pub count: i32,
    /// game: `mStartingScouts[i]`
    /// read at 0x141640eaa; named by the save's write in the same place (0x14166b820, write at 0x14166e44f)
    #[br(count = count.max(0) as usize)]
    #[bw(assert(starting_scouts.len() == (*count).max(0) as usize))]
    pub starting_scouts: Vec<u32>,
    /// game: `mLineRatio`
    /// read at 0x1416416b5; named by the save's write of this member at 0x14166e4bc
    pub line_ratio: i32,
    /// game: `mColumnRatio`
    /// read at 0x1416416f5; named by the save's write of this member at 0x14166e69b
    pub column_ratio: i32,
    /// game: `mMinColumnDistance`
    /// read at 0x141641735; named by the save's write of this member at 0x14166e7ed
    pub min_column_distance: i32,
    /// game: `mColumnToLineDistance`
    /// read at 0x141641775; named by the save's write of this member at 0x14166e93b
    pub column_to_line_distance: i32,
    /// game: `mAutoFormations`
    /// read at 0x1416417b5; named by the save's write of this member at 0x14166ea8d
    pub auto_formations: i32,
    /// game: `mFormationInfluenceDistance`
    /// read at 0x1416417f5; named by the save's write of this member at 0x14166ebde
    pub formation_influence_distance: f32,
    /// game: `mBreakAutoFormationsBySpeed`
    /// read at 0x141641841; named by the save's write of this member at 0x14166ed2d
    pub break_auto_formations_by_speed: u32,
    /// HD RGE_Player::pendingDebit (float x 4), after mBreakAutoFormationsBySpeed
    pub pending_debit: [f32; 4],
    /// HD RGE_Player::escrow (float x 4)
    pub escrow: [f32; 4],
    /// HD RGE_Player::escrowPercentage (float x 4)
    pub escrow_percentage: [f32; 4],
    /// game: `map_scroll_vector_x`
    /// read at 0x14164195a; named by the save's write of this member at 0x14166f1d0
    pub map_scroll_vector_x: f32,
    /// game: `map_scroll_vector_y`
    /// read at 0x14164199a; named by the save's write of this member at 0x14166f283
    pub map_scroll_vector_y: f32,
    /// game: `map_scroll_end_x`
    /// read at 0x1416419da; named by the save's write of this member at 0x14166f336
    pub map_scroll_end_x: f32,
    /// game: `map_scroll_end_y`
    /// read at 0x141641a1a; named by the save's write of this member at 0x14166f3e9
    pub map_scroll_end_y: f32,
    /// game: `map_scroll_start_x`
    /// read at 0x141641a5a; named by the save's write of this member at 0x14166f49c
    pub map_scroll_start_x: f32,
    /// game: `map_scroll_start_y`
    /// read at 0x141641a9a; named by the save's write of this member at 0x14166f54f
    pub map_scroll_start_y: f32,
    /// game: `map_scroll_total_distance`
    /// read at 0x141641ada; named by the save's write of this member at 0x14166f602
    pub map_scroll_total_distance: f32,
    /// game: `map_scroll_distance`
    /// read at 0x141641b1a; named by the save's write of this member at 0x14166f6b5
    pub map_scroll_distance: f32,
    /// game: `mMapScrollInSeconds`
    /// read at 0x141641b70; named by the save's write of this member at 0x14166f768
    pub map_scroll_in_seconds: i32,
    /// game: `easiest_reaction_percentage`
    /// read at 0x141641bc1; named by the save's write of this member at 0x14166f81b
    pub easiest_reaction_percentage: i32,
    /// game: `easier_reaction_percentage`
    /// read at 0x141641c01; named by the save's write of this member at 0x14166f8ce
    pub easier_reaction_percentage: i32,
    /// game: `task_ungrouped_soldiers`
    /// read at 0x141641c41; named by the save's write of this member at 0x14166f981
    pub task_ungrouped_soldiers: u8,
    /// game: `may_attack_walls`
    /// read at 0x141641c92; named by the save's write of this member at 0x14166fa34
    pub may_attack_walls: u8,
    /// game: `livestock_only_to_tc`
    /// read at 0x141641cd2; named by the save's write of this member at 0x14166fae7
    pub livestock_only_to_tc: u8,
    /// game: `&disable_build_help`
    /// helper 0x140ccd170
    pub disable_build_help: u8,
    /// game: `&local_targeting_mode`
    /// helper 0x140a91060
    pub local_targeting_mode: i32,
    /// game: `&targeting_factor_scalar`
    /// helper 0x140a91060
    pub targeting_factor_scalar: i32,
    /// game: `&tradeAttackEvasion`
    /// helper 0x140ccd170
    pub trade_attack_evasion: u8,
    /// game: `&mVillagerAttackReset`
    /// helper 0x140ccd170
    pub villager_attack_reset: u8,
    /// game: `&boarLureDestination`
    /// helper 0x140c94e10
    pub boar_lure_destination: u8,
    /// game: `&mAttackMoveMaxDistance`
    /// helper 0x140a91060
    pub attack_move_max_distance: i32,
    /// game: `&stringId`
    /// helper 0x140a91060
    pub string_id: i32,
    /// game: `string`
    /// helper 0x140932fa0; named by the save's write in the same place (0x14166b820, write at 0x141670168)
    pub string: LenString32,
    /// game: `&mNameMode`
    /// helper 0x14163caf0
    pub name_mode: i32,
    /// game: `active_selection_count`
    /// read at 0x14164214f; named by the save's write of this member at 0x1416702e5
    pub active_selection_count: i32,
    /// game: `(selected_obj->id)`
    /// read at 0x1416421a4; named by the save's write in the same place (0x14166b820, write at 0x1416703b6)
    #[br(if(active_selection_count > 0))]
    #[bw(assert(selected_obj_id.is_some() == ((*active_selection_count) > 0)))]
    pub selected_obj_id: Option<u32>,
    /// game: `selected_object_properties`
    /// read at 0x1416421f2; named by the save's write of this member at 0x141670475
    #[br(if(active_selection_count > 0))]
    #[bw(assert(selected_object_properties.is_some() == ((*active_selection_count) > 0)))]
    pub selected_object_properties: Option<u32>,
    /// game: `temp_int`
    /// read at 0x14164224a; named by the save's write in the same place (0x14166b820, write at 0x1416705a2)
    #[br(count = active_selection_count.max(0) as usize)]
    #[bw(assert(temp_int.len() == (*active_selection_count).max(0) as usize))]
    pub temp_int: Vec<u32>,
    /// game: `&preferredTradeDistance`
    /// helper 0x140a91160
    pub preferred_trade_distance: f32,
    /// game: `&disableTowerPriority`
    /// helper 0x140ccd170
    pub disable_tower_priority: u8,
    /// game: `&mMoreTechsMode`
    /// helper 0x140ccd170
    pub more_techs_mode: u8,
    /// game: `&mGaiaCiv`
    /// helper 0x1412ceaf0
    pub gaia_civ: i32,
    /// game: `&mDisableVillagerGarrison`
    /// helper 0x140a91060
    pub disable_villager_garrison: i32,
    /// game: `&mAllowSerjeantBuilding`
    /// helper 0x140ccd170
    pub allow_serjeant_building: u8,
    /// game: `&mAllowCapturingGaiaUnits`
    /// helper 0x140ccd170
    pub allow_capturing_gaia_units: u8,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 1],
}
