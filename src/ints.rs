//! `aoe2rec-tools ints`: the values of the model's 64-bit integer fields, by field path.
//!
//! Walks a parsed rec with a serde serializer that keeps only statistics, so it shows
//! what a field holds without a full JSON dump: whether a u64 is a count, a timestamp or
//! two 32-bit values, and which values JavaScript numbers cannot represent (above 2^53).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::ser::{self, Serialize};

/// Above this magnitude a JavaScript number cannot represent every integer.
pub const JS_SAFE: i128 = 1 << 53;

/// How many distinct values a field keeps as examples.
const SAMPLES: usize = 8;

#[derive(Debug, Default, Clone)]
pub struct FieldStats {
    pub count: u64,
    pub min: i128,
    pub max: i128,
    /// Values whose magnitude is above 2^53.
    pub unsafe_count: u64,
    /// The smallest distinct values seen.
    pub samples: BTreeSet<i128>,
}

impl FieldStats {
    fn add(&mut self, value: i128) {
        if self.count == 0 {
            self.min = value;
            self.max = value;
        }
        self.count += 1;
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        if value.abs() > JS_SAFE {
            self.unsafe_count += 1;
        }
        self.samples.insert(value);
        if self.samples.len() > SAMPLES {
            self.samples.pop_last();
        }
    }

    pub fn merge(&mut self, other: &FieldStats) {
        if other.count == 0 {
            return;
        }
        if self.count == 0 {
            *self = other.clone();
            return;
        }
        self.count += other.count;
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
        self.unsafe_count += other.unsafe_count;
        self.samples.extend(&other.samples);
        while self.samples.len() > SAMPLES {
            self.samples.pop_last();
        }
    }
}

/// The 64-bit integer fields of `value`, by path (`.field`, `[]` for elements).
pub fn collect<T: Serialize>(value: &T) -> Result<BTreeMap<String, FieldStats>, String> {
    let mut collector = Collector::default();
    value.serialize(&mut collector).map_err(|e| e.0)?;
    Ok(collector.fields)
}

#[derive(Default)]
struct Collector {
    path: String,
    fields: BTreeMap<String, FieldStats>,
}

impl Collector {
    fn record(&mut self, value: i128) {
        self.fields.entry(self.path.clone()).or_default().add(value);
    }

    /// Serializes `value` with `segment` appended to the path.
    fn nested<T: Serialize + ?Sized>(&mut self, segment: &str, value: &T) -> Result<(), Error> {
        let len = self.path.len();
        self.path.push_str(segment);
        let result = value.serialize(&mut *self);
        self.path.truncate(len);
        result
    }
}

#[derive(Debug)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl ser::Error for Error {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Error(msg.to_string())
    }
}

impl ser::Serializer for &mut Collector {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_i64(self, v: i64) -> Result<(), Error> {
        self.record(v.into());
        Ok(())
    }
    fn serialize_u64(self, v: u64) -> Result<(), Error> {
        self.record(v.into());
        Ok(())
    }
    fn serialize_bool(self, _: bool) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_i8(self, _: i8) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_i16(self, _: i16) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_i32(self, _: i32) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_u8(self, _: u8) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_u16(self, _: u16) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_u32(self, _: u32) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_f32(self, _: f32) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_f64(self, _: f64) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_char(self, _: char) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_str(self, _: &str) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_bytes(self, _: &[u8]) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_none(self) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), Error> {
        value.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        self.nested(&format!("::{variant}"), value)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self, Error> {
        Ok(self)
    }
    fn serialize_tuple(self, _: usize) -> Result<Self, Error> {
        Ok(self)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Error> {
        Ok(self)
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self, Error> {
        self.path.push_str(&format!("::{variant}"));
        Ok(self)
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Self, Error> {
        Ok(self)
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Error> {
        Ok(self)
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self, Error> {
        self.path.push_str(&format!("::{variant}"));
        Ok(self)
    }
}

/// Removes a `::Variant` segment pushed by a tuple or struct variant.
fn pop_variant(collector: &mut Collector) {
    if let Some(at) = collector.path.rfind("::") {
        collector.path.truncate(at);
    }
}

impl ser::SerializeSeq for &mut Collector {
    type Ok = ();
    type Error = Error;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.nested("[]", value)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeTuple for &mut Collector {
    type Ok = ();
    type Error = Error;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.nested("[]", value)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeTupleStruct for &mut Collector {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.nested("[]", value)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeTupleVariant for &mut Collector {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.nested("[]", value)
    }
    fn end(self) -> Result<(), Error> {
        pop_variant(self);
        Ok(())
    }
}

impl ser::SerializeMap for &mut Collector {
    type Ok = ();
    type Error = Error;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, _: &T) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.nested("{}", value)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeStruct for &mut Collector {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        self.nested(&format!(".{key}"), value)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeStructVariant for &mut Collector {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        self.nested(&format!(".{key}"), value)
    }
    fn end(self) -> Result<(), Error> {
        pop_variant(self);
        Ok(())
    }
}
