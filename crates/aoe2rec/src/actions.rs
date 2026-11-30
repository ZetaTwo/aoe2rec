use binrw::binrw;
use serde::Serialize;

use crate::Bool;

#[binrw]
#[derive(Serialize, Debug)]
#[br(import(length: u32, major: u16))]
pub enum ActionData {
    #[brw(magic = 0u8)]
    Interact {
        player_id: u8,
        action_length: u16,
        target_id: u32,
        x: f32,
        y: f32,
        selected: i16,
        unknown1: i16,
        unknown2: [i8; 4],
        #[br(count = if selected > -1 { selected } else { 0 })]
        unit_ids: Vec<u32>,
    },
    #[brw(magic = 1u8)]
    Stop {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 2u8)]
    AiInteract {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 3u8)]
    Move {
        player_id: u8,
        action_length: u16,
        unknown1: i32,
        x: f32,
        y: f32,
        selected: i16,
        unknown2: i16,
        unknown3: [u8; 4],
        #[br(count = if selected > -1 { selected } else { 0 })]
        unit_ids: Vec<u32>,
    },
    #[brw(magic = 4u8)]
    Create {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 5u8)]
    AddAttribute {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 6u8)]
    GiveAttribute {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 10u8)]
    AiMove {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 11u8)]
    Resign {
        player_id: u8,
        action_length: u16,
        #[br(count = action_length)]
        data: Vec<u8>,
    },
    #[brw(magic = 15u8)]
    Spec {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 16u8)]
    Waypoint {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 18u8)]
    Stance {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 19u8)]
    Guard {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 20u8)]
    Follow {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 21u8)]
    Patrol {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 23u8)]
    Formation {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 27u8)]
    Save {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 31u8)]
    AiWaypoint {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 32u8)]
    Chapter { player_id: u8, action_length: u16 },
    #[brw(magic = 33u8)]
    DeAttackMove {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 35u8)]
    DeUnknown35 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 37u8)]
    DeUnknown37 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 38u8)]
    Autoscout {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 39u8)]
    DeUnknown39 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 41u8)]
    Transform {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 43u8)]
    SwitchAttack {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 44u8)]
    Unknown44 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 45u8)]
    Unknown45 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 53u8)]
    AiCommand {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 100u8)]
    AiQueue {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 101u8)]
    Research {
        player_id: u8,
        action_length: u16,
        building_id: i32,
        selected: i16,
        technology_type: u16,
        unknown1: [u8; 5],
        #[br(count = if selected > -1 { selected } else { 0 })]
        building_ids: Vec<i32>,
    },
    #[brw(magic = 102u8)]
    Build {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 103u8)]
    Game {
        player_id: u8,
        action_length: u16,
        #[br(args(length))]
        game_command: Game,
    },
    #[brw(magic = 104u8)]
    Unknown104 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 105u8)]
    Wall {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 106u8)]
    Delete {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 107u8)]
    AttackGround {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 108u8)]
    Tribute {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 109u8)]
    DeUnknown109 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 110u8)]
    Repair {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 111u8)]
    Release {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 112u8)]
    Multiqueue {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 114u8)]
    ToggleGate {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 115u8)]
    Flare {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 117u8)]
    Order {
        player_id: u8,
        action_length: u16,
        selected: i16,
        unknown1: i16,
        building_id: i32,
        unknown2: f32,
        unknown3: f32,
        unknown4: i32,
        unknown5: u32,
        order_type: OrderType,
        multiple: u16,
        unknown7: u16,
        #[br(count = if selected > -1 { selected } else { 0 })]
        object_ids: Vec<u32>,
    },
    #[brw(magic = 119u8)]
    Queue {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 120u8)]
    Gatherpoint {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 122u8)]
    Sell {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 123u8)]
    Buy {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 126u8)]
    DropRelic {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 127u8)]
    TownBell {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 128u8)]
    BackToWork {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 129u8)]
    DeQueue {
        player_id: u8,
        action_length: u16,
        selected: u16,
        unknown1: [u8; 4],
        building_type: u16,
        unit_id: u16,
        amount: u16,
        #[br(if(major >= 66))]
        unknown2: Option<u32>,
        #[br(count = selected)]
        building_ids: Vec<u32>,
    },
    #[brw(magic = 130u8)]
    DeUnknown130 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 131u8)]
    DeUnknown131 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 135u8)]
    DeUnknown135 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 140u8)]
    DeUnknown140 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 141u8)]
    DeUnknown141 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 196u8)]
    DeUnknown196 {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
    #[brw(magic = 255u8)]
    Achievements {
        player_id: u8,
        action_length: u16,
        #[br(count = length - 1 - 3)]
        data: Vec<u8>,
    },
}

#[binrw]
#[derive(Serialize, Debug)]
#[brw(repr(u8))]
pub enum OrderType {
    Pack = 1,
    Unpack = 2,
    Unqueue = 4,
    UnknownOrder5 = 5,
    Garrison = 6,
    UnknownOrder7 = 7,
    UnknownOrder8 = 8,
}

/// Game commands. Every one carries a fixed-size payload after the subcommand
/// byte; whatever is not identified yet is kept in `unknown`.
#[binrw]
#[derive(Serialize, Debug)]
#[br(import(length: u32))]
pub enum Game {
    #[brw(magic = 0u8)]
    Diplomacy {
        target_player_id: u8,
        #[serde(skip_serializing)]
        unknown1: [u8; 4],
        stance_float: f32,
        stance: u8,
        #[serde(skip_serializing)]
        #[br(count = payload_len(length).saturating_sub(10))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 1u8)]
    Speed {
        unknown1: u32,
        #[serde(skip_serializing)]
        unknown2: u8,
        speed: f32,
        unknown3: u8,
        #[serde(skip_serializing)]
        #[br(count = payload_len(length).saturating_sub(10))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 2u8)]
    InstantBuild {
        unknown1: [u8; 9],
        #[serde(skip_serializing)]
        unknown2: u8,
        unknown3: [u8; 3],
        unknown4: u32,
        #[serde(skip_serializing)]
        #[br(count = payload_len(length).saturating_sub(17))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 4u8)]
    QuickBuild {
        status: Bool,
        #[serde(skip_serializing)]
        #[br(count = payload_len(length).saturating_sub(1))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 5u8)]
    AlliedVictory {
        player_id: u8,
        #[serde(skip_serializing)]
        unknown1: u8,
        status: Bool,
        #[serde(skip_serializing)]
        #[br(count = payload_len(length).saturating_sub(3))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 6u8)]
    Cheat {
        cheat_id: u8,
        #[serde(skip_serializing)]
        #[br(count = payload_len(length).saturating_sub(1))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 9u8)]
    UnknownCommand9 {
        player_id: u8,
        #[serde(skip_serializing)]
        #[br(count = payload_len(length).saturating_sub(1))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 10u8)]
    Spy {
        #[serde(skip_serializing)]
        #[br(count = payload_len(length))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 11u8)]
    UnknownCommand11 {
        #[serde(skip_serializing)]
        #[br(count = payload_len(length))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 13u8)]
    FarmQueue {
        #[serde(skip_serializing)]
        #[br(count = payload_len(length))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 14u8)]
    FarmUnqueue {
        #[serde(skip_serializing)]
        #[br(count = payload_len(length))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 16u8)]
    FarmAutoqueue {
        #[serde(skip_serializing)]
        #[br(count = payload_len(length))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 17u8)]
    FishtrapQueue {
        #[serde(skip_serializing)]
        #[br(count = payload_len(length))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 18u8)]
    FishtrapUnqueue {
        #[serde(skip_serializing)]
        #[br(count = payload_len(length))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 19u8)]
    FishtrapAutoqueue {
        #[serde(skip_serializing)]
        #[br(count = payload_len(length))]
        unknown: Vec<u8>,
    },
    #[brw(magic = 20u8)]
    DefaultStance {
        #[serde(skip_serializing)]
        #[br(count = payload_len(length))]
        unknown: Vec<u8>,
    },
}

/// Bytes after the subcommand: the action length minus action type, player id,
/// action length and subcommand.
fn payload_len(length: u32) -> u32 {
    length.saturating_sub(5)
}
