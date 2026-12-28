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

use super::Issues;
use super::schema::{Classes, Definition, Instance, Layout, hash};
use super::store::{Key, Store};
use serde_json::Value;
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
}

impl Record {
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
    pub classes: Classes,
    pub names: HashMap<String, String>,
    pub localized: HashSet<String>,
    remaining: usize,
}

impl Inventory {
    fn store_bytes(&mut self, bytes: usize) -> Result<(), String> {
        self.remaining = self
            .remaining
            .checked_sub(bytes)
            .ok_or("decoded inventory limit exceeded")?;
        Ok(())
    }

    fn decode(
        &mut self,
        record: &mut Record,
        store: &mut Store,
        system: &str,
    ) -> Result<(), String> {
        let raw = store.read(&mut record.key)?;
        let key = &record.key;
        if key.definition() {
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
        } else {
            let layout = Layout::new(&self.classes, key.ns(), key.class(), system)?;
            record.class.clone_from(&layout.leaf().name);
            record.parent.clone_from(&layout.leaf().parent);
            let instance = layout.instance(&raw, key.class())?;
            let kind = Kind::for_layout(&layout);
            self.store_bytes(instance.footprint)?;
            record.kind = kind;
            record.data = Some(instance);
        }
        Ok(())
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
            remaining: 192 << 20,
            localized: HashSet::new(),
        };
        // Store::open sorts class definitions ahead of instances, including the
        // built-in classes shared by all namespaces.
        for key in keys {
            let mut record = Record {
                key,
                kind: Kind::Problem,
                class: String::new(),
                parent: String::new(),
                data: None,
                error: None,
            };
            if let Err(e) = inventory.decode(&mut record, store, &system) {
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
