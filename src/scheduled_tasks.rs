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

//! `parse-file scheduled-tasks`: an inventory of Task Scheduler task definitions. Task
//! Scheduler 2.0 keeps each registered task as an XML file named after it, in folders like its
//! own, under `Windows\System32\Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag` is
//! `Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`). Task Scheduler 1.0 kept each task as a
//! binary `.job` file in `Windows\Tasks` (`At1.job` is the task `\At1`), and Windows Vista and
//! later still write one for a task registered through the 1.0 API.
//!
//! One record per action of each task, and one for a task without actions. Every record holds
//! the whole task: its registration details, the principal its actions run as (chosen by the
//! actions' `Context`), its settings, its triggers in words and the full structure of its
//! triggers, principals and action as JSON. Values stay as written: a registration date or a
//! trigger boundary without an offset is the computer's local time, and `RegistrationTimeZone`
//! and the triggers' `…TimeZone` fields say which basis each one has. A `.job` file adds its last
//! run time (local time), exit code and status.
//!
//! The format-specific reading is in [`xml`] (Task Scheduler 2.0 task XML) and [`job`] (Task
//! Scheduler 1.0 `.job` files), which both fill a [`Task`]; the records, outputs and summary are
//! built from a [`Task`] alone, so that both formats share one output.

mod job;
mod xml;

use crate::cli::{ScheduledTasksOptions, ScheduledTasksOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use indicatif::ProgressBar;
use serde_json::{Map, Value as Json, json};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Files that could not be read are printed up to this many; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Entries listed per summary list.
const MAX_PRINTED: usize = 20;
/// Larger files are not task definitions (Windows' are a few kilobytes).
const MAX_TASK_SIZE: u64 = 8 * 1024 * 1024;

// --- the task model -----------------------------------------------------------------------------

/// One task definition, whatever format it was read from. Values are as the file has them.
#[derive(Debug, Default)]
struct Task {
    /// The file format: `XML` (Task Scheduler 2.0) or `JOB` (Task Scheduler 1.0).
    format: &'static str,
    /// The format's version (the `version` attribute of `<Task>`, a `.job` file's file version).
    format_version: Option<String>,
    uri: Option<String>,
    /// The registration date as written, and its time zone basis (`UTC`, an offset or
    /// `Local`).
    registration_date: Option<String>,
    registration_time_zone: Option<String>,
    author: Option<String>,
    description: Option<String>,
    source: Option<String>,
    version: Option<String>,
    documentation: Option<String>,
    security_descriptor: Option<String>,
    /// Whether the task is enabled and hidden, with the schema's defaults when the file does
    /// not say; `None` when the file's value is not a Boolean.
    enabled: Option<bool>,
    hidden: Option<bool>,
    /// Every setting, by its output name.
    settings: Map<String, Json>,
    triggers: Vec<Trigger>,
    principals: Vec<Principal>,
    /// The principal the actions run as, by its `id`.
    context: Option<String>,
    actions: Vec<Action>,
    /// The task's own `Data` (a `.job` file's user data, in hexadecimal).
    data: Option<String>,
    /// A `.job` file's most recent run time as written (the computer's local time), and its
    /// basis (`Local`).
    last_run_time: Option<String>,
    last_run_time_zone: Option<String>,
    /// A `.job` file's exit code and status, with their `SCHED_*` names when they have one.
    exit_code: Option<String>,
    status: Option<String>,
    /// The rest of a `.job` file's structure: its versions, UUID, offsets, running instance
    /// count, reserved data, trigger count, signature and data after the triggers.
    job: Map<String, Json>,
    /// Elements and attributes the format does not have, as written, with where they are.
    unknown: Vec<String>,
    problems: Vec<String>,
}

/// A trigger in words, and all its values.
#[derive(Debug, Default)]
struct Trigger {
    summary: String,
    details: Map<String, Json>,
}

#[derive(Debug, Default)]
struct Principal {
    id: Option<String>,
    user_id: Option<String>,
    group_id: Option<String>,
    logon_type: Option<String>,
    run_level: Option<String>,
    details: Map<String, Json>,
}

#[derive(Debug, Default)]
struct Action {
    /// `Exec`, `ComHandler`, `SendEmail` or `ShowMessage`.
    kind: String,
    command: Option<String>,
    args: Option<String>,
    working_directory: Option<String>,
    class_id: Option<String>,
    /// A COM handler's data; an e-mail's sender, recipients and subject; a message's title and
    /// text.
    data: Option<String>,
    details: Map<String, Json>,
}

/// The name of a well-known SID (`S-1-5-18` is `NT AUTHORITY\SYSTEM`), from the table Juntei's
/// security descriptor decoding uses, then the one of its Group Policy decoding (which has
/// `S-1-5-4`, `INTERACTIVE`, the group of many built-in tasks).
fn account_name(sid: &str) -> Option<&'static str> {
    crate::security_descriptor::well_known_name(sid)
        .or_else(|| crate::gpo::model::well_known_sid_name(&sid.trim().to_ascii_uppercase()))
}

impl Task {
    // The task schema uses xs:ID and xs:IDREF. Ignore surrounding XML whitespace
    // when joining them, but keep the original attributes in the reported data.
    fn named_principals<'a>(&'a self, context: &'a str) -> impl Iterator<Item = &'a Principal> {
        const SPACE: [char; 4] = [' ', '\t', '\n', '\r'];
        let id = context.trim_matches(SPACE);
        self.principals.iter().filter(move |p| {
            !id.is_empty()
                && p.id
                    .as_deref()
                    .is_some_and(|name| name.trim_matches(SPACE) == id)
        })
    }

    /// The principal the actions run as: the one the actions' `Context` names, or the only one
    /// when there is no `Context`. A `Context` that names none is a problem.
    fn principal(&self) -> Option<&Principal> {
        match &self.context {
            Some(context) => {
                let mut matches = self.named_principals(context);
                let first = matches.next()?;
                matches.next().is_none().then_some(first)
            }
            None if self.principals.len() == 1 => self.principals.first(),
            None => None,
        }
    }

    fn check_context(&mut self) {
        match &self.context {
            Some(context) => {
                let count = self.named_principals(context).count();
                let why = match count {
                    0 => "no principal",
                    1 => return,
                    _ => "more than one principal",
                };
                self.problems
                    .push(format!("The actions' Context {context:?} names {why}"));
            }
            None if self.principals.len() > 1 => self.problems.push(
                "The actions have no Context, and the task has more than one principal".into(),
            ),
            _ => {}
        }
    }
}

// --- finding the task files ---------------------------------------------------------------------

/// The `Tasks` folder of `System32` that the last name of `parts` is in, at any depth: its index.
fn tasks_folder(parts: &[String]) -> Option<usize> {
    (1..parts.len().saturating_sub(1)).rev().find(|&i| {
        parts[i].eq_ignore_ascii_case("Tasks") && parts[i - 1].eq_ignore_ascii_case("System32")
    })
}

/// Whether a file name is a `.job` file's (`At1.job`, in any case).
fn is_job_name(name: &str) -> bool {
    name.len() > 4
        && name
            .get(name.len() - 4..)
            .is_some_and(|extension| extension.eq_ignore_ascii_case(".job"))
}

/// Whether the last name of `parts` is a `.job` file directly in Task Scheduler 1.0's folder,
/// `Windows\Tasks`.
fn in_job_folder(parts: &[String]) -> bool {
    let [.., windows, tasks, file] = parts else {
        return false;
    };
    is_job_name(file)
        && tasks.eq_ignore_ascii_case("Tasks")
        && windows.eq_ignore_ascii_case("Windows")
}

/// The files `-d`, `auto-parse` and disk-image staging select: every file below a
/// `Windows\System32\Tasks` folder, and the `.job` files in `Windows\Tasks`.
pub(crate) fn is_task_path(path: &Path) -> bool {
    let parts = parts(path);
    tasks_folder(&parts).is_some() || in_job_folder(&parts)
}

/// A task file to read.
struct Source {
    path: PathBuf,
    /// The file as `SourceFile` shows it: below the input directory, or its name.
    shown: String,
    /// The task's name from where the file is: its path below the `Tasks` folder, or a `.job`
    /// file's name without its extension.
    name: Option<String>,
    /// A `.job` file by its name and folder. The content decides which reader reads it.
    job: bool,
}

fn task_name(parts: &[String], folder: usize) -> String {
    format!("\\{}", parts[folder + 1..].join("\\"))
}

/// The name of the task a `.job` file holds: its file name without the extension.
fn job_task_name(file: &str) -> String {
    format!("\\{}", &file[..file.len() - 4])
}

/// The task files under `dir`, in path order: the files below every `System32\Tasks` folder and
/// the `.job` files in every `Windows\Tasks` folder. When `dir` itself is named `Tasks` (a copy
/// of one), every file below it, named from it: the `.job` files directly in it are `.job` files,
/// and `SA.DAT` and `desktop.ini` there (the Task Scheduler service's state file and the folder's
/// shell settings) are not read. A `Tasks` folder higher up the path (a case folder, say) does
/// not count.
fn find_tasks(dir: &Path) -> Vec<Source> {
    let base = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
    let base_parts = parts(&base);
    let copied = base_parts
        .last()
        .filter(|name| name.eq_ignore_ascii_case("Tasks"))
        .map(|_| base_parts.len() - 1);
    util::find_files(dir, |_| true)
        .into_iter()
        .filter_map(|path| {
            let relative = parts(path.strip_prefix(dir).unwrap_or(&path));
            let mut full = base_parts.clone();
            full.extend(relative.iter().cloned());
            let shown = relative.join("/");
            if let Some(folder) = tasks_folder(&full) {
                return Some(Source {
                    name: Some(task_name(&full, folder)),
                    shown,
                    path,
                    job: false,
                });
            }
            let file = full.last()?;
            let directly_in_copy = copied.is_some() && relative.len() == 1;
            if in_job_folder(&full) || (directly_in_copy && is_job_name(file)) {
                return Some(Source {
                    name: Some(job_task_name(file)),
                    shown,
                    path,
                    job: true,
                });
            }
            if directly_in_copy
                && (file.eq_ignore_ascii_case("SA.DAT") || file.eq_ignore_ascii_case("desktop.ini"))
            {
                return None;
            }
            let folder = copied?;
            Some(Source {
                name: Some(task_name(&full, folder)),
                shown,
                path,
                job: false,
            })
        })
        .collect()
}

fn file_source(path: &Path) -> Source {
    let full = parts(&std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()));
    let file = full.last().cloned().unwrap_or_default();
    let folder = tasks_folder(&full);
    let job = folder.is_none() && is_job_name(&file);
    Source {
        name: match folder {
            Some(folder) => Some(task_name(&full, folder)),
            None => in_job_folder(&full).then(|| job_task_name(&file)),
        },
        shown: file,
        path: path.to_path_buf(),
        job,
    }
}

/// Whether `data` starts as XML text does: with a byte order mark, or with `<` after white space
/// (in UTF-8 or UTF-16).
fn looks_like_xml(data: &[u8]) -> bool {
    if data.starts_with(&[0xFF, 0xFE])
        || data.starts_with(&[0xFE, 0xFF])
        || data.starts_with(&[0xEF, 0xBB, 0xBF])
    {
        return true;
    }
    data.iter()
        .find(|&&b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 0))
        .is_some_and(|&b| b == b'<')
}

/// Why a file gave no task.
enum Skip {
    NotTask(String),
    Unreadable(String),
}

fn read_source(source: &Source) -> Result<Task, Skip> {
    let metadata = source
        .path
        .symlink_metadata()
        .map_err(|e| Skip::Unreadable(e.to_string()))?;
    if !metadata.is_file() {
        return Err(Skip::Unreadable(
            "expected a regular file, symbolic links are not followed".into(),
        ));
    }
    let size = metadata.len();
    if size > MAX_TASK_SIZE {
        return Err(Skip::Unreadable(format!(
            "too large for a task file ({size} bytes)"
        )));
    }
    let mut data = Vec::with_capacity(size as usize);
    File::open(&source.path)
        .and_then(|f| f.take(MAX_TASK_SIZE + 1).read_to_end(&mut data))
        .map_err(|e| Skip::Unreadable(e.to_string()))?;
    if data.len() as u64 > MAX_TASK_SIZE {
        return Err(Skip::Unreadable(
            "grew beyond the size limit while reading".into(),
        ));
    }
    // A `.job` file holding task XML is read as XML, and a file of a Tasks folder holding a
    // `.job` file's binary data is read as one.
    let as_job = !looks_like_xml(&data) && (source.job || job::looks_like_job(&data));
    let read = if as_job { job::read } else { xml::read };
    let mut task = read(&data).map_err(Skip::NotTask)?;
    task.check_context();
    if source.path.to_str().is_none() {
        task.problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }
    Ok(task)
}

// --- run ----------------------------------------------------------------------------------------

/// Run the command; returns the exit status.
pub fn run(opts: &ScheduledTasksOptions) -> i32 {
    let no_color = opts.common.no_color;
    let data_on_stdout = opts.data_on_stdout();
    let report_error = |bar: Option<&ProgressBar>, msg: &str| {
        if data_on_stdout {
            eprintln!("{msg}");
        } else {
            progress::suspended(bar, || error_msg(no_color, msg));
        }
    };

    // --- inputs ---------------------------------------------------------------------------
    let sources = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            vec![file_source(f)]
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let found = find_tasks(d);
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No scheduled task files (Windows\\System32\\Tasks or Windows\\Tasks\\*.job) \
                         were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    // Wait for a task before creating or truncating the output. The shared sink still checks
    // every input for aliases before any write.
    let start_output = || {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
            sources.iter().map(|source| source.path.clone()).collect()
        })?
        .map(|sink| Records::new(sink, opts.output_type()))
        .transpose()
        .map_err(|e| format!("Could not write the records: {e}"))
    };
    if !data_on_stdout {
        let total: u64 = sources
            .iter()
            .filter_map(|source| source.path.symlink_metadata().ok())
            .filter(|m| m.is_file())
            .map(|m| m.len())
            .sum();
        p_label(no_color, "Task files: ", &fmt_num(sources.len()));
        p_label(no_color, "Total file size: ", &util::size_display(total));
        p(None, "", true);
    }
    let bar = (!data_on_stdout).then(|| {
        p(
            JunteiColor::Orange.rdg(no_color),
            "Parsing in progress. Please wait.",
            true,
        );
        p(None, "", true);
        progress::progress_bar(sources.len(), no_color)
    });

    // --- read and write ---------------------------------------------------------------------
    let mut stats = Stats::default();
    let mut records = None;
    let mut printed = 0usize;
    for source in &sources {
        if let Some(b) = &bar {
            b.set_message(progress::message(&source.path));
        }
        match read_source(source) {
            Ok(task) => {
                if stats.tasks == 0 {
                    records = match start_output() {
                        Ok(writer) => writer,
                        Err(msg) => {
                            if let Some(b) = &bar {
                                b.abandon();
                            }
                            report_error(None, &msg);
                            return 1;
                        }
                    };
                }
                let rows = rows(source, &task);
                stats.count(&rows);
                if let Some(records) = records.as_mut() {
                    for row in &rows {
                        if let Err(e) = records.write(row) {
                            if let Some(b) = &bar {
                                b.abandon();
                            }
                            report_error(None, &format!("Could not write the records: {e}"));
                            return 1;
                        }
                    }
                }
            }
            Err(skip) => {
                let message = match skip {
                    Skip::NotTask(why) => {
                        stats.not_tasks += 1;
                        format!("Not read: {}: {why}", source.shown)
                    }
                    Skip::Unreadable(why) => {
                        stats.unreadable += 1;
                        format!("Could not read {}: {why}", source.shown)
                    }
                };
                printed += 1;
                if printed <= MAX_PRINTED_ERRORS {
                    report_error(bar.as_ref(), &message);
                }
            }
        }
        if let Some(b) = &bar {
            b.inc(1);
        }
    }
    if printed > MAX_PRINTED_ERRORS {
        report_error(
            bar.as_ref(),
            &format!(
                "{} more files could not be read",
                fmt_num(printed - MAX_PRINTED_ERRORS)
            ),
        );
    }
    if let Some(b) = &bar {
        b.finish_with_message(progress::finished_message(no_color));
    }
    if let Some(records) = records
        && let Err(e) = records.finish()
    {
        report_error(None, &format!("Could not write the records: {e}"));
        return 1;
    }
    if stats.tasks == 0 && stats.unreadable == 0 {
        report_error(None, "No scheduled tasks were found");
    }

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        print_summary(&stats, no_color);
        if stats.tasks > 0 {
            if let Some(out) = &opts.output {
                p_label(
                    no_color,
                    "Results saved: ",
                    &format!("{} ({})", out.display(), util::file_size_display(out)),
                );
            } else {
                p(
                    None,
                    "To save every record, add -o <FILE> (-t csv, json or jsonl).",
                    true,
                );
            }
        }
    }
    i32::from(stats.tasks == 0)
}

// --- records ------------------------------------------------------------------------------------

/// One record: a task and one of its actions (none for a task without actions).
struct Row<'a> {
    source: &'a Source,
    task: &'a Task,
    name: Cow<'a, str>,
    /// Whether the URI names the task as its file's path does.
    path_matches_uri: Option<bool>,
    principal: Option<&'a Principal>,
    action: Option<(usize, &'a Action)>,
}

/// Keep the original text in the evidence, but don't derive names from blank fields.
fn non_blank(value: Option<&str>) -> Option<&str> {
    value.filter(|s| !s.trim().is_empty())
}

impl<'a> Row<'a> {
    /// The account the action runs as, and where it comes from: the principal's user, or its
    /// group when it has no user.
    fn user(&self) -> (Option<String>, Option<&'static str>) {
        let Some(principal) = self.principal else {
            return (None, None);
        };
        let name = |id: &str| account_name(id).unwrap_or(id).to_owned();
        if let Some(user) = non_blank(principal.user_id.as_deref()) {
            (Some(name(user)), Some("Principal UserId"))
        } else if let Some(group) = non_blank(principal.group_id.as_deref()) {
            (Some(name(group)), Some("Principal GroupId"))
        } else {
            (None, None)
        }
    }

    fn action<T>(&self, value: impl Fn(&'a Action) -> Option<T>) -> Option<T> {
        self.action.and_then(|(_, a)| value(a))
    }
}

/// A task's records: one per action, or one without an action.
fn rows<'a>(source: &'a Source, task: &'a Task) -> Vec<Row<'a>> {
    let uri = non_blank(task.uri.as_deref());
    let name = source
        .name
        .as_deref()
        .or(uri)
        .map(Cow::Borrowed)
        .unwrap_or_else(|| {
            let file = source
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            if task.format == "JOB" && is_job_name(&file) {
                Cow::Owned(job_task_name(&file))
            } else {
                Cow::Owned(format!("\\{file}"))
            }
        });
    let path_matches_uri = source.name.as_ref().zip(uri).map(|(n, u)| {
        n.trim_start_matches('\\')
            .eq_ignore_ascii_case(u.trim_start_matches('\\'))
    });
    let principal = task.principal();
    let row = |action| Row {
        source,
        task,
        name: name.clone(),
        path_matches_uri,
        principal,
        action,
    };
    if task.actions.is_empty() {
        vec![row(None)]
    } else {
        task.actions
            .iter()
            .enumerate()
            .map(|action| row(Some(action)))
            .collect()
    }
}

const CSV_HEADER: &[&str] = &[
    "RegistrationDate",
    "RegistrationTimeZone",
    "LastRunTime",
    "LastRunTimeZone",
    "TaskName",
    "Enabled",
    "Hidden",
    "ActionIndex",
    "ActionCount",
    "ActionType",
    "Command",
    "Args",
    "WorkingDirectory",
    "COM-ClassID",
    "ActionData",
    "User",
    "UserSource",
    "LogonType",
    "RunLevel",
    "Triggers",
    "ExitCode",
    "Status",
    "Author",
    "Description",
    "URI",
    "PathMatchesURI",
    "TaskSource",
    "TaskVersion",
    "Documentation",
    "SecurityDescriptor",
    "Context",
    "UserID",
    "GroupID",
    "Settings",
    "TriggerDetails",
    "PrincipalDetails",
    "ActionDetails",
    "TaskData",
    "JobDetails",
    "UnknownXML",
    "Format",
    "FormatVersion",
    "SourceFile",
    "Problems",
];

/// The values of a record, in [`CSV_HEADER`] order; `null` for an empty value. Booleans and
/// numbers keep their type in JSON, and the details are objects and lists.
fn values(r: &Row<'_>) -> Vec<Json> {
    let s = |value: Option<&str>| value.map_or(Json::Null, |v| json!(v));
    let t = r.task;
    let principal = |value: fn(&Principal) -> Option<&str>| r.principal.and_then(value);
    let (user, user_source) = r.user();
    vec![
        s(t.registration_date.as_deref()),
        s(t.registration_time_zone.as_deref()),
        s(t.last_run_time.as_deref()),
        s(t.last_run_time_zone.as_deref()),
        json!(r.name),
        t.enabled.map_or(Json::Null, |b| json!(b)),
        t.hidden.map_or(Json::Null, |b| json!(b)),
        r.action.map_or(Json::Null, |(i, _)| json!(i)),
        json!(t.actions.len()),
        s(r.action(|a| Some(a.kind.as_str()))),
        s(r.action(|a| a.command.as_deref())),
        s(r.action(|a| a.args.as_deref())),
        s(r.action(|a| a.working_directory.as_deref())),
        s(r.action(|a| a.class_id.as_deref())),
        s(r.action(|a| a.data.as_deref())),
        s(user.as_deref()),
        s(user_source),
        s(principal(|p| p.logon_type.as_deref())),
        s(principal(|p| p.run_level.as_deref())),
        json!(
            t.triggers
                .iter()
                .map(|trigger| trigger.summary.as_str())
                .collect::<Vec<_>>()
        ),
        s(t.exit_code.as_deref()),
        s(t.status.as_deref()),
        s(t.author.as_deref()),
        s(t.description.as_deref()),
        s(t.uri.as_deref()),
        r.path_matches_uri.map_or(Json::Null, |m| json!(m)),
        s(t.source.as_deref()),
        s(t.version.as_deref()),
        s(t.documentation.as_deref()),
        s(t.security_descriptor.as_deref()),
        s(t.context.as_deref()),
        s(principal(|p| p.user_id.as_deref())),
        s(principal(|p| p.group_id.as_deref())),
        Json::Object(t.settings.clone()),
        json!(
            t.triggers
                .iter()
                .map(|trigger| &trigger.details)
                .collect::<Vec<_>>()
        ),
        json!(
            t.principals
                .iter()
                .map(|principal| &principal.details)
                .collect::<Vec<_>>()
        ),
        r.action
            .map_or(Json::Null, |(_, a)| Json::Object(a.details.clone())),
        s(t.data.as_deref()),
        Json::Object(t.job.clone()),
        json!(t.unknown),
        json!(t.format),
        s(t.format_version.as_deref()),
        json!(r.source.shown),
        json!(t.problems),
    ]
}

/// A value as a CSV cell: lists of text joined with `; `, other lists and objects as compact
/// JSON, and nothing for an empty one.
fn cell(value: Json) -> String {
    match value {
        Json::Null => String::new(),
        Json::String(s) => s,
        Json::Array(items) if items.iter().all(Json::is_string) => items
            .iter()
            .filter_map(Json::as_str)
            .collect::<Vec<_>>()
            .join("; "),
        Json::Array(items) if items.is_empty() => String::new(),
        Json::Object(map) if map.is_empty() => String::new(),
        other => other.to_string(),
    }
}

fn csv_row(r: &Row<'_>) -> Vec<String> {
    values(r).into_iter().map(cell).collect()
}

fn json_record(r: &Row<'_>) -> Json {
    let mut record = Map::new();
    for (key, value) in CSV_HEADER.iter().zip(values(r)) {
        record.insert((*key).into(), value);
    }
    Json::Object(record)
}

/// Where the records go.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    fn new(out: Box<dyn Write>, output_type: ScheduledTasksOutputType) -> io::Result<Self> {
        Ok(match output_type {
            ScheduledTasksOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            ScheduledTasksOutputType::Json => Records::Json(out, true),
            ScheduledTasksOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, row: &Row<'_>) -> io::Result<()> {
        match self {
            Records::Csv(csv) => csv.write_record(csv_row(row))?,
            Records::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &json_record(row), *pretty)?;
                out.write_all(b"\n")?;
            }
        }
        Ok(())
    }

    fn finish(self) -> io::Result<()> {
        match self {
            Records::Csv(mut csv) => csv.flush(),
            Records::Json(mut out, _) => out.flush(),
        }
    }
}

// --- summary ------------------------------------------------------------------------------------

/// What the summary counts.
#[derive(Default)]
struct Stats {
    tasks: usize,
    not_tasks: usize,
    unreadable: usize,
    disabled: usize,
    hidden: usize,
    actions: BTreeMap<String, usize>,
    triggers: BTreeMap<String, usize>,
    run_as: BTreeMap<String, usize>,
    /// Tasks by file format (`XML`, `JOB`).
    formats: BTreeMap<String, usize>,
    /// `.job` tasks with a last run time.
    last_runs: usize,
    problems: usize,
    unknown: usize,
    /// (task name, URI) of tasks whose URI is not their file's path.
    renamed: Vec<(String, String)>,
    renamed_count: usize,
    /// What the tasks outside `\Microsoft\` run.
    programs: Vec<String>,
    program_count: usize,
}

impl Stats {
    fn count(&mut self, rows: &[Row<'_>]) {
        let Some(first) = rows.first() else {
            return;
        };
        let task = first.task;
        self.tasks += 1;
        *self.formats.entry(task.format.to_owned()).or_default() += 1;
        if task.last_run_time.is_some() {
            self.last_runs += 1;
        }
        if task.enabled == Some(false) {
            self.disabled += 1;
        }
        if task.hidden == Some(true) {
            self.hidden += 1;
        }
        for trigger in &task.triggers {
            let kind = trigger
                .details
                .get("Type")
                .and_then(Json::as_str)
                .unwrap_or_default();
            let kind = match kind {
                "BootTrigger"
                | "LogonTrigger"
                | "IdleTrigger"
                | "TimeTrigger"
                | "CalendarTrigger"
                | "EventTrigger"
                | "RegistrationTrigger"
                | "SessionStateChangeTrigger"
                | "WnfStateChangeTrigger" => kind.trim_end_matches("Trigger"),
                // Task Scheduler 1.0's types, counted with their 2.0 equivalents.
                "ONCE" => "Time",
                "DAILY" | "WEEKLY" | "MONTHLYDATE" | "MONTHLYDOW" => "Calendar",
                "EVENT_ON_IDLE" => "Idle",
                "EVENT_AT_SYSTEMSTART" => "Boot",
                "EVENT_AT_LOGON" => "Logon",
                _ => "other",
            };
            *self.triggers.entry(kind.to_owned()).or_default() += 1;
        }
        let (user, _) = first.user();
        let shown = user
            .as_deref()
            .map_or_else(|| "(not recorded)".into(), |u| display(u, 64));
        *self.run_as.entry(shown).or_default() += 1;
        if !task.problems.is_empty() {
            self.problems += 1;
        }
        if !task.unknown.is_empty() {
            self.unknown += 1;
        }
        if first.path_matches_uri == Some(false) {
            self.renamed_count += 1;
            if self.renamed.len() < MAX_PRINTED {
                self.renamed.push((
                    display(&first.name, 200),
                    display(task.uri.as_deref().unwrap_or_default(), 200),
                ));
            }
        }
        let outside = !first.name.to_lowercase().starts_with("\\microsoft\\");
        for row in rows {
            let Some((_, action)) = row.action else {
                continue;
            };
            let kind = match action.kind.as_str() {
                kind @ ("Exec" | "ComHandler" | "SendEmail" | "ShowMessage") => kind,
                _ => "other",
            };
            *self.actions.entry(kind.to_owned()).or_default() += 1;
            if !outside {
                continue;
            }
            self.program_count += 1;
            if self.programs.len() >= MAX_PRINTED {
                continue;
            }
            let what = match action.kind.as_str() {
                "Exec" => format!(
                    "{} {}",
                    action.command.as_deref().unwrap_or("(no command)"),
                    action.args.as_deref().unwrap_or_default()
                ),
                "ComHandler" => format!(
                    "COM handler {}",
                    action.class_id.as_deref().unwrap_or("(no class ID)")
                ),
                other => format!("{other}: {}", action.data.as_deref().unwrap_or_default()),
            };
            let what = display(&what, 200);
            let what = what.trim_end_matches(':');
            let mut notes = Vec::new();
            if let Some(user) = &user {
                notes.push(display(user, 64));
            }
            if task.enabled == Some(false) {
                notes.push("disabled".into());
            }
            if task.hidden == Some(true) {
                notes.push("hidden".into());
            }
            if let Some(time) = &task.last_run_time {
                notes.push(format!("last run {time} (local time)"));
            }
            let notes = if notes.is_empty() {
                String::new()
            } else {
                format!("  [{}]", notes.join(", "))
            };
            self.programs
                .push(format!("{}: {what}{notes}", display(&row.name, 200)));
        }
    }
}

/// Text from a task as the summary prints it: control characters as spaces, at most `max`
/// characters.
fn display(text: &str, max: usize) -> String {
    let clean: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    xml::short(clean.trim(), max)
}

/// The most frequent entries first, at most [`MAX_PRINTED`] of them.
fn counts(map: &BTreeMap<String, usize>) -> String {
    let mut list: Vec<_> = map.iter().collect();
    list.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let mut out: Vec<String> = list
        .iter()
        .take(MAX_PRINTED)
        .map(|(k, n)| format!("{k}: {}", fmt_num(**n)))
        .collect();
    if list.len() > MAX_PRINTED {
        let rest: usize = list[MAX_PRINTED..].iter().map(|(_, n)| **n).sum();
        out.push(format!("others: {}", fmt_num(rest)));
    }
    out.join(", ")
}

fn print_summary(stats: &Stats, no_color: bool) {
    p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
    p_label(
        no_color,
        "Tasks: ",
        &format!(
            "{} (disabled: {}, hidden: {})",
            fmt_num(stats.tasks),
            fmt_num(stats.disabled),
            fmt_num(stats.hidden)
        ),
    );
    if stats.formats.contains_key("JOB") {
        p_label(
            no_color,
            "Formats: ",
            &format!(
                "{} (.job files with a last run time: {})",
                counts(&stats.formats),
                fmt_num(stats.last_runs)
            ),
        );
    }
    if !stats.actions.is_empty() {
        p_label(no_color, "Actions: ", &counts(&stats.actions));
    }
    if !stats.triggers.is_empty() {
        p_label(no_color, "Triggers: ", &counts(&stats.triggers));
    }
    if !stats.run_as.is_empty() {
        p_label(no_color, "Run as: ", &counts(&stats.run_as));
    }
    if stats.not_tasks > 0 {
        p_label(
            no_color,
            "Files that are not task definitions: ",
            &fmt_num(stats.not_tasks),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    if stats.problems > 0 {
        p_label(
            no_color,
            "Tasks with problems (see Problems): ",
            &fmt_num(stats.problems),
        );
    }
    if stats.unknown > 0 {
        p_label(
            no_color,
            "Tasks with elements the schema does not have (see UnknownXML): ",
            &fmt_num(stats.unknown),
        );
    }
    if stats.renamed_count > 0 {
        p(None, "", true);
        p(
            JunteiColor::Orange.rdg(no_color),
            &format!(
                "Tasks whose URI is not their file's path: {}",
                fmt_num(stats.renamed_count)
            ),
            true,
        );
        for (name, uri) in &stats.renamed {
            p(None, &format!("  {name}  (URI {uri})"), true);
        }
    }
    if stats.program_count > 0 {
        p(None, "", true);
        p(
            JunteiColor::Orange.rdg(no_color),
            &format!(
                "Actions of tasks outside \\Microsoft\\: {}",
                fmt_num(stats.program_count)
            ),
            true,
        );
        for program in &stats.programs {
            p(None, &format!("  {program}"), true);
        }
        if stats.program_count > stats.programs.len() {
            p(
                None,
                &format!(
                    "  … and {} more",
                    fmt_num(stats.program_count - stats.programs.len())
                ),
                true,
            );
        }
    }
    p(None, "", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_files_are_selected_by_folder() {
        for path in [
            "C/Windows/System32/Tasks/GameOver",
            "HOST/C/WINDOWS/system32/tasks/Microsoft/Windows/Defrag/ScheduledDefrag",
            "C/Windows/Tasks/At1.job",
            "HOST/C/WINDOWS/TASKS/GoogleUpdateTaskMachineUA.JOB",
        ] {
            assert!(is_task_path(Path::new(path)), "{path}");
        }
        for path in [
            "C/Windows/System32/Tasks",
            "C/Users/a/Tasks/x.xml",
            "C/Windows/SysWOW64/Tasks/x",
            "C/Windows/Tasks/SA.DAT",
            "C/Windows/Tasks/desktop.ini",
            "C/Windows/Tasks/Old/At1.job",
            "C/Users/a/Tasks/At1.job",
            "C/Windows/Tasks/.job",
        ] {
            assert!(!is_task_path(Path::new(path)), "{path}");
        }
        assert_eq!(job_task_name("At1.job"), r"\At1");
        let full = parts(Path::new(
            "case/C/Windows/System32/Tasks/Microsoft/Windows/Defrag/ScheduledDefrag",
        ));
        assert_eq!(
            task_name(&full, tasks_folder(&full).unwrap()),
            r"\Microsoft\Windows\Defrag\ScheduledDefrag"
        );
    }

    #[test]
    fn columns_and_details_keep_their_names_in_json() {
        for name in CSV_HEADER {
            assert_eq!(crate::output_schema::name(name), *name);
        }
        let data = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_files/scheduled_tasks/synthetic/C/Windows/System32/Tasks/Everything"
        ))
        .unwrap();
        let task = xml::read(&data).unwrap();
        let source = Source {
            path: PathBuf::from("Everything"),
            shown: "Everything".into(),
            name: Some("\\Everything".into()),
            job: false,
        };
        for row in rows(&source, &task) {
            let record = json_record(&row);
            let mut normalized = record.clone();
            crate::output_schema::normalize(&mut normalized).unwrap();
            assert_eq!(normalized, record);
        }
        // And a .job file with every field, its job details and its triggers.
        let data = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_files/scheduled_tasks/synthetic_jobs/C/Windows/Tasks/Everything.job"
        ))
        .unwrap();
        let task = job::read(&data).unwrap();
        assert!(!task.job.is_empty() && task.triggers.len() == 9);
        let source = Source {
            path: PathBuf::from("Everything.job"),
            shown: "Everything.job".into(),
            name: Some("\\Everything".into()),
            job: true,
        };
        for row in rows(&source, &task) {
            let record = json_record(&row);
            let mut normalized = record.clone();
            crate::output_schema::normalize(&mut normalized).unwrap();
            assert_eq!(normalized, record);
        }
    }

    #[test]
    fn xml_and_job_files_are_told_apart_by_their_start() {
        assert!(looks_like_xml(b"\xff\xfe<\0"));
        assert!(looks_like_xml(b"\xef\xbb\xbf<Task/>"));
        assert!(looks_like_xml(b" \r\n<Task/>"));
        assert!(looks_like_xml(b"<\0T\0"));
        assert!(!looks_like_xml(b"\x01\x06\x01\x00"));
        assert!(!looks_like_xml(b""));
        let mut job = vec![0u8; 68];
        job[..4].copy_from_slice(&[0x01, 0x06, 0x01, 0x00]);
        assert!(job::looks_like_job(&job));
        job[2] = 2;
        assert!(!job::looks_like_job(&job));
        assert!(!job::looks_like_job(&[0x01, 0x06, 0x01, 0x00]));
    }

    #[test]
    fn context_matches_a_unique_xml_id_without_changing_the_evidence() {
        let mut task = xml::read(br#"<Task><Principals>
            <Principal id="LocalSystem"><UserId>S-1-5-18</UserId></Principal>
            </Principals><Actions Context="LocalSystem "><Exec><Command>x</Command></Exec></Actions></Task>"#).unwrap();
        task.check_context();
        assert!(task.problems.is_empty(), "{:?}", task.problems);
        assert_eq!(task.context.as_deref(), Some("LocalSystem "));
        assert_eq!(
            task.principal().unwrap().user_id.as_deref(),
            Some("S-1-5-18")
        );
        task.context = Some("localsystem".into());
        assert!(task.principal().is_none(), "IDs are case-sensitive");
        task.context = Some("LocalSystem".into());
        task.principals.push(Principal {
            id: Some("\tLocalSystem".into()),
            user_id: Some("other".into()),
            ..Default::default()
        });
        task.check_context();
        assert!(task.principal().is_none(), "duplicate IDs are ambiguous");
        assert!(
            task.problems
                .iter()
                .any(|p| p.contains("more than one principal"))
        );
    }

    #[test]
    fn the_principal_is_chosen_by_context() {
        let mut task = Task {
            context: Some("System".into()),
            principals: vec![
                Principal {
                    id: Some("User".into()),
                    user_id: Some("HOST01\\analyst".into()),
                    ..Default::default()
                },
                Principal {
                    id: Some("System".into()),
                    user_id: Some("S-1-5-18".into()),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(
            task.principal().unwrap().user_id.as_deref(),
            Some("S-1-5-18")
        );
        task.context = Some("Missing".into());
        assert!(task.principal().is_none());
        task.check_context();
        assert_eq!(
            task.problems,
            ["The actions' Context \"Missing\" names no principal"]
        );
        task.context = None;
        assert!(task.principal().is_none());
        task.principals.pop();
        assert_eq!(
            task.principal().unwrap().user_id.as_deref(),
            Some("HOST01\\analyst")
        );
    }

    #[test]
    fn cells_join_text_lists_and_keep_structures_as_json() {
        assert_eq!(cell(json!(["a", "b"])), "a; b");
        assert_eq!(cell(json!([])), "");
        assert_eq!(cell(json!({})), "");
        assert_eq!(
            cell(json!([{"Type": "BootTrigger"}])),
            r#"[{"Type":"BootTrigger"}]"#
        );
        assert_eq!(cell(json!(true)), "true");
        assert_eq!(cell(json!(2)), "2");
    }
}
