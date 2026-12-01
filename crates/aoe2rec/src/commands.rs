//! Command packets, the payloads of action operations.
//!
//! Ported once from genie-rec's `de/command/generated.rs` (https://github.com/librematch/genie,
//! commit c3672cd) and maintained by hand since; see AGENT.md. Names and offsets follow genie.

use binrw::binrw;
use serde::Serialize;

/// Bytes after the fixed part of a packet whose size field is `size`, if it fits.
fn tail_len(size: u16, fixed: usize) -> Option<usize> {
    (usize::from(size) + 4).checked_sub(fixed)
}

/// The size field of a packet with `tail` bytes after the fixed part.
fn packet_size(fixed: usize, tail: usize) -> Result<u16, std::num::TryFromIntError> {
    u16::try_from(fixed + tail - 4)
}

/// A command packet, the payload of an action operation.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
///
/// Read with the command byte already consumed (`command`), so choosing a variant
/// never needs to rewind the reader.
#[br(import(command: u8, major: u16))]
#[allow(clippy::large_enum_variant)]
pub enum Command {
    #[br(pre_assert(command == 0x00))]
    #[bw(magic = 0x00u8)]
    Interact(Interact),
    #[br(pre_assert(command == 0x01))]
    #[bw(magic = 0x01u8)]
    Stop(Stop),
    #[br(pre_assert(command == 0x02))]
    #[bw(magic = 0x02u8)]
    Work(Work),
    #[br(pre_assert(command == 0x03))]
    #[bw(magic = 0x03u8)]
    Move(Move),
    #[br(pre_assert(command == 0x04))]
    #[bw(magic = 0x04u8)]
    Create(Create),
    #[br(pre_assert(command == 0x05))]
    #[bw(magic = 0x05u8)]
    AddAttribute(AddAttribute),
    #[br(pre_assert(command == 0x07))]
    #[bw(magic = 0x07u8)]
    RgeGiveAttribute(RgeGiveAttribute),
    #[br(pre_assert(command == 0x0a))]
    #[bw(magic = 0x0au8)]
    AiOrder(AiOrder),
    #[br(pre_assert(command == 0x0b))]
    #[bw(magic = 0x0bu8)]
    Resign(Resign),
    #[br(pre_assert(command == 0x0c))]
    #[bw(magic = 0x0cu8)]
    AddWaypoint(AddWaypoint),
    #[br(pre_assert(command == 0x0d))]
    #[bw(magic = 0x0du8)]
    Pause(Pause),
    #[br(pre_assert(command == 0x0f))]
    #[bw(magic = 0x0fu8)]
    Spec(Spec),
    #[br(pre_assert(command == 0x10))]
    #[bw(magic = 0x10u8)]
    GroupWaypoint(GroupWaypoint),
    #[br(pre_assert(command == 0x11))]
    #[bw(magic = 0x11u8)]
    GroupAiOrder(GroupAiOrder),
    #[br(pre_assert(command == 0x12))]
    #[bw(magic = 0x12u8)]
    UnitAiState(UnitAiState),
    #[br(pre_assert(command == 0x13))]
    #[bw(magic = 0x13u8)]
    Guard(Guard),
    #[br(pre_assert(command == 0x14))]
    #[bw(magic = 0x14u8)]
    Follow(Follow),
    #[br(pre_assert(command == 0x15))]
    #[bw(magic = 0x15u8)]
    Patrol(Patrol),
    #[br(pre_assert(command == 0x16))]
    #[bw(magic = 0x16u8)]
    Scout(Scout),
    #[br(pre_assert(command == 0x17))]
    #[bw(magic = 0x17u8)]
    FormFormation(FormFormation),
    #[br(pre_assert(command == 0x18))]
    #[bw(magic = 0x18u8)]
    BreakFormation(BreakFormation),
    #[br(pre_assert(command == 0x19))]
    #[bw(magic = 0x19u8)]
    WheelFormation(WheelFormation),
    #[br(pre_assert(command == 0x1a))]
    #[bw(magic = 0x1au8)]
    AboutFaceFormation(AboutFaceFormation),
    #[br(pre_assert(command == 0x1b))]
    #[bw(magic = 0x1bu8)]
    Save(Save),
    #[br(pre_assert(command == 0x1c))]
    #[bw(magic = 0x1cu8)]
    FormationParameters(FormationParameters),
    #[br(pre_assert(command == 0x1d))]
    #[bw(magic = 0x1du8)]
    AutoFormations(AutoFormations),
    #[br(pre_assert(command == 0x1e))]
    #[bw(magic = 0x1eu8)]
    LockFormation(LockFormation),
    #[br(pre_assert(command == 0x1f))]
    #[bw(magic = 0x1fu8)]
    GroupMultiWaypoints(GroupMultiWaypoints),
    #[br(pre_assert(command == 0x20))]
    #[bw(magic = 0x20u8)]
    Chapter(Chapter),
    #[br(pre_assert(command == 0x21))]
    #[bw(magic = 0x21u8)]
    AttackMove(AttackMove),
    #[br(pre_assert(command == 0x22))]
    #[bw(magic = 0x22u8)]
    AttackMoveTarget(AttackMoveTarget),
    #[br(pre_assert(command == 0x23))]
    #[bw(magic = 0x23u8)]
    Retreat(Retreat),
    #[br(pre_assert(command == 0x25))]
    #[bw(magic = 0x25u8)]
    UnitKindAiState(UnitKindAiState),
    #[br(pre_assert(command == 0x26))]
    #[bw(magic = 0x26u8)]
    AutoScout(AutoScout),
    #[br(pre_assert(command == 0x27))]
    #[bw(magic = 0x27u8)]
    StopAll(StopAll),
    #[br(pre_assert(command == 0x29))]
    #[bw(magic = 0x29u8)]
    TransformObject(TransformObject),
    #[br(pre_assert(command == 0x2a))]
    #[bw(magic = 0x2au8)]
    Trigger(Trigger),
    #[br(pre_assert(command == 0x2b))]
    #[bw(magic = 0x2bu8)]
    TransformObjects(#[br(args(major))] TransformObjects),
    #[br(pre_assert(command == 0x2c))]
    #[bw(magic = 0x2cu8)]
    SeekShelter(SeekShelter),
    #[br(pre_assert(command == 0x2d))]
    #[bw(magic = 0x2du8)]
    BuildingCommandQueue(BuildingCommandQueue),
    #[br(pre_assert(command == 0x2e))]
    #[bw(magic = 0x2eu8)]
    FireActiveAbility(FireActiveAbility),
    #[br(pre_assert(command == 0x35))]
    #[bw(magic = 0x35u8)]
    AiCommand(AiCommand),
    #[br(pre_assert(command == 0x60))]
    #[bw(magic = 0x60u8)]
    RgeGiveAttributes(RgeGiveAttributes),
    #[br(pre_assert(command == 0x64))]
    #[bw(magic = 0x64u8)]
    Make(Make),
    #[br(pre_assert(command == 0x65))]
    #[bw(magic = 0x65u8)]
    Research(Research),
    #[br(pre_assert(command == 0x66))]
    #[bw(magic = 0x66u8)]
    Build(Build),
    #[br(pre_assert(command == 0x67))]
    #[bw(magic = 0x67u8)]
    Game(Game),
    #[br(pre_assert(command == 0x68))]
    #[bw(magic = 0x68u8)]
    Explore(Explore),
    #[br(pre_assert(command == 0x69))]
    #[bw(magic = 0x69u8)]
    BuildWall(BuildWall),
    #[br(pre_assert(command == 0x6a))]
    #[bw(magic = 0x6au8)]
    CancelBuild(CancelBuild),
    #[br(pre_assert(command == 0x6b))]
    #[bw(magic = 0x6bu8)]
    AttackGround(AttackGround),
    #[br(pre_assert(command == 0x6c))]
    #[bw(magic = 0x6cu8)]
    TribeGiveAttribute(TribeGiveAttribute),
    #[br(pre_assert(command == 0x6d))]
    #[bw(magic = 0x6du8)]
    TradeAttribute(TradeAttribute),
    #[br(pre_assert(command == 0x6e))]
    #[bw(magic = 0x6eu8)]
    Repair(Repair),
    #[br(pre_assert(command == 0x6f))]
    #[bw(magic = 0x6fu8)]
    Unload(#[br(args(major))] Unload),
    #[br(pre_assert(command == 0x72))]
    #[bw(magic = 0x72u8)]
    Gate(Gate),
    #[br(pre_assert(command == 0x73))]
    #[bw(magic = 0x73u8)]
    Flare(Flare),
    #[br(pre_assert(command == 0x74))]
    #[bw(magic = 0x74u8)]
    Special(Special),
    #[br(pre_assert(command == 0x75))]
    #[bw(magic = 0x75u8)]
    UnitOrder(UnitOrder),
    #[br(pre_assert(command == 0x76))]
    #[bw(magic = 0x76u8)]
    Diplomacy(Diplomacy),
    #[br(pre_assert(command == 0x77))]
    #[bw(magic = 0x77u8)]
    Queue(Queue),
    #[br(pre_assert(command == 0x78))]
    #[bw(magic = 0x78u8)]
    SetGatherPoint(SetGatherPoint),
    #[br(pre_assert(command == 0x79))]
    #[bw(magic = 0x79u8)]
    SetRetreatPoint(SetRetreatPoint),
    #[br(pre_assert(command == 0x7a))]
    #[bw(magic = 0x7au8)]
    SellCommodity(SellCommodity),
    #[br(pre_assert(command == 0x7b))]
    #[bw(magic = 0x7bu8)]
    BuyCommodity(BuyCommodity),
    #[br(pre_assert(command == 0x7c))]
    #[bw(magic = 0x7cu8)]
    OffboardTrade(OffboardTrade),
    #[br(pre_assert(command == 0x7d))]
    #[bw(magic = 0x7du8)]
    UnitTransform(UnitTransform),
    #[br(pre_assert(command == 0x7e))]
    #[bw(magic = 0x7eu8)]
    DropRelic(DropRelic),
    #[br(pre_assert(command == 0x7f))]
    #[bw(magic = 0x7fu8)]
    TownBell(TownBell),
    #[br(pre_assert(command == 0x80))]
    #[bw(magic = 0x80u8)]
    GoBackToWork(GoBackToWork),
    #[br(pre_assert(command == 0x81))]
    #[bw(magic = 0x81u8)]
    MultiQueue(#[br(args(major))] MultiQueue),
    #[br(pre_assert(command == 0x82))]
    #[bw(magic = 0x82u8)]
    SetGatherState(SetGatherState),
    #[br(pre_assert(command == 0x83))]
    #[bw(magic = 0x83u8)]
    DeleteObjects(DeleteObjects),
    #[br(pre_assert(command == 0x84))]
    #[bw(magic = 0x84u8)]
    ResetBuildings(ResetBuildings),
    #[br(pre_assert(command == 0x85))]
    #[bw(magic = 0x85u8)]
    MultiGate(MultiGate),
    #[br(pre_assert(command == 0x86))]
    #[bw(magic = 0x86u8)]
    GoBackToWork2(GoBackToWork2),
    #[br(pre_assert(command == 0x87))]
    #[bw(magic = 0x87u8)]
    ChangePlayerName(ChangePlayerName),
    #[br(pre_assert(command == 0x88))]
    #[bw(magic = 0x88u8)]
    SendAiSignal(SendAiSignal),
    #[br(pre_assert(command == 0x89))]
    #[bw(magic = 0x89u8)]
    AiEffectAmount(AiEffectAmount),
    #[br(pre_assert(command == 0x8a))]
    #[bw(magic = 0x8au8)]
    AiEffectPercent(AiEffectPercent),
    #[br(pre_assert(command == 0x8c))]
    #[bw(magic = 0x8cu8)]
    AllBackToWork(AllBackToWork),
    #[br(pre_assert(command == 0xc4))]
    #[bw(magic = 0xc4u8)]
    TribeGiveAttributes(TribeGiveAttributes),
    #[br(pre_assert(command == 0xff))]
    #[bw(magic = 0xffu8)]
    Achievements(Achievements),
    /// A command byte without a known layout, or a packet that does not fit its layout.
    Unknown(#[br(args(command))] UnknownCommand),
}

impl Command {
    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        match self {
            Self::Interact(command) => command.packet_len(),
            Self::Stop(command) => command.packet_len(),
            Self::Work(command) => command.packet_len(),
            Self::Move(command) => command.packet_len(),
            Self::Create(command) => command.packet_len(),
            Self::AddAttribute(command) => command.packet_len(),
            Self::RgeGiveAttribute(command) => command.packet_len(),
            Self::AiOrder(command) => command.packet_len(),
            Self::Resign(command) => command.packet_len(),
            Self::AddWaypoint(command) => command.packet_len(),
            Self::Pause(command) => command.packet_len(),
            Self::Spec(command) => command.packet_len(),
            Self::GroupWaypoint(command) => command.packet_len(),
            Self::GroupAiOrder(command) => command.packet_len(),
            Self::UnitAiState(command) => command.packet_len(),
            Self::Guard(command) => command.packet_len(),
            Self::Follow(command) => command.packet_len(),
            Self::Patrol(command) => command.packet_len(),
            Self::Scout(command) => command.packet_len(),
            Self::FormFormation(command) => command.packet_len(),
            Self::BreakFormation(command) => command.packet_len(),
            Self::WheelFormation(command) => command.packet_len(),
            Self::AboutFaceFormation(command) => command.packet_len(),
            Self::Save(command) => command.packet_len(),
            Self::FormationParameters(command) => command.packet_len(),
            Self::AutoFormations(command) => command.packet_len(),
            Self::LockFormation(command) => command.packet_len(),
            Self::GroupMultiWaypoints(command) => command.packet_len(),
            Self::Chapter(command) => command.packet_len(),
            Self::AttackMove(command) => command.packet_len(),
            Self::AttackMoveTarget(command) => command.packet_len(),
            Self::Retreat(command) => command.packet_len(),
            Self::UnitKindAiState(command) => command.packet_len(),
            Self::AutoScout(command) => command.packet_len(),
            Self::StopAll(command) => command.packet_len(),
            Self::TransformObject(command) => command.packet_len(),
            Self::Trigger(command) => command.packet_len(),
            Self::TransformObjects(command) => command.packet_len(),
            Self::SeekShelter(command) => command.packet_len(),
            Self::BuildingCommandQueue(command) => command.packet_len(),
            Self::FireActiveAbility(command) => command.packet_len(),
            Self::AiCommand(command) => command.packet_len(),
            Self::RgeGiveAttributes(command) => command.packet_len(),
            Self::Make(command) => command.packet_len(),
            Self::Research(command) => command.packet_len(),
            Self::Build(command) => command.packet_len(),
            Self::Game(command) => command.packet_len(),
            Self::Explore(command) => command.packet_len(),
            Self::BuildWall(command) => command.packet_len(),
            Self::CancelBuild(command) => command.packet_len(),
            Self::AttackGround(command) => command.packet_len(),
            Self::TribeGiveAttribute(command) => command.packet_len(),
            Self::TradeAttribute(command) => command.packet_len(),
            Self::Repair(command) => command.packet_len(),
            Self::Unload(command) => command.packet_len(),
            Self::Gate(command) => command.packet_len(),
            Self::Flare(command) => command.packet_len(),
            Self::Special(command) => command.packet_len(),
            Self::UnitOrder(command) => command.packet_len(),
            Self::Diplomacy(command) => command.packet_len(),
            Self::Queue(command) => command.packet_len(),
            Self::SetGatherPoint(command) => command.packet_len(),
            Self::SetRetreatPoint(command) => command.packet_len(),
            Self::SellCommodity(command) => command.packet_len(),
            Self::BuyCommodity(command) => command.packet_len(),
            Self::OffboardTrade(command) => command.packet_len(),
            Self::UnitTransform(command) => command.packet_len(),
            Self::DropRelic(command) => command.packet_len(),
            Self::TownBell(command) => command.packet_len(),
            Self::GoBackToWork(command) => command.packet_len(),
            Self::MultiQueue(command) => command.packet_len(),
            Self::SetGatherState(command) => command.packet_len(),
            Self::DeleteObjects(command) => command.packet_len(),
            Self::ResetBuildings(command) => command.packet_len(),
            Self::MultiGate(command) => command.packet_len(),
            Self::GoBackToWork2(command) => command.packet_len(),
            Self::ChangePlayerName(command) => command.packet_len(),
            Self::SendAiSignal(command) => command.packet_len(),
            Self::AiEffectAmount(command) => command.packet_len(),
            Self::AiEffectPercent(command) => command.packet_len(),
            Self::AllBackToWork(command) => command.packet_len(),
            Self::TribeGiveAttributes(command) => command.packet_len(),
            Self::Achievements(command) => command.packet_len(),
            Self::Unknown(command) => command.packet_len(),
        }
    }
}

/// A packet kept as raw bytes.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
#[br(import(command: u8))]
pub struct UnknownCommand {
    #[br(calc = command)]
    pub command: u8,
    pub commp_id: u8,
    #[br(temp)]
    #[bw(try_calc = u16::try_from(data.len()))]
    size: u16,
    #[br(count = size)]
    pub data: Vec<u8>,
}

impl UnknownCommand {
    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        4 + self.data.len()
    }
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
pub enum GameSubcommand {
    Diplomacy,
    Speed,
    InstantBuild,
    QuickBuild,
    AlliedVictory,
    Cheat,
    Spy,
    FarmQueue,
    FarmUnqueue,
    FarmAutoqueue,
    FishtrapQueue,
    FishtrapUnqueue,
    FishtrapAutoqueue,
    DefaultStance,
    /// A value without a known name.
    Unknown(u16),
}

impl From<u16> for GameSubcommand {
    fn from(value: u16) -> Self {
        match value {
            0 => Self::Diplomacy,
            1 => Self::Speed,
            2 => Self::InstantBuild,
            4 => Self::QuickBuild,
            5 => Self::AlliedVictory,
            6 => Self::Cheat,
            10 => Self::Spy,
            13 => Self::FarmQueue,
            14 => Self::FarmUnqueue,
            16 => Self::FarmAutoqueue,
            17 => Self::FishtrapQueue,
            18 => Self::FishtrapUnqueue,
            19 => Self::FishtrapAutoqueue,
            20 => Self::DefaultStance,
            value => Self::Unknown(value),
        }
    }
}

impl From<GameSubcommand> for u16 {
    fn from(value: GameSubcommand) -> Self {
        match value {
            GameSubcommand::Diplomacy => 0,
            GameSubcommand::Speed => 1,
            GameSubcommand::InstantBuild => 2,
            GameSubcommand::QuickBuild => 4,
            GameSubcommand::AlliedVictory => 5,
            GameSubcommand::Cheat => 6,
            GameSubcommand::Spy => 10,
            GameSubcommand::FarmQueue => 13,
            GameSubcommand::FarmUnqueue => 14,
            GameSubcommand::FarmAutoqueue => 16,
            GameSubcommand::FishtrapQueue => 17,
            GameSubcommand::FishtrapUnqueue => 18,
            GameSubcommand::FishtrapAutoqueue => 19,
            GameSubcommand::DefaultStance => 20,
            GameSubcommand::Unknown(value) => value,
        }
    }
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
pub enum OrderType {
    Pack,
    Unpack,
    Unqueue,
    Garrison,
    /// A value without a known name.
    Unknown(u8),
}

impl From<u8> for OrderType {
    fn from(value: u8) -> Self {
        match value {
            1 => Self::Pack,
            2 => Self::Unpack,
            4 => Self::Unqueue,
            6 => Self::Garrison,
            value => Self::Unknown(value),
        }
    }
}

impl From<OrderType> for u8 {
    fn from(value: OrderType) -> Self {
        match value {
            OrderType::Pack => 1,
            OrderType::Unpack => 2,
            OrderType::Unqueue => 4,
            OrderType::Garrison => 6,
            OrderType::Unknown(value) => value,
        }
    }
}

/// `0x00` `RGE_COMMAND_INTERACT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Interact {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub tid: i32,
    pub x: f32,
    pub y: f32,
    pub num: u16,
    pub field_0x12: u8,
    pub field_0x13: u8,
    pub field_0x14: u8,
    pub field_0x15: u8,
    pub field_0x16: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Interact {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x18;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x01` `RGE_COMMAND_STOP`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Stop {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Stop {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x02` `RGE_COMMAND_WORK`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Work {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub tid: i32,
    pub x: f32,
    pub y: f32,
    pub num: u16,
    pub field_0x12: u8,
    pub field_0x13: u8,
    pub field_0x14: u8,
    pub field_0x15: u8,
    pub field_0x16: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Work {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x18;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x03` `RGE_COMMAND_MOVE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Move {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub tid: i32,
    pub x: f32,
    pub y: f32,
    pub num: u16,
    pub field_0x12: u8,
    pub field_0x13: u8,
    pub field_0x14: u8,
    pub field_0x15: u8,
    #[serde(skip_serializing)]
    pub gap_0x16: [u8; 2],
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Move {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x18;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x04` `RGE_COMMAND_CREATE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Create {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub loc: f32,
    pub field_0x08: f32,
    pub field_0x0c: f32,
    pub obj_cat: i16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl Create {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x12;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x05` `RGE_COMMAND_ADD_ATTRIBUTE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AddAttribute {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub attr_id: u32,
    pub amt: f32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl AddAttribute {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x07` `RGE_COMMAND_GIVE_ATTRIBUTE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct RgeGiveAttribute {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl RgeGiveAttribute {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x0a` `RGE_COMMAND_AI_ORDER`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AiOrder {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub recipient: i32,
    pub tid: i32,
    #[serde(skip_serializing)]
    pub gap_0x10: [u8; 4],
    pub order: i32,
    pub tpos: f32,
    pub field_0x1c: f32,
    pub field_0x20: f32,
    pub range: f32,
    pub pri: u8,
    pub towner: u8,
    pub immediate: u8,
    pub front: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl AiOrder {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x2c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x0b` `RGE_COMMAND_RESIGN`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Resign {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub dropped: u8,
}

impl Resign {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x05;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x0c` `RGE_COMMAND_ADD_WAYPOINT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AddWaypoint {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[serde(skip_serializing)]
    pub gap_0x04: [u8; 4],
    pub recipient: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl AddWaypoint {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0a;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x0d` `RGE_COMMAND_PAUSE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Pause {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Pause {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x0f`, not in genie; raw bytes after the packet header.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Spec {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, data.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub data: Vec<u8>,
}

impl Spec {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.data.len()
    }
}

/// `0x10` `RGE_COMMAND_GROUP_WAYPOINT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct GroupWaypoint {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub num: u16,
    pub x: u16,
    pub y: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl GroupWaypoint {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0a;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x11` `RGE_COMMAND_GROUP_AI_ORDER`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct GroupAiOrder {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub recipient_count: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub tid: i32,
    #[serde(skip_serializing)]
    pub gap_0x0c: [u8; 4],
    pub order: i32,
    pub tpos: f32,
    pub field_0x18: f32,
    pub field_0x1c: f32,
    pub range: f32,
    pub pri: u8,
    pub towner: u8,
    pub immediate: u8,
    pub front: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl GroupAiOrder {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x28;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x12` `RGE_COMMAND_UNIT_AI_STATE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct UnitAiState {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub state: u8,
    #[serde(skip_serializing)]
    pub gap_0x09: [u8; 3],
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl UnitAiState {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x13` `RGE_COMMAND_GUARD`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Guard {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub target: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Guard {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x14` `RGE_COMMAND_FOLLOW`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Follow {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub target: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Follow {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x15` `RGE_COMMAND_PATROL`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Patrol {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub field_0x08: u8,
    #[serde(skip_serializing)]
    pub gap_0x09: [u8; 2],
    pub waypoints_count: u8,
    pub field_0x0c: u32,
    pub field_0x10: u32,
    pub field_0x14: u32,
    pub field_0x18: u32,
    pub field_0x1c: u32,
    pub field_0x20: u32,
    pub field_0x24: u32,
    pub field_0x28: u32,
    pub field_0x2c: u32,
    pub field_0x30: u32,
    pub field_0x34: f32,
    pub field_0x38: f32,
    pub field_0x3c: f32,
    pub field_0x40: f32,
    pub field_0x44: f32,
    pub field_0x48: f32,
    pub field_0x4c: f32,
    pub field_0x50: f32,
    pub field_0x54: f32,
    pub field_0x58: f32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Patrol {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x5c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x16` `RGE_COMMAND_SCOUT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Scout {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub x: f32,
    pub y: f32,
    #[serde(skip_serializing)]
    pub gap_0x10: [u8; 3],
    pub field_0x13: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Scout {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x14;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x17` `RGE_COMMAND_FORM_FORMATION`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct FormFormation {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub formation: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl FormFormation {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x18` `RGE_COMMAND_BREAK_FORMATION`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct BreakFormation {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub form_id: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl BreakFormation {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x19` `RGE_COMMAND_WHEEL_FORMATION`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct WheelFormation {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub form_id: i32,
    pub angle: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl WheelFormation {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x1a` `RGE_COMMAND_ABOUT_FACE_FORMATION`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AboutFaceFormation {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub form_id: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl AboutFaceFormation {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x1b` `RGE_COMMAND_SAVE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Save {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub exit_after_save: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl Save {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x05;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x1c` `RGE_COMMAND_FORMATION_PARAMETERS`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct FormationParameters {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub line_ratio: i32,
    pub col_ratio: i32,
    pub min_col_dist: i32,
    pub col_to_line_dist: i32,
    pub form_influence_dist: f32,
    pub break_auto_formations_by_speed: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl FormationParameters {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x19;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x1d` `RGE_COMMAND_AUTO_FORMATIONS`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AutoFormations {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub on: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl AutoFormations {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x05;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x1e` `RGE_COMMAND_LOCK_FORMATION`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct LockFormation {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub form_id: i32,
    pub form_kind: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl LockFormation {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x1f` `RGE_COMMAND_GROUP_MULTI_WAYPOINTS`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct GroupMultiWaypoints {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub waypoints: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl GroupMultiWaypoints {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0a;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x20` `RGE_COMMAND_CHAPTER`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Chapter {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
}

impl Chapter {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x21` `RGE_COMMAND_ATTACK_MOVE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AttackMove {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub field_0x08: u8,
    pub field_0x09: u8,
    pub field_0x0a: u8,
    pub waypoints_count: u8,
    pub field_0x0c: u32,
    #[serde(skip_serializing)]
    pub gap_0x10: [u8; 36],
    pub field_0x34: f32,
    #[serde(skip_serializing)]
    pub gap_0x38: [u8; 36],
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl AttackMove {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x5c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x22` `RGE_COMMAND_ATTACK_MOVE_TARGET`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AttackMoveTarget {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub tid: i32,
    #[serde(skip_serializing)]
    pub gap_0x0c: [u8; 3],
    pub waypoints_count: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl AttackMoveTarget {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x10;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x23` `RGE_COMMAND_RETREAT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Retreat {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub tid: i32,
    pub x: f32,
    pub y: f32,
    pub num: u16,
    pub field_0x12: u8,
    pub field_0x13: u8,
    pub field_0x14: u8,
    pub field_0x15: u8,
    pub field_0x16: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Retreat {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x18;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x25` `RGE_COMMAND_UNIT_TYPE_AI_STATE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct UnitKindAiState {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub kind: i32,
    pub state: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl UnitKindAiState {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x09;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x26` `RGE_COMMAND_AUTO_SCOUT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AutoScout {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub field_0x04: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl AutoScout {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x27` `RGE_COMMAND_STOP_ALL`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct StopAll {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl StopAll {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x29` `RGE_COMMAND_TRANSFORM_OBJECT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct TransformObject {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub field_0x04: i32,
    pub field_0x08: u32,
}

impl TransformObject {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x2a` `RGE_COMMAND_TRIGGER`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Trigger {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl Trigger {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x2b` `RGE_COMMAND_TRANSFORM_OBJECTS`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
#[br(import(major: u16))]
pub struct TransformObjects {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::fixed(major)).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED - field_0x08.map_or(4, |_| 0), ids.len() * 4))]
    size: u16,
    pub num: u32,
    #[br(if(major >= 64))]
    pub field_0x08: Option<u32>,
    #[br(count = tail_len(size, Self::fixed(major)).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl TransformObjects {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the fixed part in save version `major`.
    pub fn fixed(major: u16) -> usize {
        Self::FIXED - if major >= 64 { 0 } else { 4 }
    }

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED - self.field_0x08.map_or(4, |_| 0) + self.ids.len() * 4
    }
}

/// `0x2c` `RGE_COMMAND_SEEK_SHELTER`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SeekShelter {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl SeekShelter {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x2d` `RGE_COMMAND_BUILDING_COMMAND_QUEUE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct BuildingCommandQueue {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub tid: i32,
    pub x: f32,
    pub y: f32,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x12: [u8; 6],
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl BuildingCommandQueue {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x18;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x2e` `RGE_COMMAND_FIRE_ACTIVE_ABILITY`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct FireActiveAbility {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl FireActiveAbility {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x35`, not in genie; raw bytes after the packet header.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AiCommand {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, data.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub data: Vec<u8>,
}

impl AiCommand {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.data.len()
    }
}

/// `0x60` `RGE_COMMAND_GIVE_ATTRIBUTES`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct RgeGiveAttributes {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl RgeGiveAttributes {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x64` `TRIBE_COMMAND_MAKE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Make {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub uid: i32,
    pub qid: i32,
    pub oid: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl Make {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x10;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x65` `TRIBE_COMMAND_RESEARCH`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Research {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub uid: i32,
    pub selected: u16,
    pub tid: i16,
    pub qid: i32,
    pub field_0x10: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Research {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x11;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x66` `TRIBE_COMMAND_BUILD`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Build {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub x: f32,
    pub y: f32,
    pub oid: i32,
    pub qid: i32,
    pub field_0x18: u32,
    pub frame: u8,
    #[serde(skip_serializing)]
    pub gap_0x1d: [u8; 1],
    pub field_0x1e: u8,
    pub field_0x1f: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Build {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x20;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x67` `TRIBE_COMMAND_GAME`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Game {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    #[br(map = |value: u16| GameSubcommand::from(value))]
    #[bw(map = |value: &GameSubcommand| u16::from(*value))]
    pub subcommand: GameSubcommand,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub field_0x08: i16,
    pub field_0x0a: i16,
    pub field_0x0c: f32,
    pub field_0x10: u32,
}

impl Game {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x14;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x68` `TRIBE_COMMAND_EXPLORE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Explore {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub x: f32,
    pub y: f32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl Explore {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x10;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x69` `TRIBE_COMMAND_BUILD_WALL`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct BuildWall {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub x1: u16,
    pub y1: u16,
    pub x2: u16,
    pub y2: u16,
    pub oid: i32,
    pub qid: i32,
    #[serde(skip_serializing)]
    pub gap_0x18: [u8; 2],
    pub field_0x1a: u8,
    pub field_0x1b: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl BuildWall {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x1c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x6a` `TRIBE_COMMAND_CANCEL_BUILD`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct CancelBuild {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub uid: i32,
}

impl CancelBuild {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x6b` `TRIBE_COMMAND_ATTACK_GROUND`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AttackGround {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub x: f32,
    pub y: f32,
    #[serde(skip_serializing)]
    pub gap_0x10: [u8; 3],
    pub field_0x13: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl AttackGround {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x14;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x6c` `TRIBE_COMMAND_GIVE_ATTRIBUTE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct TribeGiveAttribute {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub amt: f32,
    pub cost: f32,
    pub attr: u16,
    pub to: u8,
}

impl TribeGiveAttribute {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0f;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x6d` `TRIBE_COMMAND_TRADE_ATTRIBUTE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct TradeAttribute {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub attr: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl TradeAttribute {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x6e` `TRIBE_COMMAND_REPAIR`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Repair {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub tid: i32,
    #[serde(skip_serializing)]
    pub gap_0x0c: [u8; 2],
    pub field_0x0e: u8,
    pub field_0x0f: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Repair {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x10;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x6f` `TRIBE_COMMAND_UNLOAD`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
#[br(import(major: u16))]
pub struct Unload {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::fixed(major)).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED - field_0x18.map_or(1, |_| 0), ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub x: f32,
    pub y: f32,
    pub unit_kind: i32,
    pub flag: u8,
    #[serde(skip_serializing)]
    pub gap_0x15: [u8; 3],
    #[br(if(major >= 66))]
    pub field_0x18: Option<u8>,
    #[br(count = tail_len(size, Self::fixed(major)).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl Unload {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x19;

    /// The length of the fixed part in save version `major`.
    pub fn fixed(major: u16) -> usize {
        Self::FIXED - if major >= 66 { 0 } else { 1 }
    }

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED - self.field_0x18.map_or(1, |_| 0) + self.ids.len() * 4
    }
}

/// `0x72` `TRIBE_COMMAND_GATE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Gate {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub uid: i32,
}

impl Gate {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x73` `TRIBE_COMMAND_FLARE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Flare {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub field_0x04: u32,
    pub field_0x08: f32,
    pub field_0x0c: f32,
    pub field_0x10: u8,
    #[serde(skip_serializing)]
    pub gap_0x11: [u8; 1],
    pub field_0x12: u8,
    pub field_0x13: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl Flare {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x14;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x74` `TRIBE_COMMAND_SPECIAL`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Special {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub tid: i32,
    pub action: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl Special {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0d;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x75` `TRIBE_COMMAND_UNIT_ORDER`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct UnitOrder {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub tid: i32,
    pub x: f32,
    pub y: f32,
    pub qid: i32,
    pub param: i32,
    #[br(map = |value: u8| OrderType::from(value))]
    #[bw(map = |value: &OrderType| u8::from(*value))]
    pub action: OrderType,
    pub field_0x1d: u8,
    pub field_0x1e: u8,
    #[serde(skip_serializing)]
    pub gap_0x1f: [u8; 1],
    pub field_0x20: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl UnitOrder {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x21;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x76` `TRIBE_COMMAND_DIPLOMACY`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Diplomacy {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub pid2: u8,
    pub seq: u8,
    pub status: u8,
    pub declare: u8,
    pub diplo: u8,
    pub int: u8,
    pub trade: u8,
    pub demand: u8,
    pub gold: i16,
    pub len: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl Diplomacy {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0f;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x77` `TRIBE_COMMAND_QUEUE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Queue {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub bid: i32,
    pub tid: i16,
    pub count: i16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl Queue {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x78` `TRIBE_COMMAND_SET_GATHER_POINT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SetGatherPoint {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub x: f32,
    pub y: f32,
    pub tid: i32,
    pub tm_id: i32,
    pub field_0x18: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl SetGatherPoint {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x19;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x79` `TRIBE_COMMAND_SET_RETREAT_POINT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SetRetreatPoint {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub uid: i32,
}

impl SetRetreatPoint {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x7a` `TRIBE_COMMAND_SELL_COMMODITY`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SellCommodity {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub attr: u16,
    pub amt: u16,
    pub uid: i32,
}

impl SellCommodity {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x7b` `TRIBE_COMMAND_BUY_COMMODITY`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct BuyCommodity {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub attr: u16,
    pub amt: u16,
    pub uid: i32,
}

impl BuyCommodity {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x7c` `TRIBE_COMMAND_OFFBOARD_TRADE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct OffboardTrade {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub uid: i32,
    pub trade_route: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl OffboardTrade {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x0c;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x7d` `TRIBE_COMMAND_UNIT_TRANSFORM`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct UnitTransform {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub uid: i32,
    pub qid: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl UnitTransform {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x10;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x7e` `TRIBE_COMMAND_DROP_RELIC`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct DropRelic {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub uid: i32,
}

impl DropRelic {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x7f` `TRIBE_COMMAND_TOWN_BELL`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct TownBell {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub uid: i32,
    pub activate: u8,
}

impl TownBell {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x09;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x80` `TRIBE_COMMAND_GO_BACK_TO_WORK`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct GoBackToWork {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub uid: i32,
}

impl GoBackToWork {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0x81` `TRIBE_COMMAND_MULTI_QUEUE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
#[br(import(major: u16))]
pub struct MultiQueue {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::fixed(major)).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED - button_location_id.map_or(4, |_| 0), ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 4],
    pub bid: i16,
    pub tid: i16,
    pub count: i16,
    #[br(if(major >= 66))]
    pub button_location_id: Option<i32>,
    #[br(count = tail_len(size, Self::fixed(major)).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl MultiQueue {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x14;

    /// The length of the fixed part in save version `major`.
    pub fn fixed(major: u16) -> usize {
        Self::FIXED - if major >= 66 { 0 } else { 4 }
    }

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED - self.button_location_id.map_or(4, |_| 0) + self.ids.len() * 4
    }
}

/// `0x82` `TRIBE_COMMAND_SET_GATHER_STATE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SetGatherState {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub field_0x08: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl SetGatherState {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x09;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x83` `TRIBE_COMMAND_DELETE_OBJECTS`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct DeleteObjects {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub field_0x08: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl DeleteObjects {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x09;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x84` `TRIBE_COMMAND_RESET_BUILDINGS`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct ResetBuildings {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some_and(|n| n % 4 == 0)))]
    #[bw(try_calc = packet_size(Self::FIXED, ids.len() * 4))]
    size: u16,
    pub num: u16,
    #[serde(skip_serializing)]
    pub gap_0x06: [u8; 2],
    pub field_0x08: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0) / 4)]
    pub ids: Vec<i32>,
}

impl ResetBuildings {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x09;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.ids.len() * 4
    }
}

/// `0x85` `TRIBE_COMMAND_MULTI_GATE`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct MultiGate {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[serde(skip_serializing)]
    pub gap_0x04: [u8; 4],
    pub state: u8,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl MultiGate {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x09;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x86` `TRIBE_COMMAND_GO_BACK_TO_WORK2`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct GoBackToWork2 {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl GoBackToWork2 {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x87` `TRIBE_COMMAND_CHANGE_PLAYER_NAME`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct ChangePlayerName {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl ChangePlayerName {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x88` `TRIBE_COMMAND_SEND_AI_SIGNAL`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SendAiSignal {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    pub name: i32,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl SendAiSignal {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x89` `TRIBE_COMMAND_AI_EFFECT_AMOUNT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AiEffectAmount {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl AiEffectAmount {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x8a` `TRIBE_COMMAND_AI_EFFECT_PERCENT`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AiEffectPercent {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, rest.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub rest: Vec<u8>,
}

impl AiEffectPercent {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.rest.len()
    }
}

/// `0x8c` `TRIBE_COMMAND_ALL_BACK_TO_WORK`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AllBackToWork {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub uid: i32,
}

impl AllBackToWork {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x08;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0xc4` `TRIBE_COMMAND_GIVE_ATTRIBUTES`.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct TribeGiveAttributes {
    pub commp_id: u8,
    #[br(temp, assert(usize::from(size) + 4 == Self::FIXED))]
    #[bw(try_calc = packet_size(Self::FIXED, 0))]
    size: u16,
    pub amt: f32,
    pub field_0x08: f32,
    pub field_0x0c: f32,
    pub field_0x10: f32,
    pub cost: f32,
    pub field_0x18: f32,
    pub field_0x1c: f32,
    pub field_0x20: f32,
    pub attr: u16,
    pub field_0x26: u16,
    pub field_0x28: u16,
    pub field_0x2a: u16,
    pub to: u8,
}

impl TribeGiveAttributes {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x2d;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED
    }
}

/// `0xff`, not in genie; raw bytes after the packet header.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Achievements {
    pub commp_id: u8,
    #[br(temp, assert(tail_len(size, Self::FIXED).is_some()))]
    #[bw(try_calc = packet_size(Self::FIXED, data.len()))]
    size: u16,
    #[br(count = tail_len(size, Self::FIXED).unwrap_or(0))]
    pub data: Vec<u8>,
}

impl Achievements {
    /// The length of the fixed part, including the 4-byte packet header.
    pub const FIXED: usize = 0x04;

    /// The length of the whole packet.
    pub fn packet_len(&self) -> usize {
        Self::FIXED + self.data.len()
    }
}
