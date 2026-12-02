//! The map: zones, the unified visible map and the tiles.

use binrw::binrw;
use serde::Serialize;

/// Read by `FUN_141410870` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, map_width: i32, map_height: i32))]
pub struct ZoneMap {
    /// game: `numberTilesInZoneValue`
    /// read at 0x141410a47; named by the save's write in the same place (0x141413c80, write at 0x141413cf8)
    #[br(count = 512)]
    #[bw(assert(number_tiles_in_zone_value.len() == 512))]
    pub number_tiles_in_zone_value: Vec<u32>,
    /// game: `zone_map`
    /// read at 0x141410c9e; named by the save's write in the same place (0x141413c80, write at 0x141413ee4)
    #[br(count = (map_height.max(0) as usize) * (map_width.max(0) as usize))]
    pub zone_map: Vec<u16>,
    /// the count of mFloatValue (TerrainRestriction.h); unnamed in the binary
    #[br(temp)]
    #[bw(try_calc = i32::try_from(float_value.len()))]
    float_value_count: i32,
    /// game: `&mFloatValue`
    /// `&mFloatValue` (TerrainRestriction.h): floats
    #[br(count = float_value_count.max(0) as usize)]
    pub float_value: Vec<f32>,
    /// game: `mNumberZones`
    /// read at 0x141410fea; named by the save's write in the same place (0x141413c80, write at 0x140a913c7)
    pub number_zones: u32,
}

impl Default for ZoneMap {
    fn default() -> Self {
        Self {
            number_tiles_in_zone_value: vec![Default::default(); 512],
            zone_map: Default::default(),
            float_value: Default::default(),
            number_zones: Default::default(),
        }
    }
}

/// Read by `FUN_1414110f0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, map_width: i32, map_height: i32))]
pub struct ZoneMaps {
    /// game: `numZoneMaps`
    /// read at 0x141411157; named by the save's write in the same place (0x141414790, write at 0x141414806)
    #[br(temp)]
    #[bw(try_calc = i32::try_from(zone_map.len()))]
    num_zone_maps: i32,
    /// unnamed in the binary
    /// read by 0x141410870
    #[br(count = num_zone_maps.max(0) as usize, args { inner: (ver, map_width, map_height,) })]
    pub zone_map: Vec<ZoneMap>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct UmvDataListEntry1 {
    /// game: `n`
    /// the entry's count of words (`n`), the next read's count
    #[br(temp)]
    #[bw(try_calc = i32::try_from(words.len()))]
    word_count: i32,
    /// the entry's `n` words (`p[1]`)
    /// aoe2rec: two i32 per word (genie: u64): small tile offsets, -4 to 3 in the corpus,
    /// such as (-1, 0) and (0, 1). Which is x is not known.
    #[br(count = word_count.max(0) as usize)]
    pub words: Vec<[i32; 2]>,
}

/// Read by `FUN_140f69c40` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct UmvDataList {
    /// game: `UMV_Data_List_Used`
    /// read at 0x140f69d0a
    pub umv_data_list_used: i32,
    /// game: `UMV_Data_List_Size`
    /// read at 0x140f69ebc
    pub umv_data_list_size: i32,
    /// game: `UMV_Data_GUID`
    /// read at 0x140f6a0ad; named by the save's write in the same place (0x140f6e1d0, write at 0x140f6e595)
    #[br(count = umv_data_list_used.max(0) as usize)]
    #[bw(assert(umv_data_guid.len() == (*umv_data_list_used).max(0) as usize))]
    pub umv_data_guid: Vec<u32>,
    /// a loop of 2 reads; named after its count `umv_data_list_used`
    #[br(count = umv_data_list_used.max(0) as usize)]
    #[bw(assert(umv_data_list.len() == (*umv_data_list_used).max(0) as usize))]
    pub umv_data_list: Vec<UmvDataListEntry1>,
}

/// Read by `FUN_1412853e0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct UnifiedVisibleMap {
    /// game: `mapWidth`
    /// read at 0x14128544d
    pub map_width: i32,
    /// game: `mapHeight`
    /// read at 0x1412855f6
    pub map_height: i32,
    /// game: `UnifiedVisibleMap`
    /// read at 0x141285a6e; named by the save's write in the same place (0x141286060, write at 0x1412863ea)
    /// aoe2rec: two u32 per tile (genie: u64): two masks of 9 bits (gaia and 8 players),
    /// equal at game start, so perhaps visible and explored.
    #[br(if(!((map_height < 1) || (map_width < 1))), count = (map_width.max(0) as usize) * (map_height.max(0) as usize))]
    #[bw(assert(unified_visible_map.as_ref().is_none_or(|v| v.len() == ((*map_width).max(0) as usize) * ((*map_height).max(0) as usize))))]
    #[bw(assert(unified_visible_map.is_some() == (!(((*map_height) < 1) || ((*map_width) < 1)))))]
    pub unified_visible_map: Option<Vec<[u32; 2]>>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct RgeTile {
    /// game: `terrainType`
    /// read at 0x140f6b3f7
    pub terrain_kind: u8,
    /// game: `restoreTerrainType`
    /// read at 0x140f6b4a9
    pub restore_terrain_kind: u8,
    /// game: `terrainType`
    /// read at 0x140f6b546
    pub terrain_kind_2: u8,
    /// game: `t->m_elevation`
    /// read at 0x140f6b5e6
    pub elevation: u8,
    /// game: `t->mask_type`
    /// read at 0x140f6b8a1
    pub mask_kind: i16,
    /// game: `layer`
    /// read at 0x140f6b902
    pub layer: i16,
    /// game: `layer`
    /// read at 0x140f6b9a1
    pub layer_2: i16,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(map_width: i32))]
pub struct RgeMapRow {
    /// one tile per `map_width` (HD RGE_Tile)
    #[br(count = map_width.max(0) as usize)]
    pub tiles: Vec<RgeTile>,
}

/// Read by `FUN_140f6a610` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct RgeMap {
    /// game: `w`
    /// the save's `header`, 0xdeaddead
    pub header: u32,
    /// game: `h`
    /// the save's `version`, the map format (3)
    pub version: u32,
    /// game: `w`
    /// the save's `map_width` (+0x18)
    pub map_width: i32,
    /// game: `h`
    /// the save's `map_height` (+0x1c)
    pub map_height: i32,
    /// read by 0x1414110f0; named by the save's write in the same place (0x140f6eaf0)
    #[br(args(ver, map_width, map_height))]
    #[bw(assert(map_zones.zone_map.iter().all(|z| z.zone_map.len() == ((*map_height).max(0) as usize) * ((*map_width).max(0) as usize))))]
    pub map_zones: ZoneMaps,
    /// game: `unencrypted_visible`
    /// read at 0x140f6ae0c
    pub unencrypted_visible: u8,
    /// game: `unencrypted_fog`
    /// read at 0x140f6b005
    pub unencrypted_fog: u8,
    /// one row of tiles per `map_height`
    #[br(count = map_height.max(0) as usize, args { inner: (map_width,) })]
    #[bw(assert(rows.len() == (*map_height).max(0) as usize))]
    #[bw(assert(rows.iter().all(|r| r.tiles.len() == (*map_width).max(0) as usize)))]
    pub rows: Vec<RgeMapRow>,
    /// unnamed in the binary
    /// read by 0x140f69c40
    #[br(args(ver))]
    pub umv_data_list: UmvDataList,
    /// read by 0x1412853e0; named by the save's write in the same place (0x140f6eaf0)
    #[br(args(ver))]
    pub unified_vis_map: UnifiedVisibleMap,
}

impl Default for RgeMap {
    fn default() -> Self {
        Self {
            header: 3735936685,
            version: 3,
            map_width: Default::default(),
            map_height: Default::default(),
            map_zones: Default::default(),
            unencrypted_visible: Default::default(),
            unencrypted_fog: Default::default(),
            rows: Default::default(),
            umv_data_list: Default::default(),
            unified_vis_map: Default::default(),
        }
    }
}
