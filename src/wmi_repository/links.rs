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

//! Join subscription endpoints within this repository only. Preserve both original
//! object paths even when a target is missing, ambiguous or uses a different key.

use super::inventory::{Kind, Record};
use super::schema::hash;
use std::collections::HashMap;

#[derive(Hash, Eq, PartialEq)]
struct Target {
    ns: String,
    class: String,
    name: String,
}

impl Target {
    fn new(ns: &str, class: &str, name: &str) -> Self {
        Self {
            ns: ns.into(),
            class: hash(class),
            name: hash(name),
        }
    }

    fn parse(ns: &str, path: &str) -> Option<Self> {
        let (left, quoted) = path.trim().split_once('=')?;
        let (scope, field) = left.trim().rsplit_once('.')?;
        if !field.eq_ignore_ascii_case("Name") {
            return None;
        }
        let (namespace, class) = if let Some((prefix, class)) = scope.split_once(':') {
            // Only a local namespace or an explicit dot server is unambiguous.
            let prefix = prefix.strip_prefix(r"\\.\").unwrap_or(prefix);
            if prefix.is_empty() || prefix.starts_with('\\') {
                return None;
            }
            (hash(prefix), class)
        } else {
            (ns.to_owned(), scope)
        };
        let mut chars = quoted.trim().chars();
        let quote = chars.next()?;
        if !matches!(quote, '"' | '\'') {
            return None;
        }
        let mut name = String::new();
        while let Some(c) = chars.next() {
            if c == quote {
                return (chars.as_str().is_empty() && !class.is_empty() && !name.is_empty())
                    .then(|| Self::new(&namespace, class, &name));
            }
            if c == '\\' {
                let escaped = chars.next()?;
                if escaped != quote && escaped != '\\' {
                    return None;
                }
                name.push(escaped);
            } else {
                name.push(c);
            }
        }
        None
    }
}

pub(super) struct Endpoint<'a> {
    pub field: &'static str,
    pub status: &'static str,
    pub target: Option<&'a Record>,
}

pub(super) struct Links<'a>(HashMap<Target, Option<&'a Record>>);

impl<'a> Links<'a> {
    pub fn new(records: &'a [Record]) -> Self {
        let mut entries = HashMap::new();
        for r in records
            .iter()
            .filter(|r| matches!(r.kind, Kind::Consumer | Kind::Filter))
        {
            if let Some(name) = r.text("Name").filter(|n| !n.is_empty()) {
                let target = Target::new(r.key.ns(), &r.class, name);
                entries
                    .entry(target)
                    .and_modify(|v| *v = None)
                    .or_insert(Some(r));
            }
        }
        Self(entries)
    }

    pub fn endpoints(&self, record: &Record) -> [Endpoint<'a>; 2] {
        [("Filter", Kind::Filter), ("Consumer", Kind::Consumer)].map(|(field, kind)| {
            let (status, target) = self.resolve(record, field, kind);
            Endpoint {
                field,
                status,
                target,
            }
        })
    }

    fn resolve(
        &self,
        record: &Record,
        field: &str,
        kind: Kind,
    ) -> (&'static str, Option<&'a Record>) {
        let Some(path) = record.text(field) else {
            return ("MissingReference", None);
        };
        let Some(target) = Target::parse(record.key.ns(), path) else {
            return ("UnsupportedReference", None);
        };
        match self.0.get(&target) {
            Some(Some(r)) if kind == r.kind => ("Resolved", Some(r)),
            Some(None) => ("Ambiguous", None),
            _ => ("Unresolved", None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn references_preserve_escapes_and_reject_remote_or_partial_names() {
        let ns = hash(r"root\subscription");
        let target = Target::new(&ns, "__EventFilter", r#"A "quoted"\name"#);
        for path in [
            r#"__eventfilter.Name="A \"quoted\"\\name""#,
            r#"\\.\ROOT\subscription:__EventFilter.NAME="A \"quoted\"\\name""#,
            r#"ROOT\SUBSCRIPTION:__EventFilter.Name='A "quoted"\\name'"#,
        ] {
            assert!(Target::parse(&ns, path).is_some_and(|t| t == target));
        }
        for path in [
            r#"\\host\root\subscription:__EventFilter.Name="A""#,
            r#"__EventFilter.Name="A",Other="B""#,
            r#"__EventFilter.Name="A"#,
            r#"__EventFilter.Name="A\oops""#,
        ] {
            assert!(Target::parse(&ns, path).is_none());
        }
    }
}
