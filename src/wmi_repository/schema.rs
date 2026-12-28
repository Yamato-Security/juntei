// Copyright (C) 2026 Shirofune Security Co., Ltd.
//
// Unless explicitly acquired and licensed from Licensor under another license, the contents of this
// file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent versions as
// allowed by the RPL, and You may not copy or use this file in either source code or executable
// form, except in compliance with the terms and conditions of the RPL.
//
// All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT WARRANTY
// OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH WARRANTIES,
// INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
// PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language governing rights
// and limitations under the RPL.

//! Decode CIM definitions before interpreting instance slots. Names, types, inheritance
//! and defaults come from this repository, not from a table of familiar consumers.

use super::store::Bytes;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};

type Result<T> = std::result::Result<T, String>;
const MAX_PROPERTIES: usize = 1024;
const MAX_NAME: usize = 2048;
const MAX_VALUE: usize = 1 << 20;
const MAX_ARRAY: usize = 65_536;
const ARRAY: u16 = 0x2000;

pub(super) fn hash(name: &str) -> String {
    use sha2::{Digest, Sha256};
    let bytes: Vec<_> = name
        .to_uppercase()
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    crate::util::hex_lower(&Sha256::digest(bytes)).to_ascii_uppercase()
}

fn utf16(raw: &[u8]) -> Result<String> {
    let units = raw
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes);
    char::decode_utf16(units)
        .collect::<std::result::Result<_, _>>()
        .map_err(|_| "invalid UTF-16".into())
}

/// The single-byte representation preserves the low byte of each character.
/// Wide strings are terminated on a code-unit boundary relative to their own start.
fn text(data: &[u8], offset: u32, limit: usize) -> Result<String> {
    let mut s = Bytes(data).at(offset)?;
    match s.byte()? {
        0 => {
            let end =
                s.0.iter()
                    .take(limit + 1)
                    .position(|c| *c == 0)
                    .ok_or("unterminated or oversized string")?;
            Ok(s.0[..end].iter().copied().map(char::from).collect())
        }
        1 => {
            let units =
                s.0.as_chunks::<2>()
                    .0
                    .iter()
                    .take(limit + 1)
                    .position(|w| *w == [0, 0])
                    .ok_or("unterminated or oversized UTF-16 string")?;
            utf16(&s.0[..units * 2])
        }
        flag => Err(format!("unsupported string encoding {flag}")),
    }
}

fn region<'a>(b: &mut Bytes<'a>) -> Result<&'a [u8]> {
    let size = b.word()? & 0x7fff_ffff;
    b.take(size as usize)
}

#[derive(Debug)]
struct Property {
    name: String,
    kind: u16,
    offset: u32,
}

pub(super) struct Definition {
    pub name: String,
    pub parent: String,
    pub written: u64,
    fields: BTreeMap<u16, Property>,
    defaults: Vec<u8>,
    data: Vec<u8>,
}

impl Definition {
    pub fn parse(raw: &[u8]) -> Result<Self> {
        let mut b = Bytes(raw);
        let n = b.count(MAX_NAME)?;
        let parent = utf16(b.take(n * 2)?)?;
        let written = u64::from_le_bytes(b.int()?);
        // The definition length includes its own size field, but excludes
        // the methods section. No property can use method bytes as data.
        let size = b.word()?.checked_sub(4).ok_or("bad class length")?;
        let mut b = Bytes(b.take(size as usize)?);
        b.byte()?; // flags
        let name_at = b.word()?;
        let fixed_size = b.word()? as usize;
        b.block()?; // second representation of the superclass name
        b.block()?; // class qualifiers
        let count = b.count(MAX_PROPERTIES)?;
        let mut refs = Bytes(b.take(count * 8)?);
        let defaults = b.take(fixed_size)?;
        let data = region(&mut b)?;
        if !b.0.is_empty() {
            return Err("inconsistent class length".into());
        }
        let name = text(data, name_at, MAX_NAME)?;
        if name.is_empty() {
            return Err("class name missing".into());
        }
        let mut fields = BTreeMap::new();
        let mut bytes = 0;
        for _ in 0..count {
            let field = match refs.word()? {
                off if off & 0x8000_0000 == 0 => text(data, off, MAX_NAME)?,
                0x8000_0001 => "PRIMARY_KEY".to_owned(),
                0x8000_0003 => "READ".to_owned(),
                0x8000_0004 => "WRITE".to_owned(),
                0x8000_0005 => "VOLATILE".to_owned(),
                0x8000_0006 => "PROVIDER".to_owned(),
                0x8000_0007 => "DYNAMIC".to_owned(),
                0x8000_000a => "TYPE".to_owned(),
                id => format!("BUILTIN_{}", id & 0x7fff_ffff),
            };
            bytes += field.len();
            if bytes > MAX_VALUE {
                return Err("property name budget exceeded".into());
            }
            let mut desc = Bytes(data).at(refs.word()?)?;
            let kind = (desc.word()? & 0x20ff) as u16;
            let index = desc.short()?;
            let offset = desc.word()?;
            if fields
                .insert(
                    index,
                    Property {
                        name: field,
                        kind,
                        offset,
                    },
                )
                .is_some()
            {
                return Err(format!("duplicate property index {index}"));
            }
        }
        Ok(Self {
            name,
            parent,
            written,
            fields,
            defaults: defaults.to_vec(),
            data: data.to_vec(),
        })
    }

    pub fn footprint(&self) -> usize {
        512 + self.name.len()
            + self.parent.len()
            + self.data.len()
            + self.defaults.len()
            + self
                .fields
                .values()
                .map(|p| p.name.len() + 128)
                .sum::<usize>()
    }

    /// Only the properties declared here. A class definition is not a live instance.
    pub fn declared(&self) -> Value {
        Value::Object(
            self.fields
                .values()
                .map(|p| {
                    let name = match p.kind & 0xff {
                        2 => "sint16",
                        3 => "sint32",
                        4 => "real32",
                        5 => "real64",
                        8 => "string",
                        11 => "boolean",
                        13 => "object",
                        16 => "sint8",
                        17 => "uint8",
                        18 => "uint16",
                        19 => "uint32",
                        20 => "sint64",
                        21 => "uint64",
                        101 => "datetime",
                        102 => "reference",
                        103 => "char16",
                        _ => {
                            return (
                                p.name.clone(),
                                Value::String(format!("CIM 0x{:04x}", p.kind)),
                            );
                        }
                    };
                    (
                        p.name.clone(),
                        Value::String(if p.kind & ARRAY != 0 {
                            format!("{name}[]")
                        } else {
                            name.into()
                        }),
                    )
                })
                .collect(),
        )
    }
}

fn width(kind: u16) -> Result<usize> {
    if kind & ARRAY != 0 {
        return Ok(4);
    }
    match kind {
        16 | 17 => Ok(1),
        2 | 11 | 18 | 103 => Ok(2),
        3 | 4 | 8 | 13 | 19 | 101 | 102 => Ok(4),
        5 | 20 | 21 => Ok(8),
        _ => Err(format!("unknown CIM type {kind}")),
    }
}

/// A data region may reference the same long string many times. Limit expanded
/// values independently of the size of the evidence record.
struct Budget(usize);

impl Budget {
    fn spend(&mut self, n: usize) -> Result<()> {
        self.0 = self
            .0
            .checked_sub(n)
            .ok_or("expanded property budget exceeded")?;
        Ok(())
    }

    fn scalar(&mut self, ty: u16, slot: &mut Bytes<'_>, region: &[u8]) -> Result<Value> {
        Ok(match ty {
            2 => i16::from_le_bytes(slot.int()?).into(),
            3 => i32::from_le_bytes(slot.int()?).into(),
            4 | 5 => {
                let value = if ty == 4 {
                    f64::from(f32::from_le_bytes(slot.int()?))
                } else {
                    f64::from_le_bytes(slot.int()?)
                };
                if !value.is_finite() {
                    return Err("non-finite real".into());
                }
                value.into()
            }
            8 | 101 | 102 => {
                let value = text(region, slot.word()?, MAX_VALUE.min(self.0))?;
                self.spend(value.len())?;
                value.into()
            }
            11 => (slot.short()? != 0).into(),
            // Embedded objects may themselves carry schemas and more objects.
            // Preserve their location in the data region without recursing, and
            // distinguish these references from numeric property values.
            13 => {
                let offset = slot.word()?;
                Bytes(region).at(offset)?.byte()?;
                self.spend(128)?;
                serde_json::json!({"CIMObjectOffset": offset})
            }
            16 => (slot.byte()? as i8).into(),
            17 => slot.byte()?.into(),
            18 => slot.short()?.into(),
            19 => slot.word()?.into(),
            20 => i64::from_le_bytes(slot.int()?).into(),
            21 => u64::from_le_bytes(slot.int()?).into(),
            103 => char::from_u32(slot.short()?.into())
                .ok_or("invalid char16")?
                .to_string()
                .into(),
            _ => return Err(format!("unknown CIM type {ty}")),
        })
    }

    fn value(&mut self, field: &Property, slots: &[u8], region: &[u8]) -> Result<Value> {
        let mut slot = Bytes(slots).at(field.offset)?;
        if field.kind & ARRAY == 0 {
            return self.scalar(field.kind, &mut slot, region);
        }
        let mut raw = Bytes(region).at(slot.word()?)?;
        let count = raw.count(MAX_ARRAY)?;
        let ty = field.kind & !ARRAY;
        let mut items = Bytes(raw.take(count * width(ty)?)?);
        self.spend(count * std::mem::size_of::<Value>())?;
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            values.push(self.scalar(ty, &mut items, region)?);
        }
        Ok(Value::Array(values))
    }
}

pub(super) type Classes = HashMap<(String, String), Definition>;

/// A class can have a namespace-local definition or inherit a system definition.
/// Keep each ancestor's own number of slots for its default-value bitmap.
pub(super) struct Layout<'a> {
    layers: Vec<(&'a Definition, usize)>,
    fields: Vec<&'a Property>,
    slot_size: usize,
    pub consumer: bool,
}

pub(super) struct Instance {
    pub properties: Map<String, Value>,
    pub times: [u64; 2],
    pub footprint: usize,
    pub issues: Vec<String>,
}

fn split_states(data: &[u8], n: usize) -> Result<(&[u8], &[u8])> {
    data.split_at_checked(n.div_ceil(4))
        .ok_or_else(|| "truncated property flags".into())
}

fn state(states: &[u8], idx: usize) -> u8 {
    (states[idx / 4] >> (2 * (idx % 4))) & 3
}

impl<'a> Layout<'a> {
    pub fn new(classes: &'a Classes, ns: &str, id: &str, system: &str) -> Result<Self> {
        let mut current = id.to_owned();
        let mut layers = Vec::new();
        let mut consumer = false;
        loop {
            if layers.len() >= 64 {
                return Err("cyclic or oversized superclass chain".into());
            }
            let definition = classes
                .get(&(ns.to_owned(), current.clone()))
                .or_else(|| classes.get(&(system.to_owned(), current.clone())))
                .ok_or_else(|| format!("no class definition for {current}"))?;
            consumer |= definition.name.eq_ignore_ascii_case("__EventConsumer");
            layers.push((definition, 0));
            if definition.parent.is_empty() {
                break;
            }
            current = hash(&definition.parent);
        }
        layers.reverse();
        let mut fields = BTreeMap::new();
        for (def, n) in &mut layers {
            fields.extend(def.fields.iter().map(|(&k, v)| (k, v)));
            *n = fields.len();
            if *n > MAX_PROPERTIES {
                return Err("too many inherited properties".into());
            }
        }
        let mut slot_size = 0;
        for (idx, (&key, p)) in fields.iter().enumerate() {
            if idx != key as usize || slot_size != p.offset as usize {
                return Err(format!("inconsistent slot layout for {}", p.name));
            }
            slot_size += width(p.kind)?;
        }
        Ok(Self {
            layers,
            fields: fields.into_values().collect(),
            slot_size,
            consumer,
        })
    }

    pub fn leaf(&self) -> &Definition {
        // new() requires at least one definition.
        self.layers.last().unwrap().0
    }

    fn default(&self, i: usize, budget: &mut Budget) -> Result<Option<Value>> {
        for (def, n) in self.layers.iter().rev() {
            if i >= *n {
                break;
            }
            let (states, slots) = split_states(&def.defaults, *n)?;
            match state(states, i) {
                0 => return budget.value(self.fields[i], slots, &def.data).map(Some),
                2 => continue,
                _ => return Ok(None),
            }
        }
        Ok(None)
    }

    pub fn instance(&self, raw: &[u8], expected: &str) -> Result<Instance> {
        let mut b = Bytes(raw);
        let header = b.take(128)?;
        if !header
            .as_chunks::<2>()
            .0
            .iter()
            .zip(expected.bytes())
            .all(|(pair, c)| *pair == [c, 0])
        {
            return Err("instance class hash disagrees with the index".into());
        }
        let times = [u64::from_le_bytes(b.int()?), u64::from_le_bytes(b.int()?)];
        let size = b.word()? as usize;
        if size != raw.len() - 144 {
            return Err("inconsistent instance length".into());
        }
        let name = b.word()?;
        b.byte()?;
        let n = self.fields.len();
        let states = b.take(n.div_ceil(4))?;
        let slots = b.take(self.slot_size)?;
        b.block()?;
        match b.byte()? {
            1 => (),
            2 => {
                let count = b.count(MAX_PROPERTIES)?;
                for _ in 0..count {
                    b.block()?;
                }
            }
            flag => return Err(format!("unknown dynamic property layout {flag}")),
        }
        let data = region(&mut b)?;
        if !text(data, name, MAX_NAME)?.eq_ignore_ascii_case(&self.leaf().name) {
            return Err("embedded class name disagrees with its definition".into());
        }

        let mut budget = Budget(4 << 20);
        let mut properties = Map::new();
        let mut issues = Vec::new();
        for (i, field) in self.fields.iter().enumerate() {
            if properties.contains_key(&field.name) {
                return Err("duplicate property name".into());
            }
            budget.spend(field.name.len() + 128)?;
            let result = match state(states, i) {
                0 => budget.value(field, slots, data).map(Some),
                2 => self.default(i, &mut budget),
                _ => Ok(None),
            };
            match result {
                Ok(Some(value)) => {
                    properties.insert(field.name.clone(), value);
                }
                Ok(None) => (),
                Err(e) if issues.len() < 8 => issues.push(format!("{}: {e}", field.name)),
                Err(_) => (),
            }
        }
        let footprint = 512 + (4 << 20) - budget.0 + issues.iter().map(String::len).sum::<usize>();
        Ok(Instance {
            properties,
            times,
            issues,
            footprint,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inherited_default_uses_the_ancestor_bitmap_and_data_region() {
        let ns = hash("root");
        let parent = Definition {
            name: "Parent".into(),
            parent: String::new(),
            written: 0,
            fields: BTreeMap::from([(
                0,
                Property {
                    name: "Name".into(),
                    kind: 8,
                    offset: 0,
                },
            )]),
            defaults: vec![0, 1, 0, 0, 0],
            data: b"x\x00Parent value\x00".to_vec(),
        };
        let child = Definition {
            name: "Child".into(),
            parent: "Parent".into(),
            written: 0,
            fields: (1..=4u16)
                .map(|i| {
                    (
                        i,
                        Property {
                            name: format!("Field{i}"),
                            kind: 19,
                            offset: u32::from(i) * 4,
                        },
                    )
                })
                .collect(),
            defaults: vec![0xfe, 0xff],
            data: Vec::new(),
        };
        let classes = Classes::from([
            ((ns.clone(), hash("Parent")), parent),
            ((ns.clone(), hash("Child")), child),
        ]);
        let layout = Layout::new(&classes, &ns, &hash("Child"), &hash("__SystemClass")).unwrap();
        assert_eq!(
            layout.default(0, &mut Budget(64)).unwrap(),
            Some("Parent value".into())
        );
        assert_eq!(layout.default(4, &mut Budget(64)).unwrap(), None);
        assert!(layout.default(0, &mut Budget(3)).is_err());
    }
}
