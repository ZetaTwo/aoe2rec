#[cfg(any(feature = "python", feature = "js"))]
mod bindings;
pub mod commands;
mod primitives;
pub mod summary;
pub mod world;

pub use primitives::ChatText;

use binrw::io::{Cursor, NoSeek};
use binrw::{binread, binrw, BinRead, BinResult, BinWrite};
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::error::Error;
use world::{compress, decompress, PlayerInfo, Save};

/// Undoes binrw's failed rewinds, so a parse error is the error that happened.
///
/// After a failed read, binrw seeks back to where the struct or enum started. `NoSeek`
/// refuses that seek, and binrw then reports the seek error, keeping the original error
/// as the frame after a "rewinding after a failure" message. Every such layer is peeled
/// off here. A rewind only follows a failure, so dropping it hides nothing; seeks the
/// parser itself asks for still fail with `NoSeek`'s error. A backtrace nested in another
/// (a chapter header's error, which `try_map` wraps in `Error::Custom`, inside the
/// chapter's) is merged into one, innermost first.
pub fn without_rewinds(error: binrw::Error) -> binrw::Error {
    use binrw::error::BacktraceFrame;
    let mut bt = match unwrap_custom(error) {
        binrw::Error::Backtrace(bt) => bt,
        error => return error,
    };
    loop {
        if let [BacktraceFrame::Message(reason), BacktraceFrame::Custom(_), ..] = &bt.frames[..] {
            if reason == "rewinding after a failure" {
                let BacktraceFrame::Custom(previous) = bt.frames.remove(1) else {
                    unreachable!()
                };
                match previous.downcast::<binrw::Error>() {
                    Ok(previous) => {
                        bt.frames.remove(0);
                        bt.error = previous;
                        continue;
                    }
                    Err(previous) => bt.frames.insert(1, BacktraceFrame::Custom(previous)),
                }
            }
        }
        match unwrap_custom(*bt.error) {
            binrw::Error::Backtrace(mut inner) => {
                inner.frames.append(&mut bt.frames);
                bt = inner;
            }
            error if bt.frames.is_empty() => return error,
            error => {
                bt.error = Box::new(error);
                return binrw::Error::Backtrace(bt);
            }
        }
    }
}

/// The `binrw::Error` that `try_map` wrapped in `Error::Custom`, or the error itself.
fn unwrap_custom(error: binrw::Error) -> binrw::Error {
    match error {
        binrw::Error::Custom { pos, err } => match err.downcast::<binrw::Error>() {
            Ok(inner) => unwrap_custom(*inner),
            Err(err) => binrw::Error::Custom { pos, err },
        },
        error => error,
    }
}

#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Savegame {
    #[br(parse_with = read_chapters)]
    #[bw(write_with = write_chapters)]
    pub chapters: Vec<Chapter>,
}

impl Savegame {
    /// The first chapter's header. A rec has at least one chapter.
    pub fn header(&self) -> &Save {
        &self.chapters[0].header
    }

    pub fn operations(&self) -> impl Iterator<Item = &Operation> {
        self.chapters.iter().flat_map(|c| c.operations.iter())
    }

    /// When the game was played, from the header's `date_time_played`.
    pub fn played_at(&self) -> Option<DateTime<Utc>> {
        DateTime::from_timestamp_secs(self.header().file_header.date_time_played.into())
    }

    pub fn is_restored(&self) -> bool {
        self.world_time() > 0
    }

    /// The world time (ms) the first chapter starts at; above 0 for a restored game.
    pub fn world_time(&self) -> u32 {
        self.header().world.base_world.world_time
    }

    /// The lobby's players.
    pub fn players(&self) -> &[PlayerInfo] {
        self.header().players()
    }
}

/// Reads chapters by following `next_chapter_address` until the last one (address 0).
#[binrw::parser(reader, endian)]
fn read_chapters() -> BinResult<Vec<Chapter>> {
    let mut chapters = Vec::new();
    loop {
        let chapter = Chapter::read_options(reader, endian, (chapters.is_empty(),))?;
        let last = chapter.next_chapter_address == 0;
        chapters.push(chapter);
        if last {
            return Ok(chapters);
        }
    }
}

/// Writes chapters, computing each chapter's offsets from the sizes of its compressed
/// header and its operations. binrw cannot express this without seeking back to patch
/// the offsets, so both are serialized into buffers first.
#[binrw::writer(writer, endian)]
#[allow(clippy::ptr_arg)] // binrw's `write_with` passes the field's type, `&Vec<Chapter>`
fn write_chapters(chapters: &Vec<Chapter>) -> BinResult<()> {
    let mut pos = writer.stream_position()?;
    for (index, chapter) in chapters.iter().enumerate() {
        let header = compress(&chapter.header)?;
        let mut operations = Cursor::new(Vec::new());
        chapter
            .operations
            .write_options(&mut operations, endian, ())?;
        let operations = operations.into_inner();
        let offset = |value: u64| {
            u32::try_from(value).map_err(|_| binrw::Error::AssertFail {
                pos,
                message: format!("offset {value:#x} does not fit in u32"),
            })
        };
        let header_end = pos + 8 + header.len() as u64;
        let chapter_end = header_end + operations.len() as u64;
        let next_chapter = if index + 1 == chapters.len() {
            0
        } else {
            chapter_end
        };
        offset(header_end)?.write_options(writer, endian, ())?;
        offset(next_chapter)?.write_options(writer, endian, ())?;
        header.write_options(writer, endian, ())?;
        operations.write_options(writer, endian, ())?;
        pos = chapter_end;
    }
    Ok(())
}

/// The first four bytes of the end marker, read as an operation type.
pub(crate) const END_OF_REPLAY_TYPE: u32 = u32::from_le_bytes(*b"\xce\xa4\x59\xb1");

/// Reads operations until the end of the chapter: `chapter_end` for all but the
/// last chapter, the end-of-replay marker for the last one. The rec's first operation
/// (`first_chapter` and none read yet) is the only one that can be a [`Operation::Pregame`].
#[binrw::parser(reader, endian)]
fn read_operations(chapter_end: u32, major: u16, first_chapter: bool) -> BinResult<Vec<Operation>> {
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
        let kind = u32::read_options(reader, endian, ())?;
        let first = first_chapter && operations.is_empty();
        let operation = Operation::read_options(reader, endian, (kind, major, first))?;
        let end_of_replay = matches!(operation, Operation::EndOfReplay);
        operations.push(operation);
        if end_of_replay {
            return Ok(operations);
        }
    }
}

/// A chapter: offsets, a compressed header and operations. Written by [`write_chapters`],
/// which recomputes the offsets.
#[binread]
#[derive(Serialize, Debug, Clone, PartialEq)]
#[br(stream = s, import(first_chapter: bool))]
pub struct Chapter {
    /// Absolute offset where the compressed header ends, as read.
    pub header_end: u32,
    /// Absolute offset of the next chapter, 0 for the last, as read.
    pub next_chapter_address: u32,
    #[br(temp, try_calc = u64::from(header_end).checked_sub(s.stream_position()?).ok_or("header ends before it starts"))]
    header_len: u64,
    /// The inflated header.
    #[br(count = header_len, try_map = decompress)]
    pub header: Save,
    #[br(parse_with = read_operations, args(next_chapter_address, header.version_major(), first_chapter))]
    pub operations: Vec<Operation>,
}

#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
#[br(import(kind: u32, major: u16, first: bool))]
// Like `Command`: per-arm errors only with `verbose-errors`.
#[cfg_attr(not(feature = "verbose-errors"), br(return_unexpected_error))]
/// The large variants are boxed: nearly every operation is a 4-byte sync or a 12-byte viewlock,
/// and an enum is as large as its largest variant (360 bytes unboxed; `operations_stay_small` in the tests).
pub enum Operation {
    /// A per-player state checkpoint, directly after every `checksum_interval`-th sync
    /// (genie-rec's `de/body.rs`: `Op::Checkpoint`). aoe2rec: genie reads the zero that
    /// precedes it as a marker after the sync; here it is the operation type, so nothing
    /// is peeked.
    #[br(pre_assert(kind == 0))]
    #[bw(magic = 0u32)]
    Checkpoint {
        /// 11 words per lobby slot; unused slots are zero.
        lanes: Box<[[u32; 11]; 8]>,
        /// The absolute world time (ms): also in a restored game, which starts later.
        world_time: u32,
    },
    #[br(pre_assert(kind == 1))]
    #[bw(magic = 1u32)]
    Action {
        #[br(temp)]
        #[bw(try_calc = u32::try_from(command.packet_len()))]
        length: u32,
        #[br(temp)]
        #[bw(ignore)]
        command_byte: u8,
        #[br(args(command_byte, major), assert(command.packet_len() == length as usize, "command packet is {} bytes, action is {length}", command.packet_len()))]
        command: Box<commands::Command>,
        world_time: u32,
    },
    #[br(pre_assert(kind == 2))]
    #[bw(magic = 2u32)]
    Sync { time_increment: u32 },
    #[br(pre_assert(kind == 3))]
    #[bw(magic = 3u32)]
    Viewlock { x: f32, y: f32, player_id: u32 },
    #[br(pre_assert(kind == 4))]
    #[bw(magic = 4u32)]
    Chat(#[br(args(major))] Box<ChatOperation>),
    #[br(pre_assert(kind == 5 && first))]
    #[bw(magic = 5u32)]
    Pregame(Box<PregameOperation>),
    #[br(pre_assert(kind == 5 && !first))]
    #[bw(magic = 5u32)]
    TriggerSync(TriggerSyncOperation),
    #[br(pre_assert(kind == 6))]
    #[bw(magic = 6u32)]
    PostGame(Box<PostGameOperation>),
    /// The end marker `CE A4 59 B1 05 DB 7B 43`. Its first four bytes are read as the
    /// operation type.
    #[br(pre_assert(kind == END_OF_REPLAY_TYPE), magic = b"\x05\xdb\x7b\x43")]
    #[bw(magic = b"\xce\xa4\x59\xb1\x05\xdb\x7b\x43")]
    EndOfReplay,
}

// The operations the match summary reads on their own, without the rest of `Operation`
// (and the commands of its actions).

/// A chat message (type 4).
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
#[br(import(major: u16))]
pub struct ChatOperation {
    /// -1 in every rec (genie-rec: the chat channel; not the JSON's `channel`).
    pub channel: i32,
    #[br(args(major))]
    pub text: ChatText,
}

/// The rec's first operation (type 5).
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PregameOperation {
    pub checksum_interval: u32,
    pub multiplayer: u32,
    pub rec_owner: u32,
    pub reveal_map: u32,
    pub use_sequence_numbers: u32,
    pub number_of_chapters: u32,
    pub aok_or_de: u32,
}

/// Type 5 after the rec's first operation: the recorded outcome of a trigger condition
/// (genie-rec's `de/body.rs`: `TriggerSync`). In the corpus only in the three single-player
/// campaign recs with triggers (63.0), in the first tick of every second of game time, for
/// exactly the triggers with an AI-signal (12) or object-visible (15) condition: conditions
/// the replay cannot work out for itself.
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct TriggerSyncOperation {
    /// The index of the condition within its trigger, or -1 when it does not hold.
    pub condition: i32,
    /// The index of the trigger.
    pub trigger: i32,
}

/// The game's length and its leaderboards (type 6).
#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PostGameOperation {
    pub game_length: u32,
    pub unknown1: u32,
    pub unknown2: u32,
    #[br(temp)]
    #[bw(try_calc = leaderboards.len().try_into())]
    num_leaderboards: u32,
    #[br(count = num_leaderboards)]
    pub leaderboards: Vec<Leaderboard>,
    pub unknown3: [u32; 4],
}

#[binrw]
#[derive(Serialize, Debug, Clone, PartialEq)]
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
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct LeaderboardPlayer {
    pub player_number: i32,
    pub rank: i32,
    pub elo: i32,
}

/// The reader every rec is parsed from. The parsers never seek: `NoSeek` fails on any seek
/// other than to the current position. Each reader type compiles another copy of the
/// parsers, so every entry point reads the whole rec and parses it from this one.
pub(crate) type RecReader<'a> = NoSeek<&'a [u8]>;

impl Savegame {
    /// Parses a rec, reading all of `reader` first.
    pub fn from_reader<R: std::io::Read>(mut reader: R) -> Result<Savegame, Box<dyn Error>> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data)?;
        Self::from_slice(&data)
    }
    pub fn from_slice(data: &[u8]) -> Result<Savegame, Box<dyn Error>> {
        let mut reader: RecReader = NoSeek::new(data);
        Ok(Savegame::read_le(&mut reader).map_err(without_rewinds)?)
    }
    pub fn from_bytes(data: bytes::Bytes) -> Result<Savegame, Box<dyn Error>> {
        Self::from_slice(&data)
    }
    pub fn from_file(path: &std::path::Path) -> Result<Savegame, Box<dyn Error>> {
        Self::from_slice(&std::fs::read(path)?)
    }
    /// Writes the rec. Headers are re-compressed, so the file differs from the original
    /// in its compressed headers and chapter offsets only. Like parsing, writing never
    /// seeks.
    pub fn write_to<W: std::io::Write>(&self, writer: W) -> Result<(), Box<dyn Error>> {
        Ok(self.write_le(&mut NoSeek::new(writer))?)
    }
    pub fn to_bytes(&self) -> Result<Vec<u8>, Box<dyn Error>> {
        let mut writer = Cursor::new(Vec::new());
        self.write_to(&mut writer)?;
        Ok(writer.into_inner())
    }

    pub fn get_duration(&self) -> u32 {
        self.operations()
            .fold(self.world_time(), |duration, operation| match operation {
                Operation::Sync { time_increment, .. } => duration + time_increment,
                _ => duration,
            })
    }
}
