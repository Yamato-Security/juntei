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

//! Resolve definitions before their instances, and namespace paths before bindings.
//! All lookups and memory budgets are confined to one repository.

use super::links::Links;
use super::metadata::Metadata;
use super::schema::{Classes, Definition, Instance, Layout, hash};
use super::store::{Key, Mapping, Store};
use super::{Input, Issues};
use serde_json::Value;
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    Class,
    Namespace,
    Instance,
    Filter,
    Consumer,
    Binding,
    Problem,
}

impl Kind {
    fn for_layout(layout: &Layout<'_>) -> Self {
        let name = &layout.leaf().name;
        if name.eq_ignore_ascii_case("__NAMESPACE") {
            Self::Namespace
        } else if name.eq_ignore_ascii_case("__EventFilter") {
            Self::Filter
        } else if name.eq_ignore_ascii_case("__FilterToConsumerBinding") {
            Self::Binding
        } else if layout.consumer {
            Self::Consumer
        } else {
            Self::Instance
        }
    }
}

pub(super) struct Record {
    pub key: Key,
    pub kind: Kind,
    pub class: String,
    pub parent: String,
    pub data: Option<Instance>,
    pub error: Option<String>,
    /// An ordinary instance, decoded only when its row is written ([`Inventory::expand`]).
    pub deferred: bool,
}

impl Record {
    fn new(key: Key) -> Self {
        Self {
            key,
            kind: Kind::Problem,
            class: String::new(),
            parent: String::new(),
            data: None,
            error: None,
            deferred: false,
        }
    }

    pub fn field(&self, name: &str) -> Option<&Value> {
        let fields = &self.data.as_ref()?.properties;
        fields.get(name).or_else(|| {
            fields
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v)
        })
    }

    pub fn text(&self, name: &str) -> Option<&str> {
        self.field(name)?.as_str()
    }

    // Preserve malformed values in Name/Properties without presenting them
    // as a verified namespace path.
    pub fn namespace_component(&self) -> Option<&str> {
        self.text("Name").filter(|name| {
            !name.is_empty() && name.len() <= 512 && !name.contains(['\\', '/', ':'])
        })
    }
}

pub(super) struct Inventory {
    pub records: Vec<Record>,
    classes: Classes,
    pub names: HashMap<String, String>,
    pub localized: HashSet<String>,
    remaining: usize,
    system: String,
}

#[derive(Clone, Copy, Default)]
struct Quality {
    decoded: usize,
    problems: usize,
    bindings: usize,
    endpoints: usize,
}

impl Quality {
    // An unresolved path may be genuine. Only use links to break a tie in
    // coverage and validation, never to promote a stale or damaged copy.
    fn rank(self) -> (bool, usize, Reverse<usize>, usize, usize) {
        (
            self.problems == 0,
            self.decoded,
            Reverse(self.problems),
            self.bindings,
            self.endpoints,
        )
    }

    fn assess(inventory: &Inventory, store: &mut Store, issues: &Issues) -> Self {
        let mut score = Self {
            problems: issues.messages.len() + issues.omitted,
            ..Self::default()
        };
        let links = Links::new(&inventory.records);
        // Use the same checks as export, including ordinary instances, without
        // retaining their data or charging the selected copy's read budget twice.
        store.probe(|store| {
            for record in &inventory.records {
                let expanded;
                let record = if record.deferred {
                    expanded = inventory.expand(record, store);
                    &expanded
                } else {
                    record
                };
                if record.kind == Kind::Problem {
                    score.problems += 1;
                    continue;
                }
                score.decoded += 1;
                if !Metadata::read(record, inventory.definition(record))
                    .problems
                    .is_empty()
                {
                    score.problems += 1;
                }
                if record.kind == Kind::Binding {
                    let endpoints = links.endpoints(record);
                    let count = endpoints.iter().filter(|e| e.target.is_some()).count();
                    score.bindings += usize::from(count == endpoints.len());
                    score.endpoints += count;
                }
            }
        });
        score
    }
}

impl std::fmt::Display for Quality {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "records={}, problems={}, resolved bindings={}, resolved endpoints={}",
            self.decoded, self.problems, self.bindings, self.endpoints
        )
    }
}

struct Candidate {
    store: Store,
    inventory: Inventory,
    issues: Issues,
    quality: Quality,
}

impl Candidate {
    fn read(input: &Input, mapping: Mapping, tied: bool) -> Result<Self, String> {
        let mut issues = Issues::default();
        let (mut store, keys) = Store::open(input, mapping, &mut issues)?;
        let inventory = Inventory::read(&mut store, keys, &mut issues);
        let quality = if tied {
            Quality::assess(&inventory, &mut store, &issues)
        } else {
            // With no competing copy only the presence of a decoded record
            // matters. Every deferred instance already has a decoded class.
            Quality {
                decoded: inventory
                    .records
                    .iter()
                    .filter(|r| r.kind != Kind::Problem)
                    .count(),
                ..Quality::default()
            }
        };
        Ok(Self {
            store,
            inventory,
            issues,
            quality,
        })
    }
}

impl Inventory {
    pub fn open(input: &Input, issues: &mut Issues) -> Result<(Store, Self), String> {
        let generations = Mapping::generations(input, issues)?;
        let newest = generations.keys().next_back().copied();
        let mut best: Option<Candidate> = None;
        let mut copies = Vec::new();
        for pairs in generations.into_values().rev() {
            let tied = pairs.len() > 1;
            for mapping in pairs {
                let name = mapping.name.clone();
                let current = match Candidate::read(input, mapping, tied) {
                    Ok(current) => current,
                    Err(e) => {
                        issues.warn(format!("{name}: {e}"));
                        continue;
                    }
                };
                copies.push((name, current.store.generation, current.quality));
                if let Some(prev) = &best
                    && (current.quality.decoded == 0
                        || (prev.quality.decoded > 0
                            && current.quality.rank() <= prev.quality.rank()))
                {
                    continue;
                }
                best = Some(current);
            }
            // Even a damaged newer generation may contain recent subscriptions absent
            // from an older one. Go back only if no object can be decoded at this generation.
            if best.as_ref().is_some_and(|c| c.quality.decoded > 0) {
                break;
            }
        }
        let best =
            best.ok_or("no usable map/index pair (requires Vista or later repository format 2.2)")?;
        // Report the disagreement even if the first copy won. Never combine
        // objects or endpoints across mappings.
        for (name, generation, quality) in copies {
            if name == best.store.mapping {
                continue;
            }
            if generation != best.store.generation {
                issues.warn(format!(
                    "{name}: no objects could be decoded in generation {generation}"
                ));
            } else if quality.rank() == best.quality.rank() {
                issues.warn(format!(
                    "Conflicting maps in generation {generation} scored equally ({quality}). Kept {} before {name} in filename order.",
                    best.store.mapping
                ));
            } else {
                issues.warn(format!(
                    "Conflicting maps in generation {generation}. Selected {} ({}) over {name} ({quality}).",
                    best.store.mapping, best.quality
                ));
            }
        }
        if Some(best.store.generation) != newest {
            issues.add(format!(
                "using older mapping generation {}",
                best.store.generation
            ));
        }
        for message in best.issues.messages {
            issues.add(message);
        }
        issues.omitted += best.issues.omitted;
        Ok((best.store, best.inventory))
    }

    pub fn definition(&self, record: &Record) -> Option<&Definition> {
        let key = &record.key;
        (record.kind == Kind::Class).then(|| &self.classes[&(key.ns().into(), key.class().into())])
    }

    fn store_bytes(&mut self, bytes: usize) -> Result<(), String> {
        self.remaining = self
            .remaining
            .checked_sub(bytes)
            .ok_or("decoded inventory limit exceeded")?;
        Ok(())
    }

    fn class(&mut self, record: &mut Record, store: &mut Store) -> Result<(), String> {
        let raw = store.read(&mut record.key)?;
        let key = &record.key;
        let definition = Definition::parse(&raw)?;
        if hash(&definition.name) != key.class() {
            return Err("class name hash disagrees with the index".into());
        }
        let id = (key.ns().to_owned(), key.class().to_owned());
        if self.classes.contains_key(&id) {
            return Err("duplicate class definition".into());
        }
        self.store_bytes(definition.footprint())?;
        record.class.clone_from(&definition.name);
        record.parent.clone_from(&definition.parent);
        self.classes.insert(id, definition);
        record.kind = Kind::Class;
        Ok(())
    }

    /// Decode an instance and return its decoded size. The caller decides whether to keep it.
    fn instance(&self, record: &mut Record, store: &mut Store) -> Result<usize, String> {
        let raw = store.read(&mut record.key)?;
        let key = &record.key;
        let layout = Layout::new(&self.classes, key.ns(), key.class(), &self.system)?;
        record.class.clone_from(&layout.leaf().name);
        record.parent.clone_from(&layout.leaf().parent);
        let instance = layout.instance(&raw, key.class())?;
        record.kind = Kind::for_layout(&layout);
        let footprint = instance.footprint;
        record.data = Some(instance);
        Ok(footprint)
    }

    /// Namespace paths and subscription links need only namespace, filter, consumer and
    /// binding instances, which are few. Every other instance waits until its row is written,
    /// so a large repository can't exhaust the decoded budget before subscriptions are read.
    fn ordinary(&self, key: &Key) -> bool {
        Layout::new(&self.classes, key.ns(), key.class(), &self.system)
            .is_ok_and(|layout| Kind::for_layout(&layout) == Kind::Instance)
    }

    /// Decode a deferred instance for its row. Nothing is kept afterwards.
    pub fn expand(&self, record: &Record, store: &mut Store) -> Record {
        let mut expanded = Record::new(record.key.clone());
        if let Err(e) = self.instance(&mut expanded, store) {
            expanded.error = Some(e);
        }
        expanded
    }

    pub fn read(store: &mut Store, keys: Vec<Key>, issues: &mut Issues) -> Self {
        let system = hash("__SystemClass");
        let mut inventory = Self {
            classes: Classes::new(),
            records: Vec::with_capacity(keys.len()),
            names: HashMap::from([
                (system.clone(), "__SystemClass".into()),
                (hash("root"), "root".into()),
            ]),
            remaining: store.limits.retained,
            localized: HashSet::new(),
            system,
        };
        // Store::open sorts class definitions ahead of instances, including the
        // built-in classes shared by all namespaces.
        for key in keys {
            let mut record = Record::new(key);
            let result = if record.key.definition() {
                inventory.class(&mut record, store)
            } else if inventory.ordinary(&record.key) {
                record.kind = Kind::Instance;
                record.deferred = true;
                Ok(())
            } else {
                match inventory.instance(&mut record, store) {
                    Ok(footprint) => inventory.store_bytes(footprint).inspect_err(|_| {
                        record.kind = Kind::Problem;
                        record.data = None;
                    }),
                    Err(e) => Err(e),
                }
            };
            if let Err(e) = result {
                record.error = Some(e);
            }
            let bytes = record.class.len()
                + record.parent.len()
                + record.error.as_ref().map_or(0, String::len);
            if inventory.store_bytes(bytes).is_err() {
                issues.add("decoded inventory limit reached, remaining objects omitted");
                break;
            }
            inventory.records.push(record);
        }
        inventory.namespaces(issues);
        inventory
    }

    /// Namespaces are stored as digests, not paths. Starting from root, an
    /// indexed __NAMESPACE.Name gives the next component. Never infer a missing
    /// branch from a filter's event namespace (which can be different).
    fn namespaces(&mut self, issues: &mut Issues) {
        let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
        for record in self.records.iter().filter(|r| r.kind == Kind::Namespace) {
            match record.namespace_component() {
                Some(name) => {
                    children.entry(record.key.ns()).or_default().push(name);
                }
                _ => issues.add(format!(
                    "invalid __NAMESPACE name at {}",
                    record.key.record_id()
                )),
            }
        }
        let mut todo = vec![hash("root")];
        let mut budget = 16usize << 20;
        while let Some(parent) = todo.pop() {
            let Some(names) = children.remove(parent.as_str()) else {
                continue;
            };
            for name in names {
                let full = format!("{}\\{}", self.names[&parent], name);
                if full.len() > 2048 || full.matches('\\').count() > 64 {
                    issues.add("namespace path limit exceeded");
                    continue;
                }
                let Some(left) = budget.checked_sub(full.len() + 128) else {
                    issues.add("namespace inventory limit reached");
                    return;
                };
                budget = left;
                let digest = hash(&full);
                self.names.entry(digest).or_insert_with_key(|ns| {
                    todo.push(ns.clone());
                    full
                });
            }
        }
        let mut missing: BTreeSet<_> = self
            .records
            .iter()
            .map(|r| r.key.ns())
            .filter(|ns| !self.names.contains_key(*ns))
            .collect();
        if missing.is_empty() {
            return;
        }

        // A translated namespace (e.g. MS_409) can retain indexed classes even
        // when its parent's index has no __NAMESPACE record for it. Reuse only
        // locale components actually present in this copy. Require the complete
        // path's index identity and label this basis separately. Do not create
        // a synthetic __NAMESPACE row.
        let locales: BTreeSet<_> = self
            .records
            .iter()
            .filter(|r| r.kind == Kind::Namespace)
            .filter_map(|r| r.text("Name"))
            .filter(|n| {
                (4..=11).contains(&n.len())
                    && n.get(..3).is_some_and(|s| s.eq_ignore_ascii_case("ms_"))
                    && n[3..].bytes().all(|b| b.is_ascii_hexdigit())
            })
            .map(str::to_ascii_uppercase)
            .collect();
        let parents: BTreeSet<_> = self.names.values().filter(|s| s.len() < 2036).collect();
        let mut verified = Vec::new();
        for (parent, locale) in parents
            .iter()
            .flat_map(|p| locales.iter().map(move |l| (p, l)))
            .take(4096)
        {
            if missing.is_empty() {
                break;
            }
            let path = format!(r"{parent}\{locale}");
            let ns = hash(&path);
            if missing.remove(ns.as_str()) {
                verified.push((ns, path));
            }
        }
        for (ns, path) in verified {
            self.localized.insert(ns.clone());
            self.names.insert(ns, path);
        }
        for ns in missing {
            issues.add(format!("unresolved namespace NS_{ns}"));
        }
    }
}
