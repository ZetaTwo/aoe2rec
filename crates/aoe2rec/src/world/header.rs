//! The save-game file header: versions, game options and the players' settings.

use super::shapes::SigString;
use super::{SAVE_63, SAVE_64, SAVE_66, SAVE_67};
use binrw::binrw;
use serde::Serialize;

/// Read by `FUN_140cba350` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Dependencies {
    /// game: `&numElements`
    /// read at 0x140cba3c6
    #[br(temp)]
    #[bw(try_calc = u32::try_from(item.len()))]
    num_elements: u32,
    /// game: `&item`
    /// read by 0x140cba0a0, a routine of one read
    #[br(count = num_elements as usize)]
    pub item: Vec<u32>,
}

/// Read by `FUN_140ea28c0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct GameOptionsDlcs {
    /// game: `&version`
    /// read at 0x140ea2934
    pub version: u32,
    /// game: `&mrefGameDataSet`
    /// read by 0x140ea1e90, a routine of one read
    #[br(if(!(version < 2)))]
    #[bw(assert(mref_game_data_set.is_some() == (!((*version) < 2))))]
    pub mref_game_data_set: Option<u32>,
    /// game: `&dependencies`
    /// read by 0x140cba350
    #[br(args(ver))]
    pub dependencies: Dependencies,
}

/// Read by `FUN_1412d1a30` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct StarredCivilizationsIds {
    /// game: `&numElements`
    /// read at 0x1412d1aa4
    #[br(temp)]
    #[bw(try_calc = u32::try_from(item.len()))]
    num_elements: u32,
    /// game: `&item`
    /// read by 0x140e87a00, a routine of one read
    #[br(count = num_elements as usize)]
    pub item: Vec<u32>,
}

/// Read by `FUN_1412d2de0` (`CivilizationChoice.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct PlayerCivilization {
    /// game: `&mCivilizationModeId`
    /// read by 0x1412ce850, a routine of one read
    pub civilization_mode_id: u32,
    /// game: `&mSpecificCivilizationId`
    /// helper 0x1412ceaf0
    pub specific_civilization_id: i32,
    /// game: `&mStarredCivilizationsIds`
    /// read by 0x1412d1a30
    #[br(args(ver))]
    pub starred_civilizations_ids: StarredCivilizationsIds,
}

/// Read by `FUN_14131a930` (`GameOptionsPlayer.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct PlayerInfo {
    /// game: `&version`
    /// PlayerInfo's own version
    pub version: i32,
    /// game: `&mScenarioPlayerIndex`
    /// read by 0x1413109a0, a routine of one read
    pub scenario_player_index: u32,
    /// game: `&mOverrideScenarioColorTableId`
    /// read by 0x1413104e0, a routine of one read
    pub override_scenario_color_table_id: u8,
    /// game: `&mUserChosenTeam`
    /// read by 0x141310780, a routine of one read
    pub user_chosen_team: u8,
    /// game: `&mResolvedTeam`
    /// read by 0x141310780, a routine of one read
    pub resolved_team: u8,
    /// game: `&mDatFileCrc`
    /// helper 0x140b4b760
    pub dat_file_crc: u32,
    /// game: `&mMultiPlayerGameVersion`
    /// helper 0x140c94e10
    pub multi_player_game_version: u8,
    /// game: `mCivilizationChoice`
    /// read by 0x1412d2de0
    #[br(args(ver))]
    pub civilization_choice: PlayerCivilization,
    /// game: `&mAiScriptBaseName`
    /// read by 0x140ed8050, a routine of one read
    pub ai_script_base_name: SigString,
    /// game: `&mAiCivNameIndex`
    /// helper 0x140c94e10
    pub ai_civ_name_index: u8,
    /// game: `&mAiPlayerName`
    /// read by 0x140ed8050, a routine of one read
    pub ai_player_name: SigString,
    /// game: `&mHumanSanitizedPlayerName`
    /// read by 0x140ed8050, a routine of one read
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(human_sanitized_player_name.is_some() == (ver >= SAVE_66)))]
    pub human_sanitized_player_name: Option<SigString>,
    /// game: `&mHumanUnsanitizedPlayerName`
    /// read by 0x140ed8050, a routine of one read
    pub human_unsanitized_player_name: SigString,
    /// game: `&mHumanity`
    /// read at 0x14131c576
    pub humanity: u32,
    /// game: `&mRlProfileId`
    /// read at 0x14131c7f3
    /// aoe2rec: an i64 (genie: u64): -1 for an empty slot.
    pub rl_profile_id: i64,
    /// game: `&mWorldPlayerArrayIndexIncludingGaia`
    /// read by 0x141319430, a routine of one read
    pub world_player_array_index_including_gaia: u32,
    /// game: `&mPrefersRandomCivs`
    /// helper 0x140ccd170
    pub prefers_random_civs: u8,
    /// game: `&mIsCustomAI`
    /// helper 0x140ccd170
    pub is_custom_ai: u8,
    /// game: `&mSlotColorOverride`
    /// helper 0x140a91060
    pub slot_color_override: i32,
    /// game: `&mHandicap`
    /// helper 0x140a91060
    pub handicap: i32,
    /// game: `&mPlayerPlatform`
    /// read at 0x14131d8d4
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(player_platform.is_some() == (ver >= SAVE_64)))]
    pub player_platform: Option<u32>,
    /// aoe2rec: from 67, an empty string in the corpus.
    #[br(if(ver >= SAVE_67))]
    #[bw(assert(unknown_67.is_some() == (ver >= SAVE_67)))]
    pub unknown_67: Option<SigString>,
}

impl Default for PlayerInfo {
    fn default() -> Self {
        Self {
            version: 14,
            scenario_player_index: Default::default(),
            override_scenario_color_table_id: Default::default(),
            user_chosen_team: Default::default(),
            resolved_team: Default::default(),
            dat_file_crc: Default::default(),
            multi_player_game_version: Default::default(),
            civilization_choice: Default::default(),
            ai_script_base_name: Default::default(),
            ai_civ_name_index: Default::default(),
            ai_player_name: Default::default(),
            human_sanitized_player_name: Default::default(),
            human_unsanitized_player_name: Default::default(),
            humanity: Default::default(),
            rl_profile_id: Default::default(),
            world_player_array_index_including_gaia: Default::default(),
            prefers_random_civs: Default::default(),
            is_custom_ai: Default::default(),
            slot_color_override: Default::default(),
            handicap: Default::default(),
            player_platform: Default::default(),
            unknown_67: Default::default(),
        }
    }
}

/// Read by `FUN_140d074c0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct UniqueFile {
    /// read by 0x14085e8a0, a routine of one read; UniqueFile's member `Crc` (FUN_14085ecf0)
    pub crc: u32,
    /// read by 0x14085e8e0, a routine of one read; read by 0x140857200, a routine of one read; UniqueFile's member `PathSpec` (FUN_14085ecf0)
    pub path_spec: SigString,
}

/// Read by `FUN_140d45910` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct StandardMapPool {
    /// game: `&numElements`
    /// read at 0x140d45984
    #[br(temp)]
    #[bw(try_calc = u32::try_from(item.len()))]
    num_elements: u32,
    /// game: `&item`
    /// read at 0x140d45c64
    #[br(count = num_elements as usize)]
    pub item: Vec<u32>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct GameOptionsEntry1 {
    /// game: `&mCustomMapPool[i][0]`
    /// read by 0x140d074c0
    #[br(args(ver))]
    pub custom_map_pool: UniqueFile,
    /// game: `&rawData`
    /// read by 0x140d073b0, a routine of one read
    pub raw_data: u32,
    /// game: `&mCustomMapPool[i][1]`
    /// read by 0x140d074c0
    #[br(args(ver))]
    pub custom_map_pool_2: UniqueFile,
    /// game: `&rawData`
    /// read by 0x140d073b0, a routine of one read
    pub raw_data_2: u32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct GameOptionsEntry2 {
    /// game: `&mCustomAIFiles[i]`
    /// read by 0x140d074c0
    #[br(args(ver))]
    pub custom_ai_files: UniqueFile,
    /// game: `&rawData`
    /// read by 0x140d073b0, a routine of one read
    pub raw_data: u32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct GameOptionsEntry3 {
    /// game: `&mCustomXSFiles[i]`
    /// read by 0x140d074c0
    #[br(args(ver))]
    pub custom_xs_files: UniqueFile,
    /// game: `&rawData`
    /// read by 0x140d073b0, a routine of one read
    pub raw_data: u32,
}

/// Read by `FUN_141305310` (`GameOptions.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, version: f32))]
#[bw(import(ver: u32))]
pub struct GameOptions {
    /// unnamed in the binary
    /// read by 0x140efb590
    #[br(args(ver))]
    pub game_options_dlcs: GameOptionsDlcs,
    /// game: `&mDifficulty`
    /// read by 0x1412dcc90, a routine of one read
    pub difficulty: u32,
    /// game: `&mMapSize`
    /// read by 0x1412dee50, a routine of one read
    pub map_size: u32,
    /// game: `&mUserChosenMapType`
    /// read by 0x140c949d0, a routine of one read
    pub user_chosen_map_kind: i32,
    /// game: `&mResolvedMapType`
    /// read by 0x140c949d0, a routine of one read
    pub resolved_map_kind: i32,
    /// game: `&mVisibilityType`
    /// read by 0x1412de4f0, a routine of one read
    pub visibility_kind: i32,
    /// game: `&mVictory.getType()`
    /// read by 0x1412de2d0, a routine of one read
    pub victory_get_kind: i32,
    /// game: `&mResourceLevel`
    /// read by 0x1412de0b0, a routine of one read
    pub resource_level: i32,
    /// game: `&mStartingAge`
    /// read by 0x140cccd30, a routine of one read
    pub starting_age: i32,
    /// game: `&mEndingAge`
    /// read by 0x140cccd30, a routine of one read
    pub ending_age: i32,
    /// game: `&mGameMode`
    /// read by 0x1412dde90, a routine of one read
    pub game_mode: i32,
    #[serde(skip_serializing)]
    pub unknown_before_game_speed: [u8; 8],
    /// game: `&mGameSpeed`
    /// read by 0x140f4dea0, a routine of one read
    /// aoe2rec: an f32 (1.69 in the corpus); genie reads it as a u32.
    pub game_speed: f32,
    /// game: `&mTreatyLength`
    /// read by 0x140ee45b0, a routine of one read
    pub treaty_length: u32,
    /// game: `&mPopulationLimit`
    /// read by 0x140ee45b0, a routine of one read
    pub population_limit: u32,
    /// game: `&mNumPlayersExcludingGaia`
    /// read by 0x140ee4d30, a routine of one read
    pub num_players_excluding_gaia: u32,
    /// game: `&mMaxPlayersForLobby`
    /// read by 0x140f4dc90, a routine of one read
    pub max_players_for_lobby: u8,
    /// game: `&unusedPlayerColor`
    /// read by 0x140ee45b0, a routine of one read
    pub unused_player_color: u32,
    /// game: `&mVictory.getAmount()`
    /// read by 0x140ee45b0, a routine of one read
    pub victory_get_amount: u32,
    #[serde(skip_serializing)]
    pub unknown_before_trading_enabled: [u8; 4],
    /// game: `&mTradingEnabled`
    /// read by 0x140f4dc90, a routine of one read
    pub trading_enabled: u8,
    /// game: `&mTeamBonusesDisabled`
    /// read by 0x140f4dc90, a routine of one read
    pub team_bonuses_disabled: u8,
    /// game: `&mRandomizePositions`
    /// read by 0x1412dd820, a routine of one read
    pub randomize_positions: u8,
    /// game: `&mFullTechTreeEnabled`
    /// read by 0x1412dd820, a routine of one read
    pub full_tech_tree_enabled: u8,
    /// game: `&mNumberOfStartingUnits`
    /// read by 0x140f4dc90, a routine of one read
    pub number_of_starting_units: u8,
    /// game: `&mTeamsLocked`
    /// read by 0x140ee46c0, a routine of one read
    pub teams_locked: u8,
    /// game: `&mSpeedLocked`
    /// read by 0x140ee46c0, a routine of one read
    pub speed_locked: u8,
    /// game: `&isMultiPlayer`
    /// read by 0x140ee46c0, a routine of one read
    pub is_multi_player: u8,
    /// game: `&mCheatsEnabled`
    /// read by 0x140ee46c0, a routine of one read
    pub cheats_enabled: u8,
    /// game: `&mRecordGameEnabled`
    /// read by 0x140ee46c0, a routine of one read
    pub record_game_enabled: u8,
    /// game: `&mAnimalsEnabled`
    /// read by 0x140ee46c0, a routine of one read
    pub animals_enabled: u8,
    /// game: `&mPredatorsEnabled`
    /// read by 0x140ee46c0, a routine of one read
    pub predators_enabled: u8,
    /// game: `&mTurboEnabled`
    /// read by 0x140ee46c0, a routine of one read
    pub turbo_enabled: u8,
    /// game: `&mSharedExploration`
    /// read by 0x140ee46c0, a routine of one read
    pub shared_exploration: u8,
    /// game: `&mTeamPositions`
    /// read by 0x140ee46c0, a routine of one read
    pub team_positions: u8,
    /// game: `&mSubGameModeFlag`
    /// read by 0x140c949d0, a routine of one read
    pub sub_game_mode_flag: i32,
    /// game: `&mBattleRoyaleTime`
    /// read by 0x140c949d0, a routine of one read
    pub battle_royale_time: i32,
    /// game: `&mHandicap`
    /// read by 0x140ee46c0, a routine of one read
    pub handicap: u8,
    /// game: `&mWalkableFarms`
    /// read by 0x140ee46c0, a routine of one read
    pub walkable_farms: u8,
    /// unnamed in the binary
    /// a marker the game checks
    pub marker: [u8; 4],
    /// game: `&mPlayerInfo[i]`
    /// read by 0x1412dcf30
    #[br(count = max_players_for_lobby as usize, args { inner: (ver,) })]
    #[bw(assert(player_info.len() == (*max_players_for_lobby) as usize))]
    #[bw(args(ver))]
    pub player_info: Vec<PlayerInfo>,
    /// game: `&dummyNumberOfMapTiles`
    /// read by 0x140ee45b0, a routine of one read
    pub dummy_number_of_map_tiles: u32,
    /// game: `&mVersion`
    /// read by 0x140f4dea0, a routine of one read
    pub version: u32,
    /// game: `&dummyIsRestoreGame`
    /// read by 0x140f4dc90, a routine of one read
    pub dummy_is_restore_game: u8,
    /// game: `&mFogOfWarEnabled`
    /// read by 0x140ee46c0, a routine of one read
    pub fog_of_war_enabled: u8,
    /// game: `&mCheatNotificationsEnabled`
    /// read by 0x140ee46c0, a routine of one read
    pub cheat_notifications_enabled: u8,
    /// game: `&mColoredChatEnabled`
    /// read by 0x140ee46c0, a routine of one read
    pub colored_chat_enabled: u8,
    #[serde(skip_serializing)]
    pub unknown_before_is_ranked: [u8; 4],
    /// game: `&mIsRanked`
    /// read by 0x1412dd820, a routine of one read
    pub is_ranked: u8,
    /// game: `&mAllowSpectators`
    /// read by 0x1412dd820, a routine of one read
    pub allow_spectators: u8,
    /// game: `&mLobbyVisibility`
    /// read by 0x1412dec30, a routine of one read
    pub lobby_visibility: u32,
    /// game: `&mHideCivNames`
    /// read by 0x1412dd820, a routine of one read
    pub hide_civ_names: u8,
    /// game: `&mIsAutomatch`
    /// read by 0x1412dd820, a routine of one read
    pub is_automatch: u8,
    /// game: `&mSpectatorDelay`
    /// read by 0x140ee45b0, a routine of one read
    pub spectator_delay: u32,
    /// game: `&mIsUsingScenarioCiv`
    /// read by 0x1412dd820, a routine of one read
    pub is_using_scenario_civ: u8,
    /// game: `&mCustomScenarioOrCampaignFile`
    /// read by 0x140d074c0
    #[br(args(ver))]
    pub custom_scenario_or_campaign_file: UniqueFile,
    /// game: `&mCustomRandomMapFile`
    /// read by 0x140d074c0
    #[br(args(ver))]
    pub custom_random_map_file: UniqueFile,
    /// game: `&mCustomRandomMapScenarioFile`
    /// read by 0x140d074c0
    #[br(args(ver))]
    pub custom_random_map_scenario_file: UniqueFile,
    /// game: `&rawData`
    /// read by 0x140d073b0, a routine of one read
    pub raw_data: u32,
    /// game: `&rawData`
    /// read by 0x140d073b0, a routine of one read
    pub raw_data_2: u32,
    /// game: `&rawData`
    /// read by 0x140d073b0, a routine of one read
    pub raw_data_3: u32,
    /// a loop of 4 reads; named after the member its entries index (`mCustomMapPool`)
    #[br(args(ver))]
    pub custom_map_pool: [GameOptionsEntry1; 10],
    /// game: `&mStandardMapPool`
    /// read by 0x1412dce30
    #[br(args(ver))]
    pub standard_map_pool: StandardMapPool,
    /// game: `&capacity`
    /// read by 0x1412dd700, a routine of one read
    #[br(temp)]
    #[bw(try_calc = u64::try_from(custom_ai_files.len()))]
    capacity: u64,
    /// a loop of 2 reads; named after the member its entries index (`mCustomAIFiles`)
    #[br(count = capacity as usize, args { inner: (ver,) })]
    pub custom_ai_files: Vec<GameOptionsEntry2>,
    /// game: `&capacity`
    /// read by 0x1412dd700, a routine of one read
    #[br(temp)]
    #[bw(try_calc = u64::try_from(custom_xs_files.len()))]
    capacity_2: u64,
    /// a loop of 2 reads; named after the member its entries index (`mCustomXSFiles`)
    #[br(count = capacity_2 as usize, args { inner: (ver,) })]
    pub custom_xs_files: Vec<GameOptionsEntry3>,
    /// game: `&mGameId`
    /// read by 0x1412dca90, a routine of one read
    pub game_id: [u8; 16],
    /// game: `&mGameTitle`
    /// read by 0x1412dd030, a routine of one read
    pub game_title: SigString,
    /// game: `&mMatchType`
    /// read by 0x1412dd5e0, a routine of one read
    pub match_kind: u64,
    /// game: `&mModdedDatasetTitle`
    /// read by 0x1412dd030, a routine of one read
    pub modded_dataset_title: SigString,
    /// game: `&mModdedDatasetWorkshopId`
    /// read by 0x1412dd700, a routine of one read
    pub modded_dataset_workshop_id: u64,
    /// game: `&mModdedDatasetCrc`
    /// read by 0x140d073b0, a routine of one read
    pub modded_dataset_crc: u32,
    /// game: `&mDatasetIsOfficial`
    /// read by 0x1412dd820, a routine of one read
    pub dataset_is_official: u8,
    /// game: `&mSelectedContentMode`
    /// read by 0x1412dd9a0, a routine of one read
    pub selected_content_mode: i32,
    /// game: `&mIsFreeHost`
    /// read by 0x1412dd820, a routine of one read
    pub is_free_host: u8,
    /// game: `&mPlayerInfo[i].getInLobby()`
    /// read by 0x1412dd820, a routine of one read
    #[br(count = max_players_for_lobby as usize)]
    #[bw(assert(player_info_get_in_lobby.len() == (*max_players_for_lobby) as usize))]
    pub player_info_get_in_lobby: Vec<u8>,
    /// game: `&mStartButtonPressed`
    /// read by 0x1412dd820, a routine of one read
    pub start_button_pressed: u8,
    /// game: `&mCampaignKey`
    /// read by 0x1412dd030, a routine of one read
    pub campaign_key: SigString,
    /// game: `&mMapStyleType`
    /// read by 0x1412dd3e0, a routine of one read
    pub map_style_kind: u32,
    /// game: `&mCollideAndCorrecting`
    /// read by 0x1412dd820, a routine of one read
    pub collide_and_correcting: u8,
    /// game: `&mVillagerForceDrop`
    /// read by 0x1412dd820, a routine of one read
    pub villager_force_drop: u8,
    /// game: `&mBlockHumanityTeamChange`
    /// read by 0x1412dd820, a routine of one read
    pub block_humanity_team_change: u8,
    /// game: `&mCoopCampaignIndex`
    /// read by 0x140ee45b0, a routine of one read
    pub coop_campaign_index: u32,
    /// game: `&mCoopScenarioIndex`
    /// read by 0x140ee45b0, a routine of one read
    pub coop_scenario_index: u32,
    /// game: `&mGameSessionId`
    /// read by 0x1412dcb90, a routine of one read
    pub game_session_id: [u8; 16],
    /// game: `&mRandomMapSeed`
    /// read by 0x140d073b0, a routine of one read
    pub random_map_seed: u32,
    /// game: `&mPlaySlideshows`
    /// read by 0x1412dd820, a routine of one read
    pub play_slideshows: u8,
    /// game: `&mOtherPlayers`
    /// read by 0x140ee45b0, a routine of one read
    pub other_players: u32,
    /// game: `&mMapFilters.asArray[i]`
    /// read by 0x1412dd820, a routine of one read
    pub map_filters_as_array: [u8; 8],
    /// game: `&mControllerOnlyScenario`
    /// read by 0x1412dd820, a routine of one read
    pub controller_only_scenario: u8,
    /// game: `&mKeyboardAndMouseOnlyScenario`
    /// read by 0x1412dd820, a routine of one read
    pub keyboard_and_mouse_only_scenario: u8,
    /// game: `&mGameWasSaved`
    /// read by 0x1412dd820, a routine of one read
    pub game_was_saved: u8,
    /// game: `&mCampaignDifficultyModifier`
    /// read by 0x140ee45b0, a routine of one read
    pub campaign_difficulty_modifier: u32,
    /// game: `&mIsEventScenario`
    /// read by 0x1412dd820, a routine of one read
    pub is_event_scenario: u8,
    /// game: `&mAllowedCivsOption`
    /// read by 0x1412dd130, a routine of one read
    /// Not before 63 (61.5 and 62.0 read the save name's signature here).
    #[br(if(ver >= SAVE_63))]
    #[bw(assert(allowed_civs_option.is_some() == (ver >= SAVE_63)))]
    pub allowed_civs_option: Option<u32>,
    /// game: `&mAntiquityMode`
    /// read by 0x1412dd820, a routine of one read
    /// Not before 63.
    #[br(if(ver >= SAVE_63))]
    #[bw(assert(antiquity_mode.is_some() == (ver >= SAVE_63)))]
    pub antiquity_mode: Option<u8>,
    /// game: `&size`
    /// read by 0x1412dd700, a routine of one read
    /// Before 66 the game options end before the civilization lists.
    #[br(temp, if(ver >= SAVE_66))]
    #[bw(try_calc = civ.as_ref().map(|v| u64::try_from(v.len())).transpose())]
    size: Option<u64>,
    /// game: `&civ`
    /// read by 0x1412dd230, a routine of one read
    #[br(if(ver >= SAVE_66), count = size.unwrap_or(0) as usize)]
    #[bw(assert(civ.is_some() == (ver >= SAVE_66)))]
    pub civ: Option<Vec<u32>>,
    /// game: `&size_pompeii`
    /// read by 0x1412dd700, a routine of one read
    #[br(temp, if(ver >= SAVE_66))]
    #[bw(try_calc = civ_2.as_ref().map(|v| u64::try_from(v.len())).transpose())]
    size_pompeii: Option<u64>,
    /// game: `&civ`
    /// read by 0x1412dd230, a routine of one read
    #[br(if(ver >= SAVE_66), count = size_pompeii.unwrap_or(0) as usize)]
    #[bw(assert(civ_2.is_some() == (ver >= SAVE_66)))]
    pub civ_2: Option<Vec<u32>>,
}

impl Default for GameOptions {
    fn default() -> Self {
        Self {
            game_options_dlcs: Default::default(),
            difficulty: Default::default(),
            map_size: Default::default(),
            user_chosen_map_kind: Default::default(),
            resolved_map_kind: Default::default(),
            visibility_kind: Default::default(),
            victory_get_kind: Default::default(),
            resource_level: Default::default(),
            starting_age: Default::default(),
            ending_age: Default::default(),
            game_mode: Default::default(),
            unknown_before_game_speed: *b"\xa3\x5f\x02\x00\xa3\x5f\x02\x00",
            game_speed: Default::default(),
            treaty_length: Default::default(),
            population_limit: Default::default(),
            num_players_excluding_gaia: Default::default(),
            max_players_for_lobby: Default::default(),
            unused_player_color: Default::default(),
            victory_get_amount: Default::default(),
            unknown_before_trading_enabled: *b"\xa3\x5f\x02\x00",
            trading_enabled: Default::default(),
            team_bonuses_disabled: Default::default(),
            randomize_positions: Default::default(),
            full_tech_tree_enabled: Default::default(),
            number_of_starting_units: Default::default(),
            teams_locked: Default::default(),
            speed_locked: Default::default(),
            is_multi_player: Default::default(),
            cheats_enabled: Default::default(),
            record_game_enabled: Default::default(),
            animals_enabled: Default::default(),
            predators_enabled: Default::default(),
            turbo_enabled: Default::default(),
            shared_exploration: Default::default(),
            team_positions: Default::default(),
            sub_game_mode_flag: Default::default(),
            battle_royale_time: Default::default(),
            handicap: Default::default(),
            walkable_farms: Default::default(),
            marker: *b"\xa3\x5f\x02\x00",
            player_info: Default::default(),
            dummy_number_of_map_tiles: Default::default(),
            version: Default::default(),
            dummy_is_restore_game: Default::default(),
            fog_of_war_enabled: Default::default(),
            cheat_notifications_enabled: Default::default(),
            colored_chat_enabled: Default::default(),
            unknown_before_is_ranked: *b"\xa3\x5f\x02\x00",
            is_ranked: Default::default(),
            allow_spectators: Default::default(),
            lobby_visibility: Default::default(),
            hide_civ_names: Default::default(),
            is_automatch: Default::default(),
            spectator_delay: Default::default(),
            is_using_scenario_civ: Default::default(),
            custom_scenario_or_campaign_file: Default::default(),
            custom_random_map_file: Default::default(),
            custom_random_map_scenario_file: Default::default(),
            raw_data: Default::default(),
            raw_data_2: Default::default(),
            raw_data_3: Default::default(),
            custom_map_pool: Default::default(),
            standard_map_pool: Default::default(),
            custom_ai_files: Default::default(),
            custom_xs_files: Default::default(),
            game_id: Default::default(),
            game_title: Default::default(),
            match_kind: Default::default(),
            modded_dataset_title: Default::default(),
            modded_dataset_workshop_id: Default::default(),
            modded_dataset_crc: Default::default(),
            dataset_is_official: Default::default(),
            selected_content_mode: Default::default(),
            is_free_host: Default::default(),
            player_info_get_in_lobby: Default::default(),
            start_button_pressed: Default::default(),
            campaign_key: Default::default(),
            map_style_kind: Default::default(),
            collide_and_correcting: Default::default(),
            villager_force_drop: Default::default(),
            block_humanity_team_change: Default::default(),
            coop_campaign_index: Default::default(),
            coop_scenario_index: Default::default(),
            game_session_id: Default::default(),
            random_map_seed: Default::default(),
            play_slideshows: Default::default(),
            other_players: Default::default(),
            map_filters_as_array: Default::default(),
            controller_only_scenario: Default::default(),
            keyboard_and_mouse_only_scenario: Default::default(),
            game_was_saved: Default::default(),
            campaign_difficulty_modifier: Default::default(),
            is_event_scenario: Default::default(),
            allowed_civs_option: Default::default(),
            antiquity_mode: Default::default(),
            civ: Default::default(),
            civ_2: Default::default(),
        }
    }
}

/// Read by `FUN_1412ff850` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct GameOptionsRead {
    /// game: `&version`
    /// GameOptions' `&version`, passed to the serializer
    pub version: f32,
    /// unnamed in the binary
    /// read by 0x141305310
    #[br(args(ver, version))]
    #[bw(args(ver))]
    pub game_options: GameOptions,
}

impl Default for GameOptionsRead {
    fn default() -> Self {
        Self {
            version: 1122.0,
            game_options: Default::default(),
        }
    }
}

/// Read by `FUN_140edcb10` (`SaveGameFileHeader.cpp`) of the build.
///
/// aoe2rec: takes no `ver` (genie imports it); the game options are read with its own
/// `new_save_game_version`.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
pub struct SaveGameFileHeader {
    /// game: `&mGameVersion`
    /// read by 0x140edc460, a routine of one read
    #[serde(serialize_with = "super::shapes::serialize_buffer_text")]
    pub game_version: [u8; 8],
    /// game: `&oldSaveGameVersion`
    /// `&oldSaveGameVersion`, `SRead<float>`
    pub old_save_game_version: f32,
    /// game: `&newSaveGameVersion.data`
    /// `&newSaveGameVersion.data` (16.16: the save version)
    pub new_save_game_version: u32,
    /// game: `&mGameBuildNumber`
    /// helper 0x140b4b760
    pub game_build_number: u32,
    /// game: `&mDateTimePlayed`
    /// helper 0x140b4b760
    pub date_time_played: u32,
    /// unnamed in the binary
    /// read by 0x1412ff850
    /// aoe2rec: with this header's `new_save_game_version` (genie: an imported `ver`).
    #[br(args(new_save_game_version))]
    #[bw(args((*new_save_game_version)))]
    pub game_options_read: GameOptionsRead,
    /// game: `&mSaveGameName`
    /// read by 0x140ed8050, a routine of one read
    pub save_game_name: SigString,
    /// aoe2rec: from 67, two strings follow the save's name.
    #[br(if(new_save_game_version >= SAVE_67))]
    #[bw(assert(unknown_67_1.is_some() == ((*new_save_game_version) >= SAVE_67)))]
    pub unknown_67_1: Option<SigString>,
    #[br(if(new_save_game_version >= SAVE_67))]
    #[bw(assert(unknown_67_2.is_some() == ((*new_save_game_version) >= SAVE_67)))]
    pub unknown_67_2: Option<SigString>,
    /// game: `&mRandomSeed`
    /// helper 0x140a91060
    pub random_seed: i32,
    /// game: `&mGameDuration`
    /// helper 0x140a91160
    pub game_duration: f32,
    /// game: `&mTimeOfSave`
    /// read at 0x140ededb0
    /// aoe2rec: an i64 (genie: u64): a `time_t`, Unix seconds (0 in some recs).
    pub time_of_save: i64,
}

impl Default for SaveGameFileHeader {
    fn default() -> Self {
        Self {
            game_version: Default::default(),
            old_save_game_version: -1.0,
            new_save_game_version: Default::default(),
            game_build_number: Default::default(),
            date_time_played: Default::default(),
            game_options_read: Default::default(),
            save_game_name: Default::default(),
            unknown_67_1: Default::default(),
            unknown_67_2: Default::default(),
            random_seed: Default::default(),
            game_duration: Default::default(),
            time_of_save: Default::default(),
        }
    }
}
