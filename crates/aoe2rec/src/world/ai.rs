//! The computer player's AI modules: build, construction, diplomacy, strategy, trade and
//! the main decision AI holding them.

use super::ai_information::TribeInformationAiState;
use super::ai_tactical::TribeTacticalAiState;
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(xsize_value: i32))]
#[bw(import(xsize_value: i32))]
pub struct TribeInformationAiModuleEntry1 {
    /// game: `(rowValue[j][i])`
    /// read at 0x140f4c865 into the temporary `tempBYTE`; named by the save's write in the same place (0x140f4cb50, write at 0x140f4d3ce)
    #[br(if(xsize_value > 0), count = xsize_value.max(0) as usize)]
    #[bw(assert(row_value.is_some() == (xsize_value > 0)))]
    pub row_value: Option<Vec<u8>>,
}

/// Read by `FUN_140f4c080` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TribeInformationAiModule {
    /// game: `xSizeValue`
    /// read at 0x140f4c0ec
    pub xsize_value: i32,
    /// game: `ySizeValue`
    /// read at 0x140f4c1ef
    #[br(temp)]
    #[bw(try_calc = i32::try_from(row_value.len()))]
    ysize_value: i32,
    /// game: `xReferencePointValue`
    /// read at 0x140f4c380
    pub xreference_point_value: i32,
    /// game: `yReferencePointValue`
    /// read at 0x140f4c512
    pub yreference_point_value: i32,
    /// game: `unchangeableLimitValue`
    /// read at 0x140f4c6a2
    pub unchangeable_limit_value: u8,
    /// a loop of 1 reads; named after the member its entries index (`rowValue`)
    #[br(count = ysize_value.max(0) as usize, args { inner: (xsize_value,) })]
    #[bw(assert(row_value.iter().all(|r| r.row_value.as_ref().map_or(0, Vec::len) == (*xsize_value).max(0) as usize)))]
    #[bw(args((*xsize_value)))]
    pub row_value: Vec<TribeInformationAiModuleEntry1>,
}

/// Read by `FUN_140b43640` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct MainDecisionAiModule {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b43817: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b43817 into a local (local_50)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b438cd.len()))]
    unnamed_at_0x140b43817: u32,
    /// unnamed in the binary
    /// read at 0x140b438cd into a local (local_4c)
    #[br(count = unnamed_at_0x140b43817 as usize)]
    pub unnamed_at_0x140b438cd: Vec<u32>,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BuildAiModuleEntry1 {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b27ea5: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b27ea5 into a local (local_220)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b27f55.len()))]
    unnamed_at_0x140b27ea5: u32,
    /// unnamed in the binary
    /// read at 0x140b27f55
    #[br(count = unnamed_at_0x140b27ea5 as usize)]
    pub unnamed_at_0x140b27f55: Vec<u8>,
    /// unnamed in the binary
    /// read at 0x140b28019 into a local (local_1fc)
    pub unnamed_at_0x140b28019: u32,
    /// unnamed in the binary
    /// read at 0x140b280c2 into a local (local_1c8)
    pub unnamed_at_0x140b280c2: u32,
    /// unnamed in the binary
    /// read at 0x140b28171 into a local (local_200)
    pub unnamed_at_0x140b28171: u32,
    /// unnamed in the binary
    /// read at 0x140b28223 into a local (local_1c4)
    pub unnamed_at_0x140b28223: u32,
    /// unnamed in the binary
    /// read at 0x140b282d5 into a local (local_1c0)
    pub unnamed_at_0x140b282d5: u32,
    /// unnamed in the binary
    /// read at 0x140b2838b into a local (local_1bc)
    pub unnamed_at_0x140b2838b: u32,
    /// unnamed in the binary
    /// read at 0x140b28441 into a local (local_208)
    pub unnamed_at_0x140b28441: u32,
    /// unnamed in the binary
    /// read at 0x140b284f7 into a local (local_20c)
    pub unnamed_at_0x140b284f7: u32,
    /// unnamed in the binary
    /// read at 0x140b285ad into a local (local_210)
    pub unnamed_at_0x140b285ad: u32,
    /// unnamed in the binary
    /// read at 0x140b28663 into a local (local_1cc)
    pub unnamed_at_0x140b28663: u32,
    /// unnamed in the binary
    /// read at 0x140b28719 into a local (local_21c)
    pub unnamed_at_0x140b28719: u32,
    /// unnamed in the binary
    /// read at 0x140b287cf into a local (local_1d4)
    pub unnamed_at_0x140b287cf: u32,
    /// unnamed in the binary
    /// read at 0x140b28885 into a local (local_1e8)
    pub unnamed_at_0x140b28885: u32,
    /// unnamed in the binary
    /// read at 0x140b2893b into a local (local_1d0)
    pub unnamed_at_0x140b2893b: u32,
    /// unnamed in the binary
    /// read at 0x140b289be into a local (local_204)
    pub unnamed_at_0x140b289be: u32,
    /// unnamed in the binary
    /// read at 0x140b28a41 into a local (local_214)
    pub unnamed_at_0x140b28a41: u32,
    /// unnamed in the binary
    /// read at 0x140b28ac4 into a local (local_218)
    pub unnamed_at_0x140b28ac4: u32,
    /// unnamed in the binary
    /// read at 0x140b28b47 into a local (local_1f4)
    pub unnamed_at_0x140b28b47: u32,
    /// unnamed in the binary
    /// read at 0x140b28bca into a local (local_1f8)
    pub unnamed_at_0x140b28bca: u32,
    /// unnamed in the binary
    /// read at 0x140b28c4d into a local (local_1b8)
    pub unnamed_at_0x140b28c4d: u32,
    /// unnamed in the binary
    /// read at 0x140b28cda into a local (local_1e4)
    pub unnamed_at_0x140b28cda: u32,
    /// unnamed in the binary
    /// read at 0x140b28d5d into a local (local_1b4)
    pub unnamed_at_0x140b28d5d: u32,
    /// unnamed in the binary
    /// read at 0x140b28de0 into a local (local_1f0)
    pub unnamed_at_0x140b28de0: u8,
    /// unnamed in the binary
    /// read at 0x140b28e74 into a local (local_1ef)
    pub unnamed_at_0x140b28e74: u8,
    /// unnamed in the binary
    /// read at 0x140b29065 into a local (local_1e0)
    pub unnamed_at_0x140b29065: u32,
    /// unnamed in the binary
    /// read at 0x140b290e8 into a local (local_1ee)
    pub unnamed_at_0x140b290e8: u8,
    /// unnamed in the binary
    /// read at 0x140b2916b into a local (local_1ed)
    pub unnamed_at_0x140b2916b: u8,
}

/// Read by `FUN_140b275c0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BuildAiModule {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b27738: [u8; 2],
    /// unnamed in the binary
    /// read into piVar3
    pub unnamed_at_0x140b27738: u32,
    /// unnamed in the binary
    /// read at 0x140b277d5 into a local (local_220)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b27877.len()))]
    unnamed_at_0x140b277d5: u32,
    /// unnamed in the binary
    /// read at 0x140b27877
    #[br(count = unnamed_at_0x140b277d5 as usize)]
    pub unnamed_at_0x140b27877: Vec<u8>,
    /// unnamed in the binary
    /// read at 0x140b27901 into a local (local_220)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b2797d.len()))]
    unnamed_at_0x140b27901: u32,
    /// unnamed in the binary
    /// read at 0x140b2797d
    #[br(count = unnamed_at_0x140b27901 as usize)]
    pub unnamed_at_0x140b2797d: Vec<u8>,
    /// unnamed in the binary
    /// read at 0x140b27a07 into a local (local_220)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b27a83.len()))]
    unnamed_at_0x140b27a07: u32,
    /// unnamed in the binary
    /// read at 0x140b27a83
    #[br(count = unnamed_at_0x140b27a07 as usize)]
    pub unnamed_at_0x140b27a83: Vec<u8>,
    /// unnamed in the binary
    /// read at 0x140b27b0d into a local (local_220)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b27b89.len()))]
    unnamed_at_0x140b27b0d: u32,
    /// unnamed in the binary
    /// read at 0x140b27b89
    #[br(count = unnamed_at_0x140b27b0d as usize)]
    pub unnamed_at_0x140b27b89: Vec<u8>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0x578: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b27c8e
    pub unnamed_0x578: u32,
    /// game: `AiMarker1`
    /// read at 0x140b27d11
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_list_at_0x140b27df1.len()))]
    ai_marker1: u32,
    /// unnamed in the binary
    /// a loop of 29 reads; unnamed in the binary
    #[br(count = ai_marker1 as usize)]
    pub unnamed_list_at_0x140b27df1: Vec<BuildAiModuleEntry1>,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

/// Read by `FUN_140b45890` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TribeBuildAiModule {
    /// read by 0x140b275c0
    #[br(args(ver))]
    pub build_ai_module: BuildAiModule,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b45a99: [u8; 2],
    /// unnamed in the binary
    /// read into (longlong)param_1+(longlong)iVar9*4+0x5c8
    #[br(count = 9000)]
    #[bw(assert(unnamed_at_0x140b45a99.len() == 9000))]
    pub unnamed_at_0x140b45a99: Vec<u32>,
    /// unnamed in the binary
    /// read into (longlong)param_1+(longlong)iVar9+0x9270
    #[br(count = 9000)]
    #[bw(assert(unnamed_at_0x140b45b68.len() == 9000))]
    pub unnamed_at_0x140b45b68: Vec<u8>,
    /// unnamed in the binary
    /// read at 0x140b45c2d
    pub unnamed_0x9268: u32,
    /// unnamed in the binary
    /// read at 0x140b45cc1
    pub unnamed_0x926c: u32,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

impl Default for TribeBuildAiModule {
    fn default() -> Self {
        Self {
            build_ai_module: Default::default(),
            unknown_before_unnamed_at_0x140b45a99: *b"\x10\x0a",
            unnamed_at_0x140b45a99: vec![Default::default(); 9000],
            unnamed_at_0x140b45b68: vec![Default::default(); 9000],
            unnamed_0x9268: Default::default(),
            unnamed_0x926c: Default::default(),
            end_marker: *b"\x20\x0a",
        }
    }
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct ConstructionAiModuleEntry1 {
    /// unnamed in the binary
    /// read at 0x140b3423c into a local (local_2f8)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b342f8.len()))]
    unnamed_at_0x140b3423c: u32,
    /// unnamed in the binary
    /// read at 0x140b342f8
    #[br(count = unnamed_at_0x140b3423c as usize)]
    pub unnamed_at_0x140b342f8: Vec<u8>,
    /// unnamed in the binary
    /// read at 0x140b343ce into a local (local_2f4)
    pub unnamed_at_0x140b343ce: u32,
    /// unnamed in the binary
    /// read at 0x140b34489 into a local (local_2b4)
    pub unnamed_at_0x140b34489: u32,
    /// unnamed in the binary
    /// read at 0x140b34544 into a local (local_2b0)
    pub unnamed_at_0x140b34544: u32,
    /// unnamed in the binary
    /// read at 0x140b345fc into a local (local_2dc)
    pub unnamed_at_0x140b345fc: u32,
    /// unnamed in the binary
    /// read at 0x140b346ae into a local (local_2e0)
    pub unnamed_at_0x140b346ae: u32,
    /// unnamed in the binary
    /// read at 0x140b34760 into a local (local_2e4)
    pub unnamed_at_0x140b34760: u32,
    /// unnamed in the binary
    /// read at 0x140b34814 into a local (local_2e8)
    pub unnamed_at_0x140b34814: u32,
    /// unnamed in the binary
    /// read at 0x140b348c8 into a local (local_2ec)
    pub unnamed_at_0x140b348c8: u32,
    /// unnamed in the binary
    /// read at 0x140b34982 into a local (local_2f0)
    pub unnamed_at_0x140b34982: u32,
    /// unnamed in the binary
    /// read at 0x140b34a3f into a local (local_2ac)
    pub unnamed_at_0x140b34a3f: u32,
    /// unnamed in the binary
    /// read at 0x140b34afc into a local (local_2a8)
    pub unnamed_at_0x140b34afc: u32,
    /// unnamed in the binary
    /// read at 0x140b34bb9 into a local (local_2bc)
    pub unnamed_at_0x140b34bb9: u32,
    /// unnamed in the binary
    /// read at 0x140b34c76 into a local (local_2b8)
    pub unnamed_at_0x140b34c76: u32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct ConstructionAiModuleEntry2 {
    /// unnamed in the binary
    /// read at 0x140b34fcc into a local (local_2f8)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b35088.len()))]
    unnamed_at_0x140b34fcc: u32,
    /// unnamed in the binary
    /// read at 0x140b35088
    #[br(count = unnamed_at_0x140b34fcc as usize)]
    pub unnamed_at_0x140b35088: Vec<u8>,
    /// unnamed in the binary
    /// read at 0x140b3515e into a local (local_2d8)
    pub unnamed_at_0x140b3515e: u32,
    /// unnamed in the binary
    /// read at 0x140b35219 into a local (local_298)
    pub unnamed_at_0x140b35219: u32,
    /// unnamed in the binary
    /// read at 0x140b352d4 into a local (local_294)
    pub unnamed_at_0x140b352d4: u32,
    /// unnamed in the binary
    /// read at 0x140b3538f into a local (local_2c4)
    pub unnamed_at_0x140b3538f: u32,
    /// unnamed in the binary
    /// read at 0x140b3544a into a local (local_2c8)
    pub unnamed_at_0x140b3544a: u32,
    /// unnamed in the binary
    /// read at 0x140b35505 into a local (local_2c0)
    pub unnamed_at_0x140b35505: u32,
    /// unnamed in the binary
    /// read at 0x140b355c2 into a local (local_2cc)
    pub unnamed_at_0x140b355c2: u32,
    /// unnamed in the binary
    /// read at 0x140b3567f into a local (local_2d0)
    pub unnamed_at_0x140b3567f: u32,
    /// unnamed in the binary
    /// read at 0x140b3573c into a local (local_2d4)
    pub unnamed_at_0x140b3573c: u32,
    /// unnamed in the binary
    /// read at 0x140b357f9 into a local (local_290)
    pub unnamed_at_0x140b357f9: u32,
    /// unnamed in the binary
    /// read at 0x140b358b6 into a local (local_2a4)
    pub unnamed_at_0x140b358b6: u32,
    /// unnamed in the binary
    /// read at 0x140b3590b into a local (local_2a0)
    pub unnamed_at_0x140b3590b: u32,
    /// unnamed in the binary
    /// read at 0x140b35960 into a local (local_29c)
    pub unnamed_at_0x140b35960: u32,
}

/// Read by `FUN_140b33b50` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct ConstructionAiModule {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0xb0: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b33d43
    #[br(temp)]
    #[bw(try_calc = i32::try_from(unnamed_list_at_0x140b3423c.len()))]
    unnamed_0xb0: i32,
    /// unnamed in the binary
    /// read at 0x140b33de2 into a local (local_2f8)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140b33e90.len()))]
    unnamed_at_0x140b33de2: u32,
    /// unnamed in the binary
    /// read at 0x140b33e90
    #[br(count = unnamed_at_0x140b33de2 as usize)]
    pub unnamed_at_0x140b33e90: Vec<u8>,
    /// unnamed in the binary
    /// read at 0x140b33f07
    pub unnamed_0x1f8: u32,
    /// unnamed in the binary
    /// read at 0x140b33f7e
    pub unnamed_0x1fc: u32,
    /// unnamed in the binary
    /// read at 0x140b33ffe
    pub unnamed_0x200: u32,
    /// unnamed in the binary
    /// read at 0x140b34079
    pub unnamed_0x204: u32,
    /// unnamed in the binary
    /// read at 0x140b340f4
    pub unnamed_0x208: u32,
    /// unnamed in the binary
    /// a marker the game checks
    pub marker: [u8; 2],
    /// unnamed in the binary
    /// a loop of 15 reads; unnamed in the binary
    #[br(count = unnamed_0xb0.max(0) as usize)]
    pub unnamed_list_at_0x140b3423c: Vec<ConstructionAiModuleEntry1>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0x148: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b34f08
    #[br(temp)]
    #[bw(try_calc = i32::try_from(unnamed_list_at_0x140b34fcc.len()))]
    unnamed_0x148: i32,
    /// unnamed in the binary
    /// a loop of 15 reads; unnamed in the binary
    #[br(count = unnamed_0x148.max(0) as usize)]
    pub unnamed_list_at_0x140b34fcc: Vec<ConstructionAiModuleEntry2>,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct DiplomacyAiModuleEntry1 {
    /// unnamed in the binary
    /// read into puVar7+-5
    pub unnamed_at_0x140b4096f: u32,
    /// unnamed in the binary
    /// read into puVar7
    pub unnamed_at_0x140b40a0f: u32,
    /// game: `AiMarker3`
    /// read at 0x140b40ab9
    pub ai_marker3: u8,
}

/// Read by `FUN_140b40830` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct DiplomacyAiModule {
    #[serde(skip_serializing)]
    pub unknown_before_ai_marker3: [u8; 2],
    /// a loop of 3 reads; named after its entries' only member (`AiMarker3`)
    pub ai_marker3: [DiplomacyAiModuleEntry1; 10],
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

impl Default for DiplomacyAiModule {
    fn default() -> Self {
        Self {
            unknown_before_ai_marker3: *b"\x10\x0a",
            ai_marker3: Default::default(),
            end_marker: *b"\x20\x0a",
        }
    }
}

/// Read by `FUN_140b429b0` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct EmotionalAiModule {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b42ad1: [u8; 2],
    /// unnamed in the binary
    /// read into (longlong)param_1+((longlong)iVar7+0x2e)*4
    pub unnamed_at_0x140b42ad1: [u32; 6],
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

impl Default for EmotionalAiModule {
    fn default() -> Self {
        Self {
            unknown_before_unnamed_at_0x140b42ad1: *b"\x10\x0a",
            unnamed_at_0x140b42ad1: Default::default(),
            end_marker: *b"\x20\x0a",
        }
    }
}

/// Read by `FUN_140c6f9e0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Unnamed140c6f9e0 {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0x8: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140c6fad7
    pub unnamed_0x8: u32,
    /// unnamed in the binary
    /// read at 0x140c6fb6d into a local (local_50)
    pub unnamed_at_0x140c6fb6d: u32,
    /// unnamed in the binary
    /// read at 0x140c6fc00
    pub unnamed_0xc: u32,
    /// unnamed in the binary
    /// read at 0x140c6fc6d
    pub unnamed_0x10: u32,
    /// unnamed in the binary
    /// read at 0x140c6fcda
    pub unnamed_0x14: u32,
    /// unnamed in the binary
    /// read at 0x140c6fd47
    pub unnamed_0x18: u32,
    /// unnamed in the binary
    /// read at 0x140c6fdb7
    pub unnamed_0x1c: u32,
    /// unnamed in the binary
    /// read at 0x140c6fe2d
    pub unnamed_0x20: u32,
    /// unnamed in the binary
    /// read at 0x140c6fea3
    pub unnamed_0x24: u32,
    /// unnamed in the binary
    /// read at 0x140c6ff19
    pub unnamed_0x28: u32,
    /// unnamed in the binary
    /// read at 0x140c6ff8f
    pub unnamed_0x2c: u32,
    /// unnamed in the binary
    /// read at 0x140c70005
    pub unnamed_0x30: u32,
    /// unnamed in the binary
    /// read at 0x140c70087
    pub unnamed_0x34: u32,
    /// unnamed in the binary
    /// read at 0x140c70108
    pub unnamed_0x38: u32,
    /// unnamed in the binary
    /// read at 0x140c7017e
    pub unnamed_0x3c: u32,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

/// Read by `FUN_140c6d5d0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Unnamed140c6d5d0 {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140c6d71c: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140c6d71c into a local (local_68)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140c6d888.len()))]
    unnamed_at_0x140c6d71c: u32,
    /// unnamed in the binary
    /// read at 0x140c6d888 into a local (local_64)
    #[br(count = unnamed_at_0x140c6d71c as usize)]
    pub unnamed_at_0x140c6d888: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140c6da75
    pub unnamed_0x30: u32,
    /// unnamed in the binary
    /// read at 0x140c6db06
    pub unnamed_0x34: u32,
    /// unnamed in the binary
    /// read at 0x140c6db97
    pub unnamed_0x38: u32,
    /// unnamed in the binary
    /// read at 0x140c6dc03
    pub unnamed_0x3c: u32,
    /// unnamed in the binary
    /// read by 0x140c6f9e0
    #[br(args(ver))]
    pub unnamed140c6f9e0: Unnamed140c6f9e0,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct Unnamed140c697e0Entry1 {
    /// game: `&num`
    /// read at 0x140c69be4
    #[br(temp)]
    #[bw(try_calc = i32::try_from(unit_id.len()))]
    num: i32,
    /// game: `&unitID`
    /// read at 0x140c69d54
    #[br(count = num.max(0) as usize)]
    pub unit_id: Vec<u32>,
}

/// Read by `FUN_140c697e0` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Unnamed140c697e0 {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed140c6f9e0: [u8; 2],
    /// unnamed in the binary
    /// read by 0x140c6f9e0
    #[br(args(ver))]
    pub unnamed140c6f9e0: Unnamed140c6f9e0,
    /// unnamed in the binary
    /// read by 0x140c6d5d0
    #[br(args(ver))]
    pub unnamed140c6d5d0: [Unnamed140c6d5d0; 2],
    /// unnamed in the binary
    /// a loop of 2 reads; unnamed in the binary
    pub unnamed_list_at_0x140c69be4: [Unnamed140c697e0Entry1; 20],
    /// unnamed in the binary
    /// read at 0x140c69f8f
    pub unnamed_0x3c8: u32,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

impl Default for Unnamed140c697e0 {
    fn default() -> Self {
        Self {
            unknown_before_unnamed140c6f9e0: *b"\x10\x0a",
            unnamed140c6f9e0: Default::default(),
            unnamed140c6d5d0: Default::default(),
            unnamed_list_at_0x140c69be4: Default::default(),
            unnamed_0x3c8: Default::default(),
            end_marker: *b"\x20\x0a",
        }
    }
}

/// Read by `FUN_140ba5a40` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TribeResourceAiModule {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0xb8: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140ba5b48
    pub unnamed_0xb8: u32,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

/// Read by `FUN_1409327a0` (`strings.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct AiStdString {
    /// game: `&stringLength`
    /// read at 0x140932838
    #[br(temp)]
    #[bw(try_calc = u32::try_from(text.len()))]
    string_length: u32,
    /// strings.cpp: the chars after the length (`&s[0]`)
    #[br(count = (string_length & 4294967295) as usize)]
    pub text: Vec<u8>,
}

/// Read by `FUN_140ba69b0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TribeStrategyAiState {
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0xb8: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140ba6b75
    pub unnamed_0xb8: u32,
    /// unnamed in the binary
    /// read at 0x140ba6c09
    pub unnamed_0xd8: u32,
    /// unnamed in the binary
    /// read at 0x140ba6c9d
    pub unnamed_0xe0: u32,
    /// unnamed in the binary
    /// read at 0x140ba6d0b
    pub unnamed_0xe4: u32,
    /// unnamed in the binary
    /// read at 0x140ba6d79
    pub unnamed_0xe8: [u8; 16],
    /// unnamed in the binary
    /// read at 0x140ba6dea
    pub unnamed_0xf8: [u8; 16],
    /// unnamed in the binary
    /// read at 0x140ba6e61
    pub unnamed_0x108: u32,
    /// unnamed in the binary
    /// read at 0x140ba6ed8
    pub unnamed_0x10c: u32,
    /// unnamed in the binary
    /// read at 0x140ba6f4f
    pub unnamed_0x110: u32,
    /// unnamed in the binary
    /// read at 0x140ba6fd2
    pub unnamed_0x968: u32,
    #[serde(skip_serializing)]
    pub unknown_before_ai_std_string: [u8; 2],
    /// read by 0x1409327a0
    #[br(args(ver))]
    pub ai_std_string: AiStdString,
    /// unnamed in the binary
    /// read at 0x140ba7142 into a local (local_68)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140ba71cd.len()))]
    unnamed_at_0x140ba7142: u32,
    /// unnamed in the binary
    /// read at 0x140ba71cd into a local (local_64)
    #[br(count = unnamed_at_0x140ba7142 as usize)]
    pub unnamed_at_0x140ba71cd: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140ba728a into a local (local_68)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140ba731b.len()))]
    unnamed_at_0x140ba728a: u32,
    /// unnamed in the binary
    /// read at 0x140ba731b into a local (local_64)
    #[br(count = unnamed_at_0x140ba728a as usize)]
    pub unnamed_at_0x140ba731b: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140ba73d8 into a local (local_68)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(unnamed_at_0x140ba746b.len()))]
    unnamed_at_0x140ba73d8: u32,
    /// unnamed in the binary
    /// read at 0x140ba746b into a local (local_64)
    #[br(count = unnamed_at_0x140ba73d8 as usize)]
    pub unnamed_at_0x140ba746b: Vec<u32>,
    /// unnamed in the binary
    /// read at 0x140ba7537
    pub unnamed_0x978: u32,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

/// Read by `FUN_140b452e0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TradeAiModule {
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 4],
}

/// Read by `FUN_140b9cae0` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, num_players: usize))]
#[bw(import(ver: u32, num_players: usize))]
pub struct TribeMainDecisionAi {
    /// read by 0x140b43640
    #[br(args(ver))]
    pub main_decision_ai_module: MainDecisionAiModule,
    /// read by 0x140b45890
    #[br(args(ver))]
    pub tribe_build_ai_module: TribeBuildAiModule,
    /// read by 0x140b49f10
    #[br(args(ver))]
    pub tribe_construction_ai_module: ConstructionAiModule,
    /// read by 0x140b40830
    #[br(args(ver))]
    pub diplomacy_ai_module: DiplomacyAiModule,
    /// read by 0x140b429b0
    #[br(args(ver))]
    pub emotional_ai_module: EmotionalAiModule,
    /// read by 0x140b4c880
    #[br(args(ver, num_players))]
    #[bw(args(num_players))]
    pub tribe_information_ai_module: TribeInformationAiState,
    /// read by 0x140ba5a40
    #[br(args(ver))]
    pub tribe_resource_ai_module: TribeResourceAiModule,
    /// read by 0x140ba69b0
    #[br(args(ver))]
    pub tribe_strategy_ai_module: TribeStrategyAiState,
    /// read by 0x140bb1040
    #[br(args(ver, num_players))]
    #[bw(args(ver, num_players))]
    pub tribe_tactical_ai_module: TribeTacticalAiState,
    /// read by 0x140b452e0
    #[br(args(ver))]
    pub trade_ai_module: TradeAiModule,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_0x28f48: [u8; 2],
    /// unnamed in the binary
    /// read at 0x140b9cf3d
    pub unnamed_0x28f48: u32,
    /// unnamed in the binary
    /// read at 0x140b9d08d
    pub unnamed_0x28f4c: u32,
    /// unnamed in the binary
    /// read at 0x140b9d0fb
    pub unnamed_0x28f50: u32,
    /// unnamed in the binary
    /// read at 0x140b9d17d
    pub unnamed_0x28f54: u32,
    /// unnamed in the binary
    /// read at 0x140b9d1f4
    pub unnamed_0x28f58: u32,
    /// unnamed in the binary
    /// read at 0x140b9d26b
    pub unnamed_0x28f5c: u32,
    /// unnamed in the binary
    /// read at 0x140b9d2e2
    pub unnamed_0x28f60: u32,
    /// unnamed in the binary
    /// read at 0x140b9d359
    pub unnamed_0x28f64: u32,
    /// unnamed in the binary
    /// read at 0x140b9d3d0
    pub unnamed_0x28f68: u32,
    /// unnamed in the binary
    /// read at 0x140b9d49d
    pub unnamed_0x28f6c: u32,
    /// unnamed in the binary
    /// read at 0x140b9d514
    pub unnamed_0x28f70: u32,
    /// one word per player (`local_3f0 * 4` bytes, local_3f0 = the player count)
    #[br(count = num_players)]
    #[bw(assert(player_words.len() == num_players))]
    pub player_words: Vec<u32>,
    #[serde(skip_serializing)]
    pub unknown_before_unnamed_at_0x140b9d6b4: [u8; 2],
    /// unnamed in the binary
    /// read into (longlong)param_1+((longlong)(int)uVar11+0xa3e4)*4
    pub unnamed_at_0x140b9d6b4: [u32; 10],
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 2],
}

impl Default for TribeMainDecisionAi {
    fn default() -> Self {
        Self {
            main_decision_ai_module: Default::default(),
            tribe_build_ai_module: Default::default(),
            tribe_construction_ai_module: Default::default(),
            diplomacy_ai_module: Default::default(),
            emotional_ai_module: Default::default(),
            tribe_information_ai_module: Default::default(),
            tribe_resource_ai_module: Default::default(),
            tribe_strategy_ai_module: Default::default(),
            tribe_tactical_ai_module: Default::default(),
            trade_ai_module: Default::default(),
            unknown_before_unnamed_0x28f48: *b"\x10\x0a",
            unnamed_0x28f48: Default::default(),
            unnamed_0x28f4c: Default::default(),
            unnamed_0x28f50: Default::default(),
            unnamed_0x28f54: Default::default(),
            unnamed_0x28f58: Default::default(),
            unnamed_0x28f5c: Default::default(),
            unnamed_0x28f60: Default::default(),
            unnamed_0x28f64: Default::default(),
            unnamed_0x28f68: Default::default(),
            unnamed_0x28f6c: Default::default(),
            unnamed_0x28f70: Default::default(),
            player_words: Default::default(),
            unknown_before_unnamed_at_0x140b9d6b4: *b"\xa0\x0a",
            unnamed_at_0x140b9d6b4: Default::default(),
            end_marker: *b"\x20\x0a",
        }
    }
}
