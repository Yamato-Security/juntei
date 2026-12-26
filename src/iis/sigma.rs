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
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_yaml_ng::{Mapping, Value};
use sigma_rust::{
    CorrelationEngine, Event, Rule, SigmaCorrelationRule, TimestampedEvent,
    correlation::CorrelationType,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fs,
    path::Path,
};
use walkdir::WalkDir;

pub(crate) const REQUEST_ID: &str = "JunteiKeptRow";
pub(crate) const LOG_SCOPE: &str = "IISLogScope";
const PATH_CHANGE_RULE: &str = "ffcfa544-e915-426e-8b4d-66af80b131f3";

/// Keep the recorded W3C fields intact. The built-in correlation needs an
/// identity even for the common layouts that omit server or site names.
pub(super) fn log_scope(
    record: &super::w3c::Record<'_>,
    computer: Option<&str>,
    folder_site: Option<&str>,
    relative: &Path,
) -> Result<Option<String>> {
    let recorded_site = record.get("s-sitename");
    let site = if recorded_site.is_empty() {
        folder_site.unwrap_or_default()
    } else {
        recorded_site
    };
    // W3SVC without a numeric suffix is a central log, not one site's ID.
    let unknown_site = site.is_empty() || site.eq_ignore_ascii_case("W3SVC");
    // An unnumbered W3SVC directory is shared by every site. Omit the
    // grouping key when the central log cannot identify this request's site.
    if unknown_site && (folder_site.is_some() || record.fields.contains_key("s-sitename")) {
        return Ok(None);
    }
    let server_ip = record.get("s-ip");
    let host = record.get("cs-host");
    let binding = unknown_site.then(|| {
        let host = if host.is_empty() {
            record.get("cs(host)")
        } else {
            host
        };
        (host.to_ascii_lowercase(), record.get("s-port"))
    });
    // A shared server address or a repeated W3SVC1 folder name is insufficient
    // to join different evidence trees. Keep rotated files in one folder together.
    let folder = (computer.is_none() || unknown_site)
        .then(|| super::source_label(relative.parent().unwrap_or(Path::new(""))));
    Ok(Some(serde_json::to_string(&(
        computer.map(str::to_ascii_lowercase),
        server_ip.to_ascii_lowercase(),
        site.to_ascii_lowercase(),
        binding,
        folder,
    ))?))
}

pub(crate) struct Detection {
    pub source: String,
    pub level: String,
    /// The one access log server (`apache`, `nginx` or `tomcat`) the rule's logsource names.
    /// IIS scans never set it.
    pub server: Option<String>,
    /// Whether a match is an alert by itself. A rule that correlations refer to is not, unless
    /// one of them sets `generate: true`.
    pub standalone: bool,
    /// Whether a correlation refers to this rule, so its matches are kept for the correlation
    /// pass after the scan.
    pub referenced: bool,
    /// Whether an active user-supplied correlation refers to this base rule.
    pub used_by_custom_correlation: bool,
    /// The fields those correlations group or count by. A kept match holds only these.
    pub correlation_fields: Vec<String>,
}

/// Report only matches of base rules referenced by active custom correlations. Count
/// each base-rule hit once even if several correlations refer to that rule.
#[derive(Default)]
pub(crate) struct HttpErrorExclusions {
    matches: u64,
    suppressed: u64,
}

impl HttpErrorExclusions {
    pub fn record(&mut self, detection: &Detection) {
        if detection.used_by_custom_correlation {
            self.matches += 1;
            self.suppressed += u64::from(!detection.standalone);
        }
    }

    pub fn warning(&self) -> Option<String> {
        if self.matches == 0 {
            return None;
        }
        let hint = if self.suppressed > 0 {
            " Set generate: true on the correlation to keep individual alerts."
        } else {
            ""
        };
        Some(format!(
            "HTTPERR is excluded from custom IIS correlations (base-rule matches: {}, standalone alerts suppressed: {}).{hint}",
            self.matches, self.suppressed
        ))
    }
}

pub(crate) struct Correlation {
    pub rule: SigmaCorrelationRule,
    pub source: String,
    /// Base rule indices in the correlation's declared order.
    steps: Vec<usize>,
}

#[derive(Default)]
pub(crate) struct RuleSet {
    detections: Vec<Detection>,
    pub correlations: Vec<Correlation>,
    engine: CorrelationEngine,
    /// The IDs, names and titles of bundled rules whose logsource is for other logs.
    skipped: HashSet<String>,
    /// The shared rule path includes a web rule for the other auto-parse task.
    other_web_rules: bool,
}

/// The logs a scan reads, which decide the webserver rules that apply.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Logs {
    /// IIS W3C and HTTPERR logs: rules without a service, or for `iis`.
    Iis,
    /// Apache, Nginx and Tomcat access logs: rules without a service, or for one of these
    /// servers. IIS-only rules are never applied.
    Access,
}

/// The servers whose access logs `parse-file web-access-logs` reads, as a Sigma logsource
/// names them.
pub(crate) const ACCESS_SERVERS: [&str; 3] = ["apache", "nginx", "tomcat"];

impl Logs {
    /// Whether a rule with this logsource applies, and the one server it is limited to.
    fn applies(self, log: &Value) -> Option<Option<String>> {
        if log["category"].as_str() != Some("webserver") {
            return None;
        }
        let service = log["service"].as_str().map(str::to_ascii_lowercase);
        let product = log["product"].as_str().map(str::to_ascii_lowercase);
        match self {
            Logs::Iis => (service.as_deref().is_none_or(|v| v == "iis")
                && product
                    .as_deref()
                    .is_none_or(|v| matches!(v, "windows" | "iis")))
            .then_some(None),
            Logs::Access => {
                let mut server: Option<String> = None;
                for name in [service, product.filter(|p| p != "windows")]
                    .into_iter()
                    .flatten()
                {
                    if !ACCESS_SERVERS.contains(&name.as_str())
                        || server.as_ref().is_some_and(|s| *s != name)
                    {
                        return None;
                    }
                    server = Some(name);
                }
                Some(server)
            }
        }
    }

    fn rules(self) -> &'static str {
        match self {
            Logs::Iis => "IIS webserver rules",
            Logs::Access => "Apache, Nginx or Tomcat webserver rules",
        }
    }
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

    pub fn fired<'a>(
        &self,
        kept: &[TimestampedEvent],
        uri_stem: impl Fn(usize) -> &'a str,
    ) -> Result<BTreeSet<(usize, usize)>> {
        let mut fired = BTreeSet::new();
        let mut path_groups = HashMap::<_, PathHits>::new();
        for result in self
            .engine
            .process_events(kept)?
            .into_iter()
            .filter(|r| r.matched)
        {
            let c = result
                .rule
                .id
                .as_deref()
                .and_then(|id| id.parse::<usize>().ok())
                .filter(|&c| c < self.correlations.len())
                .context("Unknown IIS correlation result")?;
            let mut rows = result
                .events
                .iter()
                .map(|e| {
                    e.event
                        .get(REQUEST_ID)
                        .context("Missing IIS request identity")?
                        .value_to_string()
                        .parse::<usize>()
                        .context("Invalid IIS request identity")
                })
                .collect::<Result<Vec<_>>>()?;
            // Sigma returns a compact set of windows covering the participating
            // requests, not every possible pair. Combine their members per group
            // before checking the extra condition on the original URI stems.
            let correlation = &self.correlations[c];
            if correlation.rule.id.as_deref() == Some(PATH_CHANGE_RULE) {
                let refusal = &self.engine.base_rules[&correlation.steps[0].to_string()];
                let group = path_groups
                    .entry((c, result.aggregation_key.group_values))
                    .or_default();
                for (row, event) in rows.into_iter().zip(result.events) {
                    group.insert((event.timestamp, row), std::ptr::eq(event.rule, refusal));
                }
                continue;
            }
            let kind = &result.rule.correlation.correlation_type;
            // Hits from one request are consecutive, including after the engine's
            // stable timestamp sort. Only overlapping temporal rules need a second
            // check that each step can be supplied by a different source line.
            if matches!(
                kind,
                CorrelationType::Temporal | CorrelationType::TemporalOrdered
            ) && rows.windows(2).any(|pair| pair[0] == pair[1])
            {
                let steps: Vec<_> = self.correlations[c]
                    .steps
                    .iter()
                    .map(|i| &self.engine.base_rules[&i.to_string()])
                    .collect();
                let mut hits = result.events.iter();
                let candidates: Vec<Vec<_>> = rows
                    .chunk_by(|a, b| a == b)
                    .map(|group| {
                        let mut choices = Vec::new();
                        for event in hits.by_ref().take(group.len()) {
                            for (step, base) in steps.iter().enumerate() {
                                if std::ptr::eq(*base, event.rule) {
                                    choices.push(step);
                                }
                            }
                        }
                        choices
                    })
                    .collect();
                rows.dedup();
                if *kind == CorrelationType::TemporalOrdered {
                    retain_ordered(&mut rows, &candidates, steps.len());
                } else if !distinct_steps(&candidates, steps.len()) {
                    continue;
                }
            }
            fired.extend(rows.into_iter().map(|i| (i, c)));
        }
        for ((c, _), group) in path_groups {
            let span =
                CorrelationEngine::parse_timespan(&self.correlations[c].rule.correlation.timespan)?;
            let requests = group
                .iter()
                .map(|(&(at, row), &refused)| (at, row, refused, uri_stem(row)));
            for_each_changed_path(requests, span.as_secs(), |row| {
                fired.insert((row, c));
            });
        }
        Ok(fired)
    }
}

// A request belongs to at most one step (the status sets are disjoint).
// Deduplicate overlapping windows and preserve source order for tied times.
type PathHits = BTreeMap<(DateTime<Utc>, usize), bool>;

/// For each 200, the closest preceding refusal with a different stem is
/// among the two most recent distinct stems. Reverse the scan to retain
/// exactly the refusals with a qualifying 200. Reapply the Sigma timespan
/// because the group can span several windows.
fn for_each_changed_path<'a>(
    requests: impl DoubleEndedIterator<Item = (DateTime<Utc>, usize, bool, &'a str)> + Clone,
    seconds: u64,
    mut emit: impl FnMut(usize),
) {
    fn scan<'a>(
        requests: impl Iterator<Item = (DateTime<Utc>, usize, bool, &'a str)>,
        track_refusals: bool,
        seconds: u64,
        emit: &mut impl FnMut(usize),
    ) {
        let mut recent: [Option<(&str, DateTime<Utc>)>; 2] = [None, None];
        for (at, row, refused, stem) in requests {
            if refused == track_refusals {
                if recent[0].is_some_and(|(last, _)| last != stem) {
                    recent[1] = recent[0];
                }
                recent[0] = Some((stem, at));
            } else if recent.iter().flatten().any(|&(other, when)| {
                other != stem && (at - when).num_seconds().unsigned_abs() < seconds
            }) {
                emit(row);
            }
        }
    }
    scan(requests.clone(), true, seconds, &mut emit);
    scan(requests.rev(), false, seconds, &mut emit);
}

/// Each request can advance the sequence by at most one step. Keep it if
/// some step has a complete prefix before it and a complete suffix after it.
fn retain_ordered(rows: &mut Vec<usize>, candidates: &[Vec<usize>], steps: usize) {
    let mut next = 0;
    let mut prefix = Vec::with_capacity(rows.len());
    for choices in candidates {
        prefix.push(next);
        if choices.contains(&next) {
            next += 1;
        }
    }
    let mut suffix = steps;
    let mut keep = vec![false; rows.len()];
    for (i, choices) in candidates.iter().enumerate().rev() {
        keep[i] = choices.iter().any(|&j| j <= prefix[i] && j + 1 >= suffix);
        if suffix > 0 && choices.contains(&(suffix - 1)) {
            suffix -= 1;
        }
    }
    let mut flags = keep.into_iter();
    rows.retain(|_| flags.next() == Some(true));
}

/// For unordered correlations, find a distinct request for each step. A greedy
/// first match fails for [A or B, A]. Reassign earlier choices along a path
/// to a free step, without recursing on the length of a user-supplied rule.
fn distinct_steps(candidates: &[Vec<usize>], steps: usize) -> bool {
    if candidates.len() < steps {
        return false;
    }
    let mut owner = vec![None; steps];
    let mut matched = 0;
    for row in 0..candidates.len() {
        let mut pending = vec![(row, None)];
        let mut via = vec![None; steps];
        'search: while let Some((request, previous)) = pending.pop() {
            for &step in &candidates[request] {
                if via[step].is_some() {
                    continue;
                }
                via[step] = Some((request, previous));
                if let Some(other) = owner[step] {
                    pending.push((other, Some(step)));
                } else {
                    let mut free = Some(step);
                    while let Some(i) = free {
                        let (request, previous) = via[i].expect("visited step on matching path");
                        owner[i] = Some(request);
                        free = previous;
                    }
                    matched += 1;
                    if matched == steps {
                        return true;
                    }
                    break 'search;
                }
            }
        }
    }
    false
}

/// A rule file's correlation, before its references are resolved.
struct Pending {
    rule: SigmaCorrelationRule,
    source: String,
    bundled: bool,
}

pub(crate) fn load(extra: Option<&Path>, logs: Logs, auto: bool) -> Result<RuleSet> {
    let mut rules = RuleSet::default();
    let mut pending = Vec::new();
    let mut ids = HashSet::new();
    // The shared IIS rules of Kumade and Juntei. A correlation file holds the correlation
    // and the base rules only it uses. Every other file holds exactly one rule.
    for file in iis_sigma_rules::RULES {
        let skipped = rules.skipped.len();
        let count = add(
            file.yaml,
            file.source,
            &mut ids,
            &mut rules,
            &mut pending,
            true,
            logs,
        )?;
        // An access log scan leaves out the IIS-only rules.
        let other_logs = logs == Logs::Access && count == 0 && rules.skipped.len() > skipped;
        ensure!(
            file.correlation || count == 1 || other_logs,
            "Invalid bundled rule {}",
            file.path
        );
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
                logs,
            )?;
        }
    }
    resolve(&mut rules, pending, &mut custom)?;
    // Auto-parse shares a single rule path between both parsers. An Nginx-only ruleset
    // must not break IIS (or vice versa). Still report a completely unrelated ruleset.
    if let Some(path) = extra
        && custom == 0
    {
        let message = format!("No applicable {} in {}", logs.rules(), path.display());
        ensure!(auto && rules.other_web_rules, "{message}");
        eprintln!("{message}. Using only the bundled rules for this parser.");
    }
    Ok(rules)
}

/// Resolve the rules whose hits need retaining and whose standalone alerts `generate`
/// controls. Use the same precedence as sigma-rust, including legacy titles.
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
    let by_label: HashMap<_, _> = bound.into_iter().map(|(i, label)| (label, i)).collect();
    references
        .iter()
        .map(|r| by_label.get(r.as_str()).copied())
        .collect()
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
            // A bundled correlation over IIS-only rules is left out with them.
            if p.bundled
                && p.rule
                    .correlation
                    .rules
                    .iter()
                    .any(|r| rules.skipped.contains(r))
            {
                continue;
            }
            ensure!(
                !p.bundled,
                "Bundled correlation {:?} has an unknown or ambiguous base rule",
                p.rule.title
            );
            continue;
        };
        let index = rules.correlations.len();
        for &t in &targets {
            rules.detections[t].used_by_custom_correlation |= !p.bundled;
            if referenced[t].last() != Some(&index) {
                referenced[t].push(index);
            }
        }
        if !p.bundled {
            *custom += 1;
        }
        rules.correlations.push(Correlation {
            rule: p.rule,
            source: p.source,
            steps: targets,
        });
    }
    // Correlation IDs are optional. Give only the engine's copy an internal index
    // so the original ID, title and source can always be exported together.
    for (i, c) in rules.correlations.iter().enumerate() {
        let mut compiled = c.rule.clone();
        compiled.id = Some(i.to_string());
        // sigma-rust receives one hit per matching base rule. Count distinct
        // requests before testing the threshold, including upper bounds and eq.
        if compiled.correlation.correlation_type == CorrelationType::EventCount && c.steps.len() > 1
        {
            compiled.correlation.correlation_type = CorrelationType::ValueCount;
            if let Some(aliases) = &mut compiled.correlation.aliases {
                aliases.aliases.remove(REQUEST_ID);
            }
            compiled
                .correlation
                .condition
                .get_or_insert_with(Default::default)
                .field = Some(REQUEST_ID.into());
        }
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
pub(crate) fn correlation_event(detection: &Detection, event: &Event) -> Event {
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
    logs: Logs,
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
        let Some(server) = logs.applies(&doc["logsource"]) else {
            if bundled {
                for key in ["id", "name", "title"] {
                    if let Some(label) = doc[key].as_str() {
                        rules.skipped.insert(label.to_owned());
                    }
                }
            } else {
                let other = match logs {
                    Logs::Iis => Logs::Access,
                    Logs::Access => Logs::Iis,
                };
                rules.other_web_rules |= other.applies(&doc["logsource"]).is_some();
            }
            continue;
        };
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
            server,
            source: source.to_owned(),
            standalone: true,
            correlation_fields: Vec::new(),
            referenced: false,
            used_by_custom_correlation: false,
        });
        count += 1;
    }
    Ok(count)
}

// Every bundled YAML document, including hidden base rules in a multi-document
// file, must actually reach the scanner. A file in the rule crate alone is insufficient.
#[test]
fn every_bundled_iis_rule_is_loaded_once() -> Result<()> {
    let mut packaged = BTreeSet::new();
    for file in iis_sigma_rules::RULES {
        for doc in serde_yaml_ng::Deserializer::from_str(file.yaml) {
            let rule = Value::deserialize(doc)?;
            let id = rule["id"]
                .as_str()
                .with_context(|| format!("Missing rule ID in {}", file.path))?;
            ensure!(
                !id.is_empty() && packaged.insert(id.to_owned()),
                "Empty or duplicate rule ID in {}",
                file.path
            );
        }
    }
    let rules = load(None, Logs::Iis, false)?;
    let registered: BTreeSet<_> = rules
        .detections()
        .into_iter()
        .filter_map(|(rule, _)| rule.id.clone())
        .chain(rules.correlations.iter().filter_map(|c| c.rule.id.clone()))
        .collect();
    assert_eq!(registered.len(), rules.len());
    assert_eq!(packaged, registered);
    Ok(())
}

// Juntei ships the licenses of the bundled third-party rules in THIRD_PARTY_NOTICES/iis.
#[test]
fn shipped_rule_licenses_match_the_rule_crate() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("THIRD_PARTY_NOTICES/iis");
    for license in iis_sigma_rules::LICENSES {
        let name = Path::new(license.path).file_name().unwrap();
        // A Windows checkout can convert the copies to CRLF line endings.
        let shipped = fs::read_to_string(dir.join(name)).unwrap();
        assert_eq!(
            shipped.replace("\r\n", "\n"),
            license.text.replace("\r\n", "\n"),
            "{}",
            license.path
        );
    }
}

// An access log scan loads exactly the bundled webserver rules without a service (none of the
// bundled rules names Apache, Nginx or Tomcat), and leaves out every IIS-only rule and the
// correlations over them.
#[test]
fn access_log_scans_load_the_bundled_rules_without_a_service() -> Result<()> {
    let mut expected = BTreeSet::new();
    let mut correlations = BTreeSet::new();
    for file in iis_sigma_rules::RULES {
        let docs: Vec<Value> = serde_yaml_ng::Deserializer::from_str(file.yaml)
            .map(Value::deserialize)
            .collect::<Result<_, _>>()?;
        let bases_apply = docs
            .iter()
            .filter(|d| d.get("correlation").is_none())
            .all(|d| d["logsource"]["service"].is_null());
        for doc in &docs {
            let id = doc["id"].as_str().unwrap().to_owned();
            if doc.get("correlation").is_some() {
                if bases_apply {
                    correlations.insert(id);
                }
            } else if doc["logsource"]["service"].is_null() {
                expected.insert(id);
            }
        }
    }
    let rules = load(None, Logs::Access, false)?;
    let loaded: BTreeSet<_> = rules
        .detections()
        .into_iter()
        .filter_map(|(rule, d)| {
            assert!(d.server.is_none());
            rule.id.clone()
        })
        .collect();
    assert_eq!(loaded, expected);
    let loaded: BTreeSet<_> = rules
        .correlations
        .iter()
        .filter_map(|c| c.rule.id.clone())
        .collect();
    assert_eq!(loaded, correlations);
    // 18 standalone rules, and the IIS2Bleed correlation with its two base rules.
    assert_eq!((expected.len(), correlations.len()), (20, 1));
    assert_eq!(rules.len(), 21);
    Ok(())
}

#[test]
fn access_log_rules_name_at_most_one_server() {
    let log = |yaml: &str| serde_yaml_ng::from_str::<Value>(yaml).unwrap();
    let access = |yaml: &str| Logs::Access.applies(&log(yaml));
    assert_eq!(access("category: webserver"), Some(None));
    assert_eq!(
        access("{category: webserver, service: Apache}"),
        Some(Some("apache".into()))
    );
    assert_eq!(
        access("{category: webserver, product: windows, service: nginx}"),
        Some(Some("nginx".into()))
    );
    assert_eq!(
        access("{category: webserver, product: tomcat, service: tomcat}"),
        Some(Some("tomcat".into()))
    );
    assert_eq!(access("{category: webserver, service: iis}"), None);
    assert_eq!(
        access("{category: webserver, product: nginx, service: apache}"),
        None
    );
    assert_eq!(access("{category: webserver, product: linux}"), None);
    assert_eq!(access("{category: proxy}"), None);
    // IIS scans keep their logsource filter.
    let iis = |yaml: &str| Logs::Iis.applies(&log(yaml));
    assert_eq!(iis("{category: webserver, service: IIS}"), Some(None));
    assert_eq!(iis("{category: webserver, product: windows}"), Some(None));
    assert_eq!(iis("{category: webserver, service: apache}"), None);
}
