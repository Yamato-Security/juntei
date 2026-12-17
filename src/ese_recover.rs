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

//! `ese-recover`: write a recovered copy of a dirty ESE database, its transaction logs replayed
//! as Windows' soft recovery (`esentutl /r`) would, marked as shut down cleanly, for tools that
//! read only consistent databases. The database and its logs are only read; the copy is a new
//! file that is never one of them.

use crate::cli::EseRecoverOptions;
use crate::color::JunteiColor;
use crate::ese_replay::{self, Replay};
use crate::util::{self, check_output, error_msg, fmt_num, p, p_label};
use ese::DatabaseState;
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Run the command; returns the exit status.
pub fn run(opts: &EseRecoverOptions) -> i32 {
    let no_color = opts.common.no_color;
    let fail = |msg: &str| {
        error_msg(no_color, msg);
        1
    };
    let database = &opts.filepath;
    if !database.is_file() {
        return fail(&format!("The file does not exist: {}", database.display()));
    }
    let logs: PathBuf = opts.logs.clone().unwrap_or_else(|| {
        database
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
    });
    if !logs.is_dir() {
        return fail(&format!("The directory does not exist: {}", logs.display()));
    }
    if let Err(msg) = check_output(&opts.output, false, opts.clobber) {
        return fail(&msg);
    }
    // -l selects which logs to replay. It must never make the original logs writable.
    // Check hard links and links to both sets of inputs before opening an output.
    let inputs = || {
        let mut inputs = vec![database.clone()];
        inputs.extend(ese_replay::log_files(database));
        inputs.extend(ese_replay::registry_inputs(database));
        if opts.logs.is_some() {
            inputs.extend(ese_replay::log_files_in(&logs));
        }
        inputs
    };
    if let Err(msg) = crate::registry::check_not_read(&opts.output, inputs) {
        return fail(&msg);
    }

    let data = match std::fs::read(database) {
        Ok(data) => data,
        Err(e) => return fail(&format!("Could not read {}: {e}", database.display())),
    };
    p_label(no_color, "Database: ", &database.display().to_string());
    p_label(no_color, "SHA-256: ", &hash(&data));
    p_label(
        no_color,
        "Transaction log search directory: ",
        &logs.display().to_string(),
    );
    p(None, "", true);
    let opened = match ese_replay::open_with_logs_in(&data, database, opts.logs.as_deref(), true) {
        Ok(opened) => opened,
        Err(e) => {
            return fail(&format!(
                "Could not open {} as an ESE database: {e}",
                database.display()
            ));
        }
    };
    let copy: Cow<'_, [u8]> = match (&opened.replay, opened.db.header.state) {
        (Replay::NotNeeded, DatabaseState::CleanShutdown) => {
            // Database::open is deliberately tolerant for forensic reading. A clean
            // state field alone cannot establish that the header or file is intact.
            let page_size = opened.db.header.page_size as usize;
            if opened.db.header.from_shadow
                || opened
                    .db
                    .problems
                    .iter()
                    .any(|p| p.starts_with("file header checksum mismatch"))
            {
                return fail("The primary database header is damaged. No copy was written.");
            }
            if data.len() < page_size * 3
                || !data.len().is_multiple_of(page_size)
                || opened.db.tables.is_empty()
            {
                return fail(
                    "The database is incomplete or lacks a readable catalog. No copy was written.",
                );
            }
            p(
                None,
                "The database was shut down cleanly: there is nothing to replay, so the copy is identical.",
                true,
            );
            Cow::Borrowed(&data)
        }
        (Replay::NotNeeded, state) => {
            return fail(&format!(
                "The database is in state {state:?}, neither left dirty nor shut down cleanly: it is not recovered."
            ));
        }
        (Replay::NoLogs, _) => {
            return fail(&format!(
                "The database was left dirty, but no transaction logs of its own (with its log signature) are in {}. Give their folder with -l.",
                logs.display()
            ));
        }
        (Replay::Refused { logs, reason }, _) => {
            let found = if logs.is_empty() {
                String::new()
            } else {
                format!(" ({})", logs.join(", "))
            };
            return fail(&format!(
                "Did not replay the transaction logs{found}: {reason}. No copy was written."
            ));
        }
        (Replay::Disabled, _) => {
            return fail("The log replay was turned off. No copy was written.");
        }
        (Replay::Applied { logs, report }, _) => {
            let Some(copy) = opened.db.recovered_file() else {
                return fail(
                    "The replay changed no pages that could be written. No copy was written.",
                );
            };
            p(
                JunteiColor::Green.rdg(no_color),
                "Transaction logs replayed:",
                true,
            );
            p_label(no_color, "Files: ", &logs.join(", "));
            if let Some(named_by) = &opened.logs_named_by {
                p_label(no_color, "Log folder named by: ", named_by);
            }
            if let Some((first, last)) = report.generations {
                p_label(
                    no_color,
                    "Generations: ",
                    &format!("{first:#X} to {last:#X}"),
                );
            }
            if let (Some(first), Some(last)) = (report.first_time, report.last_time) {
                p_label(no_color, "Log times: ", &format!("{first} to {last}"));
            }
            p_label(
                no_color,
                "Log records: ",
                &fmt_num(to_usize(report.records)),
            );
            p_label(
                no_color,
                "Page changes redone: ",
                &format!(
                    "{} ({} already in the file)",
                    fmt_num(to_usize(report.redone)),
                    fmt_num(to_usize(report.already_applied))
                ),
            );
            p_label(
                no_color,
                "Transactions committed: ",
                &fmt_num(to_usize(report.committed)),
            );
            p_label(
                no_color,
                "Transactions left open and rolled back: ",
                &fmt_num(report.rolled_back.len()),
            );
            p_label(no_color, "Pages changed: ", &fmt_num(report.pages_changed));
            for note in &report.notes {
                p(None, note, true);
            }
            p(None, "", true);
            Cow::Owned(copy)
        }
    };
    if let Err(e) = save_copy(&opts.output, &copy, opts.clobber) {
        return fail(&format!("Could not write {}: {e}", opts.output.display()));
    }
    p_label(
        no_color,
        "Recovered copy saved: ",
        &format!(
            "{} ({})",
            opts.output.display(),
            util::file_size_display(&opts.output)
        ),
    );
    p_label(no_color, "SHA-256: ", &hash(&copy));
    0
}

fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

// A failed write leaves the prior result intact. Replacing a file by name also
// avoids truncating a second file through a hard link or a late symlink.
fn save_copy(output: &Path, bytes: &[u8], clobber: bool) -> io::Result<()> {
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    if clobber {
        temp.persist(output)?;
    } else {
        temp.persist_noclobber(output)?;
    }
    Ok(())
}

fn hash(bytes: &[u8]) -> String {
    util::hex_lower(&Sha256::digest(bytes))
}
