pub mod actions;
pub mod header;
pub mod minimal;
mod primitives;
pub mod summary;

pub use primitives::{
    Bool, DeString, LenPrefixedString, LenString, LenString16, LengthPrefix, MyNullString,
};

use binrw::io::{BufReader, Cursor};
use binrw::{binrw, BinRead, BinReaderExt, BinResult, BinWriterExt};
use chrono::{DateTime, Utc};
use header::{decompress, RecHeader};
use serde::Serialize;
use std::error::Error;
use std::fs::File;
use summary::GameTeam;

use crate::header::Player;

#[binrw]
#[derive(Serialize)]
#[br(stream = s)]
pub struct Savegame {
    #[br(parse_with = read_chapters)]
    pub chapters: Vec<Chapter>,
}

impl Savegame {
    pub fn header(&self) -> Option<&RecHeader> {
        if self.chapters.is_empty() {
            None
        } else {
            Some(&self.chapters[0].zheader)
        }
    }

    pub fn operations(&self) -> impl Iterator<Item = &Operation> {
        self.chapters.iter().flat_map(|c| c.operations.iter())
    }
    pub fn played_at(&self) -> DateTime<Utc> {
        DateTime::from_timestamp_secs(self.header().unwrap().timestamp.into()).unwrap()
    }

    pub fn is_restored(&self) -> bool {
        self.world_time() > 0
    }

    pub fn world_time(&self) -> u32 {
        self.header().unwrap().replay.world_time
    }

    pub fn players(&self) -> &Vec<Player> {
        self.header().unwrap().players()
    }
}

/// Reads chapters by following `next_chapter_address` until the last one (address 0).
#[binrw::parser(reader, endian)]
fn read_chapters() -> BinResult<Vec<Chapter>> {
    let mut chapters = Vec::new();
    loop {
        let chapter = Chapter::read_options(reader, endian, ())?;
        let last = chapter.next_chapter_address == 0;
        chapters.push(chapter);
        if last {
            return Ok(chapters);
        }
    }
}

/// Reads operations until the end of the chapter: `chapter_end` for all but the
/// last chapter, the end-of-replay marker for the last one.
#[binrw::parser(reader, endian)]
fn read_operations(chapter_end: u32, major: u16) -> BinResult<Vec<Operation>> {
    let mut operations = Vec::new();
    loop {
        if chapter_end != 0 {
            let pos = reader.stream_position()?;
            if pos == u64::from(chapter_end) {
                return Ok(operations);
            }
            if pos > u64::from(chapter_end) {
                return Err(binrw::Error::AssertFail {
                    pos,
                    message: format!("operation overran chapter end {chapter_end:#x}"),
                });
            }
        }
        let operation = Operation::read_options(reader, endian, (major,))?;
        let end_of_replay = matches!(operation, Operation::EndOfReplay);
        operations.push(operation);
        if end_of_replay {
            return Ok(operations);
        }
    }
}

#[binrw]
#[derive(Serialize)]
#[br(stream = s)]
pub struct Chapter {
    pub header_end: u32,
    #[br(calc=<u64>::from(header_end) - s.stream_position().unwrap())]
    header_len: u64,
    pub next_chapter_address: u32,
    // #[br(if(next_chapter_address >0), parse_with=binrw::FilePtr32::parse, ski)]
    // pub next_chapter: Option<Box<Savegame>>,
    #[br(count = header_len - 4, map = decompress)]
    pub zheader: RecHeader,
    #[br(parse_with = read_operations, args(next_chapter_address, zheader.version_major))]
    pub operations: Vec<Operation>,
}

/// Reads an action and checks that it used exactly `length` bytes.
#[binrw::parser(reader, endian)]
fn read_action_data(length: u32, major: u16) -> BinResult<actions::ActionData> {
    let start = reader.stream_position()?;
    let action = actions::ActionData::read_options(reader, endian, (length, major))?;
    let consumed = reader.stream_position()? - start;
    if consumed != u64::from(length) {
        return Err(binrw::Error::AssertFail {
            pos: start,
            message: format!("action used {consumed} of its {length} bytes"),
        });
    }
    Ok(action)
}

#[binrw]
#[derive(Serialize, Debug)]
#[br(import(major: u16))]
#[allow(clippy::large_enum_variant)]
pub enum Operation {
    #[brw(magic = 0u32)]
    Checksum {
        unknown: u32,
        players: [PlayerChecksum; 8],
    },
    #[brw(magic = 1u32)]
    Action {
        length: u32,
        #[br(parse_with = read_action_data, args(length, major))]
        action_data: actions::ActionData,
        world_time: u32,
    },
    #[brw(magic = 2u32)]
    Sync { time_increment: u32 },
    #[brw(magic = 3u32)]
    Viewlock { x: f32, y: f32, player_id: u32 },
    #[brw(magic = 4u32)]
    Chat { padding: [u8; 4], text: LenString },
    #[brw(magic = 5u32)]
    Pregame {
        checksum_interval: u32,
        multiplayer: u32,
        rec_owner: u32,
        reveal_map: u32,
        use_sequence_numbers: u32,
        number_of_chapters: u32,
        aok_or_de: u32,
    },
    #[brw(magic = 6u32)]
    PostGame {
        game_length: u32,
        unknown1: u32,
        unknown2: u32,
        #[br(temp)]
        #[bw(try_calc = leaderboards.len().try_into())]
        num_leaderboards: u32,
        #[br(count = num_leaderboards)]
        leaderboards: Vec<Leaderboard>,
        unknown3: [u32; 4],
    },
    #[brw(magic = b"\xce\xa4\x59\xb1\x05\xdb\x7b\x43")]
    EndOfReplay,
}

#[binrw]
#[derive(Serialize, Debug)]
pub struct PlayerChecksum {
    pub values: [u32; 11],
}

#[binrw]
#[derive(Serialize, Debug)]
pub struct Leaderboard {
    pub id: u32,
    pub unknown1: [u8; 2],
    #[br(temp)]
    #[bw(try_calc = players.len().try_into())]
    num_players: u32,
    #[br(count = num_players)]
    pub players: Vec<LeaderboardPlayer>,
}

#[binrw]
#[derive(Serialize, Debug)]
pub struct LeaderboardPlayer {
    pub player_number: i32,
    pub rank: i32,
    pub elo: i32,
}

impl Savegame {
    pub fn from_reader<R: std::io::Read + std::io::Seek>(
        mut reader: R,
    ) -> Result<Savegame, Box<dyn Error>> {
        Ok(reader.read_le()?)
    }
    pub fn from_slice(data: &[u8]) -> Result<Savegame, Box<dyn Error>> {
        Self::from_reader(Cursor::new(data))
    }
    pub fn from_bytes(data: bytes::Bytes) -> Result<Savegame, Box<dyn Error>> {
        Self::from_slice(&data)
    }
    pub fn from_file(path: &std::path::Path) -> Result<Savegame, Box<dyn Error>> {
        Self::from_reader(BufReader::new(File::open(path)?))
    }

    pub fn get_duration(&self) -> u32 {
        self.operations().fold(
            self.chapters[0].zheader.replay.world_time,
            |duration, operation| match operation {
                Operation::Sync { time_increment, .. } => duration + time_increment,
                _ => duration,
            },
        )
    }

    pub fn get_resignations(&self) -> Vec<u8> {
        self.chapters
            .iter()
            .flat_map(|chapter| {
                chapter.operations.iter().map(|operation| match operation {
                    Operation::Action {
                        action_data: actions::ActionData::Resign { player_id, .. },
                        ..
                    } => *player_id,
                    _ => 100,
                })
            })
            .filter(|player_id| *player_id < 100)
            .collect()
    }

    pub fn get_summary(&self) -> summary::SavegameSummary<'_> {
        summary::SavegameSummary {
            header: summary::SummaryHeader {
                game: &self.chapters[0].zheader.game,
                version_minor: self.chapters[0].zheader.version_minor,
                version_major: self.chapters[0].zheader.version_major,
                build: self.chapters[0].zheader.build,
                timestamp: self.chapters[0].zheader.timestamp,
                game_settings: &self.chapters[0].zheader.game_settings,
                replay: &self.chapters[0].zheader.replay,
            },
            duration: self.get_duration(),
            resignations: self.get_resignations(),
            teams: GameTeam::from_savegame(self),
        }
    }
}

#[binrw::parser(reader, endian)]
fn read_strings_of_length() -> BinResult<Vec<DeString>> {
    let mut strings: Vec<DeString> = Vec::new();
    loop {
        let crc: u32 = reader.read_type(endian)?;
        if crc > 0 && crc < 255 {
            break;
        }
        let string: DeString = reader.read_type(endian)?;
        strings.push(string);
    }
    Ok(strings)
}

#[binrw::writer(writer, endian)]
fn write_len_and_string(strings: &Vec<DeString>) -> BinResult<()> {
    for string in strings {
        writer.write_type(&string, endian)?;
    }
    writer.write_type(&0u32, endian)?;
    Ok(())
}
