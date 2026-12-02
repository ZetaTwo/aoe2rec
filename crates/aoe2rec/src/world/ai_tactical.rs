//! The tactical AI's state: unit groups, their targets, gather locations and paths.

use super::SAVE_68;
use binrw::binrw;
use serde::Serialize;

/// Read by `FUN_140f961e0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Path {
    /// game: `mIDValue`
    /// read at 0x140f96244
    pub id_value: i32,
    /// game: `nWV`
    /// read at 0x140f963e0
    #[br(temp)]
    #[bw(try_calc = i32::try_from(waypoints.len()))]
    nwv: i32,
    /// game: `(m_waypoints[i])`
    /// read at 0x140f96586 into the temporary `temp`; named by the save's write in the same place (0x140f98f00, write at 0x140f99313)
    #[br(count = nwv.max(0) as usize)]
    pub waypoints: Vec<[u8; 12]>,
    /// game: `mPathLengthValue`
    /// read at 0x140f96640
    pub path_length_value: f32,
    /// game: `mCreationTimeValue`
    /// read at 0x140f968df
    pub creation_time_value: u32,
    /// game: `mFlags.m_bits`
    /// read at 0x140f96a72
    pub flags_bits: u32,
    /// game: `mReferenceCount`
    /// read at 0x140f96c24
    pub reference_count: i32,
    /// game: `numberIgnoreUnits`
    /// read at 0x140f96dec into the temporary `tempInt`; named by the save's write in the same place (0x140f98f00, write at 0x140f99b62)
    #[br(temp)]
    #[bw(try_calc = i32::try_from(data.len()))]
    number_ignore_units: i32,
    /// game: `data[0]`
    /// read at 0x140f97057; named by the save's write in the same place (0x140f98f00, write at 0x140f99e2b)
    #[br(count = number_ignore_units.max(0) as usize)]
    pub data: Vec<u32>,
}

/// Read by `FUN_140bd2ff0` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TribeTacticalRecord {
    /// game: `idValue`
    /// read at 0x140bd305c
    pub id_value: i32,
    /// game: `inUseValue`
    /// read at 0x140bd3148
    pub in_use_value: u32,
    /// game: `max_units`
    /// read at 0x140bd32f3
    pub max_units: i32,
    /// game: `(unitsValue[i])`
    /// read at 0x140bd347d
    #[br(count = max_units.max(0) as usize)]
    #[bw(assert(units_value.len() == (*max_units).max(0) as usize))]
    pub units_value: Vec<i32>,
    /// game: `numberUnitsValue`
    /// read at 0x140bd3947
    pub number_units_value: i32,
    /// game: `desiredNumberUnitsValue`
    /// read at 0x140bd3c20
    pub desired_number_units_value: i32,
    /// game: `actionValue`
    /// read at 0x140bd4470
    pub action_value: i32,
    /// game: `targetValue`
    /// read at 0x140bd4622
    pub target_value: i32,
    /// game: `targetTypeValue`
    /// read at 0x140bd47a0
    pub target_kind_value: i32,
    /// game: `targetLocationValue`
    /// read at 0x140bd4950
    pub target_location_value: [u8; 16],
    /// game: `gatherLocationValue`
    /// read at 0x140bd4b00
    pub gather_location_value: [u8; 16],
    /// game: `priorityValue`
    /// read at 0x140bd4dfb
    pub priority_value: i32,
    /// game: `assistGroupIDValue`
    /// read at 0x140bd509a
    pub assist_group_id_value: i32,
    /// game: `assistGroupTypeValue`
    /// read at 0x140bd51ed
    pub assist_group_kind_value: i32,
    /// game: `typeValue`
    /// read at 0x140bd533d
    pub kind_value: i32,
    /// game: `subTypeValue`
    /// read at 0x140bd545b
    pub sub_kind_value: i32,
    /// game: `mIdleTimer`
    /// read at 0x140bd55ad
    pub idle_timer: u32,
    /// game: `consecutiveGatherAttemptsValue`
    /// read at 0x140bd5c5c
    pub consecutive_gather_attempts_value: u8,
    /// game: `numberObjectsToDestroyValue`
    /// read at 0x140bd5dc6
    pub number_objects_to_destroy_value: i32,
    /// game: `objectsToDestroyValue`
    /// read at 0x140bd5f1b
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub objects_to_destroy_value: [u8; 80],
    /// game: `objectsToDestroyOwnerValue`
    /// read at 0x140bd608b
    pub objects_to_destroy_owner_value: i32,
    /// game: `lastAddedUnitTimeValue`
    /// read at 0x140bd64ac
    pub last_added_unit_time_value: u32,
    /// game: `mCentroid`
    /// read at 0x140bd65dc
    pub centroid: [u8; 12],
    /// game: `mFlags.m_bits`
    /// read at 0x140bd674f
    pub flags_bits: u32,
    /// unnamed in the binary
    /// read at 0x140bd68bc
    #[br(count = max_units.max(0) as usize)]
    #[bw(assert(unnamed_0x714.len() == (*max_units).max(0) as usize))]
    pub unnamed_0x714: Vec<u32>,
    /// game: `mRandomMovePoint`
    /// read at 0x140bd6a1c
    pub random_move_point: [u8; 12],
    /// game: `mRandomMoveTime`
    /// read at 0x140bd6b6d
    pub random_move_time: u32,
    /// game: `mRetreatUnitNumber`
    /// read at 0x140bd6cf9
    pub retreat_unit_number: i32,
    /// game: `mWaypoints`
    /// read by 0x140f961e0
    #[br(args(ver))]
    pub waypoints: Path,
}

impl Default for TribeTacticalRecord {
    fn default() -> Self {
        Self {
            id_value: Default::default(),
            in_use_value: Default::default(),
            max_units: Default::default(),
            units_value: Default::default(),
            number_units_value: Default::default(),
            desired_number_units_value: Default::default(),
            action_value: Default::default(),
            target_value: Default::default(),
            target_kind_value: Default::default(),
            target_location_value: Default::default(),
            gather_location_value: Default::default(),
            priority_value: Default::default(),
            assist_group_id_value: Default::default(),
            assist_group_kind_value: Default::default(),
            kind_value: Default::default(),
            sub_kind_value: Default::default(),
            idle_timer: Default::default(),
            consecutive_gather_attempts_value: Default::default(),
            number_objects_to_destroy_value: Default::default(),
            objects_to_destroy_value: [Default::default(); 80],
            objects_to_destroy_owner_value: Default::default(),
            last_added_unit_time_value: Default::default(),
            centroid: Default::default(),
            flags_bits: Default::default(),
            unnamed_0x714: Default::default(),
            random_move_point: Default::default(),
            random_move_time: Default::default(),
            retreat_unit_number: Default::default(),
            waypoints: Default::default(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeTacticalAiStateEntry1 {
    /// unnamed in the binary
    /// read at 0x140bb47b7 into a local (local_238)
    pub unnamed_at_0x140bb47b7: u16,
    /// unnamed in the binary
    /// read at 0x140bb481f into a local (local_228)
    pub unnamed_at_0x140bb481f: u16,
}

/// Read by `FUN_140bb1040` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeTacticalAiState {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140bb15be: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140bb15be into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb167a.len()))]
    unnamed_at_0x140bb15be: u32,
    /// unnamed in the binary
    /// read at 0x140bb167a into a local (local_230)
    #[br(count = unnamed_at_0x140bb15be as usize)]
    pub unnamed_at_0x140bb167a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb173f into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb180a.len()))]
    unnamed_at_0x140bb173f: u32,
    /// unnamed in the binary
    /// read at 0x140bb180a into a local (local_230)
    #[br(count = unnamed_at_0x140bb173f as usize)]
    pub unnamed_at_0x140bb180a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb1a4f
    pub unnamed_0x2164: u32,
    /// unnamed in the binary
    /// read at 0x140bb1af3
    pub unnamed_0x2168: u32,
    /// 250 records of 0x18 bytes at +0x9f4 (`lVar13 * 0x18`; the oracle reads 6000 bytes)
    #[br(count = 6000)]
    #[bw(assert(records.len() == 6000))]
    pub records: Vec<u8>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140bb2042: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140bb2042 into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb2111.len()))]
    unnamed_at_0x140bb2042: u32,
    /// unnamed in the binary
    /// read at 0x140bb2111 into a local (local_230)
    #[br(count = unnamed_at_0x140bb2042 as usize)]
    pub unnamed_at_0x140bb2111: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb2358 into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb2431.len()))]
    unnamed_at_0x140bb2358: u32,
    /// unnamed in the binary
    /// read at 0x140bb2431 into a local (local_230)
    #[br(count = unnamed_at_0x140bb2358 as usize)]
    pub unnamed_at_0x140bb2431: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb267d into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb273a.len()))]
    unnamed_at_0x140bb267d: u32,
    /// unnamed in the binary
    /// read at 0x140bb273a into a local (local_230)
    #[br(count = unnamed_at_0x140bb267d as usize)]
    pub unnamed_at_0x140bb273a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb27cc into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb283a.len()))]
    unnamed_at_0x140bb27cc: u32,
    /// unnamed in the binary
    /// read at 0x140bb283a into a local (local_230)
    #[br(count = unnamed_at_0x140bb27cc as usize)]
    pub unnamed_at_0x140bb283a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb28cc into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb293a.len()))]
    unnamed_at_0x140bb28cc: u32,
    /// unnamed in the binary
    /// read at 0x140bb293a into a local (local_230)
    #[br(count = unnamed_at_0x140bb28cc as usize)]
    pub unnamed_at_0x140bb293a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb29cc into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb2a3a.len()))]
    unnamed_at_0x140bb29cc: u32,
    /// unnamed in the binary
    /// read at 0x140bb2a3a into a local (local_230)
    #[br(count = unnamed_at_0x140bb29cc as usize)]
    pub unnamed_at_0x140bb2a3a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb2acc into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb2b3a.len()))]
    unnamed_at_0x140bb2acc: u32,
    /// unnamed in the binary
    /// read at 0x140bb2b3a into a local (local_230)
    #[br(count = unnamed_at_0x140bb2acc as usize)]
    pub unnamed_at_0x140bb2b3a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb2bdd into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb2c4a.len()))]
    unnamed_at_0x140bb2bdd: u32,
    /// unnamed in the binary
    /// read at 0x140bb2c4a into a local (local_230)
    #[br(count = unnamed_at_0x140bb2bdd as usize)]
    pub unnamed_at_0x140bb2c4a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb2ced into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb2d5a.len()))]
    unnamed_at_0x140bb2ced: u32,
    /// unnamed in the binary
    /// read at 0x140bb2d5a into a local (local_230)
    #[br(count = unnamed_at_0x140bb2ced as usize)]
    pub unnamed_at_0x140bb2d5a: Vec<u32>,
    #[serde(skip_serializing)]
    pub unknown_before_slot_times_count: [u8; 2],
    /// the count of the words read into +0x1f8 of the tactical module (`(iVar29 + 0x7e) * 4`)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(slot_times.len()))]
    slot_times_count: u32,
    /// the words at +0x1f8 of the tactical module: FUN_140c09de0 gives slot i of them (-1 past 0x1ff); the hear logic's explore case reads slot 0x100 in seconds
    #[br(count = slot_times_count as usize)]
    pub slot_times: Vec<i32>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140bb2fb5: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140bb2fb5 into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb301a.len()))]
    unnamed_at_0x140bb2fb5: u32,
    /// unnamed in the binary
    /// read at 0x140bb301a into a local (local_230)
    #[br(count = unnamed_at_0x140bb2fb5 as usize)]
    pub unnamed_at_0x140bb301a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb30ac into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb311a.len()))]
    unnamed_at_0x140bb30ac: u32,
    /// unnamed in the binary
    /// read at 0x140bb311a into a local (local_230)
    #[br(count = unnamed_at_0x140bb30ac as usize)]
    pub unnamed_at_0x140bb311a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb31ac into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb321a.len()))]
    unnamed_at_0x140bb31ac: u32,
    /// unnamed in the binary
    /// read at 0x140bb321a into a local (local_230)
    #[br(count = unnamed_at_0x140bb31ac as usize)]
    pub unnamed_at_0x140bb321a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb32ac into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb33ca.len()))]
    unnamed_at_0x140bb32ac: u32,
    /// unnamed in the binary
    /// read at 0x140bb33ca into a local (local_1f8)
    #[br(count = unnamed_at_0x140bb32ac as usize)]
    pub unnamed_at_0x140bb33ca: Vec<[u8; 24]>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140bb34b4: [u8; 2],
    /// unnamed in the binary
    /// read into (longlong)param_1+((longlong)iVar29+0xab2)*4
    pub unnamed_at_0x140bb34b4: [u32; 4],
    /// unnamed in the binary
    /// read into (longlong)param_1+((longlong)iVar29+0xab6)*4
    pub unnamed_at_0x140bb3554: [u32; 4],
    /// unnamed in the binary
    /// read into (longlong)param_1+((longlong)iVar29+0xaae)*4
    pub unnamed_at_0x140bb35f4: [u32; 4],
    /// unnamed in the binary
    /// read into (longlong)param_1+((longlong)iVar29+0xabc)*4
    pub unnamed_at_0x140bb3734: [u32; 4],
    /// unnamed in the binary
    /// read into (longlong)param_1+((longlong)iVar29+0xac0)*4
    pub unnamed_at_0x140bb37d4: [u32; 4],
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0x2990: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140bb3948
    pub unnamed_0x2990: u32,
    /// the count read into +0x2994 of the tactical module: the records its elements load next
    #[br(temp)]
    #[bw(try_calc = i32::try_from(tribe_tactical_record.len()))]
    count_2994: i32,
    /// read by 0x140bd2ff0
    #[br(count = count_2994.max(0) as usize, args { inner: (ver,) })]
    pub tribe_tactical_record: Vec<TribeTacticalRecord>,
    /// unnamed in the binary
    /// read at 0x140bb3a75
    pub unnamed_0x2998: u32,
    /// unnamed in the binary
    /// read at 0x140bb3ace
    pub unnamed_0x299c: u32,
    /// unnamed in the binary
    /// read at 0x140bb3b1b
    pub unnamed_0x29a0: u32,
    /// unnamed in the binary
    /// read at 0x140bb3b68
    pub unnamed_0x29a4: u32,
    /// unnamed in the binary
    /// read at 0x140bb3bb5
    pub unnamed_0x29a8: u32,
    /// unnamed in the binary
    /// read at 0x140bb3c02
    pub unnamed_0x29ac: u32,
    /// unnamed in the binary
    /// read at 0x140bb3c4f
    pub unnamed_0x29b0: u32,
    /// unnamed in the binary
    /// read at 0x140bb3ca8
    pub unnamed_0x2ae8: u32,
    /// unnamed in the binary
    /// read at 0x140bb3cf5
    pub unnamed_0x2aec: u32,
    /// unnamed in the binary
    /// read at 0x140bb3d53
    pub unnamed_0x2b10: u32,
    /// unnamed in the binary
    /// read at 0x140bb3da0
    pub unnamed_0x2b14: u32,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0x2c88: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140bb3ec9
    pub unnamed_0x2c88: u32,
    /// unnamed in the binary
    /// read at 0x140bb3f27
    pub unnamed_0x2c8c: u32,
    /// unnamed in the binary
    /// read at 0x140bb3f74
    pub unnamed_0x2c90: u32,
    /// unnamed in the binary
    /// read at 0x140bb3fd2
    pub unnamed_0x2c94: u32,
    /// unnamed in the binary
    /// read at 0x140bb401f
    pub unnamed_0x2c98: u32,
    /// unnamed in the binary
    /// read at 0x140bb407d
    pub unnamed_0x2c9c: u32,
    /// unnamed in the binary
    /// read at 0x140bb40ca
    pub unnamed_0x2ca0: u32,
    /// unnamed in the binary
    /// read at 0x140bb4117
    pub unnamed_0x2ca4: u32,
    /// unnamed in the binary
    /// read at 0x140bb4171
    pub unnamed_0x2ca8: u32,
    /// unnamed in the binary
    /// read at 0x140bb41c8
    pub unnamed_0x2cb0: u32,
    /// unnamed in the binary
    /// read at 0x140bb4219
    pub unnamed_0x2cac: u32,
    /// unnamed in the binary
    /// read at 0x140bb426a
    pub unnamed_0x2cb4: u32,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0x2cb8: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140bb4309
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub unnamed_0x2cb8: [u8; 44],
    /// one word per player (`(longlong)iVar29 * 4` bytes, iVar29 = the player count)
    #[br(count = num_players)]
    #[bw(assert(player_words.len() == num_players))]
    pub player_words: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb442b
    pub unnamed_0x2e70: u32,
    /// unnamed in the binary
    /// read at 0x140bb4481
    pub unnamed_0x2e74: [u8; 12],
    /// unnamed in the binary
    /// read at 0x140bb44e6
    pub unnamed_0x2e80: u32,
    /// unnamed in the binary
    /// read at 0x140bb4527
    pub unnamed_0x2e84: u32,
    /// unnamed in the binary
    /// read at 0x140bb4568
    pub unnamed_0x2e88: u32,
    /// unnamed in the binary
    /// read at 0x140bb45c9
    pub unnamed_0x2e8c: u32,
    /// unnamed in the binary
    /// read at 0x140bb461f
    pub unnamed_0x2e90: u32,
    /// unnamed in the binary
    /// read at 0x140bb4679
    pub unnamed_0x2e9c: u32,
    /// unnamed in the binary
    /// read at 0x140bb46ba
    pub unnamed_0x2ea0: u32,
    /// unnamed in the binary
    /// read at 0x140bb46fb
    pub unnamed_0x2ea4: u32,
    /// unnamed in the binary
    /// read at 0x140bb474c into a local (local_22c)
    #[br(temp)]
    #[bw(try_calc = u16::try_from(unnamed_list_at_0x140bb47b7.len()))]
    unnamed_at_0x140bb474c: u16,
    /// unnamed in the binary
    /// a loop of 2 reads; unnamed in the binary
    #[br(count = unnamed_at_0x140bb474c as usize)]
    pub unnamed_list_at_0x140bb47b7: Vec<TribeTacticalAiStateEntry1>,
    /// unnamed in the binary
    /// read at 0x140bb49b1 into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140bb4a0a.len()))]
    unnamed_at_0x140bb49b1: u32,
    /// unnamed in the binary
    /// read at 0x140bb4a0a into a local (local_230)
    #[br(count = unnamed_at_0x140bb49b1 as usize)]
    pub unnamed_at_0x140bb4a0a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb4aac into a local (local_234)
    #[br(temp)]
    #[bw(try_calc = i32::try_from(unnamed_at_0x140bb4b0a.len()))]
    unnamed_at_0x140bb4aac: i32,
    /// unnamed in the binary
    /// read at 0x140bb4b0a into a local (local_230)
    #[br(count = unnamed_at_0x140bb4aac.max(0) as usize)]
    pub unnamed_at_0x140bb4b0a: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140bb4bb0 into a local (local_224)
    #[br(if(ver >= 0x424ccd))]
    #[bw(assert(unnamed_at_0x140bb4bb0.is_some() == (ver >= 0x424ccd)))]
    pub unnamed_at_0x140bb4bb0: Option<u32>,
    /// unnamed in the binary
    /// read at 0x140bb4bed into a local (local_224)
    #[br(if(ver >= 0x424ccd))]
    #[bw(assert(unnamed_at_0x140bb4bed.is_some() == (ver >= 0x424ccd)))]
    pub unnamed_at_0x140bb4bed: Option<u32>,
    /// aoe2rec: from 68, 8 bytes before the end marker (zero in the corpus). Seen in one
    /// rec, the only header with a tactical AI module from 66.3 on (68.0, build 180059);
    /// genie's 66.6 layout ends after the two fields before, so 67 or 68 added them. The
    /// position within the zero run is assumed.
    #[br(if(ver >= SAVE_68))]
    #[bw(assert(unknown_68.is_some() == (ver >= SAVE_68)))]
    pub unknown_68: Option<[u8; 8]>,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

impl Default for TribeTacticalAiState {
    fn default() -> Self {
        Self {
            unknown_before_unnamed_at_0x140bb15be: *b"\x10\x0a",
            unnamed_at_0x140bb167a: Default::default(),
            unnamed_at_0x140bb180a: Default::default(),
            unnamed_0x2164: Default::default(),
            unnamed_0x2168: Default::default(),
            records: vec![Default::default(); 6000],
            unknown_before_unnamed_at_0x140bb2042: *b"\xa0\x0a",
            unnamed_at_0x140bb2111: Default::default(),
            unnamed_at_0x140bb2431: Default::default(),
            unnamed_at_0x140bb273a: Default::default(),
            unnamed_at_0x140bb283a: Default::default(),
            unnamed_at_0x140bb293a: Default::default(),
            unnamed_at_0x140bb2a3a: Default::default(),
            unnamed_at_0x140bb2b3a: Default::default(),
            unnamed_at_0x140bb2c4a: Default::default(),
            unnamed_at_0x140bb2d5a: Default::default(),
            unknown_before_slot_times_count: *b"\xa0\x0a",
            slot_times: Default::default(),
            unknown_before_unnamed_at_0x140bb2fb5: *b"\xa0\x0a",
            unnamed_at_0x140bb301a: Default::default(),
            unnamed_at_0x140bb311a: Default::default(),
            unnamed_at_0x140bb321a: Default::default(),
            unnamed_at_0x140bb33ca: Default::default(),
            unknown_before_unnamed_at_0x140bb34b4: *b"\xa0\x0a",
            unnamed_at_0x140bb34b4: Default::default(),
            unnamed_at_0x140bb3554: Default::default(),
            unnamed_at_0x140bb35f4: Default::default(),
            unnamed_at_0x140bb3734: Default::default(),
            unnamed_at_0x140bb37d4: Default::default(),
            unknown_before_unnamed_0x2990: *b"\xa0\x0a",
            unnamed_0x2990: Default::default(),
            tribe_tactical_record: Default::default(),
            unnamed_0x2998: Default::default(),
            unnamed_0x299c: Default::default(),
            unnamed_0x29a0: Default::default(),
            unnamed_0x29a4: Default::default(),
            unnamed_0x29a8: Default::default(),
            unnamed_0x29ac: Default::default(),
            unnamed_0x29b0: Default::default(),
            unnamed_0x2ae8: Default::default(),
            unnamed_0x2aec: Default::default(),
            unnamed_0x2b10: Default::default(),
            unnamed_0x2b14: Default::default(),
            unknown_before_unnamed_0x2c88: *b"\xa0\x0a",
            unnamed_0x2c88: Default::default(),
            unnamed_0x2c8c: Default::default(),
            unnamed_0x2c90: Default::default(),
            unnamed_0x2c94: Default::default(),
            unnamed_0x2c98: Default::default(),
            unnamed_0x2c9c: Default::default(),
            unnamed_0x2ca0: Default::default(),
            unnamed_0x2ca4: Default::default(),
            unnamed_0x2ca8: Default::default(),
            unnamed_0x2cb0: Default::default(),
            unnamed_0x2cac: Default::default(),
            unnamed_0x2cb4: Default::default(),
            unknown_before_unnamed_0x2cb8: *b"\xa0\x0a",
            unnamed_0x2cb8: [Default::default(); 44],
            player_words: Default::default(),
            unnamed_0x2e70: Default::default(),
            unnamed_0x2e74: Default::default(),
            unnamed_0x2e80: Default::default(),
            unnamed_0x2e84: Default::default(),
            unnamed_0x2e88: Default::default(),
            unnamed_0x2e8c: Default::default(),
            unnamed_0x2e90: Default::default(),
            unnamed_0x2e9c: Default::default(),
            unnamed_0x2ea0: Default::default(),
            unnamed_0x2ea4: Default::default(),
            unnamed_list_at_0x140bb47b7: Default::default(),
            unnamed_at_0x140bb4a0a: Default::default(),
            unnamed_at_0x140bb4b0a: Default::default(),
            unnamed_at_0x140bb4bb0: Some(Default::default()),
            unnamed_at_0x140bb4bed: Some(Default::default()),
            unknown_68: Default::default(),
            end_marker: *b"\x20\x0a",
        }
    }
}
