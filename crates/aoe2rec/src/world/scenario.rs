//! The scenario: victory conditions, scenario players, disabled techs and units.

use super::shapes::{LenString16, SigString};
use super::SAVE_66_6;
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct RgeVictoryConditionsEntry1 {
    /// game: `(temp->command)`
    /// read at 0x1414e6812; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0654)
    pub temp_command: u8,
    /// game: `(temp->obj_type)`
    /// read at 0x1414e68cf; named by the save's write in the same place (0x1414f00b0, write at 0x1414f06df)
    pub temp_obj_kind: u32,
    /// game: `(target_player)`
    /// read at 0x1414e698a; named by the save's write in the same place (0x1414f00b0, write at 0x1414f076b)
    pub target_player: u32,
    /// game: `(temp->x0)`
    /// read at 0x1414e6a4a; named by the save's write in the same place (0x1414f00b0, write at 0x1414f07f6)
    pub temp_x0: u32,
    /// game: `(temp->y0)`
    /// read at 0x1414e6b0a; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0881)
    pub temp_y0: u32,
    /// game: `(temp->x1)`
    /// read at 0x1414e6bca; named by the save's write in the same place (0x1414f00b0, write at 0x1414f090c)
    pub temp_x1: u32,
    /// game: `(temp->y1)`
    /// read at 0x1414e6c8a; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0997)
    pub temp_y1: u32,
    /// game: `(temp->number)`
    /// read at 0x1414e6d4a; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0a22)
    pub temp_number: u32,
    /// game: `(temp->count)`
    /// read at 0x1414e6e0c; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0aad)
    pub temp_count: u32,
    /// game: `(this_obj)`
    /// read at 0x1414e6ec9; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0b39)
    pub this_obj: u32,
    /// game: `(target_obj)`
    /// read at 0x1414e6f86; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0bc5)
    pub target_obj: u32,
    /// game: `(temp->victory_group)`
    /// read at 0x1414e7048; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0c44)
    pub temp_victory_group: u8,
    /// game: `(temp->ally_flag)`
    /// read at 0x1414e710a; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0cba)
    pub temp_ally_flag: u8,
    /// game: `(temp->state)`
    /// read at 0x1414e71cc; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0d2d)
    pub temp_state: u8,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct RgeVictoryConditionsEntry2 {
    /// game: `(point_temp->command)`
    /// read at 0x1414e779b; named by the save's write in the same place (0x1414f00b0, write at 0x1414f247e)
    pub point_temp_command: u8,
    /// game: `(point_temp->state)`
    /// read at 0x1414e7857; named by the save's write in the same place (0x1414f00b0, write at 0x1414f24de)
    pub point_temp_state: u8,
    /// game: `(point_temp->attribute)`
    /// read at 0x1414e7917; named by the save's write in the same place (0x1414f00b0, write at 0x1414f253e)
    pub point_temp_attribute: u32,
    /// game: `(point_temp->amount)`
    /// read at 0x1414e79d7; named by the save's write in the same place (0x1414f00b0, write at 0x1414f259e)
    pub point_temp_amount: u32,
    /// game: `(point_temp->points)`
    /// read at 0x1414e7a9c; named by the save's write in the same place (0x1414f00b0, write at 0x1414f25fe)
    pub point_temp_points: u32,
    /// game: `(point_temp->curr_points)`
    /// read at 0x1414e7b53; named by the save's write in the same place (0x1414f00b0, write at 0x1414f265e)
    pub point_temp_curr_points: u32,
    /// game: `(point_temp->id)`
    /// read at 0x1414e7c11; named by the save's write in the same place (0x1414f00b0, write at 0x1414f26be)
    pub point_temp_id: u8,
    /// game: `(point_temp->group)`
    /// read at 0x1414e7d42; named by the save's write in the same place (0x1414f00b0, write at 0x1414f271e)
    pub point_temp_group: u8,
    /// game: `(point_temp->curr_attribute_amount)`
    /// read at 0x1414e7dfb; named by the save's write in the same place (0x1414f00b0, write at 0x1414f277e)
    pub point_temp_curr_attribute_amount: u32,
    /// game: `(point_temp->attribute1)`
    /// read at 0x1414e7f19; named by the save's write in the same place (0x1414f00b0, write at 0x1414f27de)
    pub point_temp_attribute1: u32,
    /// game: `(point_temp->curr_attribute_amount1)`
    /// read at 0x1414e7fd6; named by the save's write in the same place (0x1414f00b0, write at 0x1414f283e)
    pub point_temp_curr_attribute_amount1: u32,
}

/// Read by `FUN_1414e6270` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct RgeVictoryConditions {
    /// the victory conditions' version (a float)
    pub version: f32,
    /// game: `list_num`
    /// read at 0x1414e664a; named by the save's write in the same place (0x1414f00b0, write at 0x1414f02bd)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(list.len()))]
    list_num: u32,
    /// game: `victory`
    /// read at 0x1414e66f4; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0451)
    pub victory: u8,
    /// a loop of 14 reads; named after its count `list_num`
    #[br(count = list_num as usize)]
    pub list: Vec<RgeVictoryConditionsEntry1>,
    /// game: `temp0`
    /// read at 0x1414e745b; named by the save's write in the same place (0x1414f00b0, write at 0x1414f0dfd)
    pub temp0: u32,
    /// game: `point_list_num`
    /// read at 0x1414e7557; named by the save's write in the same place (0x1414f00b0, write at 0x1414f1f70)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(point_temp.len()))]
    point_list_num: u32,
    /// game: `starting_points`
    /// read at 0x1414e760f; named by the save's write in the same place (0x1414f00b0, write at 0x1414f2125)
    pub starting_points: u32,
    /// game: `starting_group`
    /// read at 0x1414e768a; named by the save's write in the same place (0x1414f00b0, write at 0x1414f22e3)
    pub starting_group: u32,
    /// game: `point_temp`
    /// a loop of 11 reads; named by the save's write in the same place (0x1414f00b0)
    #[br(count = point_list_num as usize)]
    pub point_temp: Vec<RgeVictoryConditionsEntry2>,
}

impl Default for RgeVictoryConditions {
    fn default() -> Self {
        Self {
            version: 2.1,
            victory: Default::default(),
            list: Default::default(),
            temp0: Default::default(),
            starting_points: Default::default(),
            starting_group: Default::default(),
            point_temp: Default::default(),
        }
    }
}

/// Read by `FUN_1408d0450` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct PictureSize {
    /// game: `&width`
    /// read at 0x1408d04c9
    pub width: u32,
    /// game: `&height`
    /// read at 0x1408d0715
    pub height: u32,
}

/// Read by `FUN_1408d0e80` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Picture {
    /// game: `&version`
    /// read at 0x1408d0ef2
    pub version: u32,
    /// game: `&picSize`
    /// read by 0x1408d0450
    #[br(args(ver))]
    pub pic_size: PictureSize,
    /// game: `&orientation`
    /// read at 0x1408d13a6
    pub orientation: u16,
}

#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
pub struct BaseScenarioEntry1 {
    /// game: `playerName`
    /// helper 0x140938490
    #[br(count = 256)]
    #[bw(assert(player_name.len() == 256))]
    #[serde(serialize_with = "super::shapes::serialize_buffer_text")]
    pub player_name: Vec<u8>,
}

impl Default for BaseScenarioEntry1 {
    fn default() -> Self {
        Self {
            player_name: vec![Default::default(); 256],
        }
    }
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct BaseScenarioEntry2 {
    /// game: `&mPlayerActiveArray[i]`
    /// read at 0x140ca758f
    pub player_active_array: u32,
    /// game: `&mPlayerType[i]`
    /// read at 0x140ca7abe
    pub player_kind: u32,
    /// game: `&mPlayerCivilization[i]`
    /// helper 0x140932010
    /// Before 66.6 the civilization is a u32 (`0x00010001` in the corpus).
    #[br(if(ver < SAVE_66_6))]
    #[bw(assert(player_civilization_old.is_some() == (ver < SAVE_66_6)))]
    pub player_civilization_old: Option<u32>,
    #[br(if(ver >= SAVE_66_6))]
    #[bw(assert(player_civilization.is_some() == (ver >= SAVE_66_6)))]
    pub player_civilization: Option<SigString>,
    /// game: `&mPlayerArchitecture[i]`
    /// helper 0x140932010
    /// Before 66.6 the architecture is a u32 (`0x00010001` in the corpus).
    #[br(if(ver < SAVE_66_6))]
    #[bw(assert(player_architecture_old.is_some() == (ver < SAVE_66_6)))]
    pub player_architecture_old: Option<u32>,
    #[br(if(ver >= SAVE_66_6))]
    #[bw(assert(player_architecture.is_some() == (ver >= SAVE_66_6)))]
    pub player_architecture: Option<SigString>,
    /// game: `&mPlayerPosture[i]`
    /// helper 0x140a91060
    pub player_posture: i32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BaseScenarioEntry3 {
    /// game: `&buildListFileSize`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(build_list_file_data.len()))]
    build_list_file_size: i32,
    /// game: `&cityPlanFileSize`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(city_plan_file_data.len()))]
    city_plan_file_size: i32,
    /// game: `&aiRulesFileSize`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(ai_rules_file_data.len()))]
    ai_rules_file_size: i32,
    /// game: `&mBuildListFileData[i][0]`
    /// helper 0x140c9ea30; named by the save's write in the same place (0x140cac1b0, write at 0x140cb09d3)
    #[br(count = build_list_file_size.max(0) as usize)]
    pub build_list_file_data: Vec<u8>,
    /// game: `&mCityPlanFileData[i][0]`
    /// helper 0x140c9ea30; named by the save's write in the same place (0x140cac1b0, write at 0x140cb0a57)
    #[br(count = city_plan_file_size.max(0) as usize)]
    pub city_plan_file_data: Vec<u8>,
    /// game: `&mAiRulesFileData[i][0]`
    /// helper 0x140c9ea30; named by the save's write in the same place (0x140cac1b0, write at 0x140cb0add)
    #[br(count = ai_rules_file_size.max(0) as usize)]
    pub ai_rules_file_data: Vec<u8>,
}

/// Read by `FUN_140ca6c50` (`BaseScenario.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct BaseScenario {
    /// game: `&Version`
    /// the scenario's version (a float) the load gates on
    pub version: f32,
    /// game: `&MaxPlayers`
    /// helper 0x140b4b760
    pub max_players: i32,
    /// game: `&GaiaPlayerIndex`
    /// read by 0x140ca5250, a routine of one read
    pub gaia_player_index: u32,
    /// a loop of 1 reads; named after its entries' only member (`playerName`)
    #[br(count = max_players.max(0) as usize)]
    #[bw(assert(player_name.len() == (*max_players).max(0) as usize))]
    pub player_name: Vec<BaseScenarioEntry1>,
    /// game: `&playerNameStringId`
    /// read by 0x140c949d0, a routine of one read
    #[br(count = max_players.max(0) as usize)]
    #[bw(assert(player_name_string_id.len() == (*max_players).max(0) as usize))]
    pub player_name_string_id: Vec<i32>,
    /// a loop of 5 reads; named by the words its entries' members share (`mPlayerActiveArray`, `mPlayerType`, `mPlayerCivilization`, `mPlayerArchitecture`, `mPlayerPosture`)
    #[br(count = max_players.max(0) as usize, args { inner: (ver,) })]
    #[bw(assert(player.len() == (*max_players).max(0) as usize))]
    #[bw(args(ver))]
    pub player: Vec<BaseScenarioEntry2>,
    /// game: `mPlayerCivLockArray.data()`
    /// helper 0x140c68f90
    #[br(count = max_players.max(0) as usize)]
    #[bw(assert(player_civ_lock_array.len() == (*max_players).max(0) as usize))]
    pub player_civ_lock_array: Vec<i32>,
    /// game: `mPlayerPersonalityLockArray.data()`
    /// helper 0x140c68f90
    #[br(count = max_players.max(0) as usize)]
    #[bw(assert(player_personality_lock_array.len() == (*max_players).max(0) as usize))]
    pub player_personality_lock_array: Vec<i32>,
    /// game: `&victory_conquest`
    /// helper 0x140c94e10
    pub victory_conquest: u8,
    /// game: `&list_num`
    /// helper 0x140a90f60
    pub list_num: i16,
    /// game: `&avail_id`
    /// helper 0x140a90f60
    pub avail_id: i16,
    /// game: `&old_time`
    /// helper 0x140a91160
    pub old_time: f32,
    /// game: `mScenarioName`
    /// helper 0x140934200
    pub scenario_name: LenString16,
    /// game: `mDescription.mStringId`
    /// read by 0x14087ba80, a routine of one read; the save writes it as part of `mDescription` in the same place (0x140cac1b0, write at 0x14087c233)
    pub description_string_id: u32,
    /// game: `mHints.mStringId`
    /// read by 0x14087ba80, a routine of one read; the save writes it as part of `mHints` in the same place (0x140cac1b0, write at 0x14087c233)
    pub hints_string_id: u32,
    /// game: `mWinMessage.mStringId`
    /// read by 0x14087ba80, a routine of one read; the save writes it as part of `mWinMessage` in the same place (0x140cac1b0, write at 0x14087c233)
    pub win_message_string_id: u32,
    /// game: `mLossMessage.mStringId`
    /// read by 0x14087ba80, a routine of one read; the save writes it as part of `mLossMessage` in the same place (0x140cac1b0, write at 0x14087c233)
    pub loss_message_string_id: u32,
    /// game: `mHistoricalNotes.mStringId`
    /// read by 0x14087ba80, a routine of one read; the save writes it as part of `mHistoricalNotes` in the same place (0x140cac1b0, write at 0x14087c233)
    pub historical_notes_string_id: u32,
    /// game: `mScoutMessage.mStringId`
    /// read by 0x14087ba80, a routine of one read; the save writes it as part of `mScoutMessage` in the same place (0x140cac1b0, write at 0x14087c233)
    pub scout_message_string_id: u32,
    /// game: `mDescription`
    /// read by 0x14087b840, a routine of one read
    pub description: LenString16,
    /// game: `mHints`
    /// read by 0x14087b840, a routine of one read
    pub hints: LenString16,
    /// game: `mWinMessage`
    /// read by 0x14087b840, a routine of one read
    pub win_message: LenString16,
    /// game: `mLossMessage`
    /// read by 0x14087b840, a routine of one read
    pub loss_message: LenString16,
    /// game: `mHistoricalNotes`
    /// read by 0x14087b840, a routine of one read
    pub historical_notes: LenString16,
    /// game: `mScoutMessage`
    /// read by 0x14087b840, a routine of one read
    pub scout_message: LenString16,
    /// game: `mPreGameMovieFileName`
    /// helper 0x140934200
    pub pre_game_movie_file_name: LenString16,
    /// game: `mWinMovieFileName`
    /// helper 0x140934200
    pub win_movie_file_name: LenString16,
    /// game: `mLossMovieFileName`
    /// helper 0x140934200
    pub loss_movie_file_name: LenString16,
    /// game: `mMissionBmpName`
    /// helper 0x140934200
    pub mission_bmp_name: LenString16,
    /// read by 0x1408d0e80; named by the save's write in the same place (0x140cac1b0)
    #[br(args(ver))]
    pub mupt_mission_picture: Picture,
    /// game: `mBuildListFileName[i]`
    /// helper 0x140934200; named by the save's write in the same place (0x140cac1b0, write at 0x140cafc54)
    #[br(count = max_players.max(0) as usize)]
    #[bw(assert(build_list_file_name.len() == (*max_players).max(0) as usize))]
    pub build_list_file_name: Vec<LenString16>,
    /// game: `mCityPlanFileName[i]`
    /// helper 0x140934200; named by the save's write in the same place (0x140cac1b0, write at 0x140cafcd0)
    #[br(count = max_players.max(0) as usize)]
    #[bw(assert(city_plan_file_name.len() == (*max_players).max(0) as usize))]
    pub city_plan_file_name: Vec<LenString16>,
    /// game: `mAiRulesFileName[i]`
    /// helper 0x140934200; named by the save's write in the same place (0x140cac1b0, write at 0x140cafd46)
    #[br(count = max_players.max(0) as usize)]
    #[bw(assert(ai_rules_file_name.len() == (*max_players).max(0) as usize))]
    pub ai_rules_file_name: Vec<LenString16>,
    /// a loop of 6 reads; named by the words its entries' members share (`mBuildListFileData`, `mCityPlanFileData`, `mAiRulesFileData`)
    #[br(count = max_players.max(0) as usize)]
    #[bw(assert(file_data.len() == (*max_players).max(0) as usize))]
    pub file_data: Vec<BaseScenarioEntry3>,
    /// game: `mAiRulesType.data()`
    /// helper 0x140c94660
    #[br(count = max_players.max(0) as usize)]
    #[bw(assert(ai_rules_kind.len() == (*max_players).max(0) as usize))]
    pub ai_rules_kind: Vec<u8>,
    /// game: `&val`
    /// helper 0x140a91060
    pub val: i32,
}

impl Default for BaseScenario {
    fn default() -> Self {
        Self {
            version: 1.56,
            max_players: Default::default(),
            gaia_player_index: Default::default(),
            player_name: Default::default(),
            player_name_string_id: Default::default(),
            player: Default::default(),
            player_civ_lock_array: Default::default(),
            player_personality_lock_array: Default::default(),
            victory_conquest: Default::default(),
            list_num: Default::default(),
            avail_id: Default::default(),
            old_time: Default::default(),
            scenario_name: Default::default(),
            description_string_id: Default::default(),
            hints_string_id: Default::default(),
            win_message_string_id: Default::default(),
            loss_message_string_id: Default::default(),
            historical_notes_string_id: Default::default(),
            scout_message_string_id: Default::default(),
            description: Default::default(),
            hints: Default::default(),
            win_message: Default::default(),
            loss_message: Default::default(),
            historical_notes: Default::default(),
            scout_message: Default::default(),
            pre_game_movie_file_name: Default::default(),
            win_movie_file_name: Default::default(),
            loss_movie_file_name: Default::default(),
            mission_bmp_name: Default::default(),
            mupt_mission_picture: Default::default(),
            build_list_file_name: Default::default(),
            city_plan_file_name: Default::default(),
            ai_rules_file_name: Default::default(),
            file_data: Default::default(),
            ai_rules_kind: Default::default(),
            val: Default::default(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeScenarioEntry1 {
    /// game: `&player_info[i].Gold`
    /// read at 0x140ce4ae9
    pub player_info_gold: i32,
    /// game: `&player_info[i].Wood`
    /// read at 0x140ce4c41
    pub player_info_wood: i32,
    /// game: `&player_info[i].Food`
    /// read at 0x140ce4d88
    pub player_info_food: i32,
    /// game: `&player_info[i].Stone`
    /// read at 0x140ce4ec3
    pub player_info_stone: i32,
    /// game: `&player_info[i].Ore`
    /// read at 0x140ce501d
    pub player_info_ore: i32,
    /// game: `&player_info[i].Trade_Goods`
    /// helper 0x140a91060
    pub player_info_trade_goods: i32,
    /// game: `&player_info[i].mColorTableIndex`
    /// helper 0x140a91060
    pub player_info_color_table_index: i32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(base_scenario_max_players: i32))]
pub struct TribeScenarioEntry2 {
    /// game: `Opponent[i].Attitude.data()`
    /// helper 0x140c68f90
    #[br(count = base_scenario_max_players.max(0) as usize)]
    pub opponent_attitude: Vec<i32>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(count: i32))]
pub struct DisabledTechnology {
    /// game: `&DisabledTechnology[i][d]`
    /// read at 0x140ce9016
    #[br(if(count < 0x7fff && 0 < count), count = count.max(0) as usize)]
    pub disabled_technology: Option<Vec<u32>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(count: i32))]
pub struct DisabledUnit {
    /// game: `&DisabledUnit[i][d]`
    /// read at 0x140ce94b6
    #[br(if(count < 0x7fff && 0 < count), count = count.max(0) as usize)]
    pub disabled_unit: Option<Vec<u32>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(count: i32))]
pub struct DisabledBuilding {
    /// game: `&DisabledBuilding[i][d]`
    /// read at 0x140ce9976
    #[br(if(count < 0x7fff && 0 < count), count = count.max(0) as usize)]
    pub disabled_building: Option<Vec<u32>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeScenarioEntry6 {
    /// game: `&tempX`
    /// read at 0x140cec4bb
    pub temp_x: u32,
    /// game: `&tempY`
    /// read at 0x140cec5a1
    pub temp_y: u32,
}

/// Read by `FUN_140ce4640` (`TribeScenario.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TribeScenario {
    /// unnamed in the binary
    /// read by 0x140ca6c50
    #[br(args(ver))]
    #[bw(args(ver))]
    pub base_scenario: BaseScenario,
    /// a loop of 7 reads; named after the member its entries index (`player_info`)
    #[br(count = base_scenario.max_players as usize)]
    #[bw(assert(player_info.len() == base_scenario.max_players as usize))]
    pub player_info: Vec<TribeScenarioEntry1>,
    /// game: `&checksum`
    /// helper 0x140a91060
    pub checksum: i32,
    /// game: `&victory`
    /// read at 0x140ce6c13
    pub victory: [u8; 24],
    /// game: `&victory_all_flag`
    /// helper 0x140a91060
    pub victory_all_flag: i32,
    /// game: `&mp_victory_type`
    /// helper 0x140a91060
    pub mp_victory_kind: i32,
    /// game: `&victory_score`
    /// helper 0x140a91060
    pub victory_score: i32,
    /// game: `&victory_time`
    /// helper 0x140a91060
    pub victory_time: i32,
    /// a loop of 1 reads; named after the member its entries index (`Opponent`)
    #[br(count = base_scenario.max_players as usize, args { inner: (base_scenario.max_players,) })]
    #[bw(assert(opponent.len() == base_scenario.max_players as usize))]
    #[bw(assert(opponent.iter().all(|o| o.opponent_attitude.len() == base_scenario.max_players.max(0) as usize)))]
    pub opponent: Vec<TribeScenarioEntry2>,
    /// game: `buffer`
    /// read at 0x140ce7519
    #[br(count = base_scenario.max_players as usize)]
    #[serde(serialize_with = "super::shapes::serialize_array_vec")]
    #[bw(assert(buffer.len() == base_scenario.max_players as usize))]
    pub buffer: Vec<[u8; 720]>,
    /// game: `checksum`
    /// read at 0x140ce7e10
    pub checksum_2: i32,
    /// game: `AlliedVictory.data()`
    /// helper 0x140c68f90
    #[br(count = base_scenario.max_players as usize)]
    #[bw(assert(allied_victory.len() == base_scenario.max_players as usize))]
    pub allied_victory: Vec<i32>,
    /// game: `&teams_locked`
    /// helper 0x140ccd170
    pub teams_locked: u8,
    /// game: `&can_change_teams`
    /// helper 0x140ccd170
    pub can_change_teams: u8,
    /// game: `&random_start_locations`
    /// helper 0x140ccd170
    pub random_start_locations: u8,
    /// game: `&mMaxTeams`
    /// helper 0x140c94e10
    pub max_teams: u8,
    /// game: `num_disable_techs.data()`
    /// helper 0x140c68f90
    #[br(count = base_scenario.max_players as usize)]
    #[bw(assert(num_disable_techs.len() == base_scenario.max_players as usize))]
    pub num_disable_techs: Vec<i32>,
    /// one per player, counted by num_disable_techs
    #[br(if(base_scenario.max_players != 0), parse_with = binrw::helpers::args_iter(num_disable_techs.iter().copied().map(|value| (value as i32,)).collect::<Vec<_>>()))]
    #[bw(assert(disabled_technology.as_ref().is_none_or(|d| d.len() == num_disable_techs.len() && d.iter().zip(num_disable_techs).all(|(d, &n)| d.disabled_technology.as_ref().map_or(0, Vec::len) == if 0 < n && n < 0x7fff { n as usize } else { 0 }))))]
    #[bw(assert(disabled_technology.is_some() == (base_scenario.max_players != 0)))]
    pub disabled_technology: Option<Vec<DisabledTechnology>>,
    /// game: `num_disable_units.data()`
    /// helper 0x140c68f90
    #[br(count = base_scenario.max_players as usize)]
    #[bw(assert(num_disable_units.len() == base_scenario.max_players as usize))]
    pub num_disable_units: Vec<i32>,
    /// one per player, counted by num_disable_units
    #[br(if(base_scenario.max_players != 0), parse_with = binrw::helpers::args_iter(num_disable_units.iter().copied().map(|value| (value as i32,)).collect::<Vec<_>>()))]
    #[bw(assert(disabled_unit.as_ref().is_none_or(|d| d.len() == num_disable_units.len() && d.iter().zip(num_disable_units).all(|(d, &n)| d.disabled_unit.as_ref().map_or(0, Vec::len) == if 0 < n && n < 0x7fff { n as usize } else { 0 }))))]
    #[bw(assert(disabled_unit.is_some() == (base_scenario.max_players != 0)))]
    pub disabled_unit: Option<Vec<DisabledUnit>>,
    /// game: `num_disable_buildings.data()`
    /// helper 0x140c68f90
    #[br(count = base_scenario.max_players as usize)]
    #[bw(assert(num_disable_buildings.len() == base_scenario.max_players as usize))]
    pub num_disable_buildings: Vec<i32>,
    /// one per player, counted by num_disable_buildings
    #[br(if(base_scenario.max_players != 0), parse_with = binrw::helpers::args_iter(num_disable_buildings.iter().copied().map(|value| (value as i32,)).collect::<Vec<_>>()))]
    #[bw(assert(disabled_building.as_ref().is_none_or(|d| d.len() == num_disable_buildings.len() && d.iter().zip(num_disable_buildings).all(|(d, &n)| d.disabled_building.as_ref().map_or(0, Vec::len) == if 0 < n && n < 0x7fff { n as usize } else { 0 }))))]
    #[bw(assert(disabled_building.is_some() == (base_scenario.max_players != 0)))]
    pub disabled_building: Option<Vec<DisabledBuilding>>,
    /// game: `&ScenarioOptions`
    /// read by 0x140ce16a0, a routine of one read
    pub scenario_options: [u32; 3],
    /// game: `&mPlayerAge[i]`
    /// read by 0x140cccd30, a routine of one read
    #[br(count = base_scenario.max_players as usize)]
    #[bw(assert(player_age.len() == base_scenario.max_players as usize))]
    pub player_age: Vec<i32>,
    /// game: `checksum`
    /// read at 0x140ceb5c4
    pub checksum_3: i32,
    /// game: `view_x`
    /// read at 0x140ceb6cc
    pub view_x: i32,
    /// game: `view_y`
    /// read at 0x140ceb80e
    pub view_y: i32,
    /// game: `mMapTypeForAI`
    /// read at 0x140ceb989
    pub map_kind_for_ai: i32,
    /// game: `bases_priorities.data()`
    /// helper 0x140c94660
    #[br(count = base_scenario.max_players as usize)]
    #[bw(assert(bases_priorities.len() == base_scenario.max_players as usize))]
    pub bases_priorities: Vec<u8>,
    /// game: `&mTriggerCount`
    /// helper 0x140a91060
    pub trigger_count: i32,
    /// game: `mWaterDefType`
    /// helper 0x140932010
    pub water_def_kind: SigString,
    /// game: `mColorCorrectionType`
    /// helper 0x140932010
    pub color_correction_kind: SigString,
    /// game: `mXSFilename`
    /// helper 0x140932010
    pub xs_filename: SigString,
    /// game: `&mCollideAndCorrecting`
    /// helper 0x140ccd170
    pub collide_and_correcting: u8,
    /// game: `&mVillagerForceDrop`
    /// helper 0x140ccd170
    pub villager_force_drop: u8,
    /// game: `mPlayerViews`
    /// a loop of 2 reads; named by the save's write in the same place (0x140ced220)
    #[br(count = base_scenario.max_players as usize)]
    #[bw(assert(player_views.len() == base_scenario.max_players as usize))]
    pub player_views: Vec<TribeScenarioEntry6>,
    /// game: `&mBlockHumanityTeamChange`
    /// helper 0x140ccd170
    pub block_humanity_team_change: u8,
    /// game: `&pop`
    /// read at 0x140cecadb
    #[br(count = base_scenario.max_players as usize)]
    #[bw(assert(pop.len() == base_scenario.max_players as usize))]
    pub pop: Vec<u32>,
    /// game: `&mSecondaryGameModes`
    /// helper 0x140a91060
    pub secondary_game_modes: i32,
}
