//! The per-unit AI modules.

use super::ai_tactical::Path;
use super::SAVE_67;
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct UnitAiModuleEntry1 {
    /// game: `(newOH->mOrder)`
    /// read at 0x140c52e15
    pub new_oh_order: i32,
    /// game: `(newOH->mAction)`
    /// read at 0x140c52e6a
    pub new_oh_action: i32,
    /// game: `(newOH->mTime)`
    /// read at 0x140c52ebf
    pub new_oh_time: u32,
    /// game: `(newOH->mPosition)`
    /// read at 0x140c52f14
    pub new_oh_position: [u8; 12],
    /// game: `(newOH->mTargetID)`
    /// read at 0x140c52f69
    pub new_oh_target_id: i32,
    /// game: `(newOH->mTargetAttackCategory)`
    /// read at 0x140c52fca
    pub new_oh_target_attack_category: i32,
    /// game: `(newOH->mTargetPosition)`
    /// read at 0x140c53026
    pub new_oh_target_position: [u8; 12],
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct UnitAiModuleEntry2 {
    /// game: `targetID`
    /// read at 0x140c535df
    pub target_id: i32,
    /// game: `timeout`
    /// read at 0x140c53633
    pub timeout: u32,
}

/// Read by `FUN_140c4efc0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct UnitAiModule {
    /// game: `moodValue`
    /// read at 0x140c4f02c
    pub mood_value: i32,
    /// game: `currentOrderValue`
    /// read at 0x140c4f1de
    pub current_order_value: i32,
    /// game: `currentOrderPriorityValue`
    /// read at 0x140c4f34f
    pub current_order_priority_value: i32,
    /// game: `currentActionValue`
    /// read at 0x140c4f440
    pub current_action_value: i32,
    /// game: `currentTargetValue`
    /// read at 0x140c4f5f0
    pub current_target_value: i32,
    /// game: `currentTargetTypeValue`
    /// read at 0x140c4f770
    pub current_target_kind_value: i32,
    /// game: `currentTargetXValue`
    /// read at 0x140c4f920
    pub current_target_xvalue: f32,
    /// game: `currentTargetYValue`
    /// read at 0x140c4fad0
    pub current_target_yvalue: f32,
    /// game: `currentTargetZValue`
    /// read at 0x140c4fc80
    pub current_target_zvalue: f32,
    /// game: `desiredTargetDistanceValue`
    /// read at 0x140c4fe31
    pub desired_target_distance_value: f32,
    /// game: `lastActionValue`
    /// read at 0x140c4ffe1
    pub last_action_value: i32,
    /// game: `lastOrderValue`
    /// read at 0x140c50191
    pub last_order_value: i32,
    /// game: `lastTargetValue`
    /// read at 0x140c50333
    pub last_target_value: i32,
    /// game: `lastTargetTypeValue`
    /// read at 0x140c504a0
    pub last_target_kind_value: i32,
    /// game: `lastUpdateTimeValue`
    /// read at 0x140c50653
    pub last_update_time_value: u32,
    /// game: `idleTimerValue`
    /// read at 0x140c50803
    pub idle_timer_value: u32,
    /// game: `idleTimeoutValue`
    /// read at 0x140c5094b
    pub idle_timeout_value: u32,
    /// game: `adjustedIdleTimeoutValue`
    /// read at 0x140c50a9b
    pub adjusted_idle_timeout_value: u32,
    /// game: `secondaryTimerValue`
    /// read at 0x140c50beb
    pub secondary_timer_value: u32,
    /// game: `lookAroundTimerValue`
    /// read at 0x140c50d2e
    pub look_around_timer_value: u32,
    /// game: `lookAroundTimeoutValue`
    /// read at 0x140c50e7c
    pub look_around_timeout_value: u32,
    /// game: `defendTargetValue`
    /// read at 0x140c51279
    pub defend_target_value: i32,
    /// game: `defenseBufferValue`
    /// read at 0x140c513ab
    pub defense_buffer_value: f32,
    /// game: `lastWorldPositionValue`
    /// read at 0x140c514fc
    pub last_world_position_value: [u8; 16],
    /// game: `numberOrders`
    /// read at 0x140c51649
    #[br(temp)]
    #[bw(try_calc = i32::try_from(temp_order.len()))]
    number_orders: i32,
    /// game: `tempOrder`
    /// read at 0x140c517ec
    #[br(count = number_orders.max(0) as usize)]
    #[serde(serialize_with = "super::shapes::serialize_array_vec")]
    pub temp_order: Vec<[u8; 52]>,
    /// game: `numberNotifies`
    /// read at 0x140c519a5
    #[br(temp)]
    #[bw(try_calc = i32::try_from(temp_notify.len()))]
    number_notifies: i32,
    /// game: `tempNotify`
    /// read at 0x140c51dc4
    #[br(count = number_notifies.max(0) as usize)]
    pub temp_notify: Vec<[u8; 24]>,
    /// game: `numberUnits`
    /// read at 0x140c51e59
    #[br(temp)]
    #[bw(try_calc = i32::try_from(temp_int.len()))]
    number_units: i32,
    /// game: `tempInt`
    /// read at 0x140c520a0
    #[br(count = number_units.max(0) as usize)]
    pub temp_int: Vec<i32>,
    /// game: `stopAfterTargetKilledValue`
    /// read at 0x140c5211b
    pub stop_after_target_killed_value: u8,
    /// game: `stateValue`
    /// read at 0x140c5235b
    pub state_value: u8,
    /// game: `statePositionXValue`
    /// read at 0x140c524ab
    pub state_position_xvalue: f32,
    /// game: `statePositionYValue`
    /// read at 0x140c525fb
    pub state_position_yvalue: f32,
    /// game: `timeSinceEnemySighting`
    /// read at 0x140c5274c
    pub time_since_enemy_sighting: f32,
    /// game: `alertModeValue`
    /// read at 0x140c5289c
    pub alert_mode_value: u8,
    /// game: `alertModeObjectIDValue`
    /// read at 0x140c529ec
    pub alert_mode_object_id_value: i32,
    /// game: `hasPatrolPath`
    /// read at 0x140c52a9d
    pub has_patrol_path: u32,
    /// read by 0x140f961e0; named by the save's write in the same place (0x140c5f900)
    #[br(if(has_patrol_path == 1), args(ver))]
    #[bw(assert(patrol_path.is_some() == ((*has_patrol_path) == 1)))]
    pub patrol_path: Option<Box<Path>>,
    /// game: `mPatrolCurrentWaypoint`
    /// read at 0x140c52c43
    pub patrol_current_waypoint: i32,
    /// game: `ohCount`
    /// read at 0x140c52d0a
    #[br(temp)]
    #[bw(try_calc = i32::try_from(oh.len()))]
    oh_count: i32,
    /// a loop of 7 reads; named after its count `oh_count`
    #[br(count = oh_count.max(0) as usize)]
    pub oh: Vec<UnitAiModuleEntry1>,
    /// game: `mLastRetargetTime`
    /// read at 0x140c530c2
    pub last_retarget_time: u32,
    /// game: `mRandomizedRetargetTimer`
    /// read at 0x140c53422
    pub randomized_retarget_timer: u32,
    /// game: `mNumberRetargetEntries`
    /// read at 0x140c53520 into the temporary `tempInt`; named by the save's write in the same place (0x140c5f900, write at 0x140c637e4)
    #[br(temp)]
    #[bw(try_calc = i32::try_from(retarget_entries.len()))]
    number_retarget_entries: i32,
    /// game: `mRetargetEntries`
    /// a loop of 2 reads; named by the save's write in the same place (0x140c5f900)
    #[br(count = number_retarget_entries.max(0) as usize)]
    pub retarget_entries: Vec<UnitAiModuleEntry2>,
    /// game: `mBestUnitToAttackThisUpdate`
    /// read at 0x140c536b6
    pub best_unit_to_attack_this_update: i32,
    /// game: `mFormationType`
    /// read at 0x140c53840
    pub formation_kind: u8,
    /// game: `timeSinceLastSearchValue`
    /// read at 0x140c5390b
    pub time_since_last_search_value: u32,
    /// game: `mDisableRetargeting`
    /// read at 0x140c539d5
    pub disable_retargeting: u8,
    /// From 67, 15 more bytes (in the corpus: a byte, then what looks like an f32 x and y, then zeros).
    #[br(if(ver >= SAVE_67))]
    #[bw(assert(unknown_67.is_some() == (ver >= SAVE_67)))]
    pub unknown_67: Option<[u8; 15]>,
}

/// Read by `FUN_140c1d860` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TribeElephantUnitAiModule {
    /// unnamed in the binary
    /// read by 0x140c4efc0
    #[br(args(ver))]
    #[bw(args(ver))]
    pub unit_ai_module: UnitAiModule,
    /// game: `mOriginX`
    /// read at 0x140c1d919
    pub origin_x: f32,
    /// game: `mOriginY`
    /// read at 0x140c1dab6
    pub origin_y: f32,
    /// game: `mOriginZ`
    /// read at 0x140c1dc42
    pub origin_z: f32,
    /// game: `mFurious`
    /// read at 0x140c1ddd4
    pub furious: u8,
}

/// Read by `FUN_140c1df80` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TribeTowerUnitAiModule {
    /// unnamed in the binary
    /// read by 0x140c4efc0
    #[br(args(ver))]
    #[bw(args(ver))]
    pub unit_ai_module: UnitAiModule,
    /// game: `buildingCommandQueueSize`
    /// read at 0x140c1e03d
    #[br(temp)]
    #[bw(try_calc = i32::try_from(saved_order.len()))]
    building_command_queue_size: i32,
    /// game: `savedOrder`
    /// read at 0x140c1e214
    #[br(count = building_command_queue_size.max(0) as usize)]
    #[serde(serialize_with = "super::shapes::serialize_array_vec")]
    pub saved_order: Vec<[u8; 52]>,
}

/// Read by `FUN_140c1d3c0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TribeBuildingUnitAiModule {
    /// unnamed in the binary
    /// read by 0x140c4efc0
    #[br(args(ver))]
    #[bw(args(ver))]
    pub unit_ai_module: UnitAiModule,
    /// game: `buildingCommandQueueSize`
    /// read at 0x140c1d47f
    #[br(temp)]
    #[bw(try_calc = i32::try_from(saved_order.len()))]
    building_command_queue_size: i32,
    /// game: `savedOrder`
    /// read at 0x140c1d674
    #[br(count = building_command_queue_size.max(0) as usize)]
    #[serde(serialize_with = "super::shapes::serialize_array_vec")]
    pub saved_order: Vec<[u8; 52]>,
}
