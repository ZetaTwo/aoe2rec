//! A player's history: the events and the running military and economy statistics.

use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct HistoryEntry {
    /// game: `(history[i].civilian_pop)`
    /// read at 0x14156198c
    pub history_civilian_pop: i16,
    /// game: `(history[i].military_pop)`
    /// read at 0x141561a1d
    pub history_military_pop: i16,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct HistoryEvent {
    /// game: `temp->event`
    /// read at 0x141562124
    pub temp_event: u8,
    /// game: `temp->time_slice`
    /// read at 0x1415621af
    pub temp_time_slice: i32,
    /// game: `temp->data1`
    /// read at 0x14156224a
    pub temp_data1: f32,
    /// game: `temp->data2`
    /// read at 0x1415622d5
    pub temp_data2: f32,
    /// game: `temp->data3`
    /// read at 0x14156237b
    pub temp_data3: f32,
    /// game: `temp->world_time`
    /// read at 0x1415624b8
    pub temp_world_time: u32,
}

/// Read by `FUN_141560f20` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct History {
    #[serde(skip_serializing)]
    pub unknown_before_number_of_entries: [u8; 1],
    /// game: `number_of_entries`
    /// read at 0x141561160
    #[br(temp)]
    #[bw(try_calc = i32::try_from(history.len()))]
    number_of_entries: i32,
    /// game: `number_of_events`
    /// read at 0x1415612f0
    pub number_of_events: i32,
    /// game: `max_number_of_entries`
    /// read at 0x141561480
    pub max_number_of_entries: i32,
    #[serde(skip_serializing)]
    pub unknown_before_history: [u8; 1],
    /// `(history[i].civilian_pop)`, `(history[i].military_pop)`
    #[br(count = number_of_entries.max(0) as usize)]
    pub history: Vec<HistoryEntry>,
    /// game: `count`
    /// read at 0x141561812
    pub count: i32,
    /// `temp->event`, `temp->time_slice`, …: one per event
    #[br(count = count.max(0) as usize)]
    #[bw(assert(events.len() == (*count).max(0) as usize))]
    pub events: Vec<HistoryEvent>,
    /// game: `old_total_razings`
    /// read at 0x141562eac
    pub old_total_razings: i32,
    /// game: `old_build_value_razings`
    /// read at 0x141562ff9
    pub old_build_value_razings: i32,
    /// game: `old_total_razings_other`
    /// read at 0x141563109
    pub old_total_razings_other: i32,
    /// game: `old_build_value_razings_other`
    /// read at 0x141563248
    pub old_build_value_razings_other: i32,
    /// game: `old_total_kills`
    /// read at 0x14156339b
    pub old_total_kills: i32,
    /// game: `old_build_value_kills`
    /// read at 0x1415634e9
    pub old_build_value_kills: i32,
    /// game: `old_total_kills_other`
    /// read at 0x14156363b
    pub old_total_kills_other: i32,
    /// game: `old_build_value_kills_other`
    /// read at 0x141563789
    pub old_build_value_kills_other: i32,
    /// game: `razings_weight`
    /// read at 0x1415638d9
    pub razings_weight: f32,
    /// game: `kills_weight`
    /// read at 0x141563a2b
    pub kills_weight: f32,
    /// game: `razing_percent`
    /// read at 0x141563b7b
    pub razing_percent: f32,
    /// game: `kills_perecent`
    /// read at 0x141563cc9
    pub kills_perecent: f32,
    /// game: `razings_flag`
    /// read at 0x141563e1b
    pub razings_flag: u32,
    /// game: `battle_flag`
    /// read at 0x141563f29
    pub battle_flag: u32,
    /// game: `update_history_count`
    /// read at 0x141564079
    pub update_history_count: i32,
    /// game: `old_current_build_value_units`
    /// read at 0x1415641da
    pub old_current_build_value_units: u32,
    /// game: `old_current_build_value_buildings`
    /// read at 0x141564329
    pub old_current_build_value_buildings: u32,
    /// game: `numMaxPlayers`
    /// read at 0x1415644ab
    pub num_max_players: i32,
    /// game: `old_player_kill_BV[cntr]`
    /// read at 0x1415646be
    #[br(count = num_max_players.max(0) as usize)]
    #[bw(assert(old_player_kill_bv.len() == (*num_max_players).max(0) as usize))]
    pub old_player_kill_bv: Vec<u32>,
    /// game: `old_player_razing_BV[cntr]`
    /// read at 0x1415647e0
    #[br(count = num_max_players.max(0) as usize)]
    #[bw(assert(old_player_razing_bv.len() == (*num_max_players).max(0) as usize))]
    pub old_player_razing_bv: Vec<u32>,
    /// game: `running_ave_BV_percent`
    /// read at 0x14156484d
    pub running_ave_bv_percent: f32,
    /// game: `running_total_BV_kills`
    /// read at 0x141564dc4
    pub running_total_bv_kills: u32,
    /// game: `running_total_BV_razings`
    /// read at 0x141564ef4
    pub running_total_bv_razings: u32,
    /// game: `running_total_kills`
    /// read at 0x141565059
    pub running_total_kills: u16,
    /// game: `running_total_razings`
    /// read at 0x14156516c
    pub running_total_razings: u16,
    /// unnamed in the binary
    /// the routine's closing marker
    pub end_marker: [u8; 1],
}
