//! Queued commands, motion, formations, unit statistics and unit groups.

use super::objects::PathData;
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct CommandsEntry1 {
    /// game: `&selUnitCount`
    /// helper 0x140e536e0
    #[br(temp)]
    #[bw(try_calc = i16::try_from(last_commanded_units_id.len()))]
    sel_unit_count: i16,
    /// game: `(last_commanded_units[j][i].id)`
    /// read at 0x140e6c66b
    #[br(count = sel_unit_count.max(0) as usize)]
    pub last_commanded_units_id: Vec<i32>,
}

/// Read by `FUN_140e6baf0` (`command.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Commands {
    /// game: `&comUnitCount`
    /// helper 0x140e536e0
    #[br(temp)]
    #[bw(try_calc = i16::try_from(dummy.len()))]
    com_unit_count: i16,
    /// game: `sent_commanded_valid`
    /// read at 0x140e6bd54
    pub sent_commanded_valid: u32,
    /// game: `dummy`
    /// read at 0x140e6c157
    #[br(count = com_unit_count.max(0) as usize)]
    pub dummy: Vec<i32>,
    /// a loop of 2 reads; one entry per player slot (`while (local_210 < 9)`): the units each player last commanded
    pub per_player: [CommandsEntry1; 9],
}

/// Read by `FUN_141046660` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Motion {
    /// game: `mPosition`
    /// read at 0x1410466f1
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub position: [u8; 48],
    /// game: `mNewPosition`
    /// read at 0x14104688d
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub new_position: [u8; 48],
    /// game: `mVelocity`
    /// read at 0x141046a21
    pub velocity: [u8; 12],
    /// game: `mAcceleration`
    /// read at 0x141046bb1
    pub acceleration: [u8; 12],
    /// game: `mAngularVelocity`
    /// read at 0x141046d44
    pub angular_velocity: [u8; 12],
    /// game: `mAngularAcceleration`
    /// read at 0x141046ed2
    pub angular_acceleration: [u8; 12],
    /// game: `mTurnRadius`
    /// read at 0x14104706e
    pub turn_radius: f32,
    /// game: `mTurnRadiusSpeed`
    /// read at 0x141047223
    pub turn_radius_speed: f32,
    /// game: `mMaximumYawPerSecondMoving`
    /// read at 0x1410473d5
    pub maximum_yaw_per_second_moving: f32,
    /// game: `mStationaryYawRevolutionTime`
    /// read at 0x141047593
    pub stationary_yaw_revolution_time: u32,
    /// game: `mMaximumYawPerSecondStationary`
    /// read at 0x1410476a2
    pub maximum_yaw_per_second_stationary: f32,
    /// game: `numPathDatas`
    /// read at 0x141047856
    #[br(temp)]
    #[bw(try_calc = i32::try_from(temp_path_data.len()))]
    num_path_datas: i32,
    /// read by 0x140f97360; named by the save's write in the same place (0x1410482b0)
    #[br(count = num_path_datas.max(0) as usize, args { inner: (ver,) })]
    pub temp_path_data: Vec<PathData>,
    /// game: `mMotionFlags.m_bits`
    /// read at 0x141047c25
    pub motion_flags_bits: u32,
    /// game: `mMaximumVelocityForward`
    /// read at 0x141047de6
    pub maximum_velocity_forward: f32,
    /// game: `mNumberWaitDelays`
    /// read at 0x141047fb3
    pub number_wait_delays: i32,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            position: [Default::default(); 48],
            new_position: [Default::default(); 48],
            velocity: Default::default(),
            acceleration: Default::default(),
            angular_velocity: Default::default(),
            angular_acceleration: Default::default(),
            turn_radius: Default::default(),
            turn_radius_speed: Default::default(),
            maximum_yaw_per_second_moving: Default::default(),
            stationary_yaw_revolution_time: Default::default(),
            maximum_yaw_per_second_stationary: Default::default(),
            temp_path_data: Default::default(),
            motion_flags_bits: Default::default(),
            maximum_velocity_forward: Default::default(),
            number_wait_delays: Default::default(),
        }
    }
}

/// Read by `FUN_14101b290` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct FormationLine {
    /// game: `tempWidth`
    /// read at 0x14101b2eb
    #[br(temp)]
    #[bw(try_calc = i32::try_from(line_indices.len()))]
    temp_width: i32,
    /// game: `tempDepth`
    /// read at 0x14101b494
    pub temp_depth: i32,
    /// game: `mLineIndices`
    /// read at 0x14101b6a0; named by the save's write in the same place (0x141030280, write at 0x141030616)
    #[br(count = temp_width.max(0) as usize)]
    pub line_indices: Vec<u32>,
    /// game: `mAttackRange`
    /// read at 0x14101b841
    pub attack_range: f32,
    /// game: `mDistanceBack`
    /// read at 0x14101b9b5
    pub distance_back: f32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct FormationEntry1 {
    /// game: `(mSlots[i].mUnitID)`
    /// read at 0x141018503
    pub slots_unit_id: i32,
    /// game: `(mSlots[i].mOffset)`
    /// read at 0x14101859d
    pub slots_offset: [u8; 12],
    /// game: `(mSlots[i].mTransformPosition)`
    /// read at 0x141018637
    pub slots_transform_position: [u8; 12],
    /// game: `(mSlots[i].mTime)`
    /// read at 0x1410186d1
    pub slots_time: u32,
    /// game: `(mSlots[i].mState)`
    /// read at 0x14101876b
    pub slots_state: i32,
    /// game: `(mSlots[i].mDepth)`
    /// read at 0x141018805
    pub slots_depth: i32,
    /// game: `(mSlots[i].mDesiredTransformPosition)`
    /// read at 0x141018b7d
    pub slots_desired_transform_position: [u8; 12],
    /// game: `(mSlots[i].mPositionFilled)`
    /// read at 0x141018c3a
    pub slots_position_filled: u32,
    /// game: `(mSlots[i].mDesiredCategory)`
    /// read at 0x141018cf2
    pub slots_desired_category: i32,
    /// game: `(mSlots[i].mActive)`
    /// read at 0x141018d8c
    pub slots_active: u32,
    /// game: `(mSlots[i].mDesiredSubCategory)`
    /// read at 0x141018eee
    pub slots_desired_sub_category: i32,
}

/// Read by `FUN_1410180b0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Formation {
    /// game: `mType`
    /// read at 0x141018118
    pub kind: i32,
    /// game: `mNumberSlots`
    /// read at 0x1410182b9
    #[br(temp)]
    #[bw(try_calc = i32::try_from(slots.len()))]
    number_slots: i32,
    /// game: `mSlots`
    /// a loop of 11 reads; named by the save's write in the same place (0x14102dcf0)
    #[br(count = number_slots.max(0) as usize)]
    pub slots: Vec<FormationEntry1>,
    /// game: `mNumberTransformedSlots`
    /// read at 0x141018f9c
    pub number_transformed_slots: i32,
    /// game: `mMaximumWidth`
    /// read at 0x14101a4fe
    pub maximum_width: i32,
    /// game: `mMaximumDepth`
    /// read at 0x14101a648
    pub maximum_depth: i32,
    /// game: `mAboutFaced`
    /// read at 0x14101a7a8
    pub about_faced: u32,
    /// game: `tempMaxLines`
    /// read at 0x14101a910
    #[br(temp)]
    #[bw(try_calc = i32::try_from(lines.len()))]
    temp_max_lines: i32,
    /// read by 0x14101b290; named by the save's write in the same place (0x14102dcf0)
    #[br(count = temp_max_lines.max(0) as usize, args { inner: (ver,) })]
    pub lines: Vec<FormationLine>,
    /// game: `mTransformType`
    /// read at 0x14101ad11
    pub transform_kind: i32,
    /// game: `mNumberLines`
    /// read at 0x14101ae4d
    pub number_lines: i32,
    /// game: `mTransformOrientation`
    /// read at 0x14101b119
    pub transform_orientation: [u8; 12],
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct PointLineEntry1 {
    /// game: `(ve->mPoint)`
    /// read at 0x14101be0b
    pub ve_point: [u8; 12],
    /// game: `(ve->mForward)`
    /// read at 0x14101be7e
    pub ve_forward: [u8; 12],
    /// game: `(ve->mUp)`
    /// read at 0x14101bef1
    pub ve_up: [u8; 12],
    /// game: `(ve->mRight)`
    /// read at 0x14101bf66
    pub ve_right: [u8; 12],
}

/// Read by `FUN_14101bb60` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct PointLine {
    /// game: `mNumberPoints`
    /// read at 0x14101bc0a
    #[br(temp)]
    #[bw(try_calc = i32::try_from(points.len()))]
    number_points: i32,
    /// a loop of 4 reads; named after its count `number_points`
    #[br(count = number_points.max(0) as usize)]
    pub points: Vec<PointLineEntry1>,
    /// game: `mLength`
    /// read at 0x14101c012
    pub length: f32,
    /// game: `mDesiredLength`
    /// read at 0x14101c612
    pub desired_length: f32,
}

/// Read by `FUN_141023570` (`group.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct UnitKindStatistic {
    #[serde(skip_serializing)]
    pub unknown_before_formation_category: [u8; 4],
    /// game: `mFormationCategory`
    /// read at 0x1410237bb
    pub formation_category: i32,
    /// game: `mNumberUnits`
    /// read at 0x14102394f
    #[br(temp)]
    #[bw(try_calc = i32::try_from(units.len()))]
    number_units: i32,
    /// game: `(mUnits[i])`
    /// read at 0x141023b7e
    #[br(count = number_units.max(0) as usize)]
    pub units: Vec<i32>,
    /// game: `mUsed`
    /// read at 0x141023bfc
    pub used: u32,
    /// game: `mAttackRange`
    /// read at 0x141023ebf
    pub attack_range: f32,
    /// game: `mDesiredSpacing`
    /// read at 0x14102406b
    pub desired_spacing: f32,
    /// game: `mNumberUnitTypes`
    /// read at 0x141024214
    pub number_unit_kinds: i32,
    /// game: `mUnitTypes`
    /// read at 0x1410243c0
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub unit_kinds: [u8; 200],
    /// game: `mUnitTypeCounts`
    /// read at 0x141024573
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub unit_kind_counts: [u8; 200],
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 4],
}

impl Default for UnitKindStatistic {
    fn default() -> Self {
        Self {
            unknown_before_formation_category: *b"\xd2\x04\x00\x00",
            formation_category: Default::default(),
            units: Default::default(),
            used: Default::default(),
            attack_range: Default::default(),
            desired_spacing: Default::default(),
            number_unit_kinds: Default::default(),
            unit_kinds: [Default::default(); 200],
            unit_kind_counts: [Default::default(); 200],
            end_marker: *b"\xd2\x04\x00\x00",
        }
    }
}

/// Read by `FUN_141024960` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct UnitKindStatisticManager {
    /// game: `mNumberCategories`
    /// read at 0x141024a3e
    #[br(temp)]
    #[bw(try_calc = i32::try_from(unit_kind_statistic.len()))]
    number_categories: i32,
    /// unnamed in the binary
    /// read by 0x141023570
    #[br(count = number_categories.max(0) as usize, args { inner: (ver,) })]
    pub unit_kind_statistic: Vec<UnitKindStatistic>,
}

/// Read by `FUN_14101c7d0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TargetData {
    /// game: `mTarget`
    /// read at 0x14101c830
    pub target: i32,
    /// game: `mType`
    /// read at 0x14101c9d5
    pub kind: i32,
    /// game: `mOriginalPosition`
    /// read at 0x14101cb65
    pub original_position: [u8; 12],
    /// game: `mRange`
    /// read at 0x14101cd05
    pub range: f32,
    /// game: `mTargetRadius`
    /// read at 0x14101ce91
    pub target_radius: f32,
    /// game: `mDisableRetargeting`
    /// read at 0x14101d032
    pub disable_retargeting: u8,
    /// game: `mCertainAction`
    /// read at 0x14101d1d2
    pub certain_action: i16,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct UnitGroupEntry1 {
    /// game: `(mUnits[i])`
    /// read at 0x14101e0af
    pub units: i32,
    /// game: `(mSpecificMoves[i].mActive)`
    /// read at 0x14101e163
    pub specific_moves_active: u32,
    /// game: `(mSpecificMoves[i].mPathID)`
    /// read at 0x14101e1fb
    pub specific_moves_path_id: i32,
    /// game: `(mSpecificMoves[i].mReason)`
    /// read at 0x14101e293
    pub specific_moves_reason: i32,
    /// game: `(mSpecificMoves[i].mGoal)`
    /// read at 0x14101e33a
    pub specific_moves_goal: [u8; 12],
    /// game: `(mSpecificMoves[i].mTimer)`
    /// read at 0x14101e3cd
    pub specific_moves_timer: f32,
    /// game: `(mSpecificMoves[i].mConsecutiveMoveFailures)`
    /// read at 0x14101e456
    pub specific_moves_consecutive_move_failures: i32,
    /// game: `(mSpecificMoves[i].mDistance)`
    /// read at 0x14101e4df
    pub specific_moves_distance: f32,
    /// game: `(mSpecificMoves[i].mLastPosition)`
    /// read at 0x14101e56b
    pub specific_moves_last_position: [u8; 12],
    /// game: `(mSecondsSinceAttacking[i])`
    /// read at 0x14101e5f6
    pub seconds_since_attacking: f32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct UnitGroupEntry2 {
    /// game: `(newOrder->mCommand)`
    /// read at 0x14102167c
    pub new_order_command: i32,
    /// game: `(newOrder->mTargetID)`
    /// read at 0x1410216cd
    pub new_order_target_id: i32,
    /// game: `(newOrder->mParm)`
    /// read at 0x14102171e
    pub new_order_parm: f32,
    /// game: `(newOrder->mPoint)`
    /// read at 0x141021772
    pub new_order_point: [u8; 12],
    /// game: `(newOrder->mExecuteTime)`
    /// read at 0x1410217c3
    pub new_order_execute_time: u32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct UnitGroupEntry3 {
    /// game: `(newCommand->mCommand)`
    /// read at 0x141021ef5
    pub new_command_command: i32,
    /// game: `(newCommand->mTargetID)`
    /// read at 0x141021f46
    pub new_command_target_id: i32,
    /// game: `(newCommand->mRange)`
    /// read at 0x141021f97
    pub new_command_range: f32,
    /// game: `(newCommand->mPoint)`
    /// read at 0x141021feb
    pub new_command_point: [u8; 12],
    /// game: `(newCommand->mApproved)`
    /// read at 0x14102204c
    pub new_command_approved: u8,
    /// game: `newCommand->mDisableRetargeting`
    /// read at 0x1410220ad
    pub new_command_disable_retargeting: u8,
    /// game: `(newCommand->mApproved)`
    /// read at 0x14102210e
    pub new_command_approved_2: u16,
}

/// Read by `FUN_14101d350` (`group.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct UnitGroup {
    #[serde(skip_serializing)]
    pub unknown_before_motion: [u8; 4],
    /// unnamed in the binary
    /// read by 0x141046660
    #[br(args(ver))]
    pub motion: Motion,
    /// game: `mID`
    /// read at 0x14101d911
    pub id: i32,
    /// game: `mOwner`
    /// read at 0x14101dab7
    pub owner: f32,
    /// game: `mState`
    /// read at 0x14101dc86
    pub state: i32,
    /// game: `mNumberUnits`
    /// read at 0x14101de4b
    #[br(temp)]
    #[bw(try_calc = i32::try_from(units.len()))]
    number_units: i32,
    /// a loop of 10 reads; named after its count `number_units`
    #[br(count = number_units.max(0) as usize)]
    pub units: Vec<UnitGroupEntry1>,
    /// game: `tempBOOL`
    /// read at 0x14101e68b
    pub temp_bool: u32,
    /// read by 0x1410180b0; named by the save's write in the same place (0x1410321e0)
    #[br(if(temp_bool == 1), args(ver))]
    #[bw(assert(previous_formation.is_some() == ((*temp_bool) == 1)))]
    pub previous_formation: Option<Box<Formation>>,
    /// game: `tempBOOL`
    /// read at 0x14101f432
    pub temp_bool_2: u32,
    /// read by 0x1410180b0; named by the save's write in the same place (0x1410321e0)
    #[br(if(temp_bool_2 == 1), args(ver))]
    #[bw(assert(current_formation.is_some() == ((*temp_bool_2) == 1)))]
    pub current_formation: Option<Box<Formation>>,
    /// game: `garbage`
    /// read at 0x14101f6d2
    pub garbage: u32,
    /// game: `mFormationLockedType`
    /// read at 0x14101f826
    pub formation_locked_kind: i32,
    /// game: `mGroupFlags.m_bits`
    /// read at 0x14101faa7
    pub group_flags_bits: u32,
    /// game: `mCentroid`
    /// read at 0x14101fbfb
    pub centroid: [u8; 12],
    /// game: `mDesiredHeight`
    /// read at 0x14101fd55
    pub desired_height: f32,
    /// game: `mLargestUnitRadius`
    /// read at 0x14101fea8
    pub largest_unit_radius: f32,
    /// game: `mSmallestUnitRadius`
    /// read at 0x14101fff5
    pub smallest_unit_radius: f32,
    /// game: `mDesiredSpacing`
    /// read at 0x141020148
    pub desired_spacing: f32,
    /// game: `mSmallestUnitRange`
    /// read at 0x141020295
    pub smallest_unit_range: f32,
    /// game: `mSmallestRangedUnitRange`
    /// read at 0x1410203f8
    pub smallest_ranged_unit_range: f32,
    /// game: `mLargestUnitRange`
    /// read at 0x14102055e
    pub largest_unit_range: f32,
    /// game: `mLargestRangedUnitRange`
    /// read at 0x1410206a7
    pub largest_ranged_unit_range: f32,
    /// game: `mStoredPositions`
    /// read by 0x14101bb60
    #[br(args(ver))]
    pub stored_positions: PointLine,
    /// game: `mUnitTypes`
    /// read by 0x141024960
    #[br(args(ver))]
    pub unit_kinds: UnitKindStatisticManager,
    /// game: `mNumberWaypoints`
    /// read at 0x141020a75
    #[br(temp)]
    #[bw(try_calc = i32::try_from(waypoints.len()))]
    number_waypoints: i32,
    /// game: `(mWaypoints[i])`
    /// read at 0x141020c16
    #[br(count = number_waypoints.max(0) as usize)]
    pub waypoints: Vec<[u8; 12]>,
    /// game: `mCurrentCommand`
    /// read at 0x141020c81
    pub current_command: i32,
    /// game: `mCurrentTarget`
    /// read by 0x14101c7d0
    #[br(args(ver))]
    pub current_target: TargetData,
    /// game: `mAttackPlanType`
    /// read at 0x141021238
    pub attack_plan_kind: i32,
    /// game: `mIdleTimer`
    /// read at 0x14102139e
    pub idle_timer: u32,
    /// game: `mOrderQueueSize`
    /// read at 0x1410214e5
    #[br(temp)]
    #[bw(try_calc = i32::try_from(order_queue.len()))]
    order_queue_size: i32,
    /// a loop of 5 reads; named after its count `order_queue_size`
    #[br(count = order_queue_size.max(0) as usize)]
    pub order_queue: Vec<UnitGroupEntry2>,
    /// game: `mHibernating`
    /// read at 0x141021bf4
    pub hibernating: u8,
    /// game: `mCommandQueueSize`
    /// read at 0x141021d45
    #[br(temp)]
    #[bw(try_calc = i32::try_from(command_queue.len()))]
    command_queue_size: i32,
    /// a loop of 7 reads; named after its count `command_queue_size`
    #[br(count = command_queue_size.max(0) as usize)]
    pub command_queue: Vec<UnitGroupEntry3>,
    /// game: `objCount`
    /// read at 0x1410226e9
    #[br(temp)]
    #[bw(try_calc = i32::try_from(obj_id.len()))]
    obj_count: i32,
    /// game: `objId`
    /// read at 0x14102284c
    #[br(count = obj_count.max(0) as usize)]
    pub obj_id: Vec<i32>,
    /// game: `mDifferentiatorID`
    /// read at 0x1410228c7
    pub differentiator_id: i32,
    /// game: `mSecondsNotUnderAttack`
    /// read at 0x141022b35
    pub seconds_not_under_attack: f32,
    /// game: `mNumberDifferentiatorGroups`
    /// read at 0x141022ca1
    #[br(temp)]
    #[bw(try_calc = i32::try_from(differentiator_groups.len()))]
    number_differentiator_groups: i32,
    /// game: `mDifferentiatorGroups`
    /// read at 0x141022e2d; named by the save's write in the same place (0x1410321e0, write at 0x1410377eb)
    #[br(count = number_differentiator_groups.max(0) as usize)]
    pub differentiator_groups: Vec<u32>,
    /// game: `mTotalSpacing`
    /// read at 0x141022fae
    pub total_spacing: f32,
    /// game: `mNumberNonRetargetUnits`
    /// read at 0x1410230de
    #[br(temp)]
    #[bw(try_calc = i32::try_from(non_retarget_units.len()))]
    number_non_retarget_units: i32,
    /// game: `mNonRetargetUnits`
    /// read at 0x14102323b; named by the save's write in the same place (0x1410321e0, write at 0x141037c4b)
    #[br(count = number_non_retarget_units.max(0) as usize)]
    pub non_retarget_units: Vec<u32>,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 4],
}

/// Read by `FUN_141536ef0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct UnitGroups {
    /// game: `mNumberUnitGroups`
    /// read at 0x141536f78
    #[br(temp)]
    #[bw(try_calc = i32::try_from(unit_group.len()))]
    number_unit_groups: i32,
    /// game: `mUnitGroupCounter`
    /// read at 0x141537119
    pub unit_group_counter: i32,
    /// unnamed in the binary
    /// read by 0x14101d350
    #[br(count = number_unit_groups.max(0) as usize, args { inner: (ver,) })]
    pub unit_group: Vec<UnitGroup>,
}
