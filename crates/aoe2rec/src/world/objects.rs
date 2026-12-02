//! Objects (units, buildings, missiles) and the object lists.

use super::actions::ActionList;
use super::own_definitions::{
    OwnRgeMasterActionObject, OwnRgeMasterAnimatedObject, OwnRgeMasterMissileObject,
    OwnRgeMasterMovingObject, OwnRgeMasterStaticObject, OwnTribeMasterBuildingObject,
    OwnTribeMasterCombatObject,
};
use super::shapes::SigString;
use super::sprites::{ActiveSpriteList, Particle};
use super::unit_ai::{
    TribeBuildingUnitAiModule, TribeElephantUnitAiModule, TribeTowerUnitAiModule, UnitAiModule,
};
use super::{SAVE_64, SAVE_66, SAVE_68, SAVE_68_9};
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct RgeStaticObjectEntry1 {
    /// game: `&attributeType`
    /// read at 0x1411a02cc
    pub attribute_kind: u16,
    /// game: `&amount`
    /// read at 0x1411a0399
    pub amount: u32,
}

/// Read by `FUN_14119df60` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeStaticObject {
    /// game: `byte_val`
    /// the owner's player id: `param_1[0x27] = FUN_14152fe40(world, byte_val)`, HD RGE_Static_Object::owner
    pub owner: u8,
    /// game: `short_val`
    /// the master's index: `owner->master_objects[short_val]` (param_1\[0x14\]), HD RGE_Static_Object::master_obj
    pub master_obj: i16,
    /// game: `short_val`
    /// the sprite's index: `world->sprites[short_val]` when not negative (param_1\[0x28\]), HD RGE_Static_Object::sprite
    pub sprite: i16,
    /// game: `long_val`
    /// the id of the object it is inside, -1 for none; kept as id + 1 (param_1\[0x5e\]), HD RGE_Static_Object::inside_obj
    pub inside_obj: i32,
    /// game: `readTemp`
    /// stored through the hit-point key chain (param_1\[0x4f\]), HD RGE_Static_Object::hp
    pub hp: f32,
    /// game: `object_state`
    /// read at 0x14119e9b7
    pub object_state: u8,
    /// game: `sleep_flag`
    /// read at 0x14119eb80
    pub sleep_flag: u8,
    /// game: `dopple_flag`
    /// read at 0x14119ed4e
    pub dopple_flag: u8,
    /// game: `goto_sleep_flag`
    /// read at 0x14119ee9d
    pub goto_sleep_flag: u8,
    /// game: `id`
    /// read at 0x14119effa
    pub id: i32,
    /// game: `facet`
    /// read at 0x14119f148
    pub facet: u8,
    /// game: `tX`
    /// read at 0x14119f29a
    pub tx: f32,
    /// game: `tY`
    /// read at 0x14119f3ea
    pub ty: f32,
    /// game: `tZ`
    /// read at 0x14119f53a
    pub tz: f32,
    /// game: `screen_x_offset`
    /// read at 0x14119f796
    pub screen_xoffset: i16,
    /// game: `screen_y_offset`
    /// read at 0x14119f8eb
    pub screen_yoffset: i16,
    /// game: `shadow_x_offset`
    /// read at 0x14119fa3d
    pub shadow_xoffset: i16,
    /// game: `shadow_y_offset`
    /// read at 0x14119fb8b
    pub shadow_yoffset: i16,
    /// game: `attribute_type_held`
    /// read at 0x14119fdfb
    pub attribute_kind_held: i16,
    /// game: `attribute_amount_held`
    /// read at 0x14119ff4b
    pub attribute_amount_held: f32,
    /// game: `&attributesSize`
    /// read at 0x1411a00c3
    pub attributes_size: u16,
    /// a loop of 2 reads; named after its count `attributes_size`
    /// aoe2rec: a version gate in the count: before 66 the u16 is not followed by entries
    /// (2 with none in the corpus).
    #[br(count = if ver >= SAVE_66 { attributes_size as usize } else { 0 })]
    #[bw(assert(attributes.is_empty() || attributes.len() == usize::from(*attributes_size)))]
    pub attributes: Vec<RgeStaticObjectEntry1>,
    /// game: `mWorkerNum`
    /// read at 0x1411a0485
    pub worker_num: i32,
    /// game: `curr_damage_percent`
    /// read at 0x1411a0958
    /// Not before 66.
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(curr_damage_percent.is_some() == (ver >= SAVE_66)))]
    pub curr_damage_percent: Option<i8>,
    /// game: `damaged_lately_timer`
    /// read at 0x1411a0abb
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(damaged_lately_timer.is_some() == (ver >= SAVE_66)))]
    pub damaged_lately_timer: Option<i8>,
    /// game: `short_val`
    /// read at 0x1411a0c2e
    pub short_val: i16,
    /// game: `mTimeSinceLastAttackOrderOrDamageInflictedOrReceived`
    /// read at 0x1411a0d8e
    pub time_since_last_attack_order_or_damage_inflicted_or_received: u32,
    /// game: `underAttackValue`
    /// read at 0x1411a0f06
    pub under_attack_value: u8,
    /// game: `numberUnits`
    /// read at 0x1411a1a43
    #[br(temp)]
    #[bw(try_calc = i32::try_from(temp_int.len()))]
    number_units: i32,
    /// game: `tempInt`
    /// read at 0x1411a1bf3
    #[br(count = number_units.max(0) as usize)]
    pub temp_int: Vec<i32>,
    /// game: `mGroupID`
    /// read at 0x1411a1d9f
    pub group_id: i32,
    /// game: `mGroupFlag`
    /// read at 0x1411a1e63
    pub group_flag: i32,
    /// game: `mDeletionEnabled`
    /// read at 0x1411a1f27
    pub deletion_enabled: u8,
    /// game: `mROOAlreadyCalled`
    /// read at 0x1411a1feb
    pub roo_already_called: u8,
    /// game: `hasOwnMasterObject`
    /// read at 0x1411a20b6
    pub has_own_master_object: u8,
    /// game: `hasSuccessorMasterObj`
    /// read at 0x1411a2167
    pub has_successor_master_obj: u8,
    /// game: `masterType`
    /// read at 0x1411a222a
    #[br(if(has_own_master_object != 0))]
    #[bw(assert(master_kind.is_some() == ((*has_own_master_object) != 0)))]
    pub master_kind: Option<u8>,
    /// read by 0x1410ed770
    #[br(if(has_own_master_object != 0 && master_kind.unwrap_or_default() == 10), args(ver))]
    #[bw(assert(rge_master_static_object.is_some() == ((*has_own_master_object) != 0 && (*master_kind).unwrap_or_default() == 10)))]
    #[bw(args(ver))]
    pub rge_master_static_object: Option<Box<OwnRgeMasterStaticObject>>,
    /// read by 0x1410a69e0
    #[br(if(has_own_master_object != 0 && master_kind.unwrap_or_default() == 20), args(ver))]
    #[bw(assert(rge_master_animated_object.is_some() == ((*has_own_master_object) != 0 && (*master_kind).unwrap_or_default() == 20)))]
    #[bw(args(ver))]
    pub rge_master_animated_object: Option<Box<OwnRgeMasterAnimatedObject>>,
    /// read by 0x1410d95b0
    #[br(if(has_own_master_object != 0 && master_kind.unwrap_or_default() == 30), args(ver))]
    #[bw(assert(rge_master_moving_object.is_some() == ((*has_own_master_object) != 0 && (*master_kind).unwrap_or_default() == 30)))]
    #[bw(args(ver))]
    pub rge_master_moving_object: Option<Box<OwnRgeMasterMovingObject>>,
    /// read by 0x141094b50
    #[br(if(has_own_master_object != 0 && master_kind.unwrap_or_default() == 40), args(ver))]
    #[bw(assert(rge_master_action_object.is_some() == ((*has_own_master_object) != 0 && (*master_kind).unwrap_or_default() == 40)))]
    #[bw(args(ver))]
    pub rge_master_action_object: Option<Box<OwnRgeMasterActionObject>>,
    /// read by 0x1410d1050
    #[br(if(has_own_master_object != 0 && master_kind.unwrap_or_default() == 60), args(ver))]
    #[bw(assert(rge_master_missile_object.is_some() == ((*has_own_master_object) != 0 && (*master_kind).unwrap_or_default() == 60)))]
    #[bw(args(ver))]
    pub rge_master_missile_object: Option<Box<OwnRgeMasterMissileObject>>,
    /// read by 0x14124aec0
    #[br(if(has_own_master_object != 0 && master_kind.unwrap_or_default() == 70), args(ver))]
    #[bw(assert(tribe_master_combat_object.is_some() == ((*has_own_master_object) != 0 && (*master_kind).unwrap_or_default() == 70)))]
    #[bw(args(ver))]
    pub tribe_master_combat_object: Option<Box<OwnTribeMasterCombatObject>>,
    /// read by 0x141229a30
    #[br(if(has_own_master_object != 0 && master_kind.unwrap_or_default() == 80), args(ver))]
    #[bw(assert(tribe_master_building_object.is_some() == ((*has_own_master_object) != 0 && (*master_kind).unwrap_or_default() == 80)))]
    #[bw(args(ver))]
    pub tribe_master_building_object: Option<Box<OwnTribeMasterBuildingObject>>,
    /// game: `masterType`
    /// read at 0x1411a2714
    #[br(if(has_successor_master_obj != 0))]
    #[bw(assert(master_kind_2.is_some() == ((*has_successor_master_obj) != 0)))]
    pub master_kind_2: Option<u8>,
    /// read by 0x1410ed770
    #[br(if(has_successor_master_obj != 0 && master_kind_2.unwrap_or_default() == 10), args(ver))]
    #[bw(assert(rge_master_static_object_2.is_some() == ((*has_successor_master_obj) != 0 && (*master_kind_2).unwrap_or_default() == 10)))]
    #[bw(args(ver))]
    pub rge_master_static_object_2: Option<Box<OwnRgeMasterStaticObject>>,
    /// read by 0x1410a69e0
    #[br(if(has_successor_master_obj != 0 && master_kind_2.unwrap_or_default() == 20), args(ver))]
    #[bw(assert(rge_master_animated_object_2.is_some() == ((*has_successor_master_obj) != 0 && (*master_kind_2).unwrap_or_default() == 20)))]
    #[bw(args(ver))]
    pub rge_master_animated_object_2: Option<Box<OwnRgeMasterAnimatedObject>>,
    /// read by 0x1410d95b0
    #[br(if(has_successor_master_obj != 0 && master_kind_2.unwrap_or_default() == 30), args(ver))]
    #[bw(assert(rge_master_moving_object_2.is_some() == ((*has_successor_master_obj) != 0 && (*master_kind_2).unwrap_or_default() == 30)))]
    #[bw(args(ver))]
    pub rge_master_moving_object_2: Option<Box<OwnRgeMasterMovingObject>>,
    /// read by 0x141094b50
    #[br(if(has_successor_master_obj != 0 && master_kind_2.unwrap_or_default() == 40), args(ver))]
    #[bw(assert(rge_master_action_object_2.is_some() == ((*has_successor_master_obj) != 0 && (*master_kind_2).unwrap_or_default() == 40)))]
    #[bw(args(ver))]
    pub rge_master_action_object_2: Option<Box<OwnRgeMasterActionObject>>,
    /// read by 0x1410d1050
    #[br(if(has_successor_master_obj != 0 && master_kind_2.unwrap_or_default() == 60), args(ver))]
    #[bw(assert(rge_master_missile_object_2.is_some() == ((*has_successor_master_obj) != 0 && (*master_kind_2).unwrap_or_default() == 60)))]
    #[bw(args(ver))]
    pub rge_master_missile_object_2: Option<Box<OwnRgeMasterMissileObject>>,
    /// read by 0x14124aec0
    #[br(if(has_successor_master_obj != 0 && master_kind_2.unwrap_or_default() == 70), args(ver))]
    #[bw(assert(tribe_master_combat_object_2.is_some() == ((*has_successor_master_obj) != 0 && (*master_kind_2).unwrap_or_default() == 70)))]
    #[bw(args(ver))]
    pub tribe_master_combat_object_2: Option<Box<OwnTribeMasterCombatObject>>,
    /// read by 0x141229a30
    #[br(if(has_successor_master_obj != 0 && master_kind_2.unwrap_or_default() == 80), args(ver))]
    #[bw(assert(tribe_master_building_object_2.is_some() == ((*has_successor_master_obj) != 0 && (*master_kind_2).unwrap_or_default() == 80)))]
    #[bw(args(ver))]
    pub tribe_master_building_object_2: Option<Box<OwnTribeMasterBuildingObject>>,
    /// game: `temp_load_sprite_list`
    /// read at 0x1411a2c56
    pub temp_load_sprite_list: u8,
    /// unnamed in the binary
    /// read by 0x1413b87c0
    #[br(if(!(temp_load_sprite_list == 0)), args(ver))]
    #[bw(assert(active_sprite_list.is_some() == (!((*temp_load_sprite_list) == 0))))]
    #[bw(args(ver))]
    pub active_sprite_list: Option<Box<ActiveSpriteList>>,
    /// game: `short_val`
    /// read at 0x1411a2eee
    pub short_val_2: i16,
    /// read by 0x1408cb520; named by the save's write in the same place (0x1411985d0)
    #[br(if(short_val_2 != 0), args(ver))]
    #[bw(assert(particle_instance.is_some() == ((*short_val_2) != 0)))]
    pub particle_instance: Option<Box<Particle>>,
    /// game: `short_val`
    /// read at 0x1411a307a
    #[br(temp)]
    #[bw(try_calc = i16::try_from(instance.len()))]
    short_val_3: i16,
    /// read by 0x1408cb520; named by the save's write in the same place (0x1411985d0)
    #[br(count = short_val_3.max(0) as usize, args { inner: (ver,) })]
    pub instance: Vec<Particle>,
    /// game: `short_val`
    /// read at 0x1411a31fe
    #[br(temp)]
    #[bw(try_calc = i16::try_from(instance_2.len()))]
    short_val_4: i16,
    /// read by 0x1408cb520; named by the save's write in the same place (0x1411985d0)
    #[br(count = short_val_4.max(0) as usize, args { inner: (ver,) })]
    pub instance_2: Vec<Particle>,
    /// game: `mLastHumanOrderTime`
    /// read at 0x1411a33f2
    pub last_human_order_time: u32,
    /// game: `mTransportShipElephantJokeEnabled`
    /// read at 0x1411a351a
    pub transport_ship_elephant_joke_enabled: u8,
    /// game: `mTransportShipElephantJokeSpriteId`
    /// read at 0x1411a35cd
    pub transport_ship_elephant_joke_sprite_id: i32,
    /// game: `mSpriteOverrideId`
    /// read at 0x1411a36a1
    pub sprite_override_id: i16,
    /// game: `mColorOverrideId`
    /// read at 0x1411a376e
    pub color_override_id: i16,
    /// game: `mCivNameOverride`
    /// helper 0x140932010
    pub civ_name_override: SigString,
    /// game: `mPlayerNameOverride`
    /// helper 0x140932010
    pub player_name_override: SigString,
    /// game: `mUnitTargetingFlag`
    /// read at 0x1411a39c7
    pub unit_targeting_flag: u8,
    /// game: `mUnitAttackableFlag`
    /// read at 0x1411a3a94
    pub unit_attackable_flag: u8,
    /// game: `mSelectObjectFlag`
    /// read at 0x1411a3b61
    /// Not in 63 (one of the four flags is missing; this one assumed, since the others read
    /// as plausible values for every object).
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(select_object_flag.is_some() == (ver >= SAVE_64)))]
    pub select_object_flag: Option<u8>,
    /// game: `mTempUnitGroupRemoval`
    /// read at 0x1411a3c2e
    pub temp_unit_group_removal: u8,
    /// game: `mParentPastureID`
    /// read at 0x1411a3cfc
    pub parent_pasture_id: i32,
    /// game: `mMyPastureId`
    /// read at 0x1411a3daf
    pub my_pasture_id: i32,
    /// game: `transient_attribute_type_held`
    /// read at 0x1411a3e73
    pub transient_attribute_kind_held: i16,
    /// game: `transient_attribute_amount_held`
    /// read at 0x1411a3f26
    pub transient_attribute_amount_held: f32,
    /// game: `mCaptionId`
    /// read at 0x1411a3fea
    pub caption_id: u32,
    /// game: `captionLength`
    /// read at 0x1411a40ad
    /// Before 66 the object ends after caption_id.
    #[br(temp, if(ver >= SAVE_66))]
    #[bw(try_calc = caption.as_ref().map(|v| i32::try_from(v.len())).transpose())]
    caption_length: Option<i32>,
    /// game: `mCaption.c_str()`
    /// read at 0x1411a417a; named by the save's write in the same place (0x1411985d0, write at 0x14119cff1)
    #[br(if(ver >= SAVE_66), count = caption_length.unwrap_or(0).max(0) as usize)]
    #[bw(assert(caption.is_some() == (ver >= SAVE_66)))]
    pub caption: Option<Vec<u8>>,
}

/// Read by `FUN_141072310` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeAnimatedObject {
    /// read by 0x14119df60
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_static_object: RgeStaticObject,
    /// game: `mCurrentSpeed`
    /// read at 0x1410724f1
    pub current_speed: f32,
}

/// Read by `FUN_140f97360` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct PathData {
    /// game: `mID`
    /// read at 0x140f973d1
    pub id: i32,
    /// game: `mLinkedPathType`
    /// read at 0x140f9756d
    pub linked_path_kind: i32,
    /// game: `mWaypointLevel`
    /// read at 0x140f9766b
    pub waypoint_level: u8,
    /// game: `mPathID`
    /// read at 0x140f9797f
    pub path_id: i32,
    /// game: `mWaypoint`
    /// read at 0x140f97b0f
    pub waypoint: i32,
    /// game: `mState`
    /// read at 0x140f9805a
    pub state: i32,
    /// game: `mRange`
    /// read at 0x140f98210
    pub range: f32,
    /// game: `mTargetID`
    /// read at 0x140f983c0
    pub target_id: i32,
    /// game: `mPauseTime`
    /// read at 0x140f98570
    pub pause_time: u32,
    /// game: `mContinueCounter`
    /// read at 0x140f9867f
    pub continue_counter: i32,
    /// game: `mFlags.m_bits`
    /// read at 0x140f98841
    pub flags_bits: u32,
    /// game: `mRepathTime`
    /// read at 0x140f98a01
    pub repath_time: f32,
}

/// Read by `FUN_14115d480` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeMovingObject {
    /// read by 0x141072310
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_animated_object: RgeAnimatedObject,
    /// game: `trail_remainder`
    /// read at 0x14115d69e
    pub trail_remainder: f32,
    /// game: `velocity_x`
    /// read at 0x14115d825
    pub velocity_x: f32,
    /// game: `velocity_y`
    /// read at 0x14115d9b2
    pub velocity_y: f32,
    /// game: `velocity_z`
    /// read at 0x14115db48
    pub velocity_z: f32,
    /// game: `angle`
    /// read at 0x14115dcf7
    pub angle: f32,
    /// game: `turn_towards_time`
    /// read at 0x14115dea2
    pub turn_towards_time: f32,
    /// game: `waitingToMoveValue`
    /// read at 0x14115e733
    pub waiting_to_move_value: u8,
    /// game: `numberWaitDelays`
    /// read at 0x14115e8f3
    pub number_wait_delays: u8,
    /// game: `on_ground`
    /// read at 0x14115ee53
    pub on_ground: u8,
    /// game: `mAttackMoving`
    /// read at 0x14115f014
    pub attack_moving: u8,
    /// game: `numPathDatas`
    /// read at 0x14115f1d4
    #[br(temp)]
    #[bw(try_calc = i32::try_from(temp_path_data.len()))]
    num_path_datas: i32,
    /// read by 0x140f97360; named by the save's write in the same place (0x141159ab0)
    #[br(count = num_path_datas.max(0) as usize, args { inner: (ver,) })]
    pub temp_path_data: Vec<PathData>,
    /// game: `haveFuturePathData`
    /// read at 0x14115f41f
    pub have_future_path_data: u32,
    /// read by 0x140f97360; named by the save's write in the same place (0x141159ab0)
    #[br(if(have_future_path_data == 1), args(ver))]
    #[bw(assert(future_path_data.is_some() == ((*have_future_path_data) == 1)))]
    pub future_path_data: Option<Box<PathData>>,
    /// game: `haveMovement`
    /// read at 0x14115f7ea
    pub have_movement: u32,
    /// game: `velocity`
    /// read at 0x14115f96b into the temporary `tempVector`; named by the save's write in the same place (0x141159ab0, write at 0x14115b64f)
    #[br(if(have_movement == 1))]
    #[bw(assert(velocity.is_some() == ((*have_movement) == 1)))]
    pub velocity: Option<[u8; 12]>,
    /// game: `acceleration`
    /// read at 0x14115fad9 into the temporary `tempVector`; named by the save's write in the same place (0x141159ab0, write at 0x14115b803)
    #[br(if(have_movement == 1))]
    #[bw(assert(acceleration.is_some() == ((*have_movement) == 1)))]
    pub acceleration: Option<[u8; 12]>,
    /// game: `positionValue`
    /// read at 0x14115fc49
    pub position_value: [u8; 12],
    /// game: `orientationForwardValue`
    /// read at 0x14115fd8e
    pub orientation_forward_value: [u8; 12],
    /// game: `orientationRightValue`
    /// read at 0x14115fedb
    pub orientation_right_value: [u8; 12],
    /// From 68.9, 4 bytes before last_move_time_value (zero in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    #[bw(assert(unknown_68_9.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9: Option<[u8; 4]>,
    /// game: `lastMoveTimeValue`
    /// read at 0x14116002d
    pub last_move_time_value: u32,
    /// game: `nUDWV`
    /// read at 0x14116017b
    #[br(temp)]
    #[bw(try_calc = i32::try_from(user_defined_waypoints.len()))]
    nudwv: i32,
    /// game: `userDefinedWaypoints[i]`
    /// read at 0x141160360 into the temporary `tempVector`; named by the save's write in the same place (0x141159ab0, write at 0x14115c132)
    #[br(count = nudwv.max(0) as usize)]
    pub user_defined_waypoints: Vec<[u8; 12]>,
    /// game: `mHasSubstitutePosition`
    /// read at 0x14116040c
    pub has_substitute_position: u8,
    /// game: `mSubstitutePosition`
    /// read at 0x14116073c
    pub substitute_position: [u8; 12],
    /// game: `mConsecutiveSubstituteCount`
    /// read at 0x14116089b
    pub consecutive_substitute_count: i32,
    /// game: `mWalkTargetX`
    /// read at 0x141160cce
    pub walk_target_x: u32,
    /// game: `mWalkTargetY`
    /// read at 0x141160d71
    pub walk_target_y: f32,
    /// game: `mShowTargetX`
    /// read at 0x141160ebd
    pub show_target_x: f32,
    /// game: `mShowTargetY`
    /// read at 0x14116100b
    pub show_target_y: f32,
    /// game: `mSpeedupBuildingId`
    /// read at 0x14116116c
    pub speedup_building_id: i32,
    /// game: `mSpeedupValue`
    /// read at 0x1411612bb
    pub speedup_value: f32,
}

/// Read by `FUN_14106ec00` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeActionObject {
    /// read by 0x14115d480
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_moving_object: RgeMovingObject,
    /// game: `command_flag`
    /// read at 0x14106efba
    pub command_flag: u8,
    /// game: `Selected_Group_Info`
    /// read at 0x14106f16f
    pub selected_group_info: i32,
    /// game: `mSpeedupBuildingId`
    /// read at 0x14106f4c9
    pub speedup_building_id: i32,
    /// game: `mSpeedupValue`
    /// read at 0x14106f666
    pub speedup_value: f32,
    /// From 68, 8 bytes before the action list (zero in the corpus; pinned by a moving unit whose action list is not empty).
    #[br(if(ver >= SAVE_68))]
    #[bw(assert(unknown_68.is_some() == (ver >= SAVE_68)))]
    pub unknown_68: Option<[u8; 8]>,
    /// read by 0x140a98850; named by the save's write in the same place (0x14106d940)
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub actions: ActionList,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct RgeCombatObjectEntry1 {
    /// game: `taskId`
    /// read at 0x14108ad2f
    pub task_id: i32,
    /// game: `counter`
    /// read at 0x14108adb9
    pub counter: i32,
    /// game: `attribute`
    /// read at 0x14108ae63
    pub attribute: i32,
}

/// Read by `FUN_141089880` (`CombatObject.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeCombatObject {
    /// read by 0x14106ec00
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_action_object: RgeActionObject,
    /// game: `formation_id`
    /// read at 0x141089ad5; named by the save's write of this member at 0x1410872cf
    pub formation_id: u8,
    /// game: `formation_row`
    /// read at 0x141089bbd
    pub formation_row: u8,
    /// game: `formation_col`
    /// read at 0x141089d55
    pub formation_col: u8,
    /// game: `attack_timer`
    /// read at 0x141089f01
    pub attack_timer: f32,
    /// game: `mReloadWorldtime`
    /// read at 0x14108a0b9
    #[br(if(ver >= 0x423333))]
    #[bw(assert(reload_worldtime.is_some() == (ver >= 0x423333)))]
    pub reload_worldtime: Option<u32>,
    /// game: `capture_flag`
    /// read at 0x14108a285
    pub capture_flag: u8,
    /// game: `Multi_Unified_Points`
    /// read at 0x14108a455
    pub multi_unified_points: u8,
    /// game: `Large_Object_Radius`
    /// read at 0x14108a604
    pub large_object_radius: u8,
    /// game: `attack_count`
    /// read at 0x14108a7c8
    pub attack_count: i32,
    /// game: `mHitSomethingValidForChargeAttack`
    /// read at 0x14108a997
    /// Not in 63: missiles have only one u8 between attack_count and max_range, and no
    /// is_charge_projectile, so the charge attack fields are assumed to be missing.
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(hit_something_valid_for_charge_attack.is_some() == (ver >= SAVE_64)))]
    pub hit_something_valid_for_charge_attack: Option<u8>,
    /// game: `numKillRewards`
    /// read at 0x14108ab72
    #[br(temp)]
    #[bw(try_calc = i32::try_from(kill_reward.len()))]
    num_kill_rewards: i32,
    /// game: `killReward`
    /// a loop of 3 reads; named by the save's write in the same place (0x1410870e0)
    #[br(count = num_kill_rewards.max(0) as usize)]
    pub kill_reward: Vec<RgeCombatObjectEntry1>,
    /// game: `mObjectTriggerFlags.m_bits`
    /// read at 0x14108af38
    /// Not in 63 (no previous master id; the other fields are zero in the corpus, so which ones are missing is assumed).
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(object_trigger_flags_bits.is_some() == (ver >= SAVE_64)))]
    pub object_trigger_flags_bits: Option<u32>,
    /// game: `&previousMasterId`
    /// read at 0x14108b4c3
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(previous_master_id.is_some() == (ver >= SAVE_64)))]
    pub previous_master_id: Option<u16>,
    /// game: `&m_transformBackTimerMs`
    /// helper 0x140b4b760
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(transform_back_timer_ms.is_some() == (ver >= SAVE_64)))]
    pub transform_back_timer_ms: Option<u32>,
    /// game: `&m_specialAbilityDurationMs`
    /// helper 0x140b4b760
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(special_ability_duration_ms.is_some() == (ver >= SAVE_64)))]
    pub special_ability_duration_ms: Option<u32>,
    /// game: `&m_abilityActivatedTimeMs`
    /// helper 0x140b4b760
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(ability_activated_time_ms.is_some() == (ver >= SAVE_64)))]
    pub ability_activated_time_ms: Option<u32>,
    /// game: `&mProcessedKill`
    /// helper 0x140ccd170
    pub processed_kill: u8,
    /// From 68.9, 8 bytes after processed_kill (an i32 -1 and zeros in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    #[bw(assert(unknown_68_9.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9: Option<[u8; 8]>,
}

impl Default for RgeCombatObject {
    fn default() -> Self {
        Self {
            rge_action_object: Default::default(),
            formation_id: Default::default(),
            formation_row: Default::default(),
            formation_col: Default::default(),
            attack_timer: Default::default(),
            reload_worldtime: Some(Default::default()),
            capture_flag: Default::default(),
            multi_unified_points: Default::default(),
            large_object_radius: Default::default(),
            attack_count: Default::default(),
            hit_something_valid_for_charge_attack: Default::default(),
            kill_reward: Default::default(),
            object_trigger_flags_bits: Default::default(),
            previous_master_id: Default::default(),
            transform_back_timer_ms: Default::default(),
            special_ability_duration_ms: Default::default(),
            ability_activated_time_ms: Default::default(),
            processed_kill: Default::default(),
            unknown_68_9: Default::default(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeCombatObjectEntry1 {
    /// game: `attributeIdx`
    /// read at 0x141224ded
    pub attribute_idx: u16,
    /// game: `value`
    /// read at 0x141224e42
    pub value: f32,
}

/// Read by `FUN_14121ec90` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeCombatObject {
    /// read by 0x141089880
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_combat_object: RgeCombatObject,
    /// game: `next_volley`
    /// read at 0x14121ef2b
    pub next_volley: u8,
    /// game: `using_special_attack_animation`
    /// read at 0x14121f10a
    pub using_special_attack_animation: u8,
    /// game: `attr_amt[i]`
    /// read at 0x14121fcbd
    pub attr_amt: [i16; 6],
    /// game: `decay_timer`
    /// read at 0x14122009c
    pub decay_timer: i16,
    /// game: `raider_build_countdown`
    /// read at 0x1412202b2
    pub raider_build_countdown: i32,
    /// game: `locked_down_count`
    /// read at 0x14122042c
    pub locked_down_count: i32,
    /// game: `inside_garrison_count`
    /// read at 0x141220585
    pub inside_garrison_count: u8,
    /// game: `needUnitAI`
    /// read at 0x1412206e3
    pub need_unit_ai: i32,
    /// unnamed in the binary
    /// read by 0x140c4efc0
    #[br(if(need_unit_ai < 2 && need_unit_ai == 1), args(ver))]
    #[bw(assert(unit_ai_module.is_some() == ((*need_unit_ai) < 2 && (*need_unit_ai) == 1)))]
    #[bw(args(ver))]
    pub unit_ai_module: Option<Box<UnitAiModule>>,
    /// unnamed in the binary
    /// read by 0x140c1d860; the unit AI class FUN_141215560 builds for the type; its vtable slot 2
    #[br(if(!(need_unit_ai < 2) && need_unit_ai == 4), args(ver))]
    #[bw(assert(tribe_elephant_unit_ai_module.is_some() == (!((*need_unit_ai) < 2) && (*need_unit_ai) == 4)))]
    #[bw(args(ver))]
    pub tribe_elephant_unit_ai_module: Option<Box<TribeElephantUnitAiModule>>,
    /// unnamed in the binary
    /// read by 0x140c1df80; the unit AI class FUN_141215560 builds for the type; its vtable slot 2
    #[br(if(!(need_unit_ai < 2) && need_unit_ai == 15), args(ver))]
    #[bw(assert(tribe_tower_unit_ai_module.is_some() == (!((*need_unit_ai) < 2) && (*need_unit_ai) == 15)))]
    #[bw(args(ver))]
    pub tribe_tower_unit_ai_module: Option<Box<TribeTowerUnitAiModule>>,
    /// unnamed in the binary
    /// read by 0x140c1d3c0; the unit AI class FUN_141215560 builds for the type; its vtable slot 2
    #[br(if(!(need_unit_ai < 2) && need_unit_ai == 17), args(ver))]
    #[bw(assert(tribe_building_unit_ai_module.is_some() == (!((*need_unit_ai) < 2) && (*need_unit_ai) == 17)))]
    #[bw(args(ver))]
    pub tribe_building_unit_ai_module: Option<Box<TribeBuildingUnitAiModule>>,
    /// unnamed in the binary
    /// read by 0x140c4efc0; the unit AI class FUN_141215560 builds for the type; its vtable slot 2
    #[br(if(!(need_unit_ai < 2) && !(need_unit_ai == 4 || need_unit_ai == 15 || need_unit_ai == 17)), args(ver))]
    #[bw(assert(unit_ai_module_2.is_some() == (!((*need_unit_ai) < 2) && !((*need_unit_ai) == 4 || (*need_unit_ai) == 15 || (*need_unit_ai) == 17))))]
    #[bw(args(ver))]
    pub unit_ai_module_2: Option<Box<UnitAiModule>>,
    /// game: `mTownBellFlag`
    /// read at 0x141220a3d
    pub town_bell_flag: u8,
    /// game: `mBackToWork1.townBellTargetId`
    /// read at 0x141220b8b
    pub back_to_work1_town_bell_target_id: i32,
    /// game: `mBackToWork1.town_bell_target_x`
    /// read at 0x141220ceb
    pub back_to_work1_town_bell_target_x: f32,
    /// game: `mBackToWork1.town_bell_target_y`
    /// read at 0x141220e4e
    pub back_to_work1_town_bell_target_y: f32,
    /// game: `mBackToWork1.townBellTargetId2`
    /// read at 0x141220fae
    pub back_to_work1_town_bell_target_id2: i32,
    /// game: `mBackToWork1.town_bell_target_type`
    /// read at 0x14122111b
    pub back_to_work1_town_bell_target_kind: i32,
    /// game: `mBackToWork1.town_bell_action`
    /// read at 0x14122127f
    pub back_to_work1_town_bell_action: i32,
    /// game: `mBackToWork2.townBellTargetId`
    /// read at 0x1412213b0
    pub back_to_work2_town_bell_target_id: i32,
    /// game: `mBackToWork2.town_bell_target_x`
    /// read at 0x1412214e0
    pub back_to_work2_town_bell_target_x: f32,
    /// game: `mBackToWork2.town_bell_target_y`
    /// read at 0x141221629
    pub back_to_work2_town_bell_target_y: f32,
    /// game: `mBackToWork2.townBellTargetId2`
    /// read at 0x141221763
    pub back_to_work2_town_bell_target_id2: i32,
    /// game: `mBackToWork2.town_bell_target_type`
    /// read at 0x1412218ad
    pub back_to_work2_town_bell_target_kind: i32,
    /// game: `mBackToWork2.town_bell_action`
    /// read at 0x141221a1b
    pub back_to_work2_town_bell_action: i32,
    /// game: `berserker_timer`
    /// read at 0x1412224f8
    pub berserker_timer: f32,
    /// game: `num_builders`
    /// read at 0x141222657
    pub num_builders: u8,
    /// game: `num_healers`
    /// read at 0x1412227c5
    pub num_healers: u8,
    /// game: `mCharge`
    /// read at 0x141222925
    pub charge: f32,
    /// game: `mMeleeArmorRemoved`
    /// read at 0x141222a84
    pub melee_armor_removed: i16,
    /// game: `mPierceArmorRemoved`
    /// read at 0x141222b8d
    pub pierce_armor_removed: i16,
    /// game: `mMovementDamageTimer`
    /// read at 0x141222cf6
    pub movement_damage_timer: f32,
    /// game: `mAttackPowerup`
    /// read at 0x1412237be
    pub attack_powerup: f32,
    /// game: `mReloadPowerup`
    /// read at 0x14122390d
    pub reload_powerup: f32,
    /// game: `mPowerupUpdateOffset`
    /// read at 0x141223a5d
    pub powerup_update_offset: u32,
    /// game: `mSpeedPowerup`
    /// read at 0x141223bab
    pub speed_powerup: f32,
    /// game: `mWorkRatePowerup`
    /// read at 0x141223cfd
    pub work_rate_powerup: f32,
    /// game: `mRegenerationRatePowerup`
    /// read at 0x141223e4d
    pub regeneration_rate_powerup: f32,
    /// game: `mSpeedStinger`
    /// read at 0x141223fab
    pub speed_stinger: f32,
    /// game: `mRegenerationStinger`
    /// read at 0x1412240fb
    pub regeneration_stinger: f32,
    /// game: `mReloadStinger`
    /// read at 0x14122424d
    pub reload_stinger: f32,
    /// game: `activeStingerCount`
    /// read at 0x14122439d
    #[br(temp)]
    #[bw(try_calc = i32::try_from(stinger.len()))]
    active_stinger_count: i32,
    /// game: `stinger`
    /// read at 0x141224521
    #[br(count = active_stinger_count.max(0) as usize)]
    pub stinger: Vec<[u8; 32]>,
    /// game: `mHitpointsPowerup`
    /// read at 0x1412245cf
    pub hitpoints_powerup: f32,
    /// game: `mHitpointsMaxPowerup`
    /// read at 0x14122476b
    pub hitpoints_max_powerup: f32,
    /// game: `mMaxRangePowerup`
    /// read at 0x1412248bb
    pub max_range_powerup: f32,
    /// game: `mMeleeArmorPowerup`
    /// read at 0x141224a0d
    pub melee_armor_powerup: i32,
    /// game: `mPierceArmorPowerup`
    /// read at 0x141224b1b
    pub pierce_armor_powerup: i32,
    /// game: `localResourceStoreSize`
    /// read at 0x141224c7f
    #[br(temp)]
    #[bw(try_calc = u32::try_from(local_resource_store.len()))]
    local_resource_store_size: u32,
    /// a loop of 2 reads; named after its count `local_resource_store_size`
    #[br(count = local_resource_store_size as usize)]
    pub local_resource_store: Vec<TribeCombatObjectEntry1>,
    /// game: `mConversionRate`
    /// read at 0x141224ed2
    pub conversion_rate: f32,
    /// game: `mSkipVolleyAttack`
    /// read at 0x1412251eb
    /// Not in 63.
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(skip_volley_attack.is_some() == (ver >= SAVE_64)))]
    pub skip_volley_attack: Option<u8>,
    /// From 68 a byte follows skip_volley_attack (0 in the corpus).
    #[br(if(ver >= SAVE_68))]
    #[bw(assert(unknown_68.is_some() == (ver >= SAVE_68)))]
    pub unknown_68: Option<u8>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TribeBuildingObjectEntry1 {
    /// game: `(mProductionQueue[i].mMasterUnitId)`
    /// read at 0x1411e169b
    pub production_queue_master_unit_id: i16,
    /// game: `(mProductionQueue[i].mUnitCount)`
    /// read at 0x1411e1709
    pub production_queue_unit_count: i16,
    /// game: `(mProductionQueue[i].mTechId)`
    /// read at 0x1411e1783
    pub production_queue_tech_id: i16,
    /// game: `(mProductionQueue[i].mTrainTime)`
    /// read at 0x1411e1810
    /// Not before 66.
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(production_queue_train_time.is_some() == (ver >= SAVE_66)))]
    pub production_queue_train_time: Option<i16>,
    /// game: `(mProductionQueue[i].mButtonLocationId)`
    /// read at 0x1411e187e
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(production_queue_button_location_id.is_some() == (ver >= SAVE_66)))]
    pub production_queue_button_location_id: Option<i32>,
    /// game: `(mProductionQueue[i].mCosts)`
    /// read at 0x1411e1994
    pub production_queue_costs: [u8; 24],
}

/// Read by `FUN_1411df160` (`TribeBuildingObject.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeBuildingObject {
    /// read by 0x14121ec90
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub tribe_combat_object: TribeCombatObject,
    /// game: `built`
    /// read at 0x1411df379
    pub built: u8,
    /// game: `build_pts`
    /// read at 0x1411df536
    pub build_pts: f32,
    /// game: `unique_build_id`
    /// read at 0x1411df6f0
    pub unique_build_id: i32,
    /// game: `culture`
    /// read at 0x1411df8a0
    pub culture: u8,
    /// game: `burning`
    /// read at 0x1411dfa50
    pub burning: u8,
    /// game: `last_burn_time`
    /// read at 0x1411dfc00
    pub last_burn_time: u32,
    /// game: `last_garrison_time`
    /// read at 0x1411dfd80
    pub last_garrison_time: u32,
    /// game: `relic_count`
    /// read at 0x1411dff30
    pub relic_count: i32,
    /// game: `specific_relic_count`
    /// read at 0x1411e00e5
    pub specific_relic_count: i32,
    /// game: `gather_point_exists`
    /// read at 0x1411e02b1
    pub gather_point_exists: i32,
    /// game: `gather_point_x`
    /// read at 0x1411e045c
    pub gather_point_x: f32,
    /// game: `gather_point_y`
    /// read at 0x1411e05c4
    pub gather_point_y: f32,
    /// game: `gather_point_z`
    /// read at 0x1411e0703
    pub gather_point_z: f32,
    /// game: `gather_point_target`
    /// read at 0x1411e0813
    pub gather_point_target: i32,
    /// game: `gather_point_target_master`
    /// read at 0x1411e0959
    pub gather_point_target_master: i16,
    /// game: `desolid_flag`
    /// read at 0x1411e0aa8
    pub desolid_flag: u8,
    /// game: `&muptLinkedObjectReferences->mLinkedOwnerId`
    /// helper 0x140a91060
    pub mupt_linked_object_references_linked_owner_id: i32,
    /// game: `&muptLinkedObjectReferences->mLinkedObjectIds[i]`
    /// helper 0x140a91060
    pub mupt_linked_object_references_linked_object_ids: [i32; 4],
    /// game: `captured_unit_count`
    /// read at 0x1411e1157
    pub captured_unit_count: u8,
    /// read by 0x140a98850; named by the save's write in the same place (0x1411d72c0)
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub extra_actions: ActionList,
    /// game: `mProductionQueueSize`
    /// read at 0x1411e1528
    #[br(temp)]
    #[bw(try_calc = i16::try_from(production_queue.len()))]
    production_queue_size: i16,
    /// game: `mProductionQueue`
    /// a loop of 6 reads; named by the save's write in the same place (0x1411d72c0)
    #[br(count = production_queue_size.max(0) as usize, args { inner: (ver,) })]
    #[bw(args(ver))]
    pub production_queue: Vec<TribeBuildingObjectEntry1>,
    /// game: `mProductionQueueCount`
    /// read at 0x1411e2326
    pub production_queue_count: i16,
    /// game: `mProductionQueueTotalUnits`
    /// read at 0x1411e2479
    pub production_queue_total_units: i16,
    /// game: `mProductionQueueEnabled`
    /// read at 0x1411e25c6
    pub production_queue_enabled: u8,
    /// read by 0x140a98850; named by the save's write in the same place (0x1411d72c0)
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub production_queue_actions: ActionList,
    /// game: `mEndpoint1`
    /// read at 0x1411e2f14
    pub endpoint1: [u8; 12],
    /// game: `mEndpoint1`
    /// read at 0x1411e3053
    pub endpoint1_2: [u8; 12],
    /// game: `mGateLocked`
    /// read at 0x1411e3193
    pub gate_locked: u32,
    /// game: `mFirstUpdate`
    /// read at 0x1411e32d3
    pub first_update: u32,
    /// game: `mCloseTimer`
    /// read at 0x1411e3426
    pub close_timer: f32,
    /// game: `buildingTerrainType`
    /// read at 0x1411e358f
    pub building_terrain_kind: u8,
    /// game: `temp_semi_asleep`
    /// read at 0x1411e36e3
    pub temp_semi_asleep: u8,
    /// game: `snow_flag`
    /// read at 0x1411e3836
    pub snow_flag: u8,
    /// game: `mOriginalOwner`
    /// read at 0x1411e399d
    pub original_owner: i8,
    /// game: `temp`
    /// read at 0x1411e3af6
    pub temp: i16,
    /// game: `mLivestockSummation`
    /// read at 0x1411e3c7b
    pub livestock_summation: f32,
    /// game: `pastureLivestockCount`
    /// read at 0x1411e3dd7
    #[br(temp)]
    #[bw(try_calc = i32::try_from(livestock_id.len()))]
    pasture_livestock_count: i32,
    /// game: `livestockId`
    /// read at 0x1411e3f2c
    #[br(count = pasture_livestock_count.max(0) as usize)]
    pub livestock_id: Vec<i32>,
    /// game: `pastureWorkerNum`
    /// read at 0x1411e3fba
    #[br(temp)]
    #[bw(try_calc = i32::try_from(pasture_worker_id.len()))]
    pasture_worker_num: i32,
    /// game: `pastureWorkerId`
    /// read at 0x1411e41fc
    #[br(count = pasture_worker_num.max(0) as usize)]
    pub pasture_worker_id: Vec<u32>,
    /// game: `hasOpenClosedMasterObject`
    /// read at 0x1411e428f
    pub has_open_closed_master_object: u8,
    /// game: `masterType`
    /// read at 0x1411e44e3
    #[br(if(has_open_closed_master_object != 0))]
    #[bw(assert(master_kind.is_some() == ((*has_open_closed_master_object) != 0)))]
    pub master_kind: Option<u8>,
    /// read by 0x141229a30
    #[br(if(has_open_closed_master_object != 0), args(ver))]
    #[bw(assert(tribe_master_building_object.is_some() == ((*has_open_closed_master_object) != 0)))]
    #[bw(args(ver))]
    pub tribe_master_building_object: Option<Box<OwnTribeMasterBuildingObject>>,
    /// game: `attackingUnitsCount`
    /// read at 0x1411e4805
    #[br(temp)]
    #[bw(try_calc = i32::try_from(unit_id.len()))]
    attacking_units_count: i32,
    /// game: `unitID`
    /// read at 0x1411e491c
    #[br(count = attacking_units_count.max(0) as usize)]
    pub unit_id: Vec<i32>,
    /// game: `localDisabledTechsSize`
    /// read at 0x1411e4ab0
    #[br(temp)]
    #[bw(try_calc = u32::try_from(value.len()))]
    local_disabled_techs_size: u32,
    /// game: `value`
    /// read at 0x1411e4ced
    #[br(count = local_disabled_techs_size as usize)]
    pub value: Vec<i16>,
    /// game: `localAvailableUnitsSize`
    /// read at 0x1411e4d70
    /// Not in 63.
    #[br(temp, if(ver >= SAVE_64))]
    #[bw(try_calc = value_2.as_ref().map(|v| u32::try_from(v.len())).transpose())]
    local_available_units_size: Option<u32>,
    /// game: `value`
    /// read at 0x1411e4f9c
    #[br(if(ver >= SAVE_64), count = local_available_units_size.unwrap_or(0) as usize)]
    #[bw(assert(value_2.is_some() == (ver >= SAVE_64)))]
    pub value_2: Option<Vec<i16>>,
    /// game: `localResearchedTechsSize`
    /// read at 0x1411e502f
    /// Not before 66.
    #[br(temp, if(ver >= SAVE_66))]
    #[bw(try_calc = value_3.as_ref().map(|v| u32::try_from(v.len())).transpose())]
    local_researched_techs_size: Option<u32>,
    /// game: `value`
    /// read at 0x1411e5294
    #[br(if(ver >= SAVE_66), count = local_researched_techs_size.unwrap_or(0) as usize)]
    #[bw(assert(value_3.is_some() == (ver >= SAVE_66)))]
    pub value_3: Option<Vec<i16>>,
    /// game: `mIsOnMangroveShallows`
    /// read at 0x1411e532c
    #[br(if(ver >= 0x421999))]
    #[bw(assert(is_on_mangrove_shallows.is_some() == (ver >= 0x421999)))]
    pub is_on_mangrove_shallows: Option<u8>,
}

impl Default for TribeBuildingObject {
    fn default() -> Self {
        Self {
            tribe_combat_object: Default::default(),
            built: Default::default(),
            build_pts: Default::default(),
            unique_build_id: Default::default(),
            culture: Default::default(),
            burning: Default::default(),
            last_burn_time: Default::default(),
            last_garrison_time: Default::default(),
            relic_count: Default::default(),
            specific_relic_count: Default::default(),
            gather_point_exists: Default::default(),
            gather_point_x: Default::default(),
            gather_point_y: Default::default(),
            gather_point_z: Default::default(),
            gather_point_target: Default::default(),
            gather_point_target_master: Default::default(),
            desolid_flag: Default::default(),
            mupt_linked_object_references_linked_owner_id: Default::default(),
            mupt_linked_object_references_linked_object_ids: Default::default(),
            captured_unit_count: Default::default(),
            extra_actions: Default::default(),
            production_queue: Default::default(),
            production_queue_count: Default::default(),
            production_queue_total_units: Default::default(),
            production_queue_enabled: Default::default(),
            production_queue_actions: Default::default(),
            endpoint1: Default::default(),
            endpoint1_2: Default::default(),
            gate_locked: Default::default(),
            first_update: Default::default(),
            close_timer: Default::default(),
            building_terrain_kind: Default::default(),
            temp_semi_asleep: Default::default(),
            snow_flag: Default::default(),
            original_owner: Default::default(),
            temp: Default::default(),
            livestock_summation: Default::default(),
            livestock_id: Default::default(),
            pasture_worker_id: Default::default(),
            has_open_closed_master_object: Default::default(),
            master_kind: Default::default(),
            tribe_master_building_object: Default::default(),
            unit_id: Default::default(),
            value: Default::default(),
            value_2: Default::default(),
            value_3: Default::default(),
            is_on_mangrove_shallows: Some(Default::default()),
        }
    }
}

/// Read by `FUN_14108dda0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeDopplegangerObject {
    /// read by 0x141092570
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_animated_object: RgeAnimatedObject,
    /// game: `long_val`
    /// read at 0x14108df65; named by the save's write in the same place (0x1410913c0, write at 0x1410915e4)
    pub long_val: u32,
    /// game: `map_draw_level`
    /// read at 0x14108e00d; named by the save's write of this member at 0x14109177a
    pub map_draw_level: u8,
    /// game: `map_color`
    /// read at 0x14108e07b; named by the save's write of this member at 0x141091907
    pub map_color: i32,
    /// game: `long_val`
    /// read at 0x14108e0e9; named by the save's write in the same place (0x1410913c0, write at 0x141091af5)
    pub long_val_2: u32,
    /// game: `doppled_player`
    /// read at 0x14108e165; named by the save's write of this member at 0x141091c87
    pub doppled_player: i32,
    /// game: `CantSeeBits`
    /// read at 0x14108e1e6; named by the save's write of this member at 0x141091e34
    pub cant_see_bits: u32,
    /// game: `Multi_Unified_Points`
    /// read at 0x14108e266; named by the save's write of this member at 0x141091fd3
    pub multi_unified_points: u8,
}

/// Read by `FUN_141140610` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct RgeMissileObject {
    /// read by 0x141089880
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub rge_combat_object: RgeCombatObject,
    /// game: `max_range`
    /// read at 0x141140835
    pub max_range: f32,
    /// game: `fired_from_id`
    /// read at 0x141140a0c
    pub fired_from_id: i32,
    /// game: `mIsChargeProjectile`
    /// read at 0x141141207
    /// Not in 63.
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(is_charge_projectile.is_some() == (ver >= SAVE_64)))]
    pub is_charge_projectile: Option<u8>,
}

/// Read by `FUN_141165e30` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, object_kind: u8, num_players: usize))]
#[bw(import(ver: u32, object_kind: u8, num_players: usize))]
pub struct RgeObject {
    /// read by 0x14116a500
    #[br(if(object_kind == 10), args(ver))]
    #[bw(assert(rge_static_object.is_some() == (object_kind == 10)))]
    #[bw(args(ver))]
    pub rge_static_object: Option<Box<RgeStaticObject>>,
    /// read by 0x141070e10
    #[br(if(object_kind == 20), args(ver))]
    #[bw(assert(rge_animated_object.is_some() == (object_kind == 20)))]
    #[bw(args(ver))]
    pub rge_animated_object: Option<Box<RgeAnimatedObject>>,
    /// read by 0x14108dda0
    #[br(if(object_kind == 25), args(ver))]
    #[bw(assert(rge_doppleganger_object.is_some() == (object_kind == 25)))]
    #[bw(args(ver))]
    pub rge_doppleganger_object: Option<Box<RgeDopplegangerObject>>,
    /// read by 0x141141b10
    #[br(if(object_kind == 30), args(ver))]
    #[bw(assert(rge_moving_object.is_some() == (object_kind == 30)))]
    #[bw(args(ver))]
    pub rge_moving_object: Option<Box<RgeMovingObject>>,
    /// read by 0x141068160
    #[br(if(object_kind == 40), args(ver, num_players))]
    #[bw(assert(rge_action_object.is_some() == (object_kind == 40)))]
    #[bw(args(ver, num_players))]
    pub rge_action_object: Option<Box<RgeActionObject>>,
    /// read by 0x141072d20
    #[br(if(object_kind == 50), args(ver, num_players))]
    #[bw(assert(rge_combat_object.is_some() == (object_kind == 50)))]
    #[bw(args(ver, num_players))]
    pub rge_combat_object: Option<Box<RgeCombatObject>>,
    /// read by 0x14113c660
    #[br(if(object_kind == 60), args(ver, num_players))]
    #[bw(assert(rge_missile_object.is_some() == (object_kind == 60)))]
    #[bw(args(ver, num_players))]
    pub rge_missile_object: Option<Box<RgeMissileObject>>,
}

/// Read by `FUN_141278040` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, object_kind: u8, num_players: usize))]
#[bw(import(ver: u32, object_kind: u8, num_players: usize))]
pub struct Object {
    /// read by 0x1411ea960
    #[br(if(object_kind == 70), args(ver, num_players))]
    #[bw(assert(tribe_combat_object.is_some() == (object_kind == 70)))]
    #[bw(args(ver, num_players))]
    pub tribe_combat_object: Option<Box<TribeCombatObject>>,
    /// read by 0x1411ac170
    #[br(if(!(object_kind == 70) && object_kind == 80), args(ver, num_players))]
    #[bw(assert(tribe_building_object.is_some() == (!(object_kind == 70) && object_kind == 80)))]
    #[bw(args(ver, num_players))]
    pub tribe_building_object: Option<Box<TribeBuildingObject>>,
    /// unnamed in the binary
    /// read by 0x141165e30
    #[br(if(!(object_kind == 70) && !(object_kind == 80)), args(ver, object_kind, num_players))]
    #[bw(assert(rge_object.is_some() == (!(object_kind == 70) && !(object_kind == 80))))]
    #[bw(args(ver, object_kind, num_players))]
    pub rge_object: Option<Box<RgeObject>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct ObjectListEntry1 {
    /// the type the object factory (param_3) switches on
    pub object_kind: u8,
    /// unnamed in the binary
    /// read by 0x141278040
    #[br(if(object_kind != 0), args(ver, object_kind, num_players))]
    #[bw(assert(object.is_some() == ((*object_kind) != 0)))]
    #[bw(args(ver, (*object_kind), num_players))]
    pub object: Option<Box<Object>>,
}

/// Read by `FUN_141168280` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct ObjectList {
    /// game: `ListSize`
    /// read at 0x1411682f2
    pub list_size: u32,
    /// game: `GrowSize`
    /// read at 0x141168486
    pub grow_size: u32,
    /// unnamed in the binary
    /// entries until a object_kind of 0, that one included
    #[br(parse_with = binrw::helpers::until(|entry: &ObjectListEntry1| entry.object_kind == 0), args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub object_kind_list: Vec<ObjectListEntry1>,
}

impl Default for ObjectList {
    fn default() -> Self {
        Self {
            list_size: Default::default(),
            grow_size: Default::default(),
            object_kind_list: vec![Default::default()],
        }
    }
}
