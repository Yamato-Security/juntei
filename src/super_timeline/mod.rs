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

//! Semantically labeled projections of existing parsed evidence, with optional chronological sorting.
mod adapters;
mod compact;
mod input;
mod model;
mod output;
mod paths;
mod sort;
#[cfg(test)]
mod tests;

use crate::cli::SuperTimelineOptions;
use crate::color::JunteiColor;
use crate::{progress, util};
use model::{ArtifactCounts, Counts, SortRow};
use serde_json::{Value, json};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Shared with the auto-parse task coverage test, so a new parser cannot be silently omitted.
pub(crate) fn supports_artifact(artifact: &str) -> bool {
    adapters::ARTIFACTS.contains(&artifact)
}

struct Scratch(PathBuf);
impl Scratch {
    fn new(parent: &Path) -> io::Result<Self> {
        fs::create_dir_all(parent)?;
        let clock = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        for index in 0..1000 {
            let path = parent.join(format!(
                ".juntei-super-timeline-{}-{clock}-{index}",
                std::process::id()
            ));
            let builder = fs::DirBuilder::new();
            #[cfg(unix)]
            let builder = {
                use std::os::unix::fs::DirBuilderExt;
                let mut private_builder = builder;
                private_builder.mode(0o700);
                private_builder
            };
            match builder.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::other(
            "Could not create private timeline temporary directory",
        ))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Targets {
    timeline: PathBuf,
}
impl Targets {
    fn new(path: &Path) -> io::Result<Self> {
        if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(io::Error::other(
                "Timeline output must not be a symbolic link",
            ));
        }
        let path = crate::auto_parse::absolute_candidate(path)?;
        path.file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| io::Error::other("Timeline output needs a filename"))?;
        path.parent()
            .ok_or_else(|| io::Error::other("Timeline output needs a parent directory"))?;
        Ok(Self { timeline: path })
    }
    fn all(&self) -> [&Path; 1] {
        [&self.timeline]
    }
    fn check(&self, inventory: &input::Inventory, clobber: bool) -> io::Result<()> {
        for target in self.all() {
            if let Ok(meta) = fs::symlink_metadata(target) {
                if meta.file_type().is_symlink() || !meta.is_file() {
                    return Err(io::Error::other(format!(
                        "Output must be a regular file: {}",
                        target.display()
                    )));
                }
                if !clobber {
                    return Err(io::Error::other(format!(
                        "Output exists: {}. Use -C to replace the timeline.",
                        target.display()
                    )));
                }
            }
            crate::registry::check_not_read(target, || inventory.protected.clone())
                .map_err(io::Error::other)?;
            for root in &inventory.evidence_roots {
                let root = crate::auto_parse::absolute_candidate(root)?;
                if target.starts_with(&root) || root.starts_with(target) {
                    return Err(io::Error::other(format!(
                        "Timeline outputs must be outside evidence directories: {}",
                        root.display()
                    )));
                }
            }
        }
        Ok(())
    }
    fn referenced_source(&self, source: &str) -> io::Result<()> {
        let path = Path::new(source);
        if !path.is_absolute() {
            return Ok(());
        }
        for target in self.all() {
            if target == path {
                return Err(io::Error::other(
                    "Timeline output overlaps a referenced raw source",
                ));
            }
            if path.is_file() {
                crate::registry::check_not_read(target, || vec![path.to_path_buf()])
                    .map_err(io::Error::other)?;
                if let Some(parent) = path.parent() {
                    let root = fs::canonicalize(parent)?;
                    if target.starts_with(&root) {
                        return Err(io::Error::other(format!(
                            "Output is inside a referenced raw-source directory: {}",
                            root.display()
                        )));
                    }
                }
            }
        }
        Ok(())
    }
}

struct Completed {
    chunks: Vec<PathBuf>,
    event_file: Option<PathBuf>,
    counts: ArtifactCounts,
    largest: usize,
}

fn process(
    input: &input::Input,
    opts: &SuperTimelineOptions,
    policy: &adapters::Policy,
    targets: &Targets,
    inventory: &input::Inventory,
    folder: &Path,
    budget: usize,
) -> io::Result<Completed> {
    let mut buffer = opts
        .sort
        .then(|| sort::Buffer::new(folder, input.index, budget));
    let event_file = (!opts.sort).then(|| folder.join(format!("input-{}-events", input.index)));
    let mut direct = event_file
        .as_ref()
        .map(|path| {
            output::Writer::fragment(
                OpenOptions::new().write(true).create_new(true).open(path)?,
                opts.output_type,
                opts.profile,
                inventory.has_shadow,
            )
        })
        .transpose()?;
    let mut counts = ArtifactCounts::new();
    let mut previous_source = String::new();
    let mut compactor = compact::Compactor::new(opts.merge_times, policy.window);
    let mut record_events = Vec::new();
    let mut deliver = |mut row: SortRow| -> io::Result<()> {
        if !opts.full
            && opts.profile == crate::cli::TimelineProfile::Native
            && compact::omitted_message(&row.event)
        {
            row.event.message.clear();
        }
        if let Some(buffer) = &mut buffer {
            buffer.push(row)
        } else if let Some(writer) = &mut direct {
            writer.event(&row.event)
        } else {
            Ok(())
        }
    };
    input::records(input, opts.max_record_size * 1024 * 1024, |value, ctx| {
        crate::interrupt::check()?;
        if !opts.artifacts.is_empty()
            && !opts.artifacts.iter().any(|a| {
                a.eq_ignore_ascii_case(&ctx.artifact)
                    || (a == "prefetch" && ctx.artifact == "prefetch-timeline")
            })
        {
            return Ok(());
        }
        if ctx.artifact.is_empty() {
            return Err(io::Error::other(
                "Untagged records need --input-artifact; use native auto-parse JSONL with Artifact/Comp metadata",
            ));
        }
        if !adapters::ARTIFACTS.contains(&ctx.artifact.as_str()) {
            return Err(io::Error::other(format!(
                "No timestamp adapter for artifact '{}'",
                ctx.artifact
            )));
        }
        let (source, raw) = adapters::source(value, ctx);
        if raw && source != previous_source {
            targets.referenced_source(&source)?;
            previous_source = source;
        }
        let projected = adapters::project_into(value, ctx, policy, |item| {
            match item {
                adapters::Item::Event(mut event) => {
                    if event
                        .event
                        .details
                        .get("RawSourceAvailable")
                        .and_then(Value::as_bool)
                        == Some(true)
                        && event.event.source_file != previous_source
                    {
                        targets.referenced_source(&event.event.source_file)?;
                        previous_source = event.event.source_file.clone();
                    }
                    inventory.references.event(&mut event.event);
                    if opts.full {
                        deliver(event)?;
                    } else {
                        record_events.push(event);
                    }
                }
                // The original parsed records retain untimed data and diagnostic context.
                // Aggregate counts below, without creating a second copy on disk.
                adapters::Item::Diagnostic(_) => {}
            }
            Ok(())
        })?;
        compactor.record(std::mem::take(&mut record_events), &mut deliver)?;
        let name = if ctx.artifact == "prefetch-timeline" {
            "prefetch"
        } else {
            &ctx.artifact
        };
        counts.entry(name.into()).or_default().add(&projected);
        Ok(())
    })?;
    compactor.flush(&mut deliver)?;
    drop(deliver);
    for (name, reduced) in compactor.counts {
        let counts = counts.entry(name).or_default();
        counts.emitted_events = counts
            .emitted_events
            .saturating_sub(reduced.short_name_duplicates + reduced.merged_events);
        counts.short_name_duplicates += reduced.short_name_duplicates;
        counts.merged_events += reduced.merged_events;
    }
    if let Some(buffer) = &mut buffer {
        buffer.flush()?;
    }
    if let Some(writer) = direct {
        writer.finish()?;
    }
    let (chunks, largest) = buffer
        .map(|buffer| (buffer.chunks, buffer.largest_row))
        .unwrap_or_default();
    Ok(Completed {
        chunks,
        event_file,
        counts,
        largest,
    })
}

fn write_sorted(
    chunks: Vec<PathBuf>,
    scratch: &Path,
    opts: &SuperTimelineOptions,
    counts: &mut ArtifactCounts,
    largest: usize,
    timeline: &Path,
    show_shadow: bool,
) -> io::Result<(u64, usize)> {
    let memory = opts.memory_limit * 1024 * 1024;
    let expected_passes = sort::merge_passes(chunks.len(), memory, largest);
    let events: u64 = counts.values().map(|c| c.emitted_events).sum();
    let total = events.saturating_mul(expected_passes as u64 + 1);
    util::p_label(
        opts.common.no_color,
        "Sorting chunks: ",
        &util::fmt_num(chunks.len()),
    );
    let bar = progress::progress_bar_events(total, opts.common.no_color);
    bar.set_message("Sorting timeline: merging timestamped events");
    let result = (|| {
        let (chunks, passes) = sort::reduce(chunks, scratch, memory, largest, || bar.inc(1))?;
        let mut writer = output::Writer::new(
            output::Sink::for_output(
                OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(timeline)?,
                !opts.no_compression,
            ),
            opts.output_type,
            opts.profile,
            show_shadow,
        )?;
        let mut pending: Option<SortRow> = None;
        let mut written = 0u64;
        sort::merge(&chunks, |row| {
            bar.inc(1);
            if let Some(previous) = &mut pending {
                if previous.time == row.time && previous.identity == row.identity {
                    output::duplicate(previous, &row);
                    counts
                        .entry(row.event.artifact.clone())
                        .or_default()
                        .duplicate_events += 1;
                    return Ok(());
                }
                writer.event(&previous.event)?;
                written += 1;
            }
            pending = Some(row);
            Ok(())
        })?;
        if let Some(row) = pending {
            writer.event(&row.event)?;
            written += 1;
        }
        writer.finish()?;
        Ok((written, passes))
    })();
    match &result {
        Ok(_) => bar.finish_with_message("Sorting finished.\n"),
        Err(_) if crate::interrupt::requested() => bar.abandon_with_message("Cancelled"),
        Err(_) => bar.abandon_with_message("Sorting failed"),
    }
    result
}

fn write_unsorted(
    completed: &[Completed],
    opts: &SuperTimelineOptions,
    timeline: &Path,
    show_shadow: bool,
) -> io::Result<u64> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(timeline)?;
    // Emit the single CSV header first; JSONL has no header. Then copy already-formatted
    // fragments without parsing or serializing their events a second time.
    let mut file = output::Writer::new(
        output::Sink::for_output(file, !opts.no_compression),
        opts.output_type,
        opts.profile,
        show_shadow,
    )?
    .into_sink()?;
    let mut buffer = vec![0u8; 256 * 1024];
    let mut written = 0;
    for input in completed {
        let path = input
            .event_file
            .as_ref()
            .ok_or_else(|| io::Error::other("Missing unsorted event fragment"))?;
        let mut fragment = File::open(path)?;
        loop {
            crate::interrupt::check()?;
            let count = fragment.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            file.write_all(&buffer[..count])?;
        }
        written += input.counts.values().map(|c| c.emitted_events).sum::<u64>();
    }
    file.finish()?;
    Ok(written)
}

fn output_path(opts: &SuperTimelineOptions) -> io::Result<PathBuf> {
    let path = &opts.output;
    if path.file_name().is_none() || path.is_dir() {
        return Err(io::Error::other("Timeline output needs a filename"));
    }
    let gz_suffix = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("gz"));
    if opts.no_compression && gz_suffix {
        return Err(io::Error::other(
            "Remove the .gz suffix when using --no-compression",
        ));
    }
    if opts.no_compression || gz_suffix {
        Ok(path.clone())
    } else {
        Ok(path.with_added_extension("gz"))
    }
}

fn execute(opts: &SuperTimelineOptions, output: &Path) -> io::Result<Value> {
    crate::interrupt::check()?;
    let started = Instant::now();
    let inventory = input::discover(opts)?;
    let input_bytes = inventory.inputs.iter().try_fold(0u64, |total, input| {
        let bytes = fs::metadata(&input.path)
            .map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "Could not read input size for {}: {error}",
                        input.path.display()
                    ),
                )
            })?
            .len();
        total
            .checked_add(bytes)
            .ok_or_else(|| io::Error::other("Total input size exceeds the supported range"))
    })?;
    for artifact in opts.artifacts.iter().chain(opts.input_artifact.iter()) {
        if !adapters::ARTIFACTS.contains(&artifact.as_str()) {
            return Err(io::Error::other(format!(
                "Unknown --artifact/--input-artifact '{artifact}'"
            )));
        }
    }
    let policy =
        adapters::Policy::new(opts, inventory.references.clone()).map_err(io::Error::other)?;
    let targets = Targets::new(output)?;
    targets.check(&inventory, opts.clobber)?;
    let temp_base = crate::auto_parse::absolute_candidate(
        &opts.temp_dir.clone().unwrap_or_else(std::env::temp_dir),
    )?;
    for evidence in &inventory.evidence_roots {
        let root = crate::auto_parse::absolute_candidate(evidence)?;
        if temp_base.starts_with(&root) {
            return Err(io::Error::other(
                "Temporary files must be outside evidence directories",
            ));
        }
    }
    let scratch = Scratch::new(&temp_base)?;
    let memory = opts.memory_limit * 1024 * 1024;
    let available = std::thread::available_parallelism().map_or(1, usize::from);
    let workers = opts
        .threads
        .unwrap_or(available)
        .min(inventory.inputs.len())
        .min(if opts.sort {
            (memory / (4 * 1024 * 1024)).max(1)
        } else {
            usize::MAX
        })
        .max(1);
    let per_worker = memory / workers;
    util::p_label(
        opts.common.no_color,
        "Input files: ",
        &format!(
            "{} ( {} )",
            util::fmt_num(inventory.inputs.len()),
            util::size_display(input_bytes)
        ),
    );
    util::p_label(
        opts.common.no_color,
        "Parallel workers: ",
        &util::fmt_num(workers),
    );
    util::p(None, "", true);
    util::p(
        JunteiColor::Orange.rdg(opts.common.no_color),
        "Normalizing timestamps.",
        true,
    );
    util::p(None, "", true);
    let bar = progress::progress_bar(inventory.inputs.len(), opts.common.no_color);
    let next = AtomicUsize::new(0);
    let completed = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    if crate::interrupt::requested() {
                        break;
                    }
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(input) = inventory.inputs.get(index) else {
                        break;
                    };
                    bar.set_message(progress::message(&input.path));
                    let result = process(
                        input, opts, &policy, &targets, &inventory, &scratch.0, per_worker,
                    )
                    .map_err(|e| io::Error::other(format!("{}: {e}", input.path.display())));
                    completed.lock().unwrap().push((index, result));
                    bar.inc(1);
                }
            });
        }
    });
    if crate::interrupt::requested() {
        bar.abandon_with_message("Cancelled");
        crate::interrupt::check()?;
    }
    let mut completed = completed.into_inner().unwrap();
    completed.sort_by_key(|(i, _)| *i);
    if completed.iter().any(|(_, r)| r.is_err()) {
        bar.abandon_with_message("Input failed");
        let errors = completed
            .into_iter()
            .filter_map(|(_, r)| r.err())
            .map(|e| e.to_string())
            .collect::<Vec<_>>();
        return Err(io::Error::other(format!(
            "{}; no timeline was replaced",
            errors.join("\n")
        )));
    }
    bar.finish_with_message(progress::finished_message(opts.common.no_color));
    let completed: Vec<_> = completed.into_iter().map(|(_, r)| r.unwrap()).collect();
    let mut counts = ArtifactCounts::new();
    let mut chunks = Vec::new();
    let mut largest = 0;
    for result in &completed {
        for (name, n) in &result.counts {
            counts.entry(name.clone()).or_default().add(n);
        }
        chunks.extend(result.chunks.iter().cloned());
        largest = largest.max(result.largest);
    }
    let original_chunks = chunks.len();
    // Outputs are staged only after every input has been read and checked. A private sibling
    // directory keeps final replacements on the same filesystem as their destination.
    let parent = targets.timeline.parent().unwrap();
    let staged = Scratch::new(parent)?;
    let timeline = staged.0.join("timeline");
    let (written, passes) = if opts.sort {
        write_sorted(
            chunks,
            &scratch.0,
            opts,
            &mut counts,
            largest,
            &timeline,
            inventory.has_shadow,
        )?
    } else {
        (
            write_unsorted(&completed, opts, &timeline, inventory.has_shadow)?,
            0,
        )
    };
    let mut total = Counts::default();
    for value in counts.values() {
        total.add(value);
    }
    let summary = json!({
        "SchemaVersion":1,"Complete":true,"JunteiVersion":env!("CARGO_PKG_VERSION"),
        "Output":format!("./{}",targets.timeline.file_name().unwrap().to_string_lossy()),
        "Format":match opts.output_type { crate::cli::TimelineOutputType::Csv=>"csv",crate::cli::TimelineOutputType::Jsonl=>"jsonl" },
        "Profile":match opts.profile { crate::cli::TimelineProfile::Native=>"native",crate::cli::TimelineProfile::Timesketch=>"timesketch" },
        "Workers":workers,"Sorted":opts.sort,"DuplicateConsolidation":opts.sort,"MergedTimes":opts.merge_times,
        "SortMemoryBudgetMiB":opts.sort.then_some(opts.memory_limit),"LargestSerializedSortRowBytes":largest,
        "InitialSortChunks":original_chunks,"MergePasses":passes,"OutputEvents":written,
        "Counts":total,"Artifacts":counts,"ElapsedSeconds":started.elapsed().as_secs_f64(),
        "SourceRecordsRetainedInInput":true,"InputFiles":inventory.inputs.iter().map(|i|inventory.references.parsed(&i.path)).collect::<Vec<_>>(),
        "TimestampSemantics":"Typed timestamps are recorded evidence, not a verdict that an action or attack occurred"
    });
    targets.check(&inventory, opts.clobber)?;
    crate::interrupt::check()?;
    // Publish only the completed timeline. Failed inputs, sorting or cancellation leave an
    // existing result intact; prior companion files are never touched.
    crate::registry::check_not_read(&targets.timeline, || inventory.protected.clone())
        .map_err(io::Error::other)?;
    fs::rename(&timeline, &targets.timeline)?;
    Ok(summary)
}

pub fn run(opts: &SuperTimelineOptions) -> i32 {
    if let Err(error) = crate::interrupt::install() {
        util::error_msg(opts.common.no_color, &error.to_string());
        return 1;
    }
    match output_path(opts).and_then(|path| execute(opts, &path).map(|summary| (path, summary))) {
        Ok((path, summary)) => {
            util::p(None, "", true);
            util::p_label(
                opts.common.no_color,
                "Timeline events: ",
                &summary["OutputEvents"].to_string(),
            );
            if opts.sort {
                util::p_label(
                    opts.common.no_color,
                    "Duplicate events consolidated: ",
                    &summary["Counts"]["DuplicateEvents"].to_string(),
                );
            }
            if let Some(n @ 1..) = summary["Counts"]["ShadowCopyDuplicates"].as_u64() {
                util::p_label(
                    opts.common.no_color,
                    "Repeated shadow-copy records linked: ",
                    &n.to_string(),
                );
            }
            if summary["Counts"]["ShortNameDuplicates"]
                .as_u64()
                .unwrap_or(0)
                > 0
            {
                util::p_label(
                    opts.common.no_color,
                    "Short-name times kept on the long name: ",
                    &summary["Counts"]["ShortNameDuplicates"].to_string(),
                );
            }
            if opts.merge_times {
                util::p_label(
                    opts.common.no_color,
                    "Same-time events merged: ",
                    &summary["Counts"]["MergedEvents"].to_string(),
                );
            }
            util::p_label(
                opts.common.no_color,
                "Untimed records: ",
                &summary["Counts"]["UntimedRecords"].to_string(),
            );
            for (key, label) in [
                (
                    "IisRequestsOmitted",
                    "IIS requests left out (add --include-iis-requests): ",
                ),
                (
                    "WebRequestsOmitted",
                    "Apache, Nginx and Tomcat requests left out (add --include-web-requests): ",
                ),
            ] {
                if summary["Counts"][key].as_u64().unwrap_or(0) > 0 {
                    util::p_label(
                        opts.common.no_color,
                        label,
                        &summary["Counts"][key].to_string(),
                    );
                }
            }
            for (key, label) in [
                ("InvalidTimestamps", "Invalid timestamps: "),
                ("UnresolvedTimeZones", "Unresolved time zones: "),
            ] {
                if summary["Counts"][key].as_u64().unwrap_or(0) > 0 {
                    util::p_label(
                        opts.common.no_color,
                        label,
                        &summary["Counts"][key].to_string(),
                    );
                }
            }
            util::p_label(
                opts.common.no_color,
                "Results saved: ",
                &format!(
                    "{} ( {} )",
                    crate::auto_parse::shown(&path),
                    util::file_size_display(&path)
                ),
            );
            0
        }
        Err(error) => {
            if error.kind() == io::ErrorKind::Interrupted || crate::interrupt::requested() {
                util::p(None, "Cancelled.", true);
                return 130;
            }
            util::error_msg(opts.common.no_color, &error.to_string());
            1
        }
    }
}
