//! The value shapes of the world layout, ported from genie-save's
//! `src/layout_shapes.rs` (GPL-3.0) without `Unsupported`, which the layout does not use.
//! Each writes back the bytes it read: a length is the length of what follows.

// binrw's expansion of the lengths' `try_calc` casts and qualifies; the code is the macro's
#![allow(trivial_casts, unused_qualifications)]

use binrw::io::{Read, Seek, Write};
use binrw::{binrw, BinRead, BinResult, BinWrite, Endian};
use serde::{Serialize, Serializer};
use std::borrow::Cow;
use std::ops::Deref;

/// A u16 length, then that many bytes (158041: `0x140933990`, `SRead<short> &requiredBufSize`).
#[binrw]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[brw(little)]
pub struct LenString16 {
    #[br(temp)]
    #[bw(try_calc = u16::try_from(bytes.len()))]
    len: u16,
    /// The bytes.
    #[br(count = len)]
    pub bytes: Vec<u8>,
}

/// A u32 length, then that many bytes (158041: `0x140932fa0`, `SRead<unsigned int> &requiredBufSize`).
#[binrw]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[brw(little)]
pub struct LenString32 {
    #[br(temp)]
    #[bw(try_calc = u32::try_from(bytes.len()))]
    len: u32,
    /// The bytes.
    #[br(count = len)]
    pub bytes: Vec<u8>,
}

/// A string behind the signature `0x0a60` (158041: `0x140932010`, `strings.cpp`).
///
/// Two u16, the signature `&theSig` and the length `&theLen`, then that many bytes. The game takes
/// the pair in either order: when the first is not the signature but the second is, the first is
/// the length.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SigString {
    /// The length came first and the signature second.
    pub swapped: bool,
    /// The bytes.
    pub bytes: Vec<u8>,
}

/// The signature of a [`SigString`].
pub const STRING_SIGNATURE: u16 = 0x0a60;

impl BinRead for SigString {
    type Args<'args> = ();

    fn read_options<R: Read + Seek>(reader: &mut R, endian: Endian, (): ()) -> BinResult<Self> {
        let pos = reader.stream_position()?;
        let first = u16::read_options(reader, endian, ())?;
        let second = u16::read_options(reader, endian, ())?;
        let (swapped, len) = if first == STRING_SIGNATURE {
            (false, second)
        } else if second == STRING_SIGNATURE {
            (true, first)
        } else {
            return Err(binrw::Error::BadMagic {
                pos,
                found: Box::new([first, second]),
            });
        };
        let args = binrw::VecArgs::builder().count(len as usize).finalize();
        Ok(Self {
            swapped,
            bytes: Vec::<u8>::read_options(reader, endian, args)?,
        })
    }
}

impl BinWrite for SigString {
    type Args<'args> = ();

    fn write_options<W: Write + Seek>(
        &self,
        writer: &mut W,
        endian: Endian,
        (): (),
    ) -> BinResult<()> {
        let len =
            u16::try_from(self.bytes.len()).map_err(|try_from_int_error| binrw::Error::Custom {
                pos: writer.stream_position().unwrap_or_default(),
                err: Box::new(try_from_int_error),
            })?;
        let pair = if self.swapped {
            [len, STRING_SIGNATURE]
        } else {
            [STRING_SIGNATURE, len]
        };
        pair.write_options(writer, endian, ())?;
        self.bytes.write_options(writer, endian, ())
    }
}

/// A NUL-terminated string behind a length that leaves out the NUL (158041: the length,
/// then helper `0x14092a340` reading length + 1 bytes). `$read` says when the bytes are
/// there at all; written, the length is the text's.
macro_rules! nul_string {
    ($(#[$doc:meta])* $name:ident, $len:ty, |$n:ident| $read:expr) => {
        $(#[$doc])*
        #[binrw]
        #[derive(Debug, Clone, PartialEq, Eq, Default)]
        #[brw(little)]
        pub struct $name {
            #[br(temp)]
            #[bw(try_calc = <$len>::try_from(bytes.len()))]
            len: $len,
            /// The text, without the NUL.
            #[br(if({ let $n = len; $read }), count = len)]
            pub bytes: Vec<u8>,
            #[br(temp, if({ let $n = len; $read }), assert(nul.unwrap_or(0) == 0, "string not NUL-terminated"))]
            #[bw(calc = { let $n = bytes.len(); $read }.then_some(0))]
            nul: Option<u8>,
        }

        impl $name {
            /// The text, invalid UTF-8 replaced.
            pub fn text(&self) -> Cow<'_, str> {
                text(&self.bytes)
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.text())
            }
        }
    };
}

nul_string!(
    /// A u8 length, then that many bytes and a NUL, also for an empty text (`AiRule`).
    NulString8,
    u8,
    |n| {
        let _ = n;
        true
    }
);
nul_string!(
    /// A u32 length, then that many bytes and a NUL; nothing more when it is 0 (`BxsSymbol`).
    NulString32,
    u32,
    |n| n > 0
);
nul_string!(
    /// An i32 length, then that many bytes and a NUL; nothing more when it is not positive
    /// (`XsFileEntry`).
    NulStringI32,
    i32,
    |n| n > 0
);

/// A u32 count, then that many values (158041: `0x140d46ce0`, a `vector<int64_t>`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LenVec32<T>(pub Vec<T>);

impl<T> BinRead for LenVec32<T>
where
    T: for<'args> BinRead<Args<'args> = ()> + 'static,
{
    type Args<'args> = ();

    fn read_options<R: Read + Seek>(reader: &mut R, endian: Endian, (): ()) -> BinResult<Self> {
        let count = u32::read_options(reader, endian, ())?;
        let args = binrw::VecArgs::builder().count(count as usize).finalize();
        Ok(Self(Vec::<T>::read_options(reader, endian, args)?))
    }
}

impl<T> BinWrite for LenVec32<T>
where
    T: for<'args> BinWrite<Args<'args> = ()> + 'static,
{
    type Args<'args> = ();

    fn write_options<W: Write + Seek>(
        &self,
        writer: &mut W,
        endian: Endian,
        (): (),
    ) -> BinResult<()> {
        let count =
            u32::try_from(self.0.len()).map_err(|try_from_int_error| binrw::Error::Custom {
                pos: writer.stream_position().unwrap_or_default(),
                err: Box::new(try_from_int_error),
            })?;
        count.write_options(writer, endian, ())?;
        self.0.write_options(writer, endian, ())
    }
}

/// A value with the stream position it was read at.
///
/// The reader reports where the save's sections start (aoe2de-exe-re `layout`, overlay
/// `positioned`). Writes the value only. binrw's own `PosValue` compares only with the bare
/// value, so a struct holding it cannot derive `PartialEq`. Its default is the value's at
/// position 0 (for a test's save parts).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Positioned<T> {
    /// The stream position.
    pub pos: u64,
    /// The value.
    pub val: T,
}

impl<T> Deref for Positioned<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.val
    }
}

impl<T: BinRead> BinRead for Positioned<T> {
    type Args<'args> = T::Args<'args>;

    fn read_options<R: Read + Seek>(
        reader: &mut R,
        endian: Endian,
        args: Self::Args<'_>,
    ) -> BinResult<Self> {
        let pos = reader.stream_position()?;
        Ok(Self {
            pos,
            val: T::read_options(reader, endian, args)?,
        })
    }
}

impl<T: BinWrite> BinWrite for Positioned<T> {
    type Args<'args> = T::Args<'args>;

    fn write_options<W: Write + Seek>(
        &self,
        writer: &mut W,
        endian: Endian,
        args: Self::Args<'_>,
    ) -> BinResult<()> {
        self.val.write_options(writer, endian, args)
    }
}

/// Bytes that hold text, as a string (invalid UTF-8 replaced).
fn text(bytes: &[u8]) -> Cow<'_, str> {
    String::from_utf8_lossy(bytes)
}

/// A fixed-size buffer holding NUL-terminated text, as the text before the first NUL (invalid
/// UTF-8 replaced).
pub fn buffer_text(bytes: &[u8]) -> Cow<'_, str> {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    text(&bytes[..end])
}

/// Serializes a fixed-size text buffer as its [`buffer_text`].
pub(super) fn serialize_buffer_text<S: Serializer, B: AsRef<[u8]>>(
    bytes: &B,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&buffer_text(bytes.as_ref()))
}

impl LenString16 {
    /// The text, invalid UTF-8 replaced.
    pub fn text(&self) -> Cow<'_, str> {
        text(&self.bytes)
    }
}

impl LenString32 {
    /// The text, invalid UTF-8 replaced.
    pub fn text(&self) -> Cow<'_, str> {
        text(&self.bytes)
    }
}

impl SigString {
    /// The text, invalid UTF-8 replaced.
    pub fn text(&self) -> Cow<'_, str> {
        text(&self.bytes)
    }
}

impl Serialize for LenString16 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text())
    }
}

impl Serialize for LenString32 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text())
    }
}

impl Serialize for SigString {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text())
    }
}

impl<T: Serialize> Serialize for LenVec32<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

/// Serializes the value only; the position is for diagnostics.
impl<T: Serialize> Serialize for Positioned<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.val.serialize(serializer)
    }
}

/// Serializes a byte array longer than serde's 32 elements.
pub(super) fn serialize_array<S: Serializer, const N: usize>(
    bytes: &[u8; N],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(bytes)
}

/// Serializes an optional byte array longer than serde's 32 elements.
pub(super) fn serialize_option_array<S: Serializer, const N: usize>(
    bytes: &Option<[u8; N]>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match bytes {
        Some(bytes) => serializer.collect_seq(bytes),
        None => serializer.serialize_none(),
    }
}

/// Serializes a list of byte arrays longer than serde's 32 elements.
pub(super) fn serialize_array_vec<S: Serializer, const N: usize>(
    arrays: &[[u8; N]],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(arrays.iter().map(|bytes| bytes.as_slice()))
}
