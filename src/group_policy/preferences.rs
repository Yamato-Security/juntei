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

//! MS-GPPREF. Preserve targeting and nested settings, including task actions.
//! Never resolve entities, request external resources or display cpassword.
use super::{files::Source, invalid};
use chrono::NaiveDateTime;
use quick_xml::{Reader, escape::unescape, events::Event};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io;

#[derive(Default, Serialize)]
#[serde(rename_all = "PascalCase")]
struct Node {
    tag: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    attributes: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    children: Vec<Node>,
}

fn sensitive(name: &str) -> bool {
    matches!(
        name.rsplit(':')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "cpassword" | "password"
    )
}

impl Node {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
    fn nested(&self, tag: &str) -> Option<&Self> {
        if self.tag.eq_ignore_ascii_case(tag) {
            Some(self)
        } else {
            self.children.iter().find_map(|c| c.nested(tag))
        }
    }
}

fn parse(input: &str) -> io::Result<Node> {
    let mut reader = Reader::from_str(input);
    reader.config_mut().expand_empty_elements = true;
    let mut stack = vec![Node::default()];
    let mut nodes = 0;
    loop {
        let event = reader
            .read_event()
            .map_err(|_| invalid("Malformed policy XML"))?;
        let node = stack.last_mut().unwrap();
        match event {
            Event::DocType(_) => {
                return Err(invalid("DTD declarations are not allowed in policy XML"));
            }
            Event::Start(e) => {
                nodes += 1;
                if stack.len() > 48 || nodes > 100_000 {
                    return Err(invalid("Policy XML exceeds 48 levels or 100,000 elements"));
                }
                let tag = e.local_name().as_ref().to_owned();
                let mut item = Node {
                    tag,
                    ..Node::default()
                };
                for a in e.attributes() {
                    let a = a.map_err(|_| invalid("Malformed XML attribute"))?;
                    let k = a.key.as_ref();
                    if item.attributes.len() >= 256 {
                        return Err(invalid("Too many attributes on preference item"));
                    }
                    // An empty cpassword holds no secret; keep it empty so that a present
                    // password stays distinguishable from none.
                    let v = if sensitive(k) && !a.value.is_empty() {
                        "[redacted]".to_owned()
                    } else if sensitive(k) {
                        String::new()
                    } else {
                        unescape(&a.value)
                            .map_err(|_| invalid("Invalid XML attribute reference"))?
                            .into_owned()
                    };
                    item.attributes.insert(k.to_owned(), v);
                }
                stack.push(item);
            }
            Event::Text(t) => node.text.push_str(&t.into_inner()),
            Event::CData(t) => node.text.push_str(&t.into_inner()),
            Event::GeneralRef(t) => node.text.push_str(
                &unescape(&format!("&{};", t.as_ref()))
                    .map_err(|_| invalid("Invalid XML reference"))?,
            ),
            Event::End(_) => {
                if stack.len() < 2 {
                    return Err(invalid("Unmatched closing element"));
                }
                let mut item = stack.pop().unwrap();
                if sensitive(&item.tag) {
                    item.attributes.clear();
                    item.children.clear();
                    item.text = "[redacted]".to_owned();
                } else if item.text.trim().is_empty() {
                    item.text.clear();
                }
                stack.last_mut().unwrap().children.push(item);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if stack.len() != 1 || stack[0].children.len() != 1 || !stack[0].text.trim().is_empty() {
        return Err(invalid("Expected one complete policy XML document"));
    }
    Ok(stack[0].children.pop().unwrap())
}

fn preference(item: &Node, props: &Node, order: usize) -> Value {
    let changed = item
        .attr("changed")
        .and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").ok())
        .map(|dt| dt.format("%Y-%m-%dT%H:%M:%SZ").to_string());
    let problem = (changed.is_none() && item.attr("changed").is_some())
        .then_some("Invalid preference edit time");
    let action = props.attr("action").map(|s| match s {
        "C" => "Create",
        "U" => "Update",
        "R" => "Replace",
        "D" => "Delete",
        other => other,
    });
    let key = props.attr("key").map(|key| match props.attr("hive") {
        Some(hive) => format!(r"{hive}\{key}"),
        None => key.to_owned(),
    });
    let exec = props.nested("Exec");
    let command = props
        .attr("appName")
        .or_else(|| exec?.nested("Command").map(|v| v.text.as_str()));
    let parameters = props
        .attr("args")
        .or_else(|| exec?.nested("Arguments").map(|v| v.text.as_str()));
    let target = props
        .attr("value")
        .or_else(|| props.attr("path"))
        .or_else(|| props.attr("targetPath"))
        .or_else(|| props.attr("groupName"));
    json!({
        "Section": item.tag,
        "Order": order,
        "Name": item.attr("name").or_else(|| props.attr("name")),
        "Action": action,
        "KeyPath": key,
        "ValueName": props.attr("key").and_then(|_| props.attr("name")),
        "ValueType": props.attr("type"),
        "ValueData": target,
        "Command": command,
        "Parameters": parameters,
        "ItemUID": item.attr("uid"),
        "Changed": changed,
        "Disabled": item.attr("disabled"),
        "Raw": item,
        "Problems": problem.into_iter().collect::<Vec<_>>()
    })
}

fn items(node: &Node, source: &mut Source<'_>, order: usize) -> io::Result<usize> {
    if let Some(props) = node
        .children
        .iter()
        .find(|c| c.tag.eq_ignore_ascii_case("Properties"))
    {
        source.emit("Preference", preference(node, props, order))?;
        return Ok(1);
    }
    // Collections can themselves be nested. Do not duplicate their children's settings.
    let mut n = 0;
    for child in &node.children {
        n += items(child, source, order + n)?;
    }
    if n == 0 && node.attr("uid").is_some() {
        source.emit("Preference", preference(node, node, order))?;
        n = 1;
    }
    Ok(n)
}

pub(super) fn read(text: &str, comments: bool, source: &mut Source<'_>) -> io::Result<()> {
    let root = parse(text)?;
    if comments {
        if root.tag != "policyComments" {
            return Err(invalid("Expected policyComments XML"));
        }
        return source.emit("PolicyComment", json!({"Section":root.tag,"Raw":root}));
    }
    if items(&root, source, 0)? == 0 && root.attr("clsid").is_none() {
        return Err(invalid("No Group Policy preference items in XML"));
    }
    Ok(())
}
