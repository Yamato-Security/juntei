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

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_yaml_ng::{Mapping, Value};
use sigma_rust::{CorrelationEngine, Event, Rule, SigmaCorrelationRule};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};
use walkdir::WalkDir;

pub(super) struct Detection {
    pub source: String,
    pub level: String,
    /// Whether a match is an alert by itself. A rule that correlations refer to is not, unless
    /// one of them sets `generate: true`.
    pub standalone: bool,
    /// Whether a correlation refers to this rule, so its matches are kept for the correlation
    /// pass after the scan.
    pub referenced: bool,
    /// The fields those correlations group or count by. A kept match holds only these.
    pub correlation_fields: Vec<String>,
}

pub(super) struct Correlation {
    pub rule: SigmaCorrelationRule,
    pub source: String,
}

#[derive(Default)]
pub(super) struct RuleSet {
    detections: Vec<Detection>,
    pub correlations: Vec<Correlation>,
    pub engine: CorrelationEngine,
}

impl RuleSet {
    pub fn len(&self) -> usize {
        self.detections.len() + self.correlations.len()
    }

    /// Borrow the engine's rules in load order once per scan.
    pub fn detections(&self) -> Vec<(&Rule, &Detection)> {
        self.detections
            .iter()
            .enumerate()
            .map(|(i, d)| (&self.engine.base_rules[&i.to_string()], d))
            .collect()
    }
}

/// A rule file's correlation, before its references are resolved.
struct Pending {
    rule: SigmaCorrelationRule,
    source: String,
    bundled: bool,
}

macro_rules! bundled {
    ($folder:literal, $source:literal, $($name:literal),+ $(,)?) => {
        [$(($source, include_str!(concat!("rules/", $folder, "/", $name, ".yml")))),+]
    };
}

pub(super) fn load(extra: Option<&Path>) -> Result<RuleSet> {
    let mut rules = RuleSet::default();
    let mut pending = Vec::new();
    let mut ids = HashSet::new();
    let upstream = bundled!(
        "sigmahq",
        "https://github.com/SigmaHQ/sigma/tree/97a340da810a1dc0a0f937caf462c912a9923528/rules/web/webserver_generic",
        "web_f5_tm_utility_bash_api_request",
        "web_iis_tilt_shortname_scan",
        "web_java_payload_in_access_logs",
        "web_jndi_exploit",
        "web_path_traversal_exploitation_attempt",
        "web_source_code_enumeration",
        "web_sql_injection_in_access_logs",
        "web_ssti_in_access_logs",
        "web_susp_useragents",
        "web_susp_windows_path_uri",
        "web_webshell_regeorg",
        "web_win_webshells_in_access_logs",
        "web_xss_in_access_logs"
    );
    let community = bundled!(
        "community",
        "https://github.com/BLuef0x27/IIS2Bleed-Nemesiis-detection-kit/tree/c3092750cd02a2e7207a2312aff2008522d62ddf",
        "bluefox"
    );
    let iis2bleed_kit = bundled!(
        "community",
        "https://github.com/BLuef0x27/IIS2Bleed-Nemesiis-detection-kit/blob/88268efe13fc3190a711c7ef5cc1c6c15e90278f/detections/siem-edr/sigma-iis2bleed.yml",
        "iis2bleed_short_name_config",
        "iis2bleed_partial_content_noaccess"
    );
    let offseq = bundled!(
        "community",
        "https://github.com/offseq/nemesiis-check/blob/bffb494ed23cdb03e9acdf19071d47d9f28be6c2/hunt_iis_logs.py",
        "offseq_path",
        "offseq_code"
    );
    let ostmann = bundled!(
        "community",
        "https://github.com/uniqu3-us3r/Detections/tree/5e3da77cf50477ed003e4a4429e71fe3d7650a4b",
        "web_cve_2026_142748_aspnet_path_code_injection",
        "web_cve_2026_142748_winsxs_traversal"
    );
    for (source, data) in upstream
        .into_iter()
        .chain(community)
        .chain(iis2bleed_kit)
        .chain(offseq)
        .chain(ostmann)
    {
        ensure!(
            add(data, source, &mut ids, &mut rules, &mut pending, true)? == 1,
            "Invalid bundled rule at {source}"
        );
    }
    // A correlation file holds the correlation and the base rules only it uses.
    let yamato = bundled!(
        "yamato",
        "https://github.com/Yamato-Security/juntei/blob/main/src/iis/rules/yamato/iis2bleed_staging_then_partial_content.yml",
        "iis2bleed_staging_then_partial_content"
    );
    for (source, data) in yamato {
        add(data, source, &mut ids, &mut rules, &mut pending, true)?;
    }
    let mut custom = 0;
    if let Some(path) = extra {
        let mut files = Vec::new();
        if path.is_file() {
            files.push(path.to_owned());
        } else {
            for item in WalkDir::new(path).sort_by_file_name() {
                let item = item?;
                if item.file_type().is_file()
                    && item
                        .path()
                        .extension()
                        .and_then(|s| s.to_str())
                        .is_some_and(|s| matches!(s.to_ascii_lowercase().as_str(), "yaml" | "yml"))
                {
                    files.push(item.into_path());
                }
            }
        }
        for file in files {
            let name = file
                .strip_prefix(path)
                .ok()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new(file.file_name().unwrap_or_default()));
            custom += add(
                &fs::read_to_string(&file)
                    .with_context(|| format!("Reading {}", file.display()))?,
                &name.to_string_lossy(),
                &mut ids,
                &mut rules,
                &mut pending,
                false,
            )?;
        }
    }
    resolve(&mut rules, pending, &mut custom)?;
    if let Some(path) = extra {
        ensure!(
            custom > 0,
            "No applicable IIS webserver rules in {}",
            path.display()
        );
    }
    Ok(rules)
}

/// Resolve the rules whose hits need retaining and whose standalone alerts `generate`
/// controls. Use the same precedence as sigma-rust 0.7.3, including legacy titles.
/// A display title shadowed by a name or ID must not hide a standalone detection.
fn targets(bases: &[&Rule], references: &[String]) -> Option<Vec<usize>> {
    let title = |label: &str| {
        let mut hits = bases
            .iter()
            .enumerate()
            .filter(|(_, rule)| rule.title == label);
        let (i, _) = hits.next()?;
        hits.next().is_none().then_some(i)
    };
    let mut bound = HashMap::new();
    let mut legacy = Vec::new();
    for reference in references {
        let label = reference.as_str();
        if let Some(i) = bases.iter().position(|r| r.id.as_deref() == Some(label)) {
            bound.insert(i, label);
            continue;
        }
        let mut names = bases
            .iter()
            .enumerate()
            .filter_map(|(i, rule)| (rule.name.as_deref() == Some(label)).then_some(i));
        match (names.next(), names.next()) {
            (None, _) => legacy.push(label),
            (Some(i), None) => {
                bound.entry(i).or_insert(label);
            }
            (Some(_), Some(_)) => return None,
        }
    }
    // If [A, B] are titles and B is also named A, keep both title owners.
    while let Some(label) = legacy.pop() {
        let i = title(label)?;
        if let Some(&previous) = bound.get(&i) {
            if previous == label
                || bases[i].id.as_deref() == Some(previous)
                || title(previous).is_none_or(|other| other == i)
            {
                continue;
            }
            legacy.push(previous);
        }
        bound.insert(i, label);
    }
    Some(bound.into_keys().collect())
}

/// Keep the correlations whose base rules are all loaded, and mark those rules. A user rule
/// directory can hold correlations over Windows event rules, which this scan skips with their
/// base rules.
fn resolve(rules: &mut RuleSet, pending: Vec<Pending>, custom: &mut usize) -> Result<()> {
    let bases: Vec<_> = (0..rules.detections.len())
        .map(|i| &rules.engine.base_rules[&i.to_string()])
        .collect();
    let mut referenced = vec![Vec::new(); bases.len()];
    for p in pending {
        let Some(targets) = targets(&bases, &p.rule.correlation.rules).filter(|t| !t.is_empty())
        else {
            ensure!(
                !p.bundled,
                "Bundled correlation {:?} has an unknown or ambiguous base rule",
                p.rule.title
            );
            continue;
        };
        let index = rules.correlations.len();
        for t in targets {
            referenced[t].push(index);
        }
        if !p.bundled {
            *custom += 1;
        }
        rules.correlations.push(Correlation {
            rule: p.rule,
            source: p.source,
        });
    }
    // Correlation IDs are optional. Give only the engine's copy an internal index
    // so the original ID, title and source can always be exported together.
    for (i, c) in rules.correlations.iter().enumerate() {
        let mut compiled = c.rule.clone();
        compiled.id = Some(i.to_string());
        rules.engine.add_correlation_rule(compiled);
    }
    for (detection, by) in rules.detections.iter_mut().zip(referenced) {
        if by.is_empty() {
            continue;
        }
        let mut fields = Vec::new();
        for c in &by {
            let section = &rules.correlations[*c].rule.correlation;
            fields.extend(section.group_by.iter().flatten().cloned());
            fields.extend(section.condition.as_ref().and_then(|c| c.field.clone()));
            if let Some(aliases) = &section.aliases {
                fields.extend(aliases.aliases.values().flat_map(|m| m.values().cloned()));
            }
        }
        fields.sort();
        fields.dedup();
        detection.referenced = true;
        detection.correlation_fields = fields;
        detection.standalone = by
            .iter()
            .any(|c| rules.correlations[*c].rule.correlation.generate == Some(true));
    }
    Ok(())
}

/// The part of a matched event that its correlations read.
pub(super) fn correlation_event(detection: &Detection, event: &Event) -> Event {
    let mut kept = Event::new();
    for field in &detection.correlation_fields {
        if let Some(value) = event.get(field) {
            kept.insert(field.clone(), value.clone());
        }
    }
    kept
}

fn add(
    data: &str,
    source: &str,
    ids: &mut HashSet<String>,
    rules: &mut RuleSet,
    pending: &mut Vec<Pending>,
    bundled: bool,
) -> Result<usize> {
    let mut count = 0;
    for doc in serde_yaml_ng::Deserializer::from_str(data) {
        let mut doc =
            Value::deserialize(doc).with_context(|| format!("Invalid Sigma YAML in {source}"))?;
        if doc.get("correlation").is_some() {
            let rule = sigma_rust::correlation::parse_correlation_rule_from_yaml(
                &serde_yaml_ng::to_string(&doc)?,
            )
            .with_context(|| {
                format!(
                    "Cannot compile correlation rule {:?} in {source}",
                    doc["title"].as_str()
                )
            })?;
            CorrelationEngine::parse_timespan(&rule.correlation.timespan).with_context(|| {
                format!(
                    "Invalid timespan in correlation rule {:?} in {source}",
                    rule.title
                )
            })?;
            if let Some(id) = &rule.id
                && !ids.insert(id.clone())
            {
                bail!("Duplicate Sigma rule ID {id} in {source}");
            }
            pending.push(Pending {
                rule,
                source: source.to_owned(),
                bundled,
            });
            continue;
        }
        let log = &doc["logsource"];
        if log["category"].as_str() != Some("webserver")
            || log["service"]
                .as_str()
                .is_some_and(|v| !v.eq_ignore_ascii_case("iis"))
            || log["product"]
                .as_str()
                .is_some_and(|v| !matches!(v.to_ascii_lowercase().as_str(), "windows" | "iis"))
        {
            continue;
        }
        // In an access log a Sigma keyword searches the raw record. Keep field-based
        // selectors (including their modifiers) unchanged.
        if let Some(selections) = doc["detection"].as_mapping_mut() {
            for (key, s) in selections {
                if key.as_str() == Some("condition") || key.as_str() == Some("timeframe") {
                    continue;
                }
                if s.as_sequence()
                    .is_some_and(|v| !v.is_empty() && v.iter().all(|x| x.is_string()))
                {
                    let mut map = Mapping::new();
                    map.insert("IISRawRequest|contains".into(), std::mem::take(s));
                    *s = Value::Mapping(map);
                }
            }
        }
        let level = doc["level"].as_str().unwrap_or("").to_owned();
        let rule =
            sigma_rust::rule_from_yaml(&serde_yaml_ng::to_string(&doc)?).with_context(|| {
                format!(
                    "Cannot compile rule {:?} in {source}",
                    doc["title"].as_str()
                )
            })?;
        if let Some(id) = &rule.id
            && !ids.insert(id.clone())
        {
            bail!("Duplicate Sigma rule ID {id} in {source}");
        }
        // The engine needs the full namespace even for rules with no hits. Use a
        // separate storage key so a title cannot replace another rule's name or ID.
        rules
            .engine
            .add_base_rule(rules.detections.len().to_string(), rule);
        rules.detections.push(Detection {
            level,
            source: source.to_owned(),
            standalone: true,
            correlation_fields: Vec::new(),
            referenced: false,
        });
        count += 1;
    }
    Ok(count)
}
