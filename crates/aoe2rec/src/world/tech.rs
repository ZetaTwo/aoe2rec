//! Technology state: each player's researched techs and the tech tree.

use super::shapes::SigString;
use super::{SAVE_64, SAVE_66, SAVE_68, SAVE_68_9};
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribePlayerTechEntry1 {
    /// game: `(tech_player_tree[index].mCostAmountOverride[j])`
    /// read at 0x1413c381a; named by the save's write in the same place (0x1413d1a60, write at 0x1413d2229)
    pub tech_player_tree_cost_amount_override: u16,
    /// game: `(tech_player_tree[index].mCostAttributeTypeOverride[j])`
    /// read at 0x1413c38ae; named by the save's write in the same place (0x1413d1a60, write at 0x1413d22bf)
    pub tech_player_tree_cost_attribute_kind_override: u16,
    /// game: `(tech_player_tree[index].mCostAttributeUsedOverride[j])`
    /// read at 0x1413c3965; named by the save's write in the same place (0x1413d1a60, write at 0x1413d2358)
    pub tech_player_tree_cost_attribute_used_override: u16,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribePlayerTechEntry2 {
    /// game: `location.mResearchLocationID`
    /// read at 0x1413c3d76; named by the save's write in the same place (0x1413d1a60, write at 0x1413d2716)
    pub location_research_location_id: u16,
    /// game: `location.mResearchTime`
    /// read at 0x1413c3df2; named by the save's write in the same place (0x1413d1a60, write at 0x1413d278f)
    pub location_research_time: u16,
    /// game: `location.mButtonLocationID`
    /// read at 0x1413c3e6e; named by the save's write in the same place (0x1413d1a60, write at 0x1413d2802)
    pub location_button_location_id: u8,
    /// game: `location.mHotkeyID`
    /// read at 0x1413c3eb7; named by the save's write in the same place (0x1413d1a60, write at 0x1413d2856)
    pub location_hotkey_id: u32,
    /// game: `location.mResearchAdjustment`
    /// read at 0x1413c3f00; named by the save's write in the same place (0x1413d1a60, write at 0x1413d28b6)
    pub location_research_adjustment: u32,
}

#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TechPlayerTree {
    /// HD Tech_Player_Tree::research_done (float, +0)
    pub research_done: f32,
    /// HD Tech_Player_Tree::state (int16, +4)
    pub state: i16,
    /// HD Tech_Player_Tree::cost_adj (int16 x 3, +6)
    #[br(count = 3)]
    pub cost_adj: Vec<i16>,
    /// game: `(tech_player_tree[index].mTimesResearched)`
    /// read at 0x1413c340b; named by the save's write in the same place (0x1413d1a60, write at 0x1413d1e88)
    pub tech_player_tree_times_researched: u16,
    /// Before 66, 5 bytes before allow_multiple_research (zero in the corpus).
    #[br(if(ver < SAVE_66))]
    #[serde(skip_serializing)]
    pub unknown_before_66: Option<[u8; 5]>,
    /// game: `(tech_player_tree[index].mAllowMultipleResearch)`
    /// read at 0x1413c34d9; named by the save's write in the same place (0x1413d1a60, write at 0x1413d1f1e)
    pub tech_player_tree_allow_multiple_research: u8,
    /// a state's +0x10: shown instead of the tech's name (FUN_1414ab460), set by a trigger (FUN_1415c3f20 case 7)
    pub name_override: SigString,
    /// a state's +0x28: shown instead of the tech's description (FUN_1414ab460), set by a trigger (FUN_1415c3f20 case 8)
    pub description_override: SigString,
    /// From 68.9 a third string follows the name and description overrides (empty in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    pub unknown_68_9: Option<SigString>,
    /// game: `(tech_player_tree[index].mStackTech)`
    /// read at 0x1413c3621; named by the save's write in the same place (0x1413d1a60, write at 0x1413d205e)
    pub tech_player_tree_stack_tech: u8,
    /// game: `(tech_player_tree[index].mResearchCap)`
    /// read at 0x1413c36d1; named by the save's write in the same place (0x1413d1a60, write at 0x1413d20f1)
    pub tech_player_tree_research_cap: u16,
    /// game: `(tech_player_tree[index].mPendingCount)`
    /// read at 0x1413c3762; named by the save's write in the same place (0x1413d1a60, write at 0x1413d2184)
    pub tech_player_tree_pending_count: u16,
    /// a loop of 3 reads; named by the words its entries' members share (`mCostAmountOverride`, `mCostAttributeTypeOverride`, `mCostAttributeUsedOverride`)
    #[br(count = 3)]
    pub cost_override: Vec<TribePlayerTechEntry1>,
    /// game: `(tech_player_tree[index].mIconOverride)`
    /// read at 0x1413c39d6; named by the save's write in the same place (0x1413d1a60, write at 0x1413d23fd)
    pub tech_player_tree_icon_override: u16,
    /// game: `(tech_player_tree[index].mHotkeyOverride)`
    /// read at 0x1413c3adc; named by the save's write in the same place (0x1413d1a60, write at 0x1413d2493)
    pub tech_player_tree_hotkey_override: u32,
    /// game: `(tech_player_tree[index].mEnabledTech)`
    /// read at 0x1413c3b8d; named by the save's write in the same place (0x1413d1a60, write at 0x1413d2529)
    pub tech_player_tree_enabled_tech: u8,
    /// game: `(tech_player_tree[index].mEffectOverride)`
    /// read at 0x1413c3c38; named by the save's write in the same place (0x1413d1a60, write at 0x1413d25bc)
    /// Not in 63.
    #[br(if(ver >= SAVE_64))]
    pub tech_player_tree_effect_override: Option<u16>,
    /// game: `numLocations`
    /// read at 0x1413c3cde; named by the save's write in the same place (0x1413d1a60, write at 0x1413d265a)
    /// Before 66 the entry ends after the effect override: no locations or building.
    #[br(if(ver >= SAVE_66))]
    pub num_locations: Option<u16>,
    /// game: `location`
    /// a loop of 5 reads; named by the save's write in the same place (0x1413d1a60)
    #[br(if(num_locations.unwrap_or(0) > 0), count = num_locations.unwrap_or(0) as usize)]
    pub location: Option<Vec<TribePlayerTechEntry2>>,
    /// game: `tech_player_tree[index].mResearchBuildingMasterId`
    /// read at 0x1413c3ff5; named by the save's write in the same place (0x1413d1a60, write at 0x1413d293e)
    #[br(if(ver >= SAVE_66))]
    pub tech_player_tree_research_building_master_id: Option<u16>,
}

impl Default for TechPlayerTree {
    fn default() -> Self {
        Self {
            research_done: Default::default(),
            state: Default::default(),
            cost_adj: vec![Default::default(); 3],
            tech_player_tree_times_researched: Default::default(),
            unknown_before_66: Default::default(),
            tech_player_tree_allow_multiple_research: Default::default(),
            name_override: Default::default(),
            description_override: Default::default(),
            unknown_68_9: Default::default(),
            tech_player_tree_stack_tech: Default::default(),
            tech_player_tree_research_cap: Default::default(),
            tech_player_tree_pending_count: Default::default(),
            cost_override: vec![Default::default(); 3],
            tech_player_tree_icon_override: Default::default(),
            tech_player_tree_hotkey_override: Default::default(),
            tech_player_tree_enabled_tech: Default::default(),
            tech_player_tree_effect_override: Default::default(),
            num_locations: Default::default(),
            location: Default::default(),
            tech_player_tree_research_building_master_id: Default::default(),
        }
    }
}

/// Read by `FUN_1413c2a40` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TribePlayerTech {
    /// HD TRIBE_Player_Tech::tech_player_tree_num (int16), the count of the tech states
    pub tech_player_tree_num: i16,
    /// HD TRIBE_Player_Tech::tech_player_tree, one state per tech
    #[br(count = tech_player_tree_num.max(0) as usize, args { inner: (ver,) })]
    pub tech_player_tree: Vec<TechPlayerTree>,
}

#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
pub struct TechTreeEntry1 {
    /// game: `(mTech_tree_ages[cntr1].age_id)`
    /// read at 0x1413ea0a2
    pub tech_tree_ages_age_id: i32,
    /// game: `(mTech_tree_ages[cntr1].age_status)`
    /// read at 0x1413ea141
    pub tech_tree_ages_age_status: u8,
    /// game: `(mTech_tree_ages[cntr1].number_dependent_buildings)`
    /// read at 0x1413ea1ed
    pub tech_tree_ages_number_dependent_buildings: u8,
    /// game: `mTech_tree_ages[cntr1].dependent_building_ids`
    /// read at 0x1413ea2a6; named by the save's write in the same place (0x1413f15e0, write at 0x1413f2048)
    #[br(count = tech_tree_ages_number_dependent_buildings as usize)]
    pub tech_tree_ages_dependent_building_ids: Vec<u32>,
    /// game: `(mTech_tree_ages[cntr1].number_dependent_units)`
    /// read at 0x1413ea341
    pub tech_tree_ages_number_dependent_units: u8,
    /// game: `mTech_tree_ages[cntr1].dependent_unit_ids`
    /// read at 0x1413ea3ce; named by the save's write in the same place (0x1413f15e0, write at 0x1413f217f)
    #[br(count = tech_tree_ages_number_dependent_units as usize)]
    pub tech_tree_ages_dependent_unit_ids: Vec<u32>,
    /// game: `(mTech_tree_ages[cntr1].number_dependent_techs)`
    /// read at 0x1413ea43e
    pub tech_tree_ages_number_dependent_techs: u8,
    /// game: `mTech_tree_ages[cntr1].dependent_tech_ids`
    /// read at 0x1413ea4cf; named by the save's write in the same place (0x1413f15e0, write at 0x1413f22c2)
    #[br(count = tech_tree_ages_number_dependent_techs as usize)]
    pub tech_tree_ages_dependent_tech_ids: Vec<u32>,
    /// game: `(mTech_tree_ages[cntr1].age_preregs)`
    /// read at 0x1413ea82f
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub tech_tree_ages_age_preregs: [u8; 84],
    /// game: `(mTech_tree_ages[cntr1].num_building_levels)`
    /// read at 0x1413ea8b3
    pub tech_tree_ages_num_building_levels: u8,
    /// game: `(mTech_tree_ages[cntr1].bld_per_zone)`
    /// read at 0x1413ea925; named by the save's write in the same place (0x1413f15e0, write at 0x1413f247e)
    #[br(count = 10)]
    pub tech_tree_ages_bld_per_zone: Vec<u8>,
    /// game: `(mTech_tree_ages[cntr1].grp_len_per_zone)`
    /// read at 0x1413ea997; named by the save's write in the same place (0x1413f15e0, write at 0x1413f24ec)
    #[br(count = 10)]
    pub tech_tree_ages_grp_len_per_zone: Vec<u8>,
    /// game: `(mTech_tree_ages[cntr1].max_age_len)`
    /// read at 0x1413eaa0a
    pub tech_tree_ages_max_age_len: u8,
    /// game: `(mTech_tree_ages[cntr1].node_type)`
    /// read at 0x1413eaa84
    pub tech_tree_ages_node_kind: u32,
}

impl Default for TechTreeEntry1 {
    fn default() -> Self {
        Self {
            tech_tree_ages_age_id: Default::default(),
            tech_tree_ages_age_status: Default::default(),
            tech_tree_ages_number_dependent_buildings: Default::default(),
            tech_tree_ages_dependent_building_ids: Default::default(),
            tech_tree_ages_number_dependent_units: Default::default(),
            tech_tree_ages_dependent_unit_ids: Default::default(),
            tech_tree_ages_number_dependent_techs: Default::default(),
            tech_tree_ages_dependent_tech_ids: Default::default(),
            tech_tree_ages_age_preregs: [Default::default(); 84],
            tech_tree_ages_num_building_levels: Default::default(),
            tech_tree_ages_bld_per_zone: vec![Default::default(); 10],
            tech_tree_ages_grp_len_per_zone: vec![Default::default(); 10],
            tech_tree_ages_max_age_len: Default::default(),
            tech_tree_ages_node_kind: Default::default(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
pub struct TechTreeEntry2 {
    /// game: `(mTech_tree_buildings[cntr1].building_id)`
    /// read at 0x1413eab3e
    pub tech_tree_buildings_building_id: i32,
    /// game: `(mTech_tree_buildings[cntr1].building_status)`
    /// read at 0x1413eaba9
    pub tech_tree_buildings_building_status: u8,
    /// game: `(mTech_tree_buildings[cntr1].number_dependent_buildings)`
    /// read at 0x1413eac24
    pub tech_tree_buildings_number_dependent_buildings: u8,
    /// game: `mTech_tree_buildings[cntr1].dependent_building_ids`
    /// read at 0x1413eacb1; named by the save's write in the same place (0x1413f15e0, write at 0x1413f27b6)
    #[br(count = tech_tree_buildings_number_dependent_buildings as usize)]
    pub tech_tree_buildings_dependent_building_ids: Vec<u32>,
    /// game: `(mTech_tree_buildings[cntr1].number_dependent_units)`
    /// read at 0x1413ead1c
    pub tech_tree_buildings_number_dependent_units: u8,
    /// game: `mTech_tree_buildings[cntr1].dependent_unit_ids`
    /// read at 0x1413eada9; named by the save's write in the same place (0x1413f15e0, write at 0x1413f288d)
    #[br(count = tech_tree_buildings_number_dependent_units as usize)]
    pub tech_tree_buildings_dependent_unit_ids: Vec<u32>,
    /// game: `(mTech_tree_buildings[cntr1].number_dependent_techs)`
    /// read at 0x1413eae14
    pub tech_tree_buildings_number_dependent_techs: u8,
    /// game: `mTech_tree_buildings[cntr1].dependent_tech_ids`
    /// read at 0x1413eaea5; named by the save's write in the same place (0x1413f15e0, write at 0x1413f2964)
    #[br(count = tech_tree_buildings_number_dependent_techs as usize)]
    pub tech_tree_buildings_dependent_tech_ids: Vec<u32>,
    /// game: `(mTech_tree_buildings[cntr1].building_preregs)`
    /// read at 0x1413ec86b
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub tech_tree_buildings_building_preregs: [u8; 84],
    /// game: `(mTech_tree_buildings[cntr1].level_no)`
    /// read at 0x1413ec8de
    pub tech_tree_buildings_level_no: u8,
    /// game: `(mTech_tree_buildings[cntr1].dep_units_tech_per_ages)`
    /// read at 0x1413ec940
    pub tech_tree_buildings_dep_units_tech_per_ages: [u8; 5],
    /// game: `(mTech_tree_buildings[cntr1].num_unit_tech_zones_per_ages)`
    /// read at 0x1413ec9af
    pub tech_tree_buildings_num_unit_tech_zones_per_ages: [u8; 5],
    /// game: `(mTech_tree_buildings[cntr1].node_type)`
    /// read at 0x1413eca18
    pub tech_tree_buildings_node_kind: u32,
    /// game: `(mTech_tree_buildings[cntr1].inabling_tech_id)`
    /// read at 0x1413eca81
    pub tech_tree_buildings_inabling_tech_id: i32,
}

impl Default for TechTreeEntry2 {
    fn default() -> Self {
        Self {
            tech_tree_buildings_building_id: Default::default(),
            tech_tree_buildings_building_status: Default::default(),
            tech_tree_buildings_number_dependent_buildings: Default::default(),
            tech_tree_buildings_dependent_building_ids: Default::default(),
            tech_tree_buildings_number_dependent_units: Default::default(),
            tech_tree_buildings_dependent_unit_ids: Default::default(),
            tech_tree_buildings_number_dependent_techs: Default::default(),
            tech_tree_buildings_dependent_tech_ids: Default::default(),
            tech_tree_buildings_building_preregs: [Default::default(); 84],
            tech_tree_buildings_level_no: Default::default(),
            tech_tree_buildings_dep_units_tech_per_ages: Default::default(),
            tech_tree_buildings_num_unit_tech_zones_per_ages: Default::default(),
            tech_tree_buildings_node_kind: Default::default(),
            tech_tree_buildings_inabling_tech_id: Default::default(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
pub struct TechTreeEntry3 {
    /// game: `(mTech_tree_units[cntr1].unit_id)`
    /// read at 0x1413ecb2d
    pub tech_tree_units_unit_id: i32,
    /// game: `(mTech_tree_units[cntr1].unit_status)`
    /// read at 0x1413ecb98
    pub tech_tree_units_unit_status: u8,
    /// game: `(mTech_tree_units[cntr1].build_from)`
    /// read at 0x1413ecc00
    pub tech_tree_units_build_from: i32,
    /// game: `(mTech_tree_units[cntr1].unit_preregs)`
    /// read at 0x1413ecc5f
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub tech_tree_units_unit_preregs: [u8; 84],
    /// game: `(mTech_tree_units[cntr1].grp_id)`
    /// read at 0x1413ecccb
    pub tech_tree_units_grp_id: i32,
    /// game: `(mTech_tree_units[cntr1].number_dependent_units)`
    /// read at 0x1413ecd3a
    pub tech_tree_units_number_dependent_units: u8,
    /// game: `mTech_tree_units[cntr1].dependent_unit_ids`
    /// read at 0x1413ecdbf; named by the save's write in the same place (0x1413f15e0, write at 0x1413f2f53)
    #[br(count = tech_tree_units_number_dependent_units as usize)]
    pub tech_tree_units_dependent_unit_ids: Vec<u32>,
    /// game: `(mTech_tree_units[cntr1].level_no)`
    /// read at 0x1413ee4fa
    pub tech_tree_units_level_no: i32,
    /// game: `(mTech_tree_units[cntr1].trigger_tech_id)`
    /// read at 0x1413ee562
    pub tech_tree_units_trigger_tech_id: i32,
    /// game: `(mTech_tree_units[cntr1].node_type)`
    /// read at 0x1413ee5ca
    pub tech_tree_units_node_kind: u32,
    /// game: `(mTech_tree_units[cntr1].inabling_tech_id)`
    /// read at 0x1413ee632
    pub tech_tree_units_inabling_tech_id: i32,
}

impl Default for TechTreeEntry3 {
    fn default() -> Self {
        Self {
            tech_tree_units_unit_id: Default::default(),
            tech_tree_units_unit_status: Default::default(),
            tech_tree_units_build_from: Default::default(),
            tech_tree_units_unit_preregs: [Default::default(); 84],
            tech_tree_units_grp_id: Default::default(),
            tech_tree_units_number_dependent_units: Default::default(),
            tech_tree_units_dependent_unit_ids: Default::default(),
            tech_tree_units_level_no: Default::default(),
            tech_tree_units_trigger_tech_id: Default::default(),
            tech_tree_units_node_kind: Default::default(),
            tech_tree_units_inabling_tech_id: Default::default(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
pub struct TechTreeEntry4 {
    /// game: `(mTech_tree_techs[cntr1].tech_id)`
    /// read at 0x1413ee6de
    pub tech_tree_techs_tech_id: i32,
    /// game: `(mTech_tree_techs[cntr1].tech_status)`
    /// read at 0x1413ee749
    pub tech_tree_techs_tech_status: u8,
    /// game: `(mTech_tree_techs[cntr1].research_from)`
    /// read at 0x1413ee7b1
    pub tech_tree_techs_research_from: i32,
    /// game: `(mTech_tree_techs[cntr1].number_dependent_buildings)`
    /// read at 0x1413ee82c
    pub tech_tree_techs_number_dependent_buildings: u8,
    /// game: `mTech_tree_techs[cntr1].dependent_building_ids`
    /// read at 0x1413ee8ad; named by the save's write in the same place (0x1413f15e0, write at 0x1413f334c)
    #[br(count = tech_tree_techs_number_dependent_buildings as usize)]
    pub tech_tree_techs_dependent_building_ids: Vec<u32>,
    /// game: `(mTech_tree_techs[cntr1].number_dependent_units)`
    /// read at 0x1413ee90c
    pub tech_tree_techs_number_dependent_units: u8,
    /// game: `mTech_tree_techs[cntr1].dependent_units_ids`
    /// read at 0x1413ee98d; named by the save's write in the same place (0x1413f15e0, write at 0x1413f340b)
    #[br(count = tech_tree_techs_number_dependent_units as usize)]
    pub tech_tree_techs_dependent_units_ids: Vec<u32>,
    /// game: `(mTech_tree_techs[cntr1].number_dependent_techs)`
    /// read at 0x1413ee9ec
    pub tech_tree_techs_number_dependent_techs: u8,
    /// game: `mTech_tree_techs[cntr1].dependent_tech_ids`
    /// read at 0x1413eea71; named by the save's write in the same place (0x1413f15e0, write at 0x1413f34ca)
    #[br(count = tech_tree_techs_number_dependent_techs as usize)]
    pub tech_tree_techs_dependent_tech_ids: Vec<u32>,
    /// game: `(mTech_tree_techs[cntr1].tech_preregs)`
    /// read at 0x1413efb32
    #[serde(serialize_with = "super::shapes::serialize_array")]
    pub tech_tree_techs_tech_preregs: [u8; 84],
    /// game: `(mTech_tree_techs[cntr1].grp_id)`
    /// read at 0x1413efb9e
    pub tech_tree_techs_grp_id: i32,
    /// game: `(mTech_tree_techs[cntr1].level_no)`
    /// read at 0x1413efc0a
    pub tech_tree_techs_level_no: i32,
    /// game: `(mTech_tree_techs[cntr1].node_type)`
    /// read at 0x1413efc73
    pub tech_tree_techs_node_kind: u32,
}

impl Default for TechTreeEntry4 {
    fn default() -> Self {
        Self {
            tech_tree_techs_tech_id: Default::default(),
            tech_tree_techs_tech_status: Default::default(),
            tech_tree_techs_research_from: Default::default(),
            tech_tree_techs_number_dependent_buildings: Default::default(),
            tech_tree_techs_dependent_building_ids: Default::default(),
            tech_tree_techs_number_dependent_units: Default::default(),
            tech_tree_techs_dependent_units_ids: Default::default(),
            tech_tree_techs_number_dependent_techs: Default::default(),
            tech_tree_techs_dependent_tech_ids: Default::default(),
            tech_tree_techs_tech_preregs: [Default::default(); 84],
            tech_tree_techs_grp_id: Default::default(),
            tech_tree_techs_level_no: Default::default(),
            tech_tree_techs_node_kind: Default::default(),
        }
    }
}

/// Read by `FUN_1413e9790` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct TechTree {
    /// game: `mNumber_ages`
    /// read at 0x1413e9804
    pub number_ages: u8,
    /// game: `mNumber_buildings`
    /// read at 0x1413e99a5
    pub number_buildings: u8,
    /// game: `mNumber_units`
    /// read at 0x1413e9b35
    /// Before 68 the unit count is a u8, from 68 a u16 (`number_units_68`).
    #[br(if(ver < SAVE_68))]
    pub number_units: Option<u8>,
    #[br(if(ver >= SAVE_68))]
    pub number_units_68: Option<u16>,
    /// game: `mNumber_techs`
    /// read at 0x1413e9cd5
    pub number_techs: u8,
    /// game: `mNumber_grps`
    /// read at 0x1413e9e7b
    pub number_grps: i32,
    /// game: `mTech_tree_ages`
    /// a loop of 14 reads; named by the save's write in the same place (0x1413f15e0)
    #[br(count = number_ages as usize)]
    pub tech_tree_ages: Vec<TechTreeEntry1>,
    /// game: `mTech_tree_buildings`
    /// a loop of 14 reads; named by the save's write in the same place (0x1413f15e0)
    #[br(count = number_buildings as usize)]
    pub tech_tree_buildings: Vec<TechTreeEntry2>,
    /// game: `mTech_tree_units`
    /// a loop of 11 reads; named by the save's write in the same place (0x1413f15e0)
    /// aoe2rec: counted by `number_units_68` (a u16, from 68) or `number_units` (a u8).
    #[br(count = number_units_68.map_or(usize::from(number_units.unwrap_or(0)), usize::from))]
    pub tech_tree_units: Vec<TechTreeEntry3>,
    /// game: `mTech_tree_techs`
    /// a loop of 13 reads; named by the save's write in the same place (0x1413f15e0)
    #[br(count = number_techs as usize)]
    pub tech_tree_techs: Vec<TechTreeEntry4>,
}
