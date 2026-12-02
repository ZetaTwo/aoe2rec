//! The information AI's state: the map size, per-player counts and scores, and object lists.

use super::ai::{TribeInformationAiModule, Unnamed140c697e0};
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry1 {
    /// unnamed in the binary
    /// read into (longlong)local_34f0+(longlong)iVar28*4+*plVar16
    pub unnamed_at_0x140b4d3e2: u32,
    /// unnamed in the binary
    /// read into (longlong)local_34f0+(longlong)iVar28*4+local_3538\[0x20a0\]
    pub unnamed_at_0x140b4d4a3: u32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry2 {
    /// unnamed in the binary
    /// a loop of 2 reads; unnamed in the binary
    pub unnamed_list_at_0x140b4d3e2: [TribeInformationAiStateEntry1; 4],
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry3 {
    /// unnamed in the binary
    /// read at 0x140b4d74e into a local (local_378)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b4d810.len()))]
    unnamed_at_0x140b4d74e: u32,
    /// unnamed in the binary
    /// read at 0x140b4d810 into a local (local_348)
    #[br(count = unnamed_at_0x140b4d74e as usize)]
    pub unnamed_at_0x140b4d810: Vec<u32>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry4 {
    /// unnamed in the binary
    /// read into local_3538\[0x20a5\]+(longlong)local_3548*4
    pub unnamed_at_0x140b4dd9c: u32,
    /// unnamed in the binary
    /// read into local_3538\[0x20a9\]+(longlong)local_3520
    pub unnamed_at_0x140b4de3e: u16,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+2
    pub unnamed_at_0x140b4dedb: u16,
    /// unnamed in the binary
    /// read at 0x140b4e154 into a local (local_2d0)
    pub unnamed_at_0x140b4e154: u32,
    /// unnamed in the binary
    /// read at 0x140b4e1e2 into a local (local_2cc)
    pub unnamed_at_0x140b4e1e2: u32,
    /// unnamed in the binary
    /// read at 0x140b4e270 into a local (local_2c8)
    pub unnamed_at_0x140b4e270: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x10
    pub unnamed_at_0x140b4e347: u8,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x12
    pub unnamed_at_0x140b4e3e6: u16,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x14
    pub unnamed_at_0x140b4e485: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x11
    pub unnamed_at_0x140b4e4e3: u8,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x18
    pub unnamed_at_0x140b4e541: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x1c
    pub unnamed_at_0x140b4e59f: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x20
    pub unnamed_at_0x140b4e5fd: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x24
    pub unnamed_at_0x140b4e65b: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x28
    pub unnamed_at_0x140b4e6c5: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x30
    pub unnamed_at_0x140b4e756: u16,
    /// unnamed in the binary
    /// read into (longlong)local_3520+local_3538\[0x20a9\]+0x2c
    pub unnamed_at_0x140b4e7b4: u32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry5 {
    /// unnamed in the binary
    /// read at 0x140b4f208 into a local (local_3540)
    pub unnamed_at_0x140b4f208: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3540+4
    pub unnamed_at_0x140b4f294: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3540+8
    pub unnamed_at_0x140b4f330: u32,
    /// unnamed in the binary
    /// read at 0x140b4f3c6 into a local (local_33f0)
    pub unnamed_at_0x140b4f3c6: u32,
    /// unnamed in the binary
    /// read at 0x140b4f46c into a local (local_33e8)
    pub unnamed_at_0x140b4f46c: u32,
    /// unnamed in the binary
    /// read at 0x140b4f517 into a local (local_34c0)
    pub unnamed_at_0x140b4f517: u32,
    /// unnamed in the binary
    /// read into (longlong)local_3540+0x18
    /// aoe2rec: two i32 (genie: u64), map coordinates in the corpus (0 to 218).
    pub unnamed_at_0x140b4f5a7: [i32; 2],
    /// unnamed in the binary
    /// read into (longlong)local_3540+0x20
    /// aoe2rec: two i32 (genie: u64), map coordinates in the corpus (0 to 218).
    pub unnamed_at_0x140b4f633: [i32; 2],
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry6 {
    /// unnamed in the binary
    /// read into local_3520+-3
    pub unnamed_at_0x140b4ebdb: u32,
    /// unnamed in the binary
    /// read at 0x140b4ec6f into a local (local_3a4)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_list_at_0x140b4f208.len()))]
    unnamed_at_0x140b4ec6f: u32,
    /// unnamed in the binary
    /// read at 0x140b4ed31 into a local (local_33f8)
    pub unnamed_at_0x140b4ed31: u32,
    /// unnamed in the binary
    /// read into local_3520+1
    pub unnamed_at_0x140b4edbf: u32,
    /// unnamed in the binary
    /// read at 0x140b4ee54 into a local (local_34f0)
    pub unnamed_at_0x140b4ee54: u32,
    /// unnamed in the binary
    /// read at 0x140b4eef9 into a local (local_3490)
    pub unnamed_at_0x140b4eef9: u32,
    /// unnamed in the binary
    /// read at 0x140b4ef94 into a local (local_3488)
    pub unnamed_at_0x140b4ef94: u32,
    /// unnamed in the binary
    /// read into local_3520+5
    pub unnamed_at_0x140b4f062: u32,
    /// unnamed in the binary
    /// read into local_3520+6
    pub unnamed_at_0x140b4f0f0: u32,
    /// unnamed in the binary
    /// a loop of 8 reads; unnamed in the binary
    #[br(count = unnamed_at_0x140b4ec6f as usize)]
    pub unnamed_list_at_0x140b4f208: Vec<TribeInformationAiStateEntry5>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry7 {
    /// unnamed in the binary
    /// read into *plVar16+(longlong)local_3540
    pub unnamed_at_0x140b5085b: u32,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+4
    pub unnamed_at_0x140b50a38: u32,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+8
    pub unnamed_at_0x140b50ad0: u32,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+0xc
    pub unnamed_at_0x140b50b68: u8,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+0x10
    pub unnamed_at_0x140b50c00: u32,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+0x14
    pub unnamed_at_0x140b50c9a: u8,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+0x15
    pub unnamed_at_0x140b50d34: u8,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+0x16
    pub unnamed_at_0x140b50dce: u8,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+0x17
    pub unnamed_at_0x140b50e68: u8,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+0x18
    pub unnamed_at_0x140b50f02: u32,
    /// unnamed in the binary
    /// read into *local_3508+(longlong)local_3540+0x1c
    pub unnamed_at_0x140b50f9c: u32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(count: i32))]
pub struct InformationList {
    /// unnamed in the binary
    /// a loop of 11 reads; unnamed in the binary
    #[br(if(!(count == 0)), count = count.max(0) as usize)]
    pub unnamed_list_at_0x140b5085b: Option<Vec<TribeInformationAiStateEntry7>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(read_count: i32))]
pub struct TribeInformationAiStateEntry9 {
    /// one row of read_count words per player (`(longlong)local_3a0 << 2` bytes at player * 0x1000)
    #[br(count = read_count.max(0) as usize)]
    pub unit_counts: Vec<u32>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry10 {
    /// unnamed in the binary
    /// read at 0x140b51c1a into a local (local_340)
    pub unnamed_at_0x140b51c1a: u32,
    /// unnamed in the binary
    /// read at 0x140b51c5f into a local (local_33c)
    pub unnamed_at_0x140b51c5f: [u8; 12],
    /// unnamed in the binary
    /// read at 0x140b51ca4 into a local (local_330)
    pub unnamed_at_0x140b51ca4: u32,
    /// unnamed in the binary
    /// read at 0x140b51ce9 into a local (local_32c)
    pub unnamed_at_0x140b51ce9: u32,
    /// unnamed in the binary
    /// read at 0x140b51d2e into a local (local_318)
    pub unnamed_at_0x140b51d2e: u32,
    /// unnamed in the binary
    /// read at 0x140b51d83 into a local (local_328)
    pub unnamed_at_0x140b51d83: u32,
    /// unnamed in the binary
    /// read at 0x140b51dc8 into a local (local_324)
    pub unnamed_at_0x140b51dc8: [u8; 12],
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry11 {
    /// unnamed in the binary
    /// read at 0x140b51eae into a local (local_384)
    pub unnamed_at_0x140b51eae: u16,
    /// unnamed in the binary
    /// read at 0x140b51ef3 into a local (local_344)
    pub unnamed_at_0x140b51ef3: u32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeInformationAiStateEntry12 {
    /// unnamed in the binary
    /// read at 0x140b520bc into a local (local_374)
    pub unnamed_at_0x140b520bc: u32,
    /// unnamed in the binary
    /// read at 0x140b52101 into a local (local_36c)
    pub unnamed_at_0x140b52101: u32,
    /// unnamed in the binary
    /// read at 0x140b52146 into a local (local_370)
    pub unnamed_at_0x140b52146: u32,
}

/// Read by `FUN_140b4c880` (`TribeInformationAIModule.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(num_players: usize))]
pub struct TribeInformationAiState {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0x4e0: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b4d040
    pub unnamed_0x4e0: u32,
    /// unnamed in the binary
    /// read at 0x140b4d0d9
    pub unnamed_0x104e4: u32,
    /// unnamed in the binary
    /// read at 0x140b4d18d into a local (local_38c)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b4d255.len()))]
    unnamed_at_0x140b4d18d: u32,
    /// unnamed in the binary
    /// read into (longlong)puVar23+uVar24*4+0x4e4
    #[br(count = unnamed_at_0x140b4d18d as usize)]
    pub unnamed_at_0x140b4d255: Vec<u32>,
    /// unnamed in the binary
    /// a loop of 1 reads; unnamed in the binary
    #[br(count = num_players)]
    #[bw(assert(unnamed_list_at_0x140b4d3e2.len() == num_players))]
    pub unnamed_list_at_0x140b4d3e2: Vec<TribeInformationAiStateEntry2>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_list_at_0x140b4d74e: [u8; 2],
    /// unnamed in the binary
    /// a loop of 2 reads; unnamed in the binary
    pub unnamed_list_at_0x140b4d74e: [TribeInformationAiStateEntry3; 4],
    /// the width read into +0x10518 of the information module (FUN_140b8ab60's bound on x)
    pub map_width: i32,
    /// the height read into +0x1051c of the information module (FUN_140b8ab60's bound on y)
    pub map_height: i32,
    /// unnamed in the binary
    /// read into puVar23+0x20a4
    pub unnamed_at_0x140b4dab6: u32,
    /// unnamed in the binary
    /// read at 0x140b4db06 into a local (local_380)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_list_at_0x140b4dd9c.len()))]
    unnamed_at_0x140b4db06: u32,
    /// unnamed in the binary
    /// a marker the game checks
    pub marker: [u8; 2],
    /// unnamed in the binary
    /// a loop of 17 reads; unnamed in the binary
    #[br(count = unnamed_at_0x140b4db06 as usize)]
    pub unnamed_list_at_0x140b4dd9c: Vec<TribeInformationAiStateEntry4>,
    #[serde(skip_serializing)]
    pub unknown_before_count_192fc: [u8; 2],
    /// the count read into +0x192fc of the information module: the records read next, 16 bytes each
    #[br(temp)]
    #[bw(try_calc = i32::try_from(unnamed_at_0x140b4e9d2.len()))]
    count_192fc: i32,
    /// unnamed in the binary
    /// read into (longlong)local_3548*0x10+puVar23\[0x3260\]
    #[br(count = count_192fc.max(0) as usize)]
    pub unnamed_at_0x140b4e9d2: Vec<[u8; 16]>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_list_at_0x140b4ebdb: [u8; 2],
    /// unnamed in the binary
    /// a loop of 10 reads; unnamed in the binary
    pub unnamed_list_at_0x140b4ebdb: [TribeInformationAiStateEntry6; 2],
    #[serde(skip_serializing)]
    pub unknown_before_count_326e: [u8; 2],
    /// the count read into puVar23\[0x326e\]: the 40-byte records read next
    #[br(temp)]
    #[bw(try_calc = i32::try_from(unnamed_at_0x140b4f91e.len()))]
    count_326e: i32,
    /// unnamed in the binary
    /// read into local_3538\[0x326f\]+(longlong)local_3548*0x28
    #[br(count = count_326e.max(0) as usize)]
    #[serde(serialize_with = "super::shapes::serialize_array_vec")]
    pub unnamed_at_0x140b4f91e: Vec<[u8; 40]>,
    /// unnamed in the binary
    /// read at 0x140b4fb04 into a local (local_39c)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b4fb61.len()))]
    unnamed_at_0x140b4fb04: u32,
    /// unnamed in the binary
    /// read at 0x140b4fb61 into a local (local_3a8)
    #[br(count = unnamed_at_0x140b4fb04 as usize)]
    pub unnamed_at_0x140b4fb61: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140b4fbf3 into a local (local_39c)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b4fc50.len()))]
    unnamed_at_0x140b4fbf3: u32,
    /// unnamed in the binary
    /// read at 0x140b4fc50 into a local (local_3a8)
    #[br(count = unnamed_at_0x140b4fbf3 as usize)]
    pub unnamed_at_0x140b4fc50: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140b4fce2 into a local (local_39c)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b4fd4e.len()))]
    unnamed_at_0x140b4fce2: u32,
    /// unnamed in the binary
    /// read at 0x140b4fd4e into a local (local_3a8)
    #[br(count = unnamed_at_0x140b4fce2 as usize)]
    pub unnamed_at_0x140b4fd4e: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140b4fde0 into a local (local_39c)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b4fe40.len()))]
    unnamed_at_0x140b4fde0: u32,
    /// unnamed in the binary
    /// read at 0x140b4fe40 into a local (local_3a8)
    #[br(count = unnamed_at_0x140b4fde0 as usize)]
    pub unnamed_at_0x140b4fe40: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140b4fed2 into a local (local_39c)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b4ff2f.len()))]
    unnamed_at_0x140b4fed2: u32,
    /// unnamed in the binary
    /// read at 0x140b4ff2f into a local (local_3a8)
    #[br(count = unnamed_at_0x140b4fed2 as usize)]
    pub unnamed_at_0x140b4ff2f: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140b4ffc1 into a local (local_39c)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b5001e.len()))]
    unnamed_at_0x140b4ffc1: u32,
    /// unnamed in the binary
    /// read at 0x140b5001e into a local (local_3a8)
    #[br(count = unnamed_at_0x140b4ffc1 as usize)]
    pub unnamed_at_0x140b5001e: Vec<u32>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b5017a: [u8; 2],
    /// unnamed in the binary
    /// read into (longlong)local_3538+(longlong)iVar30*4+0x10648
    #[br(count = 9000)]
    #[bw(assert(unnamed_at_0x140b5017a.len() == 9000))]
    pub unnamed_at_0x140b5017a: Vec<u32>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b5026b: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b5026b into a local (local_3448)
    pub unnamed_at_0x140b5026b: u32,
    /// unnamed in the binary
    /// read by 0x140f4c080
    #[br(args(ver))]
    pub tribe_information_ai_module: TribeInformationAiModule,
    /// unnamed in the binary
    /// read at 0x140b502e8 into a local (local_3408)
    /// aoe2rec: an i64 (genie: u64), always -1 in the corpus (or two i32 (-1, -1), like
    /// the coordinate pairs in `TribeInformationAiStateEntry5`).
    pub unnamed_at_0x140b502e8: i64,
    /// unnamed in the binary
    /// read at 0x140b50326 into a local (local_3420)
    /// aoe2rec: an i64 (genie: u64), always -1 in the corpus (see the previous field).
    pub unnamed_at_0x140b50326: i64,
    /// unnamed in the binary
    /// read at 0x140b504c6 into a local (local_3418)
    pub unnamed_at_0x140b504c6: u32,
    /// unnamed in the binary
    /// read at 0x140b5050a into a local (local_3a8)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b5054c.len()))]
    unnamed_at_0x140b5050a: u32,
    /// unnamed in the binary
    /// read at 0x140b5054c
    #[br(count = unnamed_at_0x140b5050a as usize)]
    pub unnamed_at_0x140b5054c: Vec<u8>,
    /// 16 records of 3 words at +0x19484 of the information module (`FUN_140b71990`'s punt search scores record i by `a + draw % 100 + b * 25` over the map's 4 by 4 quadrants, i = 4 * column + row; the third word is not read)
    pub quadrant_scores: [[i32; 3]; 16],
    #[serde(skip_serializing)]
    pub unknown_before_list_counts: [u8; 2],
    /// 16 bytes: the entry count of each of the four lists below (`*local_34e8`, advanced by one per list)
    pub list_counts: [i32; 4],
    /// 16 bytes read next to the counts, not used by the loops below
    pub list_capacities: [i32; 4],
    /// the four lists of `count` entries each
    #[br(parse_with = binrw::helpers::args_iter(list_counts.iter().copied().map(|value| (value as i32,)).collect::<Vec<_>>()))]
    #[bw(assert(lists.len() == list_counts.len() && lists.iter().zip(list_counts).all(|(l, &n)| l.unnamed_list_at_0x140b5085b.as_ref().map_or(0, Vec::len) == n.max(0) as usize)))]
    pub lists: Vec<InformationList>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b510d4: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b510d4 into a local (local_2b8)
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub unnamed_at_0x140b510d4: [u8; 64],
    /// unnamed in the binary
    /// read at 0x140b51126 into a local (local_3480)
    pub unnamed_at_0x140b51126: [u8; 32],
    /// unnamed in the binary
    /// read at 0x140b51168 into a local (local_3478)
    pub unnamed_at_0x140b51168: [u8; 32],
    /// unnamed in the binary
    /// read into local_3538+0x32b9
    pub unnamed_at_0x140b51274: u32,
    /// one byte per player (`pvVar26` = the player count bytes)
    #[br(count = num_players)]
    #[bw(assert(player_bytes_a.len() == num_players))]
    pub player_bytes_a: Vec<u8>,
    /// one byte per player (`pvVar26` = the player count bytes)
    #[br(count = num_players)]
    #[bw(assert(player_bytes_b.len() == num_players))]
    pub player_bytes_b: Vec<u8>,
    /// unnamed in the binary
    /// read into puVar23+0x32e6
    pub unnamed_at_0x140b51395: u32,
    /// unnamed in the binary
    /// read into (longlong)puVar23+0x19734
    pub unnamed_at_0x140b513da: u32,
    /// unnamed in the binary
    /// read into puVar23+0x32e7
    pub unnamed_at_0x140b5141f: u32,
    /// unnamed in the binary
    /// read into (longlong)puVar23+0x1973c
    pub unnamed_at_0x140b51464: u32,
    /// unnamed in the binary
    /// read into puVar23+0x32e8
    pub unnamed_at_0x140b514cb: u32,
    #[serde(skip_serializing)]
    pub unknown_before_last_player_count_refresh_time: [u8; 2],
    /// game: `&mLastPlayerCountRefreshTime`
    /// helper 0x140b4b760
    pub last_player_count_refresh_time: u32,
    /// game: `&read_count`
    /// `&read_count` (TribeInformationAIModule.cpp line 0x3bf): words per player in the table below
    pub read_count: i32,
    /// unnamed in the binary
    /// a loop of 1 reads; unnamed in the binary
    #[br(count = num_players, args { inner: (read_count,) })]
    #[bw(assert(unnamed_list_at_0x140b517c6.iter().all(|e| e.unit_counts.len() == (*read_count).max(0) as usize)))]
    #[bw(assert(unnamed_list_at_0x140b517c6.len() == num_players))]
    pub unnamed_list_at_0x140b517c6: Vec<TribeInformationAiStateEntry9>,
    /// one word per player (`(local_3510 - local_34f8) << 2` bytes)
    #[br(count = num_players)]
    #[bw(assert(player_words_0x140b51872.len() == num_players))]
    pub player_words_0x140b51872: Vec<u32>,
    /// one word per player (`(local_3510 - local_34f8) << 2` bytes)
    #[br(count = num_players)]
    #[bw(assert(player_words_0x140b518c4.len() == num_players))]
    pub player_words_0x140b518c4: Vec<u32>,
    /// one word per player (`(local_3510 - local_34f8) << 2` bytes)
    #[br(count = num_players)]
    #[bw(assert(player_words_0x140b5190a.len() == num_players))]
    pub player_words_0x140b5190a: Vec<u32>,
    /// unnamed in the binary
    /// read into puVar23+0x32f5
    pub unnamed_at_0x140b51967: u32,
    /// unnamed in the binary
    /// read into (longlong)puVar23+0x197ac
    pub unnamed_at_0x140b51a6f: u32,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b51b9f: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b51b9f into a local (local_388)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_list_at_0x140b51c1a.len()))]
    unnamed_at_0x140b51b9f: u32,
    /// unnamed in the binary
    /// a loop of 7 reads; unnamed in the binary
    #[br(count = unnamed_at_0x140b51b9f as usize)]
    pub unnamed_list_at_0x140b51c1a: Vec<TribeInformationAiStateEntry10>,
    /// unnamed in the binary
    /// read at 0x140b51e53 into a local (local_390)
    #[br(temp)]
    #[bw(try_calc = u16::try_from(unnamed_list_at_0x140b51eae.len()))]
    unnamed_at_0x140b51e53: u16,
    /// unnamed in the binary
    /// a loop of 2 reads; unnamed in the binary
    #[br(count = unnamed_at_0x140b51e53 as usize)]
    pub unnamed_list_at_0x140b51eae: Vec<TribeInformationAiStateEntry11>,
    /// unnamed in the binary
    /// read by 0x140c697e0
    #[br(args(ver))]
    pub unnamed140c697e0: Unnamed140c697e0,
    /// unnamed in the binary
    /// read into *puVar11+(longlong)iVar30*4
    #[br(count = num_players)]
    #[bw(assert(unnamed_at_0x140b51fe1.len() == num_players))]
    pub unnamed_at_0x140b51fe1: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140b52045 into a local (local_37c)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_list_at_0x140b520bc.len()))]
    unnamed_at_0x140b52045: u32,
    /// unnamed in the binary
    /// a loop of 3 reads; unnamed in the binary
    #[br(count = unnamed_at_0x140b52045 as usize)]
    pub unnamed_list_at_0x140b520bc: Vec<TribeInformationAiStateEntry12>,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

impl Default for TribeInformationAiState {
    fn default() -> Self {
        Self {
            unknown_before_unnamed_0x4e0: *b"\x10\x0a",
            unnamed_0x4e0: Default::default(),
            unnamed_0x104e4: Default::default(),
            unnamed_at_0x140b4d255: Default::default(),
            unnamed_list_at_0x140b4d3e2: Default::default(),
            unknown_before_unnamed_list_at_0x140b4d74e: *b"\xa0\x0a",
            unnamed_list_at_0x140b4d74e: Default::default(),
            map_width: Default::default(),
            map_height: Default::default(),
            unnamed_at_0x140b4dab6: Default::default(),
            marker: *b"\xa0\x0a",
            unnamed_list_at_0x140b4dd9c: Default::default(),
            unknown_before_count_192fc: *b"\xa0\x0a",
            unnamed_at_0x140b4e9d2: Default::default(),
            unknown_before_unnamed_list_at_0x140b4ebdb: *b"\xa0\x0a",
            unnamed_list_at_0x140b4ebdb: Default::default(),
            unknown_before_count_326e: *b"\xa0\x0a",
            unnamed_at_0x140b4f91e: Default::default(),
            unnamed_at_0x140b4fb61: Default::default(),
            unnamed_at_0x140b4fc50: Default::default(),
            unnamed_at_0x140b4fd4e: Default::default(),
            unnamed_at_0x140b4fe40: Default::default(),
            unnamed_at_0x140b4ff2f: Default::default(),
            unnamed_at_0x140b5001e: Default::default(),
            unknown_before_unnamed_at_0x140b5017a: *b"\xa0\x0a",
            unnamed_at_0x140b5017a: vec![Default::default(); 9000],
            unknown_before_unnamed_at_0x140b5026b: *b"\xa0\x0a",
            unnamed_at_0x140b5026b: Default::default(),
            tribe_information_ai_module: Default::default(),
            unnamed_at_0x140b502e8: Default::default(),
            unnamed_at_0x140b50326: Default::default(),
            unnamed_at_0x140b504c6: Default::default(),
            unnamed_at_0x140b5054c: Default::default(),
            quadrant_scores: Default::default(),
            unknown_before_list_counts: *b"\xa0\x0a",
            list_counts: Default::default(),
            list_capacities: Default::default(),
            lists: Default::default(),
            unknown_before_unnamed_at_0x140b510d4: *b"\xa0\x0a",
            unnamed_at_0x140b510d4: [Default::default(); 64],
            unnamed_at_0x140b51126: Default::default(),
            unnamed_at_0x140b51168: Default::default(),
            unnamed_at_0x140b51274: Default::default(),
            player_bytes_a: Default::default(),
            player_bytes_b: Default::default(),
            unnamed_at_0x140b51395: Default::default(),
            unnamed_at_0x140b513da: Default::default(),
            unnamed_at_0x140b5141f: Default::default(),
            unnamed_at_0x140b51464: Default::default(),
            unnamed_at_0x140b514cb: Default::default(),
            unknown_before_last_player_count_refresh_time: *b"\xa0\x0a",
            last_player_count_refresh_time: Default::default(),
            read_count: Default::default(),
            unnamed_list_at_0x140b517c6: Default::default(),
            player_words_0x140b51872: Default::default(),
            player_words_0x140b518c4: Default::default(),
            player_words_0x140b5190a: Default::default(),
            unnamed_at_0x140b51967: Default::default(),
            unnamed_at_0x140b51a6f: Default::default(),
            unknown_before_unnamed_at_0x140b51b9f: *b"\xa0\x0a",
            unnamed_list_at_0x140b51c1a: Default::default(),
            unnamed_list_at_0x140b51eae: Default::default(),
            unnamed140c697e0: Default::default(),
            unnamed_at_0x140b51fe1: Default::default(),
            unnamed_list_at_0x140b520bc: Default::default(),
            end_marker: *b"\x20\x0a",
        }
    }
}
