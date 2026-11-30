use binrw::binrw;
use serde::Serialize;

/// A one-byte flag. The raw byte is kept so values other than 0 and 1 round-trip;
/// it reads as true only for 1.
#[binrw]
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Bool {
    pub raw: u8,
}

impl Bool {
    pub fn value(self) -> bool {
        self.raw == 1
    }
}

impl std::fmt::Debug for Bool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.raw {
            0 | 1 => write!(f, "{}", self.value()),
            raw => write!(f, "Bool({raw})"),
        }
    }
}

impl Serialize for Bool {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_bool(self.value())
    }
}

impl From<bool> for Bool {
    fn from(value: bool) -> Self {
        Bool {
            raw: u8::from(value),
        }
    }
}

impl From<Bool> for bool {
    fn from(value: Bool) -> Self {
        value.value()
    }
}
