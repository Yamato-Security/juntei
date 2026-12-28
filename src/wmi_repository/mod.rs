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

//! Structural, offline CIM repository inventory. No COM, WQL execution or carving.
//! A repository is a unit: never borrow a page map or a class from a different copy.

mod inventory;
mod links;
mod metadata;
mod output;
mod schema;
mod store;

use crate::cli::{CommonOptions, RegistryOutputType};
use crate::color::JunteiColor;
use crate::progress;
use crate::registry::RecordWriter;
use crate::util::{self, fmt_num, p, p_label};
use clap::{ArgGroup, Args};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

// auto-parse needs to distinguish a completed export with gaps from an I/O failure.
pub(crate) const PARTIAL_EXIT: i32 = 3;

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct Options {
    /// Directory to search recursively for WMI repositories
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// One OBJECTS.DATA file beside its index and mapping files
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Attribute these repositories to a known computer
    #[arg(help_heading = Some("Input"), long, value_name = "NAME", display_order = 102)]
    pub computer: Option<String>,

    #[arg(long, hide = true, requires = "computer")]
    pub computer_source: Option<String>,

    #[arg(long, hide = true, requires = "output")]
    pub report_partial: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, write the records to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite the output file
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl Options {
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

const FILES: [&str; 5] = [
    "OBJECTS.DATA",
    "INDEX.BTR",
    "MAPPING1.MAP",
    "MAPPING2.MAP",
    "MAPPING3.MAP",
];

pub(crate) fn is_objects_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(FILES[0])
}

pub(crate) fn repository_file(name: &str) -> bool {
    FILES.iter().any(|file| name.eq_ignore_ascii_case(file))
}

fn basename(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[derive(Default)]
struct Issues {
    messages: Vec<String>,
    omitted: usize,
    incomplete: bool,
}

impl Issues {
    fn add(&mut self, message: impl Into<String>) {
        self.incomplete = true;
        self.warn(message);
    }

    // Damage confined to an unused mapping does not make the selected inventory partial.
    fn warn(&mut self, message: impl Into<String>) {
        if self.messages.len() < 64 {
            self.messages.push(message.into());
        } else {
            self.omitted += 1;
        }
    }
    fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }
}

struct Input {
    path: Option<PathBuf>,
    shown: String,
    index: Option<PathBuf>,
    mappings: Vec<PathBuf>,
    ambiguous: bool,
}

fn discover(opts: &Options) -> Result<(Vec<Input>, Vec<PathBuf>), String> {
    let (dir, recursive) = if let Some(file) = &opts.filepath {
        if !is_objects_name(&basename(file)) || !file.symlink_metadata().is_ok_and(|m| m.is_file())
        {
            return Err(format!(
                "Expected a regular OBJECTS.DATA file: {}",
                file.display()
            ));
        }
        (
            file.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new(".")),
            false,
        )
    } else {
        let dir = opts
            .directory
            .as_deref()
            .ok_or("Expected an input directory")?;
        if !dir.is_dir() {
            return Err(format!("Not a directory: {}", dir.display()));
        }
        (dir, true)
    };
    let mut groups = BTreeMap::<PathBuf, BTreeMap<String, PathBuf>>::new();
    let mut sources = Vec::new();
    let mut warnings = 0;
    let mut walk = WalkDir::new(dir).follow_links(false);
    if !recursive {
        walk = walk.max_depth(1);
    }
    for entry in walk {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                if warnings < 8 {
                    eprintln!("WMI repository discovery: {e}");
                }
                warnings += 1;
                continue;
            }
        };
        if !entry.file_type().is_file() || !repository_file(&entry.file_name().to_string_lossy()) {
            continue;
        }
        if sources.len() >= 32_768 {
            return Err("Too many WMI repository files".into());
        }
        let path = entry.into_path();
        let files = groups
            .entry(path.parent().unwrap_or(dir).to_owned())
            .or_default();
        if files
            .insert(basename(&path).to_ascii_uppercase(), path.clone())
            .is_some()
        {
            // Case-sensitive images can contain two disagreeing copies.
            files.insert(String::new(), PathBuf::new());
        }
        sources.push(path);
    }
    let mut inputs = Vec::new();
    for (_, mut files) in groups {
        let path = files.remove(FILES[0]);
        let index = files.remove(FILES[1]);
        let ambiguous = files.remove("").is_some();
        // An index and mapping together are distinctive even if collection
        // missed the data file. A stray index or map alone is not sufficient.
        let Some(anchor) = path
            .as_ref()
            .or_else(|| index.as_ref().filter(|_| !files.is_empty()))
        else {
            continue;
        };
        let shown = anchor
            .strip_prefix(dir)
            .unwrap_or(anchor)
            .iter()
            .map(|s| s.to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        inputs.push(Input {
            shown,
            path,
            index,
            ambiguous,
            mappings: files.into_values().collect(),
        });
    }
    if inputs.is_empty() {
        return Err("No WMI repositories (OBJECTS.DATA) were found".into());
    }
    Ok((inputs, sources))
}

fn parse(opts: &Options) -> Result<i32, String> {
    let data_only = opts.data_on_stdout();
    let no_color = opts.common.no_color;
    let (inputs, sources) = discover(opts)?;
    if let Some(path) = &opts.output
        && (path.is_symlink() || repository_file(&basename(path)))
    {
        return Err("Choose an output path other than a link or WMI repository filename".into());
    }
    if !data_only {
        let size = sources
            .iter()
            .filter_map(|s| s.metadata().ok())
            .fold(0u64, |sum, m| sum.saturating_add(m.len()));
        p_label(no_color, "WMI repositories: ", &fmt_num(inputs.len()));
        p_label(no_color, "Total file size: ", &util::size_display(size));
        p(None, "", true);
    }
    let sink = crate::registry::sink(opts.output.as_ref(), opts.clobber, data_only, || sources)?;
    let mut writer = sink
        .map(|out| {
            RecordWriter::new(
                out,
                opts.output_type.unwrap_or(RegistryOutputType::Csv),
                output::COLUMNS,
            )
        })
        .transpose()
        .map_err(|e| e.to_string())?;
    let bar = (!data_only).then(|| {
        p(
            JunteiColor::Orange.rdg(no_color),
            "Parsing in progress. Please wait.",
            true,
        );
        p(None, "", true);
        progress::progress_bar(inputs.len(), no_color)
    });
    let mut stats = output::Stats::default();
    for input in &inputs {
        if let Some(b) = &bar {
            b.set_message(input.shown.clone());
        }
        output::export(input, opts, &mut writer, &mut stats)
            .map_err(|e| format!("Could not write records: {e}"))?;
        if let Some(b) = &bar {
            b.inc(1);
        }
    }
    if let Some(b) = bar {
        b.finish_with_message(progress::finished_message(no_color));
    }
    if let Some(writer) = writer {
        writer
            .finish()
            .map_err(|e| format!("Could not finish writing: {e}"))?;
    }
    if !data_only {
        stats.print(no_color);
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
    Ok(if stats.decoded() == 0 {
        1
    } else if opts.report_partial && stats.incomplete {
        PARTIAL_EXIT
    } else {
        0
    })
}

pub(crate) fn run(opts: &Options) -> i32 {
    match parse(opts) {
        Ok(code) => code,
        Err(msg) => {
            if opts.data_on_stdout() {
                eprintln!("{msg}");
            } else {
                util::error_msg(opts.common.no_color, &msg);
            }
            1
        }
    }
}
