//! Unit actions (move, gather, attack, build, ...) and action lists.

use super::{SAVE_64, SAVE_66, SAVE_67, SAVE_68};
use binrw::binrw;
use serde::Serialize;

/// Read by `FUN_140a7a2f0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeAction {
    /// game: `state`
    /// read at 0x140a7a367
    pub state: u8,
    /// game: `long_val`
    /// read at 0x140a7a502
    pub long_val: i32,
    /// game: `long_val`
    /// read at 0x140a7a6aa
    pub long_val_2: i32,
    /// game: `targetID`
    /// read at 0x140a7a85a
    pub target_id: i32,
    /// game: `target2ID`
    /// read at 0x140a7a9f4
    pub target2_id: i32,
    /// game: `target_x`
    /// read at 0x140a7ab82
    pub target_x: f32,
    /// game: `target_y`
    /// read at 0x140a7ad1a
    pub target_y: f32,
    /// game: `target_z`
    /// read at 0x140a7aec9
    pub target_z: f32,
    /// game: `mTimer`
    /// read at 0x140a7b085
    pub timer: f32,
    /// game: `mTargetMovedState`
    /// read at 0x140a7b243
    pub target_moved_state: u8,
    /// game: `short_val`
    /// read at 0x140a7b3fb
    pub short_val: i16,
    /// game: `subActionValue`
    /// read at 0x140a7b66c
    pub sub_action_value: u8,
    /// read by 0x140a98850; named by the save's write in the same place (0x140a78790)
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub sub_actions: ActionList,
    /// game: `short_val`
    /// read at 0x140a7b9c3
    pub short_val_2: i16,
}

/// Read by `FUN_140a85700` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeActionEnter {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `mFirstTimeEnter`
    /// read at 0x140a85771; named by the save's write of this member at 0x140a87169
    pub first_time_enter: u32,
}

/// Read by `FUN_140aa1240` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeActionMoveTo {
    // From 68 the move-to action ends after `range`: no wait state, timer or default wait.
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `range`
    /// read at 0x140aa12d6; named by the save's write of this member at 0x140aa2363
    pub range: f32,
    /// game: `mMovementWaitState`
    /// read at 0x140aa142a; named by the save's write of this member at 0x140aa24f5
    #[br(if(ver < SAVE_68))]
    #[bw(assert(movement_wait_state.is_some() == (ver < SAVE_68)))]
    pub movement_wait_state: Option<u8>,
    /// game: `mTimer`
    /// read at 0x140aa14c2; named by the save's write of this member at 0x140aa269f
    #[br(if(ver < SAVE_68))]
    #[bw(assert(timer.is_some() == (ver < SAVE_68)))]
    pub timer: Option<f32>,
    /// game: `kDefaultWaitTime`
    /// read at 0x140aa1546; named by the save's write in the same place (0x140aa2180, write at 0x140aa2834)
    #[br(if(ver < SAVE_68))]
    #[bw(assert(default_wait_time.is_some() == (ver < SAVE_68)))]
    pub default_wait_time: Option<u32>,
}

/// Read by `FUN_140a88940` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeActionGather {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `mTargetType`
    /// read at 0x140a889be; named by the save's write of this member at 0x140a8baf4
    pub target_kind: i32,
    /// game: `mNumberStops`
    /// read at 0x140a88a6b; named by the save's write of this member at 0x140a8bc87
    pub number_stops: u8,
    /// game: `mCurrentStop`
    /// read at 0x140a88ad3; named by the save's write of this member at 0x140a8be21
    pub current_stop: u8,
    /// game: `mTimePerStop`
    /// read at 0x140a88b3d; named by the save's write of this member at 0x140a8bfb1
    pub time_per_stop: f32,
    /// game: `mTimeAtCurrentStop`
    /// read at 0x140a88ba7; named by the save's write of this member at 0x140a8c143
    pub time_at_current_stop: f32,
    /// game: `mLastStopX`
    /// read at 0x140a88c21; named by the save's write of this member at 0x140a8c2d4
    pub last_stop_x: f32,
    /// game: `mLastStopY`
    /// read at 0x140a88c8b; named by the save's write of this member at 0x140a8c476
    pub last_stop_y: f32,
    /// game: `mFarmX`
    /// read at 0x140a88e26; named by the save's write of this member at 0x140a8c635
    pub farm_x: f32,
    /// game: `mFarmY`
    /// read at 0x140a88e9c; named by the save's write of this member at 0x140a8c7f5
    pub farm_y: f32,
    /// game: `mGatherX`
    /// read at 0x140a88f38; named by the save's write of this member at 0x140a8c9b5
    pub gather_x: f32,
    /// game: `mGatherY`
    /// read at 0x140a88fae; named by the save's write of this member at 0x140a8cb75
    pub gather_y: f32,
}

/// Read by `FUN_140a9a4d0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeActionMissile {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `velocity_x`
    /// read at 0x140a9a549; named by the save's write of this member at 0x140a9cde7
    pub velocity_x: f32,
    /// game: `velocity_y`
    /// read at 0x140a9a5e1; named by the save's write of this member at 0x140a9cf85
    pub velocity_y: f32,
    /// game: `velocity_z`
    /// read at 0x140a9a672; named by the save's write of this member at 0x140a9d111
    pub velocity_z: f32,
    /// game: `ballistic_velocity`
    /// read at 0x140a9a6dc; named by the save's write of this member at 0x140a9d2a3
    pub ballistic_velocity: f32,
    /// game: `ballistic_acceleration`
    /// read at 0x140a9a746; named by the save's write of this member at 0x140a9d433
    pub ballistic_acceleration: f32,
    /// game: `distance`
    /// read at 0x140a9a80c; named by the save's write of this member at 0x140a9d5c4
    pub distance: f32,
    /// game: `mHussiteCollsion`
    /// read at 0x140a9a890; named by the save's write of this member at 0x140a9d769
    pub hussite_collsion: u8,
    /// game: `mHussiteWagonId`
    /// read at 0x140a9a918; named by the save's write of this member at 0x140a9d927
    pub hussite_wagon_id: i32,
    /// game: `mInteractedWithAgility`
    /// read at 0x140a9a9a2; named by the save's write of this member at 0x140a9dae7
    pub interacted_with_agility: u8,
    /// game: `mProjectileData`
    /// read at 0x140a9ac7b; named by the save's write of this member at 0x140a9dca5
    pub projectile_data: [u8; 28],
    /// From 67 an i32 follows the projectile data (the firing unit's id in the corpus).
    #[br(if(ver >= SAVE_67))]
    #[bw(assert(unknown_67.is_some() == (ver >= SAVE_67)))]
    pub unknown_67: Option<i32>,
}

/// Read by `FUN_140a7c880` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeActionAttack {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `range`
    /// read at 0x140a7c94e; named by the save's write of this member at 0x140a80564
    pub range: f32,
    /// game: `min_range`
    /// read at 0x140a7c9e9; named by the save's write of this member at 0x140a806f4
    pub min_range: f32,
    /// game: `missile_id`
    /// read at 0x140a7ca82; named by the save's write of this member at 0x140a80884
    pub missile_id: i16,
    /// game: `frameDelay`
    /// read at 0x140a7cb1a; named by the save's write of this member at 0x140a80a14
    pub frame_delay: i16,
    /// game: `need_to_attack`
    /// read at 0x140a7cb8a; named by the save's write of this member at 0x140a80ba4
    pub need_to_attack: u8,
    /// game: `was_same_owner`
    /// read at 0x140a7cbfa; named by the save's write of this member at 0x140a80d3d
    pub was_same_owner: u8,
    /// game: `indirect_fire_flag`
    /// read at 0x140a7cc6a; named by the save's write of this member at 0x140a80eec
    pub indirect_fire_flag: u8,
    /// game: `short_val`
    /// read at 0x140a7ccdc; named by the save's write in the same place (0x140a80380, write at 0x140a810b9)
    pub short_val: u16,
    /// game: `short_val`
    /// read at 0x140a7cd6a; named by the save's write in the same place (0x140a80380, write at 0x140a8128b)
    pub short_val_2: u16,
    /// game: `short_val`
    /// read at 0x140a7cdf8; named by the save's write in the same place (0x140a80380, write at 0x140a8145c)
    pub short_val_3: u16,
    /// game: `short_val`
    /// read at 0x140a7ce9a; named by the save's write in the same place (0x140a80380, write at 0x140a8162e)
    /// Not in 63 (only three shorts before the target position, nothing after it).
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(short_val_4.is_some() == (ver >= SAVE_64)))]
    pub short_val_4: Option<u16>,
    /// game: `lastTargetPositionX`
    /// read at 0x140a7cf3d; named by the save's write of this member at 0x140a817e5
    pub last_target_position_x: f32,
    /// game: `lastTargetPositionY`
    /// read at 0x140a7cfb6; named by the save's write of this member at 0x140a819a5
    pub last_target_position_y: f32,
    /// game: `lastTargetPositionZ`
    /// read at 0x140a7d02f; named by the save's write of this member at 0x140a81b65
    pub last_target_position_z: f32,
    /// game: `interrupt_animation_at_frame`
    /// read at 0x140a7d0b9; named by the save's write of this member at 0x140a81d27
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(interrupt_animation_at_frame.is_some() == (ver >= SAVE_64)))]
    pub interrupt_animation_at_frame: Option<i16>,
    /// game: `short_val`
    /// read at 0x140a7d131; named by the save's write in the same place (0x140a80380, write at 0x140a81ef9)
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(short_val_5.is_some() == (ver >= SAVE_64)))]
    pub short_val_5: Option<u16>,
}

/// Read by `FUN_140a99480` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeActionMake {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `work_timer`
    /// read at 0x140a994f0; named by the save's write of this member at 0x140a99ba9
    pub work_timer: f32,
}

/// Read by `FUN_140a916c0` (`ActionHeroPower.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct ActionHeroPower {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `&mChargeType`
    /// read at 0x140a91771
    pub charge_kind: u16,
    /// game: `&mChargeType`
    /// helper 0x140a90f60
    pub charge_kind_2: i16,
    /// game: `&mChargeEvent`
    /// helper 0x140a91160
    pub charge_event: f32,
    /// game: `&specialSpriteId`
    /// read at 0x140a9197f
    pub special_sprite_id: u16,
    /// game: `&mSingleAttackTransform`
    /// read at 0x140a91ad1
    pub single_attack_transform: u8,
    /// game: `&mAIAction`
    /// helper 0x140a91060
    pub ai_action: i32,
    /// game: `&mAIOrder`
    /// helper 0x140a91060
    pub ai_order: i32,
    /// game: `&mAITargetId`
    /// helper 0x140a91060
    pub ai_target_id: i32,
    /// game: `&x`
    /// read at 0x140a91d92
    pub x: u32,
    /// game: `&y`
    /// read at 0x140a91eae
    pub y: u32,
    /// game: `&z`
    /// read at 0x140a91fca
    pub z: u32,
}

/// Read by `FUN_140a97a10` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, action_kind: i16, num_players: usize))]
#[bw(import(ver: u32, action_kind: i16, num_players: usize))]
pub struct RgeActionByKind {
    /// read by 0x140aa1240
    #[br(if(action_kind == 1), args(ver, num_players))]
    #[bw(assert(rge_action_move_to.is_some() == (action_kind == 1)))]
    #[bw(args(ver, num_players))]
    pub rge_action_move_to: Option<Box<RgeActionMoveTo>>,
    /// read by 0x140a85700
    #[br(if(action_kind == 3), args(ver, num_players))]
    #[bw(assert(rge_action_enter.is_some() == (action_kind == 3)))]
    #[bw(args(ver, num_players))]
    pub rge_action_enter: Option<Box<RgeActionEnter>>,
    /// read by 0x140a87da0
    #[br(if(action_kind == 4), args(ver, num_players))]
    #[bw(assert(rge_action_explore.is_some() == (action_kind == 4)))]
    #[bw(args(ver, num_players))]
    pub rge_action_explore: Option<Box<RgeAction>>,
    /// read by 0x140a88940
    #[br(if(action_kind == 5), args(ver, num_players))]
    #[bw(assert(rge_action_gather.is_some() == (action_kind == 5)))]
    #[bw(args(ver, num_players))]
    pub rge_action_gather: Option<Box<RgeActionGather>>,
    /// read by 0x140a9a4d0
    #[br(if(action_kind == 8), args(ver, num_players))]
    #[bw(assert(rge_action_missile.is_some() == (action_kind == 8)))]
    #[bw(args(ver, num_players))]
    pub rge_action_missile: Option<Box<RgeActionMissile>>,
    /// read by 0x140a7c880
    #[br(if(action_kind == 9), args(ver, num_players))]
    #[bw(assert(rge_action_attack.is_some() == (action_kind == 9)))]
    #[bw(args(ver, num_players))]
    pub rge_action_attack: Option<Box<RgeActionAttack>>,
    /// read by 0x140a84700
    #[br(if(action_kind == 10), args(ver, num_players))]
    #[bw(assert(rge_action_bird.is_some() == (action_kind == 10)))]
    #[bw(args(ver, num_players))]
    pub rge_action_bird: Option<Box<RgeAction>>,
    /// read by 0x140a90c60
    #[br(if(action_kind == 13), args(ver, num_players))]
    #[bw(assert(rge_action_guard.is_some() == (action_kind == 13)))]
    #[bw(args(ver, num_players))]
    pub rge_action_guard: Option<Box<RgeAction>>,
    /// read by 0x140a99480
    #[br(if(action_kind == 21), args(ver, num_players))]
    #[bw(assert(rge_action_make.is_some() == (action_kind == 21)))]
    #[bw(args(ver, num_players))]
    pub rge_action_make: Option<Box<RgeActionMake>>,
    /// read by 0x140a916c0
    #[br(if(action_kind == 126), args(ver, num_players))]
    #[bw(assert(action_hero_power.is_some() == (action_kind == 126)))]
    #[bw(args(ver, num_players))]
    pub action_hero_power: Option<Box<ActionHeroPower>>,
}

/// Read by `FUN_140aad670` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionBuild {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `added_to_num_builders`
    /// read at 0x140aad6db; named by the save's write of this member at 0x140aae049
    pub added_to_num_builders: i32,
}

/// Read by `FUN_140acb1e0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionMakeObj {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `obj_id`
    /// read at 0x140acb2d2; named by the save's write of this member at 0x140acf6d3
    pub obj_id: i16,
    /// game: `work_done`
    /// read at 0x140acb36a; named by the save's write of this member at 0x140acf865
    pub work_done: f32,
    /// game: `unique_id`
    /// read at 0x140acb405; named by the save's write of this member at 0x140acf9ef
    pub unique_id: i32,
    /// game: `mTrainTime`
    /// read at 0x140acb48b; named by the save's write of this member at 0x140acfb7f
    /// Not before 66 (as in the production queue entries).
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(train_time.is_some() == (ver >= SAVE_66)))]
    pub train_time: Option<i16>,
    /// game: `mButtonLocationId`
    /// read at 0x140acb501; named by the save's write of this member at 0x140acfd0f
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(button_location_id.is_some() == (ver >= SAVE_66)))]
    pub button_location_id: Option<i32>,
}

/// Read by `FUN_140ad0840` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionMakeTech {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `tech_id`
    /// read at 0x140ad08ae; named by the save's write of this member at 0x140ad2343
    pub tech_id: i16,
    /// game: `unique_id`
    /// read at 0x140ad0945; named by the save's write of this member at 0x140ad24d5
    pub unique_id: i32,
    /// game: `m_researchProgress`
    /// read at 0x140ad09ed; named by the save's write of this member at 0x140ad2662
    pub research_progress: f32,
    /// game: `actual_start_time`
    /// read at 0x140ad0b62; named by the save's write of this member at 0x140ad27f1
    pub actual_start_time: u32,
}

/// Read by `FUN_140ab3b70` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionConvert {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `was_same_owner`
    /// read at 0x140ab3c16; named by the save's write of this member at 0x140ab8c24
    pub was_same_owner: u8,
    /// game: `requiredRange`
    /// read at 0x140ab3caa; named by the save's write of this member at 0x140ab8db5
    pub required_range: f32,
    /// game: `mTotalTimer`
    /// read at 0x140ab3d49; named by the save's write of this member at 0x140ab8f32
    pub total_timer: f32,
    /// game: `target_locked`
    /// read at 0x140ab3dc5; named by the save's write of this member at 0x140ab90c1
    pub target_locked: u8,
    /// game: `save_own_master`
    /// read at 0x140ab3e30; named by the save's write of this member at 0x140ab9253
    pub save_own_master: u8,
    /// game: `save_speed`
    /// read at 0x140ab3e9b; named by the save's write of this member at 0x140ab93e4
    pub save_speed: f32,
    /// game: `lastTargetXPoint`
    /// read at 0x140ab3f17; named by the save's write of this member at 0x140ab9586
    pub last_target_xpoint: f32,
    /// game: `lastTargetYPoint`
    /// read at 0x140ab3f8b; named by the save's write of this member at 0x140ab9745
    pub last_target_ypoint: f32,
    /// game: `savedTargetID`
    /// read at 0x140ab3ffe; named by the save's write of this member at 0x140ab9905
    pub saved_target_id: i32,
}

/// Read by `FUN_140ada4c0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionRepair {
    /// read by 0x140a7a2f0
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `save_target_command_flag`
    /// read at 0x140ada6a9
    pub save_target_command_flag: u8,
    /// game: `added_to_num_builders`
    /// read at 0x140ada856
    pub added_to_num_builders: i32,
}

/// Read by `FUN_140aa8a10` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionArtifact {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `mAutomoveLivestock`
    /// read at 0x140aa8a78; named by the save's write of this member at 0x140aacc79
    pub automove_livestock: u8,
}

/// Read by `FUN_140abc4d0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionDiscoveryArtifact {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// HD TRIBE_Action_Discovery_Artifact::flags (uchar*), one per player
    #[br(count = num_players)]
    #[bw(assert(flags.len() == num_players))]
    pub flags: Vec<u8>,
}

/// Read by `FUN_140ac3010` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionHunt {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `targetType`
    /// read at 0x140ac3159; named by the save's write of this member at 0x140ac5765
    pub target_kind: i32,
    /// game: `moved_sheep`
    /// read at 0x140ac31f7; named by the save's write in the same place (0x140ac5580, write at 0x140ac58f5)
    pub moved_sheep: u32,
    /// game: `sheep_still_time`
    /// read at 0x140ac3364; named by the save's write in the same place (0x140ac5580, write at 0x140ac5a81)
    pub sheep_still_time: u16,
    /// game: `sheep_start_x`
    /// read at 0x140ac33d2; named by the save's write in the same place (0x140ac5580, write at 0x140ac5c13)
    pub sheep_start_x: u32,
    /// game: `sheep_start_y`
    /// read at 0x140ac3446; named by the save's write in the same place (0x140ac5580, write at 0x140ac5da4)
    pub sheep_start_y: u32,
    /// game: `sheep_drop_site_id`
    /// read at 0x140ac34ba; named by the save's write in the same place (0x140ac5580, write at 0x140ac5f34)
    pub sheep_drop_site_id: u32,
}

/// Read by `FUN_140adea70` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionTrade {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `trade_attribute`
    /// read at 0x140adeb93; named by the save's write of this member at 0x140ae2748
    pub trade_attribute: u8,
    /// game: `trade_left`
    /// read at 0x140adec24; named by the save's write of this member at 0x140ae28e7
    pub trade_left: f32,
    /// game: `total_trade`
    /// read at 0x140adec8e; named by the save's write of this member at 0x140ae2a81
    pub total_trade: f32,
    /// game: `pick_up_x`
    /// read at 0x140aded15; named by the save's write of this member at 0x140ae2c13
    pub pick_up_x: f32,
    /// game: `pick_up_y`
    /// read at 0x140aded7f; named by the save's write of this member at 0x140ae2da3
    pub pick_up_y: f32,
    /// game: `converted_resource`
    /// read at 0x140adee0b; named by the save's write of this member at 0x140ae2f33
    pub converted_resource: i16,
    /// game: `conversion_rate`
    /// read at 0x140adee7a; named by the save's write of this member at 0x140ae30d5
    pub conversion_rate: f32,
}

/// Read by `FUN_140ae8fa0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionWonder {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `wonder_time`
    /// read at 0x140ae9099; named by the save's write of this member at 0x140aec119
    pub wonder_time: f32,
    /// game: `hun_bonus`
    /// read at 0x140ae9146; named by the save's write of this member at 0x140aec2af
    pub hun_bonus: u8,
}

/// Read by `FUN_140abdba0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionGather {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `targetType`
    /// read at 0x140abdc88; named by the save's write of this member at 0x140abe9e9
    pub target_kind: i32,
}

/// Read by `FUN_140ac1bc0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionHousing {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `unique_id`
    /// read at 0x140ac1c20; named by the save's write of this member at 0x140ac26b9
    pub unique_id: i32,
}

/// Read by `FUN_140ad5090` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionPack {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `unique_id`
    /// read at 0x140ad517f; named by the save's write of this member at 0x140ad6423
    pub unique_id: i32,
    /// game: `m_packStatus`
    /// read at 0x140ad5217; named by the save's write of this member at 0x140ad65a2
    pub pack_status: u8,
    /// game: `mTimer`
    /// read at 0x140ad52be; named by the save's write of this member at 0x140ad672f
    pub timer: f32,
}

/// Read by `FUN_140ae59d0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionUnpack {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `unique_id`
    /// read at 0x140ae5ac0; named by the save's write of this member at 0x140ae6f73
    pub unique_id: i32,
    /// game: `m_unpackStatus`
    /// read at 0x140ae5b58; named by the save's write of this member at 0x140ae7105
    pub unpack_status: u8,
    /// game: `range`
    /// read at 0x140ae5bff; named by the save's write of this member at 0x140ae7292
    pub range: f32,
    /// game: `mTimer`
    /// read at 0x140ae5c8b; named by the save's write of this member at 0x140ae7421
    pub timer: f32,
}

/// Read by `FUN_140ad3080` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionOffboardTrade {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `trade_route_being_used`
    /// read at 0x140ad30eb; named by the save's write of this member at 0x140ad3abf
    pub trade_route_being_used: i32,
    /// game: `trade_route_being_explored`
    /// read at 0x140ad317d; named by the save's write of this member at 0x140ad3c50
    pub trade_route_being_explored: i32,
}

/// Read by `FUN_140ae4820` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionUnitTransform {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `transform_id`
    /// read at 0x140ae4908; named by the save's write of this member at 0x140ae5079
    pub transform_id: i32,
}

/// Read by `FUN_140ae8220` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeActionWaitSolidify {
    /// read by 0x140a73f00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action: RgeAction,
    /// game: `mTargetBuildingId`
    /// read at 0x140ae8279; named by the save's write of this member at 0x140ae89a9
    pub target_building_id: i32,
}

/// Read by `FUN_140ac9b40` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, action_kind: i16, num_players: usize))]
#[bw(import(ver: u32, action_kind: i16, num_players: usize))]
pub struct Action {
    /// read by 0x140a85700
    #[br(if(action_kind == 3), args(ver, num_players))]
    #[bw(assert(rge_action_enter.is_some() == (action_kind == 3)))]
    #[bw(args(ver, num_players))]
    pub rge_action_enter: Option<Box<RgeActionEnter>>,
    /// unnamed in the binary
    /// read by 0x140a97a10
    #[br(if(!(action_kind == 3 || action_kind == 12 || action_kind == 14 || action_kind == 101 || action_kind == 102 || action_kind == 103 || action_kind == 104 || action_kind == 105 || action_kind == 106 || action_kind == 107 || action_kind == 108 || action_kind == 110 || action_kind == 111 || action_kind == 120 || action_kind == 121 || action_kind == 122 || action_kind == 123 || action_kind == 124 || action_kind == 125 || action_kind == 131 || action_kind == 132 || action_kind == 133 || action_kind == 134 || action_kind == 135 || action_kind == 136 || action_kind == 149 || action_kind == 154)), args(ver, action_kind, num_players))]
    #[bw(assert(rge_action_by_kind.is_some() == (!(action_kind == 3 || action_kind == 12 || action_kind == 14 || action_kind == 101 || action_kind == 102 || action_kind == 103 || action_kind == 104 || action_kind == 105 || action_kind == 106 || action_kind == 107 || action_kind == 108 || action_kind == 110 || action_kind == 111 || action_kind == 120 || action_kind == 121 || action_kind == 122 || action_kind == 123 || action_kind == 124 || action_kind == 125 || action_kind == 131 || action_kind == 132 || action_kind == 133 || action_kind == 134 || action_kind == 135 || action_kind == 136 || action_kind == 149 || action_kind == 154))))]
    #[bw(args(ver, action_kind, num_players))]
    pub rge_action_by_kind: Option<Box<RgeActionByKind>>,
    /// read by 0x140aa3b20
    #[br(if(action_kind == 12), args(ver, num_players))]
    #[bw(assert(rge_action_transport.is_some() == (action_kind == 12)))]
    #[bw(args(ver, num_players))]
    pub rge_action_transport: Option<Box<RgeAction>>,
    /// read by 0x140aa4b90
    #[br(if(action_kind == 14), args(ver, num_players))]
    #[bw(assert(rge_action_transport_over_wall.is_some() == (action_kind == 14)))]
    #[bw(args(ver, num_players))]
    pub rge_action_transport_over_wall: Option<Box<RgeAction>>,
    /// read by 0x140aad670
    #[br(if(action_kind == 101), args(ver, num_players))]
    #[bw(assert(tribe_action_build.is_some() == (action_kind == 101)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_build: Option<Box<TribeActionBuild>>,
    /// read by 0x140acb1e0
    #[br(if(action_kind == 102), args(ver, num_players))]
    #[bw(assert(tribe_action_make_obj.is_some() == (action_kind == 102)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_make_obj: Option<Box<TribeActionMakeObj>>,
    /// read by 0x140ad0840
    #[br(if(action_kind == 103), args(ver, num_players))]
    #[bw(assert(tribe_action_make_tech.is_some() == (action_kind == 103)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_make_tech: Option<Box<TribeActionMakeTech>>,
    /// read by 0x140ab3b70
    #[br(if(action_kind == 104), args(ver, num_players))]
    #[bw(assert(tribe_action_convert.is_some() == (action_kind == 104)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_convert: Option<Box<TribeActionConvert>>,
    /// read by 0x140ac07e0
    #[br(if(action_kind == 105), args(ver, num_players))]
    #[bw(assert(tribe_action_heal.is_some() == (action_kind == 105)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_heal: Option<Box<RgeAction>>,
    /// read by 0x140ad8110
    #[br(if(action_kind == 106), args(ver, num_players))]
    #[bw(assert(tribe_action_repair.is_some() == (action_kind == 106)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_repair: Option<Box<TribeActionRepair>>,
    /// read by 0x140aa8a10
    #[br(if(action_kind == 107), args(ver, num_players))]
    #[bw(assert(tribe_action_artifact.is_some() == (action_kind == 107)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_artifact: Option<Box<TribeActionArtifact>>,
    /// read by 0x140abc4d0
    #[br(if(action_kind == 108), args(ver, num_players))]
    #[bw(assert(tribe_action_discovery_artifact.is_some() == (action_kind == 108)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_discovery_artifact: Option<Box<TribeActionDiscoveryArtifact>>,
    /// read by 0x140ac3010
    #[br(if(action_kind == 110), args(ver, num_players))]
    #[bw(assert(tribe_action_hunt.is_some() == (action_kind == 110)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_hunt: Option<Box<TribeActionHunt>>,
    /// read by 0x140adea70
    #[br(if(action_kind == 111), args(ver, num_players))]
    #[bw(assert(tribe_action_trade.is_some() == (action_kind == 111)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_trade: Option<Box<TribeActionTrade>>,
    /// read by 0x140ae8fa0
    #[br(if(action_kind == 120), args(ver, num_players))]
    #[bw(assert(tribe_action_wonder.is_some() == (action_kind == 120)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_wonder: Option<Box<TribeActionWonder>>,
    /// read by 0x140abd5c0
    #[br(if(action_kind == 121), args(ver, num_players))]
    #[bw(assert(tribe_action_farm.is_some() == (action_kind == 121)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_farm: Option<Box<RgeAction>>,
    /// read by 0x140abdba0
    #[br(if(action_kind == 122), args(ver, num_players))]
    #[bw(assert(tribe_action_gather.is_some() == (action_kind == 122)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_gather: Option<Box<TribeActionGather>>,
    /// read by 0x140ac1bc0
    #[br(if(action_kind == 123), args(ver, num_players))]
    #[bw(assert(tribe_action_housing.is_some() == (action_kind == 123)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_housing: Option<Box<TribeActionHousing>>,
    /// read by 0x140ad5090
    #[br(if(action_kind == 124), args(ver, num_players))]
    #[bw(assert(tribe_action_pack.is_some() == (action_kind == 124)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_pack: Option<Box<TribeActionPack>>,
    /// read by 0x140ae59d0
    #[br(if(action_kind == 125), args(ver, num_players))]
    #[bw(assert(tribe_action_unpack.is_some() == (action_kind == 125)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_unpack: Option<Box<TribeActionUnpack>>,
    /// read by 0x140ad3080
    #[br(if(action_kind == 131), args(ver, num_players))]
    #[bw(assert(tribe_action_offboard_trade.is_some() == (action_kind == 131)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_offboard_trade: Option<Box<TribeActionOffboardTrade>>,
    /// read by 0x140ad70c0
    #[br(if(action_kind == 132), args(ver, num_players))]
    #[bw(assert(tribe_action_pickup_relic.is_some() == (action_kind == 132)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_pickup_relic: Option<Box<RgeAction>>,
    /// read by 0x140ab2f40
    #[br(if(action_kind == 133), args(ver, num_players))]
    #[bw(assert(tribe_action_charge.is_some() == (action_kind == 133)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_charge: Option<Box<RgeAction>>,
    /// read by 0x140ae4820
    #[br(if(action_kind == 134), args(ver, num_players))]
    #[bw(assert(tribe_action_unit_transform.is_some() == (action_kind == 134)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_unit_transform: Option<Box<TribeActionUnitTransform>>,
    /// read by 0x140ab1c20
    #[br(if(action_kind == 135), args(ver, num_players))]
    #[bw(assert(tribe_action_capture.is_some() == (action_kind == 135)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_capture: Option<Box<RgeAction>>,
    /// read by 0x140abb720
    #[br(if(action_kind == 136), args(ver, num_players))]
    #[bw(assert(tribe_action_deliver_relic.is_some() == (action_kind == 136)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_deliver_relic: Option<Box<RgeAction>>,
    /// read by 0x140adb7a0
    #[br(if(action_kind == 149), args(ver, num_players))]
    #[bw(assert(tribe_action_shepherd.is_some() == (action_kind == 149)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_shepherd: Option<Box<RgeAction>>,
    /// read by 0x140ae8220
    #[br(if(action_kind == 154), args(ver, num_players))]
    #[bw(assert(tribe_action_wait_solidify.is_some() == (action_kind == 154)))]
    #[bw(args(ver, num_players))]
    pub tribe_action_wait_solidify: Option<Box<TribeActionWaitSolidify>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct ActionListEntry1 {
    /// the type the action factory (param_4) switches on
    pub action_kind: i16,
    /// unnamed in the binary
    /// read by 0x140ac9b40
    #[br(if(action_kind != 0), args(ver, action_kind, num_players))]
    #[bw(assert(action.is_some() == ((*action_kind) != 0)))]
    #[bw(args(ver, (*action_kind), num_players))]
    pub action: Option<Box<Action>>,
}

/// Read by `FUN_140a98850` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct ActionList {
    /// unnamed in the binary
    /// entries until a action_kind of 0, that one included
    #[br(parse_with = binrw::helpers::until(|entry: &ActionListEntry1| entry.action_kind == 0), args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub action_kind_list: Vec<ActionListEntry1>,
}

impl Default for ActionList {
    fn default() -> Self {
        Self {
            action_kind_list: vec![Default::default()],
        }
    }
}
