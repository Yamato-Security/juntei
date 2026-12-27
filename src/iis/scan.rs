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

//! The Sigma pass over web requests that `parse-file iis` and `parse-file web-access-logs` share:
//! an alert row for each single-request match, and the matches that correlations refer to, which
//! are evaluated once every log has been read.
use super::{
    kept_rows::KeptRows,
    sigma::{self, Detection, HttpErrorExclusions, RuleSet},
    tables::Table,
};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde_json::{Map, Value, json};
use sigma_rust::{Event, Rule, TimestampedEvent};
use std::path::Path;

pub(crate) struct Scan<'r> {
    rules: &'r RuleSet,
    detections: Vec<(&'r Rule, &'r Detection)>,
    /// Matches of rules that correlations refer to.
    kept: Vec<TimestampedEvent<'r>>,
    /// The alert columns of the requests in `kept`.
    kept_rows: KeptRows,
    excluded: HttpErrorExclusions,
    hits: usize,
}

impl<'r> Scan<'r> {
    /// `output`: the results directory, where the rows of kept requests wait in a temporary file.
    pub fn new(rules: &'r RuleSet, output: &Path) -> Self {
        Self {
            rules,
            detections: rules.detections(),
            kept: Vec::new(),
            kept_rows: KeptRows::new(output),
            excluded: HttpErrorExclusions::default(),
            hits: 0,
        }
    }

    /// Match one request and write its alerts. `row` holds the alert columns. `correlate` is
    /// false for an HTTP.sys error, which never becomes a stage of a correlation. `applies` says
    /// whether a rule applies to this request. `scope` gives the request's
    /// [`sigma::LOG_SCOPE`], and is called only for a correlation that groups by it.
    #[allow(clippy::too_many_arguments)]
    pub fn request(
        &mut self,
        row: &Map<String, Value>,
        event: &Event,
        timestamp: Option<DateTime<Utc>>,
        correlate: bool,
        applies: impl Fn(&Detection) -> bool,
        mut scope: impl FnMut() -> Result<Option<String>>,
        alerts: &mut Table,
    ) -> Result<()> {
        // Every base-rule hit for this physical source line shares one
        // identity, even if another line has identical content and time.
        let mut request = None;
        for &(rule, d) in &self.detections {
            if !applies(d) || !rule.is_match(event) {
                continue;
            }
            if !correlate {
                self.excluded.record(d);
            } else if d.referenced
                && let Some(timestamp) = timestamp
            {
                let id = match request {
                    Some(id) => id,
                    None => *request.insert(self.kept_rows.push(row)?),
                };
                let mut kept = sigma::correlation_event(d, event);
                if d.correlation_fields.iter().any(|f| f == sigma::LOG_SCOPE)
                    && let Some(scope) = scope()?
                {
                    kept.insert(sigma::LOG_SCOPE, scope);
                }
                kept.insert(sigma::REQUEST_ID, id as i64);
                self.kept.push(TimestampedEvent {
                    event: kept,
                    timestamp,
                    rule,
                });
            }
            if d.standalone {
                let mut hit = row.clone();
                for (key, v) in [
                    ("RuleTitle", json!(rule.title)),
                    ("RuleID", json!(rule.id)),
                    ("Level", json!(d.level)),
                    ("RuleAuthor", json!(rule.author)),
                    ("RuleSource", json!(d.source)),
                ] {
                    hit.insert(key.into(), v);
                }
                alerts.row(&hit)?;
                self.hits += 1;
            }
        }
        Ok(())
    }

    /// Evaluate the correlations and write one alert per request that took part in one, in
    /// request order. Returns the number of alerts. `context` names the scan in an error.
    pub fn finish(mut self, alerts: &mut Table, context: &'static str) -> Result<usize> {
        if let Some(warning) = self.excluded.warning() {
            eprintln!("Warning: {warning}");
        }
        let kept_rows = &self.kept_rows;
        let fired = self
            .rules
            .fired(&self.kept, |i| kept_rows.stem(i))
            .context(context)?;
        for (i, c) in fired {
            let rule = &self.rules.correlations[c].rule;
            let mut hit = self.kept_rows.row(i)?;
            for (key, v) in [
                ("RuleTitle", json!(rule.title)),
                ("RuleID", json!(rule.id)),
                ("Level", json!(rule.level)),
                ("RuleAuthor", json!(rule.author)),
                ("RuleSource", json!(self.rules.correlations[c].source)),
            ] {
                hit.insert(key.into(), v);
            }
            alerts.row(&hit)?;
            self.hits += 1;
        }
        Ok(self.hits)
    }
}
