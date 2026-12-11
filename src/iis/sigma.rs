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
use std::{collections::HashSet, fs, path::Path};
use walkdir::WalkDir;

pub(super) struct Detection {
    pub rule: Rule,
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
    /// An engine holding only this rule, so each result belongs to it.
    pub engine: CorrelationEngine,
    pub source: String,
}

#[derive(Default)]
pub(super) struct RuleSet {
    pub detections: Vec<Detection>,
    pub correlations: Vec<Correlation>,
}

impl RuleSet {
    pub fn len(&self) -> usize {
        self.detections.len() + self.correlations.len()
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
    let mut rules = Vec::new();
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
    let correlations = resolve(&mut rules, pending, &mut custom)?;
    if let Some(path) = extra {
        ensure!(
            custom > 0,
            "No applicable IIS webserver rules in {}",
            path.display()
        );
    }
    Ok(RuleSet {
        detections: rules,
        correlations,
    })
}

/// Whether `reference`, an entry of a correlation's `rules` list, refers to `rule`. The Sigma
/// specification uses the rule's `name` or `id`; sigma-rust also accepts the title.
fn refers_to(reference: &str, rule: &Rule) -> bool {
    [
        rule.name.as_deref(),
        rule.id.as_deref(),
        Some(rule.title.as_str()),
    ]
    .into_iter()
    .flatten()
    .any(|key| key == reference)
}

/// Keep the correlations whose base rules are all loaded, and mark those rules. A user rule
/// directory can hold correlations over Windows event rules, which this scan skips with their
/// base rules.
fn resolve(
    rules: &mut [Detection],
    pending: Vec<Pending>,
    custom: &mut usize,
) -> Result<Vec<Correlation>> {
    let mut correlations = Vec::new();
    let mut referenced = vec![Vec::new(); rules.len()];
    for p in pending {
        let mut targets = Vec::new();
        for reference in &p.rule.correlation.rules {
            let found: Vec<_> = rules
                .iter()
                .enumerate()
                .filter(|(_, d)| refers_to(reference, &d.rule))
                .map(|(i, _)| i)
                .collect();
            if found.is_empty() {
                ensure!(
                    !p.bundled,
                    "Bundled correlation {:?} refers to an unknown rule {reference:?}",
                    p.rule.title
                );
                targets.clear();
                break;
            }
            targets.extend(found);
        }
        if targets.is_empty() {
            continue;
        }
        let index = correlations.len();
        for t in targets {
            referenced[t].push(index);
        }
        if !p.bundled {
            *custom += 1;
        }
        let mut engine = CorrelationEngine::new();
        engine.add_correlation_rule(p.rule.clone());
        correlations.push(Correlation {
            rule: p.rule,
            engine,
            source: p.source,
        });
    }
    for (detection, by) in rules.iter_mut().zip(referenced) {
        if by.is_empty() {
            continue;
        }
        let mut fields = Vec::new();
        for c in &by {
            let section = &correlations[*c].rule.correlation;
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
            .any(|c| correlations[*c].rule.correlation.generate == Some(true));
    }
    Ok(correlations)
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
    rules: &mut Vec<Detection>,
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
        rules.push(Detection {
            rule,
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
