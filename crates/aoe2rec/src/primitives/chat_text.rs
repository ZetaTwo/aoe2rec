use std::borrow::Cow;

use binrw::binrw;
use serde::{Serialize, Serializer};

/// The text of a chat operation: a u32 length, then that many bytes of JSON (`player`,
/// `channel`, `message`, `tauntNumber`, `messageAGP`, from 64 `destinationMap`).
///
/// The text is UTF-8, except that before save version 68 a message rewritten by the
/// profanity filter (`####`) can be in Windows-1252, the code page of the recording
/// client. In the corpus: 4 of 270000 chat messages, all censored, all 63.0 or 67.2,
/// while the same players' other messages are UTF-8; censored messages with non-ASCII
/// text in 68.0 are UTF-8. Nothing in the operation marks the encoding, so the bytes are
/// kept as read and [`ChatText::text`] decodes them.
#[binrw]
#[derive(Clone, Default, PartialEq, Eq)]
#[brw(little)]
#[br(import(major: u16))]
pub struct ChatText {
    #[br(temp)]
    #[bw(try_calc = u32::try_from(bytes.len()))]
    len: u32,
    /// The bytes, as read.
    #[br(count = len)]
    pub bytes: Vec<u8>,
    /// Whether text that is not UTF-8 is read as Windows-1252 (save versions before 68).
    #[br(calc = major < 68)]
    #[bw(ignore)]
    pub windows_1252_fallback: bool,
}

impl ChatText {
    /// The text: UTF-8, or else Windows-1252 before save version 68, or else UTF-8 with
    /// the invalid bytes replaced.
    pub fn text(&self) -> Cow<'_, str> {
        match std::str::from_utf8(&self.bytes) {
            Ok(text) => Cow::Borrowed(text),
            Err(_) if self.windows_1252_fallback => Cow::Owned(windows_1252(&self.bytes)),
            Err(_) => String::from_utf8_lossy(&self.bytes),
        }
    }
}

impl From<String> for ChatText {
    fn from(text: String) -> Self {
        Self {
            bytes: text.into_bytes(),
            windows_1252_fallback: false,
        }
    }
}

impl std::fmt::Debug for ChatText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.text())
    }
}

impl Serialize for ChatText {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text())
    }
}

/// Windows-1252 bytes 0x80 to 0x9f; the bytes it leaves undefined map to the C1 controls
/// (as in the WHATWG encoding standard). Every other byte is the code point of its value.
const WINDOWS_1252_80_9F: [char; 32] = [
    '\u{20ac}', '\u{81}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8d}', '\u{17d}', '\u{8f}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{9d}', '\u{17e}', '\u{178}',
];

fn windows_1252(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9f => WINDOWS_1252_80_9F[usize::from(b - 0x80)],
            _ => char::from(b),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use binrw::BinRead;

    fn read(bytes: &[u8], major: u16) -> ChatText {
        let mut data = u32::try_from(bytes.len()).unwrap().to_le_bytes().to_vec();
        data.extend_from_slice(bytes);
        ChatText::read_args(&mut binrw::io::Cursor::new(data), (major,)).unwrap()
    }

    #[test]
    fn it_decodes_utf8_in_every_version() {
        for major in [63, 67, 68] {
            assert_eq!(read("säga".as_bytes(), major).text(), "säga");
        }
    }

    #[test]
    fn it_falls_back_to_windows_1252_before_68() {
        // From a 63.0 rec in the corpus.
        let bytes = b"s\xe5 k\xf6r \x80";
        assert_eq!(read(bytes, 67).text(), "så kör €");
        assert_eq!(read(bytes, 68).text(), "s\u{fffd} k\u{fffd}r \u{fffd}");
    }
}
