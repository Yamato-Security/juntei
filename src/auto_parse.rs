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

//! `auto-parse`: discover collected Windows systems, run every Juntei parser in parallel, and
//! organize the results by computer. Parser commands run as child processes so one damaged
//! artifact cannot take down the whole collection and CPU-heavy parsers can run concurrently.

use crate::cli::{AutoOutputType, AutoParseOptions};
use crate::color::JunteiColor;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use chrono::Utc;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

mod disk_images;
mod flat_outputs;
pub(crate) mod shadow;
mod srum_outputs;
mod timeline;
mod timestamps;

#[cfg(test)]
pub(crate) use disk_images::tests::add_reparse_point;

const WORK_DIR_PREFIX: &str = ".juntei-work-";

const CATEGORIES: &[&str] = &[
    "Accounts",
    "Applications",
    "BrowserActivity",
    "Communication",
    "ExternalDevices",
    "FileAndFolderOpening",
    "FileExistence",
    "FileSystem",
    "LateralMovement",
    "NetworkActivity",
    "Persistence",
    "ProcessExecution",
    "Registry",
    "SecurityProducts",
    "ShellHistory",
    "SystemInformation",
];

/// Investigative categories are independent of a parser's storage format or command group.
fn artifact_category(artifact: &str) -> &'static str {
    match artifact {
        // Certificates are credentials: the CA's database says which account got one, and for
        // whom. DPAPI holds each account's saved passwords and keys.
        "certlog" | "dpapi" | "lsa-secrets" | "sam" => "Accounts",
        "app-history" => "Applications",
        "installed-programs" => "Applications",
        "browser" | "webcache" => "BrowserActivity",
        "notifications" | "outlook" => "Communication",
        "usb" => "ExternalDevices",
        "jump-lists" | "lnk" | "mru" | "notepad-tabs" | "office" | "opensavemru" | "recentdocs"
        | "shellbags" => "FileAndFolderOpening",
        "amcache" | "recycle-bin" | "shimcache" | "thumbcache" | "windows-search" => {
            "FileExistence"
        }
        "boot" | "i30" | "logfile" | "mft" | "secure-sds" | "usn-journal" => "FileSystem",
        "bits" | "cryptnet-url-cache" | "firewall" | "iis" | "networks" | "web-access-logs" => {
            "NetworkActivity"
        }
        // Group Policy pushes settings, tasks and scripts from a domain controller to every
        // computer in scope: like remote access, it is how actions reach other computers. The
        // domain's accounts and groups (`ntds`) come from the same database and sit beside it.
        "gpo-analysis" | "ntds" | "rdp-cache" | "remote-access" | "remote-access-logs" | "ual" => {
            "LateralMovement"
        }
        "bcd" | "persistence" | "persistence-hunter" | "scheduled-tasks" | "services"
        | "taskcache" | "wmi-repository" => "Persistence",
        "activities-cache" | "appcompat" | "bam" | "capability-access" | "clr-usage-logs"
        | "featureusage" | "muicache" | "prefetch" | "pca" | "prefetch-timeline" | "userassist" => {
            "ProcessExecution"
        }
        "registry" => "Registry",
        "defender-history" | "defender-logs" | "defender-quarantine" | "security-settings" => {
            "SecurityProducts"
        }
        "powershell-history" | "powershell-transcript" | "shell-history" => "ShellHistory",
        "event-transcript" | "system-info" | "srum" => "SystemInformation",
        "auditpol" | "group-policy" | "registry-group-policy" => "SystemInformation",
        _ => unreachable!("unclassified auto-parse artifact: {artifact}"),
    }
}

/// User-facing output names are independent of stable CLI and SIEM artifact identifiers.
fn artifact_filename(artifact: &str) -> &'static str {
    match artifact {
        "activities-cache" => "ActivitiesCache",
        "amcache" => "Registry-Amcache",
        "bcd" => "Registry-BCD",
        "bits" => "BitsJobs",
        "boot" => "Boot",
        "capability-access" => "CapabilityAccess",
        "browser" => "Browser",
        "certlog" => "CertLog",
        "appcompat" => "Registry-AppCompat",
        "auditpol" => "Registry-AuditPolicy",
        "app-history" => "Registry-AppHistory",
        "bam" => "Registry-BAM",
        "defender-history" => "DefenderHistory",
        "defender-logs" => "DefenderLogs",
        "defender-quarantine" => "DefenderQuarantine",
        "dpapi" => "DPAPI",
        "event-transcript" => "EventTranscript",
        "featureusage" => "Registry-FeatureUsage",
        "firewall" => "FirewallLogs",
        "gpo-analysis" => "GPO",
        "ntds" => "NTDS",
        "group-policy" => "GroupPolicy",
        "registry-group-policy" => "Registry-GroupPolicy",
        "i30" => "I30",
        "installed-programs" => "Registry-InstalledPrograms",
        "jump-lists" => "JumpLists",
        "lnk" => "LNK",
        "logfile" => "LogFile",
        "lsa-secrets" => "Registry-LsaSecrets",
        "mft" => "MFT",
        "networks" => "Registry-Networks",
        "notepad-tabs" => "NotepadTabs",
        "notifications" => "Notifications",
        "office" => "Registry-Office",
        "outlook" => "Outlook",
        "mru" => "Registry-MRU",
        "muicache" => "Registry-MuiCache",
        "opensavemru" => "Registry-OpenSaveMRU",
        "persistence" => "Registry-Persistence",
        "persistence-hunter" => "PersistenceHunter",
        "powershell-history" => "PowerShellHistory",
        "powershell-transcript" => "PowerShellTranscripts",
        "shell-history" => "ShellHistory",
        "pca" => "PCA",
        "clr-usage-logs" => "CLRUsageLogs",
        "cryptnet-url-cache" => "CryptnetUrlCache",
        "prefetch" => "Prefetch",
        "prefetch-timeline" => "PrefetchTimeline",
        "recentdocs" => "Registry-RecentDocs",
        "iis" => "IIS",
        "rdp-cache" => "RdpCache",
        "recycle-bin" => "RecycleBin",
        "registry" => "Registry-Dump",
        "remote-access" => "Registry-RemoteAccess",
        "remote-access-logs" => "RemoteAccessLogs",
        "sam" => "Registry-SAM",
        "scheduled-tasks" => "ScheduledTasks",
        "secure-sds" => "SecureSDS",
        "security-settings" => "Registry-SecuritySettings",
        "services" => "Registry-Services",
        "shellbags" => "Registry-ShellBags",
        "shimcache" => "Registry-ShimCache",
        "srum" => "SRUM",
        "system-info" => "Registry-SystemInfo",
        "taskcache" => "Registry-TaskCache",
        "thumbcache" => "Thumbcache",
        "usb" => "Registry-USB",
        "ual" => "UAL",
        "web-access-logs" => "WebAccessLogs",
        "wmi-repository" => "WMIRepository",
        "usn-journal" => "UsnJournal",
        "userassist" => "Registry-UserAssist",
        "webcache" => "WebCache",
        "windows-search" => "WindowsSearch",
        _ => unreachable!("unknown auto-parse artifact: {artifact}"),
    }
}

// Auto-parse writes no absolute path: what it shows and records says where a file is in the
// evidence or the results, not where they are on the analyst's system. The parsers run in the
// evidence directory and are given paths relative to it (`./HOST/C`); the manifests and logs give
// the results' paths relative to the output directory (`./HOST/FileSystem/MFT.csv`).

/// `path` relative to `base`, both resolved through the file system as the containment checks
/// resolve them (a symbolic link's `..` is beside its target): `HOST/C`, `.` for `base` itself,
/// `../other` outside it, and only the name when they share no root (two Windows drives).
fn relative_path(base: &Path, path: &Path) -> PathBuf {
    let resolve = |p: &Path| {
        absolute_candidate(p).unwrap_or_else(|_| {
            normalize_absolute(&std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf()))
        })
    };
    let base = resolve(base);
    let path = resolve(path);
    let base_parts: Vec<_> = base.components().collect();
    let path_parts: Vec<_> = path.components().collect();
    let common = base_parts
        .iter()
        .zip(&path_parts)
        .take_while(|(a, b)| a == b)
        .count();
    if common == 0 {
        return path.file_name().map_or_else(|| ".".into(), PathBuf::from);
    }
    let mut relative = PathBuf::new();
    for _ in common..base_parts.len() {
        relative.push("..");
    }
    for part in &path_parts[common..] {
        relative.push(part.as_os_str());
    }
    if relative.as_os_str().is_empty() {
        relative.push(".");
    }
    relative
}

/// `path` relative to `base` from `.` when inside it (`./HOST/C`, `.` for `base` itself), as the
/// host list, the parsers' inputs and the manifests write it.
fn dot_relative(base: &Path, path: &Path) -> PathBuf {
    let relative = relative_path(base, path);
    match relative.components().next() {
        Some(Component::Normal(_)) => Path::new(".").join(relative),
        _ => relative,
    }
}

/// The `ManifestVersion` of manifests whose result paths are relative to the output directory.
/// Earlier manifests have no version and record the paths as given to `-o`.
const MANIFEST_VERSION: u64 = 2;

/// Whether an earlier run's manifest records its result paths from the output directory.
fn paths_from_output(manifest: &Value) -> bool {
    manifest
        .get("ManifestVersion")
        .and_then(Value::as_u64)
        .is_some_and(|version| version >= MANIFEST_VERSION)
}

/// A result path from an earlier run's manifest in the output directory `root`: from `root` in a
/// manifest that records them so (`./HOST1/...`, see [`paths_from_output`]), else as given to
/// `-o` (`./results/HOST1/...`).
fn recorded_path(root: &Path, recorded: &str, from_output: bool) -> PathBuf {
    let path = Path::new(recorded);
    if from_output && path.is_relative() {
        root.join(path)
    } else {
        path.to_path_buf()
    }
}

/// `path` for the terminal: as given when relative, else relative to the current directory.
pub(crate) fn shown(path: &Path) -> String {
    if path.is_relative() {
        return path.display().to_string();
    }
    let relative = std::env::current_dir().map_or_else(
        |_| path.file_name().map_or_else(|| ".".into(), PathBuf::from),
        |current| relative_path(&current, path),
    );
    relative.display().to_string()
}

/// What the parser tasks' commands, logs and errors show for the absolute directories they use:
/// the evidence directory (where they run) and the output directory (their outputs' paths), each
/// as `.`.
struct TaskPaths {
    /// The evidence directory as given, made absolute: where the parsers run. A canonical Windows
    /// path is a verbatim one (`\\?\C:\...`), which not every API accepts.
    directory: PathBuf,
    /// The output directory that generated paths in parser logs are relative to.
    output_directory: PathBuf,
    /// Each directory's absolute spellings, longest first, so that none replaces part of another.
    roots: Vec<String>,
}

impl TaskPaths {
    fn new(directory: PathBuf, evidence: &[&Path], output: &Path) -> Self {
        let mut roots: Vec<String> = evidence
            .iter()
            .copied()
            .chain([output])
            .map(|p| {
                p.to_string_lossy()
                    .trim_end_matches(['/', '\\'])
                    .to_string()
            })
            .filter(|p| !p.is_empty())
            .collect();
        roots.sort_by_key(|root| std::cmp::Reverse(root.len()));
        roots.dedup();
        Self {
            directory,
            output_directory: output.to_path_buf(),
            roots,
        }
    }

    /// `text` with each directory, where it ends a word or a path continues from it, as `.`.
    fn text(&self, text: &str) -> String {
        let mut text = text.to_string();
        for root in &self.roots {
            if !text.contains(root.as_str()) {
                continue;
            }
            let mut replaced = String::with_capacity(text.len());
            let mut rest = text.as_str();
            while let Some(at) = rest.find(root.as_str()) {
                let after = &rest[at + root.len()..];
                let ends = after
                    .chars()
                    .next()
                    .is_none_or(|c| !(c.is_alphanumeric() || "-_.~$%{}()[]".contains(c)));
                replaced.push_str(&rest[..at]);
                replaced.push_str(if ends { "." } else { root });
                rest = after;
            }
            replaced.push_str(rest);
            text = replaced;
        }
        text
    }
}

fn defender_extraction_directory(output: &Path, computer_folder: &str) -> PathBuf {
    output
        .join(computer_folder)
        .join(artifact_category("defender-quarantine"))
        .join("DefenderQuarantined")
}

/// Where `rdp-cache` saves its collages and tiles: a folder beside its records.
fn rdp_cache_image_directory(output: &Path, computer_folder: &str) -> PathBuf {
    output
        .join(computer_folder)
        .join(artifact_category("rdp-cache"))
        .join(artifact_filename("rdp-cache"))
}

#[derive(Clone)]
struct Host {
    shadow: Option<shadow::Source>,
    hostname: String,
    computer: String,
    fqdn: Option<String>,
    source: &'static str,
    root: PathBuf,
    windows: Vec<PathBuf>,
    folder: String,
}

#[derive(Clone, Copy)]
enum OutputShape {
    File,
    Directory,
    CsvDirectory,
}

#[derive(Clone)]
struct Task {
    shadow: Option<shadow::Source>,
    computer: String,
    artifact: &'static str,
    output_type: AutoOutputType,
    timeline_only: bool,
    input_bytes: u64,
    args: Vec<OsString>,
    output: PathBuf,
    log: PathBuf,
}

/// The CRL table belongs to the same CA task and log replay as its requests. It
/// has a different schema, so keep the two files separate in every output format.
fn crl_output(primary: &Path, format: AutoOutputType) -> PathBuf {
    primary.with_file_name(format!("CertLog-CRLs.{}", format.as_str()))
}

impl Task {
    fn data_files(&self) -> Vec<PathBuf> {
        if self.artifact == "certlog" {
            vec![
                self.output.clone(),
                crl_output(&self.output, self.output_type),
            ]
        } else {
            json_files(&self.output, self.output_type)
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum TaskStatus {
    Succeeded,
    Partial,
    Skipped,
    Failed,
}

impl TaskStatus {
    fn has_output(self) -> bool {
        matches!(self, Self::Succeeded | Self::Partial)
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Partial => "partial",
            Self::Skipped => "skipped",
            Self::Failed => "failed",
        }
    }
}

#[derive(Clone, Serialize)]
struct TaskResult {
    #[serde(flatten)]
    shadow: Option<shadow::Source>,
    #[serde(rename = "Comp")]
    computer: String,
    #[serde(rename = "Artifact")]
    artifact: String,
    #[serde(rename = "Category")]
    category: &'static str,
    #[serde(rename = "OutputType")]
    output_type: &'static str,
    #[serde(rename = "Purpose")]
    purpose: &'static str,
    #[serde(rename = "Status")]
    status: TaskStatus,
    #[serde(rename = "DurationMs")]
    duration_ms: u128,
    #[serde(rename = "ExitCode")]
    exit_code: Option<i32>,
    #[serde(rename = "Command")]
    command: Vec<String>,
    #[serde(rename = "Output")]
    output: Option<String>,
    #[serde(rename = "OutputFiles")]
    output_files: Vec<String>,
    #[serde(rename = "Log")]
    log: String,
    #[serde(rename = "Error")]
    error: Option<String>,
    /// Structured diagnostics emitted by a child while reading a staged placeholder.
    #[serde(skip)]
    image_errors: Vec<ImageProblem>,
    /// The dirty ESE databases the parser read, and what became of their transaction logs.
    #[serde(rename = "EseLogReplay", skip_serializing_if = "Vec::is_empty")]
    ese_log_replay: Vec<Value>,
}

impl TaskResult {
    /// The result as the manifests record it: its paths from the output directory `output`.
    fn recorded(&self, output: &Path) -> Self {
        let path = |p: &str| {
            dot_relative(output, Path::new(p))
                .to_string_lossy()
                .into_owned()
        };
        Self {
            output: self.output.as_deref().map(path),
            output_files: self.output_files.iter().map(|p| path(p)).collect(),
            log: path(&self.log),
            ..self.clone()
        }
    }
}

#[derive(Serialize)]
struct ManifestHost {
    #[serde(flatten)]
    shadow: Option<shadow::Source>,
    #[serde(rename = "Comp")]
    computer: String,
    #[serde(rename = "Hostname")]
    hostname: String,
    #[serde(rename = "FQDN")]
    fqdn: Option<String>,
    #[serde(rename = "HostnameSource")]
    hostname_source: &'static str,
    #[serde(rename = "EvidenceRoot")]
    evidence_root: String,
    #[serde(rename = "WindowsDirectories")]
    windows_directories: Vec<String>,
    #[serde(rename = "OutputDirectory")]
    output_directory: String,
    /// With `--vhdx`: the disk image the system's files are in, from the evidence directory.
    #[serde(rename = "Image", skip_serializing_if = "Option::is_none")]
    image: Option<String>,
}

#[derive(Serialize)]
struct Manifest<'a> {
    #[serde(rename = "GeneratedUTC")]
    generated_utc: String,
    #[serde(rename = "JunteiVersion")]
    juntei_version: &'static str,
    #[serde(rename = "ManifestVersion")]
    manifest_version: u64,
    #[serde(rename = "EvidenceDirectory")]
    evidence_directory: String,
    #[serde(rename = "OutputDirectory")]
    output_directory: String,
    #[serde(rename = "OutputType")]
    output_type: &'static str,
    #[serde(rename = "OutputTimeZone")]
    output_time_zone: String,
    #[serde(rename = "JSON-Timeline")]
    json_timeline: Option<String>,
    #[serde(rename = "JSON-TimelineError")]
    json_timeline_error: Option<String>,
    #[serde(rename = "ExtractDefenderQuarantined")]
    extract_defender_quarantined: bool,
    #[serde(rename = "Threads")]
    threads: usize,
    #[serde(rename = "MaxDepth")]
    max_depth: usize,
    #[serde(rename = "Hosts")]
    hosts: Vec<ManifestHost>,
    #[serde(rename = "Tasks")]
    tasks: &'a [TaskResult],
    #[serde(
        rename = "ImageErrors",
        skip_serializing_if = "<[ImageProblem]>::is_empty"
    )]
    image_errors: &'a [ImageProblem],
    #[serde(
        rename = "ImageDriveMappings",
        skip_serializing_if = "<[ImageDriveMapping]>::is_empty"
    )]
    image_drive_mappings: &'a [ImageDriveMapping],
}

struct DataFile {
    linked: bool,
    path: PathBuf,
    output_type: AutoOutputType,
    artifact: &'static str,
}

/// The disk images prepared for a run: the name of the directory they were found in, and
/// each staging folder (in the directory the parsers read) with its image, from that directory
/// (`./host1-triage.vhdx`).
pub(crate) struct Images {
    directory_name: String,
    mounts: Vec<(PathBuf, String)>,
    drives: Vec<ImageDriveMapping>,
    problems: Vec<ImageProblem>,
    metadata: crate::image_metadata::Snapshot,
    /// Files that were not copied: canonical placeholder path → size in the image.
    placeholders: HashMap<PathBuf, u64>,
    /// Where each staged volume came from, for reading placeholders on demand.
    sources: crate::image_files::Sources,
    indexes: Vec<crate::i30::NativeIndex>,
}

/// Provenance for each verified drive letter in the private staging tree.
#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct ImageDriveMapping {
    image: String,
    volume: String,
    offset_bytes: u64,
    drive_letter: char,
    source: &'static str,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct ImageProblem {
    #[serde(rename = "Image")]
    pub(crate) image: String,
    #[serde(rename = "Path")]
    pub(crate) path: String,
    #[serde(rename = "Error")]
    pub(crate) error: String,
}

impl Images {
    /// The image a host's files are in.
    fn of(&self, root: &Path) -> Option<&str> {
        self.mounts
            .iter()
            .find(|(folder, _)| root.starts_with(folder))
            .map(|(_, image)| image.as_str())
    }
}

/// Run the command; returns the exit status.
pub fn run(opts: &AutoParseOptions) -> i32 {
    if opts.vhdx || opts.e01 {
        return disk_images::run(opts);
    }
    if !opts.map_drive.is_empty() {
        error_msg(opts.common.no_color, "--map-drive requires --vhdx or --e01");
        return 1;
    }
    if opts.image_layout != crate::cli::ImageLayout::Auto {
        error_msg(
            opts.common.no_color,
            "--image-layout requires --vhdx or --e01",
        );
        return 1;
    }
    if opts.temp_dir.is_some() {
        error_msg(opts.common.no_color, "--temp-dir requires --vhdx or --e01");
        return 1;
    }
    run_evidence(opts, None)
}

/// Parse the systems found in `opts.directory`; `images`, the disk images its folders are
/// mounted from.
fn run_evidence(opts: &AutoParseOptions, images: Option<&Images>) -> i32 {
    let no_color = opts.common.no_color;
    if !opts.directory.is_dir() {
        error_msg(
            no_color,
            &format!(
                "The evidence directory does not exist: {}",
                shown(&opts.directory)
            ),
        );
        return 1;
    }
    let evidence = match fs::canonicalize(&opts.directory) {
        Ok(path) => path,
        Err(e) => {
            error_msg(
                no_color,
                &format!(
                    "Could not resolve the evidence directory {}: {e}",
                    shown(&opts.directory)
                ),
            );
            return 1;
        }
    };
    let parser_directory = match std::path::absolute(&opts.directory) {
        Ok(path) => path,
        Err(e) => {
            error_msg(
                no_color,
                &format!(
                    "Could not resolve the evidence directory {}: {e}",
                    shown(&opts.directory)
                ),
            );
            return 1;
        }
    };
    if let Err(msg) = output_separate_from_evidence(&evidence, &opts.output) {
        error_msg(no_color, &msg);
        return 1;
    }
    if let Err(msg) = util::check_output(&opts.output, true, opts.clobber) {
        error_msg(no_color, &msg);
        return 1;
    }

    // Read a Kumade plan or event log from an image only when comparison needs it.
    if images.is_some()
        && let Some(path) = opts.image_files.as_deref()
        && let Err(e) = crate::image_files::install(path)
    {
        error_msg(no_color, &e);
        return 1;
    }
    let mut hosts = match discover_hosts(&evidence, opts.max_depth) {
        Ok(hosts) if !hosts.is_empty() => hosts,
        Ok(_) => {
            error_msg(
                no_color,
                &format!(
                    "No Windows directories were found within depth {} of {}.",
                    opts.max_depth,
                    shown(&opts.directory)
                ),
            );
            return 1;
        }
        Err(e) => {
            error_msg(
                no_color,
                &format!("Could not search {}: {e}", shown(&opts.directory)),
            );
            return 1;
        }
    };
    for host in &hosts {
        if let Err(msg) = output_separate_from_evidence(&host.root, &opts.output) {
            error_msg(no_color, &msg);
            return 1;
        }
    }
    assign_output_folders(&mut hosts);
    let mut json_timeline = match opts
        .json_timeline
        .as_deref()
        .map(|path| timeline::validate(path, &evidence, &opts.output, &hosts, opts.clobber))
        .transpose()
    {
        Ok(path) => path,
        Err(msg) => {
            error_msg(no_color, &msg);
            return 1;
        }
    };

    if let Err(e) = fs::create_dir_all(&opts.output) {
        error_msg(
            no_color,
            &format!("Could not create {}: {e}", shown(&opts.output)),
        );
        return 1;
    }
    let work = opts.output.clone();
    // Not normalized: `link/..` is where the link points, as the containment check and the
    // parsers resolve it (see `build_tasks`).
    let output_root = match std::path::absolute(&opts.output) {
        Ok(path) => path,
        Err(e) => {
            error_msg(
                no_color,
                &format!("Could not resolve {}: {e}", shown(&opts.output)),
            );
            return 1;
        }
    };
    let mut source_roots = vec![evidence.as_path(), parser_directory.as_path()];
    if let Some(parent) = opts.image_source_metadata.as_deref().and_then(Path::parent) {
        source_roots.push(parent);
    }
    let views = match shadow::isolate(&mut hosts, &evidence, &output_root) {
        Ok(v) => v,
        Err(e) => {
            error_msg(
                no_color,
                &format!("Could not isolate nested shadow copies: {e}"),
            );
            return 1;
        }
    };
    source_roots.extend(views.iter().map(|v| v.path()));
    let task_paths = TaskPaths::new(parser_directory.clone(), &source_roots, &output_root);
    let inventories: Vec<InputInventory> = hosts
        .iter()
        .map(|host| {
            let placeholders = images.map(|images| &images.placeholders);
            let mut inventory = match &host.shadow {
                Some(source) => source.inventory(&evidence, placeholders),
                None => InputInventory::for_host(&host.root, &evidence, placeholders),
            };
            if let Some(images) = images {
                for index in images
                    .indexes
                    .iter()
                    .filter(|i| i.directory.starts_with(&host.root))
                {
                    inventory.add_size("i30", index.size);
                    inventory.total = inventory.total.saturating_add(index.size);
                }
            }
            inventory
        })
        .collect();
    let evidence_bytes: u64 = inventories.iter().map(|inputs| inputs.total).sum();

    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(e) => {
            error_msg(
                no_color,
                &format!("Could not locate the Juntei executable: {e}"),
            );
            return 1;
        }
    };
    let mut tasks = match build_tasks(&hosts, &inventories, opts, &evidence, &work) {
        Ok(tasks) => tasks,
        Err(e) => {
            error_msg(
                no_color,
                &format!("Could not prepare the parser tasks: {e}"),
            );
            return 1;
        }
    };
    // CSV columns can omit nested forensic data. Use native JSONL for the SIEM export instead
    // of coercing CSV cells back into JSON. JSON/JSONL outputs can be reused directly.
    let timeline_work = if json_timeline.is_some() && opts.output_type == AutoOutputType::Csv {
        let prepared = (|| -> io::Result<PathBuf> {
            let path = unused_child(
                &opts.output,
                &format!("{WORK_DIR_PREFIX}{}", std::process::id()),
            )?;
            fs::create_dir_all(&path)?;
            let mut json_opts = opts.clone();
            json_opts.output_type = AutoOutputType::Jsonl;
            json_opts.rdp_cache_images = false;
            json_opts.extract_defender_quarantined = false;
            let mut extra = build_tasks(&hosts, &inventories, &json_opts, &evidence, &path)?;
            for task in &mut extra {
                task.timeline_only = true;
                let name = task.log.file_stem().unwrap_or_default().to_string_lossy();
                let name = name.strip_suffix("-logs").unwrap_or(&name);
                task.log
                    .set_file_name(format!("{name}-json-timeline-logs.txt"));
            }
            tasks.extend(extra);
            prioritize_long_tasks(&mut tasks);
            Ok(path)
        })();
        match prepared {
            Ok(path) => Some(path),
            Err(e) => {
                error_msg(
                    no_color,
                    &format!("Could not prepare JSONL timeline tasks: {e}"),
                );
                return 1;
            }
        }
    } else {
        None
    };
    // Once category directories exist, canonicalization also resolves case-insensitive aliases
    // of previously missing output parents. Recheck before clearing any prior parser results.
    if let Some(path) = &json_timeline {
        match timeline::validate(path, &evidence, &opts.output, &hosts, opts.clobber) {
            Ok(path) => json_timeline = Some(path),
            Err(msg) => {
                error_msg(no_color, &msg);
                return 1;
            }
        }
    }
    if opts.clobber
        && let Err(e) = clear_generated_outputs(&tasks, &work)
    {
        error_msg(
            no_color,
            &format!("Could not clear an earlier generated output: {e}"),
        );
        return 1;
    }
    if opts.clobber
        && let Err(e) = clear_extractions(&hosts, &opts.output)
    {
        error_msg(
            no_color,
            &format!("Could not clear earlier extracted output: {e}"),
        );
        return 1;
    }
    if opts.clobber {
        let root_files = [
            opts.output.join("manifest.json"),
            opts.output.join("manifest.csv"),
        ];
        for path in root_files {
            if let Err(e) = remove_generated_file(&path) {
                error_msg(
                    no_color,
                    &format!(
                        "Could not clear earlier generated file {}: {e}",
                        shown(&path)
                    ),
                );
                return 1;
            }
        }
    }
    let available = std::thread::available_parallelism().map_or(1, usize::from);
    let threads = opts
        .threads
        .unwrap_or(available)
        .max(1)
        .min(tasks.len().max(1));

    let computers: HashSet<_> = hosts.iter().map(|host| &host.computer).collect();
    p_label(no_color, "Windows systems: ", &fmt_num(computers.len()));
    let snapshots = hosts
        .iter()
        .filter_map(|h| h.shadow.as_ref())
        .filter(|s| s.kind == shadow::Kind::Historical)
        .count();
    if snapshots > 0 {
        p_label(no_color, "Historical shadow copies: ", &fmt_num(snapshots));
    }
    for host in &hosts {
        let fqdn = host
            .fqdn
            .as_deref()
            .filter(|fqdn| *fqdn != host.computer)
            .map_or_else(String::new, |fqdn| format!(" ({fqdn})"));
        let image = images
            .and_then(|images| images.of(&host.root))
            .map_or_else(String::new, |image| format!(" ({image})"));
        p(
            None,
            &format!(
                "  {}{}: {}{image}",
                host.computer,
                fqdn,
                dot_relative(&evidence, &host.root).display()
            ),
            true,
        );
    }
    let timezone = if opts.timezone.is_utc() {
        "UTC".to_owned()
    } else {
        format!("UTC{}", opts.timezone)
    };
    p_label(no_color, "Timezone: ", &timezone);
    p_label(no_color, "Parser tasks: ", &fmt_num(tasks.len()));
    p_label(no_color, "Parallel processes: ", &fmt_num(threads));
    p_label(
        no_color,
        "Total filesize: ",
        &util::size_display(evidence_bytes),
    );
    p(None, "", true);
    p(
        JunteiColor::Orange.rdg(no_color),
        "Parsing in progress.",
        true,
    );
    p(None, "", true);

    let bar = progress::progress_bar(tasks.len(), no_color);
    let mut results = run_tasks(
        &tasks,
        &executable,
        &task_paths,
        threads,
        &bar,
        opts.timezone,
    );
    if crate::interrupt::requested() {
        bar.abandon_with_message("Cancelled");
        if let Some(path) = &timeline_work
            && temporary_work_directory(&opts.output, path)
            && let Err(error) = fs::remove_dir_all(path)
        {
            error_msg(
                no_color,
                &format!("Could not remove cancelled timeline workspace: {error}"),
            );
        }
        return 130;
    }
    bar.finish_with_message(progress::finished_message(no_color));
    drop(views);
    for (task, result) in tasks.iter().zip(&mut results) {
        if matches!(
            task.artifact,
            "amcache"
                | "browser"
                | "gpo-analysis"
                | "iis"
                | "jump-lists"
                | "outlook"
                | "ual"
                | "web-access-logs"
                | "webcache"
        ) && task.output_type == AutoOutputType::Csv
            && result.status == TaskStatus::Succeeded
        {
            match flat_outputs::distribute(task, &output_root) {
                Ok(files) => {
                    result.output_files = files
                        .iter()
                        .map(|p| p.to_string_lossy().into_owned())
                        .collect();
                    result.output = task
                        .output
                        .parent()
                        .map(|p| p.to_string_lossy().into_owned());
                }
                Err(error) => {
                    result.status = TaskStatus::Failed;
                    result.output = None;
                    result.error = Some(format!(
                        "could not organize {} tables: {error}",
                        task.artifact
                    ));
                }
            }
        }
    }
    for (task, result) in tasks.iter().zip(&mut results) {
        if task.artifact == "srum" && !task.timeline_only && result.status == TaskStatus::Succeeded
        {
            match srum_outputs::distribute(task, &output_root) {
                Ok(files) => {
                    result.output_files = files
                        .iter()
                        .map(|p| p.to_string_lossy().into_owned())
                        .collect();
                    result.output = task
                        .output
                        .parent()
                        .and_then(Path::parent)
                        .map(|p| p.to_string_lossy().into_owned());
                }
                Err(error) => {
                    result.status = TaskStatus::Failed;
                    result.output = None;
                    result.error = Some(format!("could not organize SRUM tables: {error}"));
                }
            }
        }
    }
    let mut data_files = Vec::new();
    {
        for (task, result) in tasks.iter().zip(&mut results) {
            if !task.output_type.is_json() || !result.status.has_output() {
                continue;
            }
            let files = if task.artifact == "srum" && !task.timeline_only {
                result.output_files.iter().map(PathBuf::from).collect()
            } else {
                task.data_files()
            };
            if files.is_empty() {
                result.status = TaskStatus::Failed;
                result.error = Some("the parser succeeded but produced no JSON data file".into());
                continue;
            }
            let mut annotated = Vec::new();
            for path in files {
                let annotation = if task.artifact == "srum" && !task.timeline_only {
                    Ok(())
                } else {
                    annotate_json_file(&path, &task.computer, task.artifact, task.output_type)
                };
                if let Err(e) = annotation {
                    result.status = TaskStatus::Failed;
                    result.output = None;
                    result.error = Some(format!(
                        "could not add Comp and Artifact to {}: {e}",
                        shown(&path)
                    ));
                    break;
                }
                annotated.push(DataFile {
                    linked: task.shadow.is_some(),
                    path,
                    output_type: task.output_type,
                    artifact: task.artifact,
                });
            }
            if result.status.has_output() {
                if matches!(task.artifact, "iis" | "gpo-analysis" | "web-access-logs")
                    && !task.timeline_only
                {
                    result.output_files = annotated
                        .iter()
                        .map(|f| f.path.to_string_lossy().into_owned())
                        .collect();
                }
                data_files.extend(annotated);
            }
        }
    }

    let comparisons = if hosts.iter().any(|h| h.shadow.is_some()) {
        p(None, "Comparing shadow copies…", true);
        let comparison = shadow::Comparison {
            evidence: &evidence,
            output: &output_root,
            timeline_work: timeline_work.as_deref(),
            options: opts,
        };
        match comparison.run(&hosts, &tasks, &mut results, &mut data_files) {
            Ok(counts) => Some(counts),
            Err(e) => {
                error_msg(no_color, &format!("Could not compare shadow copies: {e:#}"));
                return if crate::interrupt::requested() {
                    130
                } else {
                    1
                };
            }
        }
    } else {
        None
    };
    let mut combined = None;
    let mut json_timeline_error = None;
    if let Some(path) = &json_timeline {
        match timeline::write(&data_files, path, opts.clobber) {
            Ok(()) => {
                // Shown and recorded as given: the checked path is canonical, unlike the output
                // directory's that the manifests give paths from.
                let given = opts.json_timeline.clone().unwrap_or_else(|| path.clone());
                // Keep the primary result paths: the timeline is an additional output.
                for (task, result) in tasks.iter().zip(&mut results) {
                    if task.timeline_only && result.status.has_output() {
                        result.output = Some(given.to_string_lossy().to_string());
                    }
                }
                combined = Some(given);
            }
            Err(e) => {
                let msg = format!("Could not create JSONL timeline {}: {e}", shown(path));
                error_msg(no_color, &msg);
                json_timeline_error = Some(msg);
            }
        }
    }
    if let Some(path) = &timeline_work {
        if json_timeline_error.is_none() && !results.iter().any(|r| r.status == TaskStatus::Failed)
        {
            if temporary_work_directory(&opts.output, path)
                && let Err(e) = fs::remove_dir_all(path)
            {
                let msg = format!(
                    "Could not remove temporary JSONL outputs {}: {e}",
                    shown(path)
                );
                error_msg(no_color, &msg);
                json_timeline_error = Some(msg);
            }
        } else {
            p(
                JunteiColor::Orange.rdg(no_color),
                &format!(
                    "Temporary JSONL outputs were kept in {} because a parser or timeline export failed.",
                    shown(path)
                ),
                true,
            );
        }
    }
    let timeline_failed = json_timeline_error.is_some();

    // The manifests name the two directories, and give the other paths from them.
    let name = |path: &Path| {
        path.file_name()
            .map_or_else(|| ".".into(), |name| name.to_string_lossy().into_owned())
    };
    let recorded: Vec<TaskResult> = results
        .iter()
        .map(|result| result.recorded(&output_root))
        .collect();
    let mut image_errors = images.map_or_else(Vec::new, |i| i.problems.clone());
    let staged_errors = image_errors.len();
    let comparison_errors = crate::image_files::problems();
    for problem in results
        .iter()
        .flat_map(|result| &result.image_errors)
        .chain(&comparison_errors)
    {
        if !image_errors.contains(problem) {
            image_errors.push(problem.clone());
        }
    }
    let manifest = Manifest {
        generated_utc: Utc::now().to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true),
        juntei_version: env!("CARGO_PKG_VERSION"),
        manifest_version: MANIFEST_VERSION,
        evidence_directory: images.map_or_else(|| name(&evidence), |i| i.directory_name.clone()),
        output_directory: name(&output_root),
        output_type: opts.output_type.as_str(),
        output_time_zone: opts.timezone.to_string(),
        json_timeline: opts
            .json_timeline
            .as_ref()
            .filter(|_| json_timeline.is_some())
            .map(|p| dot_relative(&output_root, p).to_string_lossy().into_owned()),
        json_timeline_error,
        extract_defender_quarantined: opts.extract_defender_quarantined,
        threads,
        max_depth: opts.max_depth,
        hosts: hosts
            .iter()
            .map(|host| manifest_host(host, &evidence, images))
            .collect(),
        tasks: &recorded,
        image_errors: &image_errors,
        image_drive_mappings: images.map_or(&[], |i| i.drives.as_slice()),
    };
    let manifest_path = opts.output.join("manifest.json");
    if let Err(e) = write_pretty_json(&manifest_path, &manifest) {
        error_msg(
            no_color,
            &format!("Could not write {}: {e}", shown(&manifest_path)),
        );
        return 1;
    }
    let manifest_csv_path = opts.output.join("manifest.csv");
    if let Err(e) = write_manifest_csv(&manifest_csv_path, &manifest) {
        error_msg(
            no_color,
            &format!("Could not write {}: {e}", shown(&manifest_csv_path)),
        );
        return 1;
    }
    let (file_count, total_bytes) = match output_totals(&opts.output) {
        Ok(totals) => totals,
        Err(e) => {
            error_msg(no_color, &format!("Could not summarize output files: {e}"));
            return 1;
        }
    };

    let succeeded = results
        .iter()
        .filter(|r| r.status == TaskStatus::Succeeded)
        .count();
    let partial = results
        .iter()
        .filter(|r| r.status == TaskStatus::Partial)
        .count();
    let skipped = results
        .iter()
        .filter(|r| r.status == TaskStatus::Skipped)
        .count();
    let failed = results
        .iter()
        .filter(|r| r.status == TaskStatus::Failed)
        .count();
    p(None, "", true);
    p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
    p_label(no_color, "Succeeded: ", &fmt_num(succeeded));
    if partial > 0 {
        p_label(no_color, "Partial: ", &fmt_num(partial));
    }
    p_label(no_color, "Not collected / skipped: ", &fmt_num(skipped));
    p_label(no_color, "Failed: ", &fmt_num(failed));
    if let Some(counts) = comparisons
        && snapshots > 0
    {
        p_label(
            no_color,
            "Older records or versions across copies: ",
            &fmt_num(counts.older),
        );
        p_label(
            no_color,
            "Shadow-copy comparison gaps: ",
            &fmt_num(counts.gaps),
        );
    }
    p_label(
        no_color,
        "Results saved: ",
        &format!(
            "{}/ ( {} files / {} )",
            shown(&opts.output).trim_end_matches(['/', '\\']),
            fmt_num(file_count),
            util::size_display(total_bytes),
        ),
    );
    if let Some(path) = combined {
        p_label(no_color, "JSONL timeline: ", &shown(&path));
    } else if timeline_failed {
        p_label(no_color, "JSONL timeline: ", "Failed (see manifest.json)");
    }
    for result in &results {
        let (color, message) = match result.status {
            TaskStatus::Failed => (JunteiColor::Red, "Parsing error"),
            TaskStatus::Partial => (JunteiColor::Orange, "Incomplete results"),
            _ => continue,
        };
        p(
            color.rdg(no_color),
            &format!(
                "  {} / {}: {message} (log: {})",
                result.computer,
                result.artifact,
                shown(Path::new(&result.log))
            ),
            true,
        );
    }

    if image_errors.len() > staged_errors {
        error_msg(
            no_color,
            &format!(
                "Incomplete disk image input: {} read problem(s) discovered during parsing. Readable results were retained; see ImageErrors in manifest.json or the disk-image rows in manifest.csv.",
                image_errors.len() - staged_errors,
            ),
        );
    }
    i32::from(
        failed > 0 || partial > 0 || succeeded == 0 || timeline_failed || !image_errors.is_empty(),
    )
}

fn discovered_roots(input: &Path, max_depth: usize) -> io::Result<BTreeMap<PathBuf, Vec<PathBuf>>> {
    Ok(roots_from_windows(
        input,
        windows_directories(input, max_depth)?,
    ))
}

fn roots_from_windows(input: &Path, windows: Vec<PathBuf>) -> BTreeMap<PathBuf, Vec<PathBuf>> {
    let mut roots: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    for windows_dir in windows {
        let root = if windows_dir == input {
            input.to_path_buf()
        } else {
            collection_root(input, &windows_dir)
                .or_else(|| windows_dir.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| input.to_path_buf())
        };
        roots.entry(root).or_default().push(windows_dir);
    }
    merge_nested_roots(roots)
}

/// Discover collection boundaries without loading registry hives or client metadata.
/// The persistence hunter applies its bounded readers after these roots are known.
pub(crate) fn evidence_roots(input: &Path, max_depth: usize) -> io::Result<Vec<PathBuf>> {
    Ok(discovered_roots(input, max_depth)?.into_keys().collect())
}

fn discover_hosts(input: &Path, max_depth: usize) -> io::Result<Vec<Host>> {
    let mut candidates = shadow::Candidates::default();
    let mut directories = locate_windows(input, max_depth, Some(&mut candidates))?;
    let mut hosts = candidates.discover(input, max_depth, &mut directories)?;
    let roots = roots_from_windows(input, directories);
    for (root, mut windows) in roots {
        windows.sort();
        windows.dedup();
        let client = client_info(&root);
        let (computer, fqdn, source) = if let Some((hostname, fqdn)) = client {
            (hostname, fqdn, "client_info.json")
        } else if let Some(name) = system_computer_name(&windows) {
            (name, None, "SYSTEM hive")
        } else {
            (fallback_computer(&root), None, "directory name")
        };
        hosts.push(Host {
            shadow: None,
            folder: safe_component(&computer),
            hostname: computer.clone(),
            computer,
            fqdn,
            source,
            root,
            windows,
        });
    }
    hosts.sort_by(|a, b| {
        a.computer
            .to_ascii_lowercase()
            .cmp(&b.computer.to_ascii_lowercase())
            .then_with(|| match (&a.shadow, &b.shadow) {
                (Some(x), Some(y)) => x
                    .collection
                    .cmp(&y.collection)
                    .then_with(|| x.order().cmp(&y.order())),
                (None, Some(_)) => std::cmp::Ordering::Less,
                (Some(_), None) => std::cmp::Ordering::Greater,
                _ => a.root.cmp(&b.root),
            })
    });
    Ok(hosts)
}

/// A legacy installation such as `C\Windows.old\Windows` belongs to the same collected volume as
/// `C\Windows`. Merge its candidate root into the outer root instead of parsing it a second time.
/// A nested collection with its own `client_info.json` remains a distinct system.
fn merge_nested_roots(roots: BTreeMap<PathBuf, Vec<PathBuf>>) -> BTreeMap<PathBuf, Vec<PathBuf>> {
    let mut entries: Vec<_> = roots.into_iter().collect();
    entries.sort_by(|(a, _), (b, _)| {
        a.components()
            .count()
            .cmp(&b.components().count())
            .then_with(|| a.cmp(b))
    });
    let mut merged: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    for (root, windows) in entries {
        let ancestor = (!root.join("client_info.json").is_file())
            .then(|| {
                merged
                    .keys()
                    .filter(|candidate| root != **candidate && root.starts_with(candidate))
                    .max_by_key(|candidate| candidate.components().count())
                    .cloned()
            })
            .flatten();
        if let Some(ancestor) = ancestor {
            merged.get_mut(&ancestor).unwrap().extend(windows);
        } else {
            merged.insert(root, windows);
        }
    }
    merged
}

fn windows_directories(root: &Path, max_depth: usize) -> io::Result<Vec<PathBuf>> {
    locate_windows(root, max_depth, None)
}

fn locate_windows(
    root: &Path,
    max_depth: usize,
    mut candidates: Option<&mut shadow::Candidates>,
) -> io::Result<Vec<PathBuf>> {
    if is_windows_system_directory(root) {
        return Ok(vec![root.to_path_buf()]);
    }
    let mut found = Vec::new();
    let mut pending = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = pending.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if depth == 0 => return Err(e),
            Err(_) => continue,
        };
        let mut children = Vec::new();
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if (kind.is_file() || kind.is_dir())
                && let Some(candidates) = candidates.as_mut()
            {
                candidates.observe(&path, kind.is_dir());
            }
            if !kind.is_dir() {
                continue;
            }
            let child_depth = depth + 1;
            if is_windows_system_directory(&path) {
                if child_depth <= max_depth {
                    found.push(path);
                }
                continue;
            }
            if child_depth < max_depth {
                children.push(path);
            }
        }
        children.sort();
        pending.extend(children.into_iter().rev().map(|p| (p, depth + 1)));
    }
    found.sort();
    found.dedup();
    Ok(found)
}

fn is_windows_system_directory(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("Windows"))
        && ["System32", "Prefetch", "AppCompat"]
            .iter()
            .any(|child| child_ci(path, child).is_some_and(|candidate| candidate.is_dir()))
}

fn collection_root(input: &Path, windows: &Path) -> Option<PathBuf> {
    let mut at = Some(windows);
    while let Some(dir) = at {
        if dir.join("client_info.json").is_file() {
            return Some(dir.to_path_buf());
        }
        if dir == input {
            break;
        }
        at = dir.parent().filter(|parent| parent.starts_with(input));
    }
    None
}

fn client_info(root: &Path) -> Option<(String, Option<String>)> {
    let path = root.join("client_info.json");
    let metadata = fs::symlink_metadata(&path).ok()?;
    if !metadata.is_file() || metadata.len() > 1024 * 1024 {
        return None;
    }
    if !path
        .canonicalize()
        .ok()?
        .starts_with(root.canonicalize().ok()?)
    {
        return None;
    }
    let file = File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(1024 * 1024 + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 1024 * 1024 {
        return None;
    }
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    let hostname = value.get("hostname")?.as_str()?.trim();
    if hostname.is_empty() {
        return None;
    }
    let fqdn = value
        .get("fqdn")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Some((hostname.to_string(), fqdn))
}

fn system_computer_name(windows: &[PathBuf]) -> Option<String> {
    read_system_hive(windows, registry::system::computer_name)
}

/// What `read` finds in the first `System32\config\SYSTEM` of `windows` that gives something.
fn read_system_hive<T>(
    windows: &[PathBuf],
    read: impl Fn(&registry::Hive) -> Option<T>,
) -> Option<T> {
    for windows in windows {
        let config = child_ci(windows, "System32").and_then(|p| child_ci(&p, "config"));
        let system = config.and_then(|p| child_ci(&p, "SYSTEM"));
        let Some(system) = system else {
            continue;
        };
        if !fs::symlink_metadata(&system).is_ok_and(|m| m.is_file()) {
            continue;
        }
        let (Ok(real_system), Ok(real_windows)) = (system.canonicalize(), windows.canonicalize())
        else {
            continue;
        };
        if !real_system.starts_with(&real_windows) {
            continue;
        }
        // Use the hunter's bounded hive/log reader during discovery as well:
        // an oversized or linked transaction log must not bypass its guards
        // before the actual parser starts.
        let Ok(context) = crate::persistence_hunter::context::Context::open(&system, false) else {
            continue;
        };
        if let Some(found) = context
            .machine_hive("SYSTEM")
            .and_then(|h| read(&h.opened.hive))
        {
            return Some(found);
        }
    }
    None
}

fn child_ci(dir: &Path, name: &str) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name))
        })
}

fn fallback_computer(root: &Path) -> String {
    let name = root
        .ancestors()
        .filter_map(Path::file_name)
        .map(|name| name.to_string_lossy().to_string())
        .find(|name| !name.is_empty() && !collection_scaffolding(name))
        .unwrap_or_else(|| "UNKNOWN".to_string());
    name.split_once("_F.")
        .map_or(name.clone(), |(computer, _)| computer.to_string())
}

/// Directory names used to lay out a collected volume are not useful computer names. Walk above
/// them so `HOST2/C/Windows` becomes `HOST2`, and a Velociraptor path such as
/// `HOST2/uploads/auto/C%3A/Windows` does too.
fn collection_scaffolding(name: &str) -> bool {
    if name.eq_ignore_ascii_case("auto") || name.eq_ignore_ascii_case("uploads") {
        return true;
    }
    let bytes = name.as_bytes();
    (bytes.len() == 1 && bytes[0].is_ascii_alphabetic())
        || (bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
        || (bytes.len() == 4
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b'%'
            && bytes[2] == b'3'
            && bytes[3].eq_ignore_ascii_case(&b'a'))
}

fn safe_component(name: &str) -> String {
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let safe = safe.trim_matches('.');
    let safe = if safe.is_empty() { "UNKNOWN" } else { safe };
    let upper = safe.to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || upper
            .strip_prefix("COM")
            .or_else(|| upper.strip_prefix("LPT"))
            .is_some_and(|number| {
                matches!(number, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9")
            });
    if reserved {
        format!("_{safe}")
    } else {
        safe.to_string()
    }
}

fn assign_output_folders(hosts: &mut [Host]) {
    shadow::unique_folders(hosts);
}

/// The parser tasks for `hosts`. The parsers run in `evidence` (see [`dot_relative`]), so
/// their output paths are absolute.
fn build_tasks(
    hosts: &[Host],
    inventories: &[InputInventory],
    opts: &AutoParseOptions,
    evidence: &Path,
    work: &Path,
) -> io::Result<Vec<Task>> {
    // The output directory as given, made absolute but not normalized: the file system resolves
    // `link/..` to where the link points, as the containment check does, while removing it from
    // the text would name another directory, which can be inside the evidence. `TaskPaths`
    // spells it the same way, so that the parsers' messages show it as `.`.
    let custom_web_rules = opts
        .web_sigma
        .sigma_rules
        .as_deref()
        .map(std::path::absolute)
        .transpose()?;
    let parser_work = std::path::absolute(work)?;
    let parser_output = std::path::absolute(&opts.output)?;
    let mut tasks = Vec::new();
    for (host, inputs) in hosts.iter().zip(inventories) {
        let data_dir = work.join(&host.folder);
        let parser_data_dir = parser_work.join(&host.folder);
        let host_output_dir = opts.output.join(&host.folder);
        let root = dot_relative(evidence, &host.root);
        for directory in [&data_dir, &host_output_dir] {
            if fs::symlink_metadata(directory).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(io::Error::other(
                    "Computer output directories must not be symbolic links",
                ));
            }
            for category in CATEGORIES {
                let path = directory.join(category);
                if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
                    return Err(io::Error::other(
                        "Category output directories must not be symbolic links",
                    ));
                }
                fs::create_dir_all(path)?;
            }
        }
        let mut add =
            |artifact: &'static str, command: &[&str], shape: OutputShape, extra: &[&str]| {
                let output = task_output(&data_dir, artifact, opts.output_type, shape);
                let mut args: Vec<OsString> = command.iter().map(OsString::from).collect();
                if matches!(artifact, "gpo-analysis" | "ntds")
                    && let Some(db) = &inputs.external_ntds
                {
                    args.extend(["-f".into(), dot_relative(evidence, db).into_os_string()]);
                } else {
                    args.push("-d".into());
                    args.push(root.clone().into_os_string());
                }
                // SYSVOL and the database can move independently. A directory input
                // already searches the system volume, whereas -f needs an explicit root.
                if artifact == "gpo-analysis" {
                    if let Some(dir) = &inputs.external_sysvol {
                        args.extend([
                            "--sysvol".into(),
                            dot_relative(evidence, dir).into_os_string(),
                        ]);
                    } else if inputs.external_ntds.is_some() {
                        args.extend(["--sysvol".into(), root.clone().into_os_string()]);
                    }
                }
                args.push("-o".into());
                args.push(
                    task_output(&parser_data_dir, artifact, opts.output_type, shape)
                        .into_os_string(),
                );
                args.push("-t".into());
                args.push(opts.output_type.as_str().into());
                if artifact == "certlog" {
                    let primary = task_output(&parser_data_dir, artifact, opts.output_type, shape);
                    args.extend([
                        "--crl-output".into(),
                        crl_output(&primary, opts.output_type).into_os_string(),
                    ]);
                }
                if artifact == "wmi-repository" {
                    args.push(format!("--computer={}", host.computer).into());
                    args.push(format!("--computer-source={}", host.source).into());
                    args.push("--report-partial".into());
                }
                args.extend(extra.iter().map(OsString::from));
                if opts.no_log_replay && command.first() == Some(&"parse-ese") {
                    args.push("--no-log-replay".into());
                }
                if artifact == "defender-quarantine" && opts.extract_defender_quarantined {
                    let extract = defender_extraction_directory(&parser_output, &host.folder);
                    args.push("--extract".into());
                    args.push(extract.clone().into_os_string());
                    // `ExtractedFile` from the output directory, as the manifests write paths
                    args.push("--extract-shown-as".into());
                    args.push(dot_relative(&parser_output, &extract).into_os_string());
                }
                if artifact == "persistence-hunter" {
                    // Its child sees only the volume root (often C), not sibling
                    // collections or any suffix chosen to disambiguate host names.
                    args.push(format!("--auto-computer={}", host.computer).into());
                }
                if artifact == "iis" {
                    args.extend(["--computer".into(), host.computer.clone().into()]);
                    args.extend([
                        "--source-prefix".into(),
                        root.clone().into_os_string(),
                        "--code-page".into(),
                        opts.code_page.to_string().into(),
                    ]);
                    if opts.web_sigma.sigma {
                        args.push("--sigma".into());
                    }
                    if let Some(path) = &custom_web_rules {
                        args.extend(["--sigma-rules".into(), path.as_os_str().into()]);
                    }
                }
                if artifact == "web-access-logs" {
                    args.extend([
                        "--computer".into(),
                        host.computer.clone().into(),
                        "--source-prefix".into(),
                        root.clone().into_os_string(),
                    ]);
                    if opts.web_sigma.sigma {
                        args.push("--sigma".into());
                    }
                    if let Some(path) = &custom_web_rules {
                        args.extend(["--sigma-rules".into(), path.as_os_str().into()]);
                    }
                }
                if artifact == "rdp-cache" && opts.rdp_cache_images {
                    let images = rdp_cache_image_directory(&parser_output, &host.folder);
                    args.push("--extract".into());
                    args.push(images.clone().into_os_string());
                    // `TileImage` and `Collage` from the output directory, as the manifests
                    // write paths
                    args.push("--extract-shown-as".into());
                    args.push(dot_relative(&parser_output, &images).into_os_string());
                    if !opts.extract_rdp_tiles {
                        args.push("--collage-only".into());
                    }
                }
                if matches!(
                    artifact,
                    "lnk" | "jump-lists" | "powershell-history" | "gpo-analysis"
                ) && let Some(path) = &opts.image_source_metadata
                {
                    args.push("--image-source-metadata".into());
                    args.push(path.clone().into_os_string());
                }
                if artifact == "i30"
                    && let Some(path) = &opts.image_indexes
                {
                    args.push("--image-indexes".into());
                    args.push(path.clone().into_os_string());
                }
                if matches!(artifact, "persistence-hunter" | "gpo-analysis")
                    && let Some(path) = &opts.image_files
                {
                    args.push("--image-files".into());
                    args.push(path.clone().into_os_string());
                }
                args.push("-C".into());
                args.push("-K".into());
                args.push("-q".into());
                tasks.push(Task {
                    shadow: host.shadow.clone(),
                    computer: host.computer.clone(),
                    artifact,
                    output_type: opts.output_type,
                    timeline_only: false,
                    input_bytes: inputs.sizes.get(artifact).copied().unwrap_or(0),
                    args,
                    output,
                    log: host_output_dir
                        .join(artifact_category(artifact))
                        .join(format!("{}-logs.txt", artifact_filename(artifact))),
                });
            };

        add(
            "amcache",
            &["parse-registry", "amcache"],
            OutputShape::CsvDirectory,
            &["-a"],
        );
        add(
            "prefetch",
            &["parse-file", "prefetch"],
            OutputShape::File,
            &[],
        );
        add(
            "prefetch-timeline",
            &["parse-file", "prefetch"],
            OutputShape::File,
            &["--timeline"],
        );
        add("i30", &["parse-ntfs", "i30"], OutputShape::File, &[]);
        add("boot", &["parse-ntfs", "boot"], OutputShape::File, &[]);
        add(
            "secure-sds",
            &["parse-ntfs", "secure-sds"],
            OutputShape::File,
            &[],
        );
        let srum_extra: &[&str] = if opts.output_type.is_json() {
            &["--include-value-state"]
        } else {
            &[]
        };
        add(
            "srum",
            &["parse-ese", "srum"],
            OutputShape::Directory,
            srum_extra,
        );
        add("iis", &["parse-file", "iis"], OutputShape::Directory, &[]);
        add(
            "web-access-logs",
            &["parse-file", "web-access-logs"],
            OutputShape::Directory,
            &[],
        );
        add("ual", &["parse-ese", "ual"], OutputShape::CsvDirectory, &[]);
        add("bits", &["parse-ese", "bits"], OutputShape::File, &[]);
        // An AD CS database and its CRLs, replayed together.
        add("certlog", &["parse-ese", "certlog"], OutputShape::File, &[]);
        // A domain controller's ntds.dit, with SYSVOL and the transaction logs beside the
        // database in the same collection, and every collected computer of the evidence to
        // confirm what applied (the parsers run in the evidence directory).
        add(
            "gpo-analysis",
            &["gpo-analysis"],
            OutputShape::Directory,
            if opts.no_log_replay {
                &["--hosts", ".", "--no-log-replay"]
            } else {
                &["--hosts", "."]
            },
        );
        // The accounts, computers and groups of the same database.
        add("ntds", &["parse-ese", "ntds"], OutputShape::File, &[]);
        add(
            "webcache",
            &["parse-ese", "webcache"],
            OutputShape::CsvDirectory,
            &[],
        );
        // One table for every Windows version: the SQLite index of Windows 11 22H2 and later is
        // read into the same output as Windows.edb.
        add(
            "windows-search",
            &["parse-ese", "windows-search"],
            OutputShape::File,
            &["--include-sqlite"],
        );
        add(
            "browser",
            &["parse-sqlite", "browser"],
            OutputShape::CsvDirectory,
            &[],
        );
        add(
            "activities-cache",
            &["parse-sqlite", "activities-cache"],
            OutputShape::File,
            &[],
        );
        add(
            "capability-access",
            &["parse-sqlite", "capability-access"],
            OutputShape::File,
            &[],
        );
        add(
            "event-transcript",
            &["parse-sqlite", "event-transcript"],
            OutputShape::File,
            &[],
        );
        add(
            "notifications",
            &["parse-sqlite", "notifications"],
            OutputShape::File,
            &[],
        );
        let code_page = opts.code_page.to_string();
        add(
            "lnk",
            &["parse-file", "lnk"],
            OutputShape::File,
            &["--code-page", &code_page],
        );
        add(
            "jump-lists",
            &["parse-file", "jump-lists"],
            OutputShape::CsvDirectory,
            &["--code-page", &code_page],
        );
        add(
            "outlook",
            &["parse-file", "outlook"],
            OutputShape::CsvDirectory,
            &["--code-page", &code_page],
        );
        add(
            "recycle-bin",
            &["parse-file", "recycle-bin"],
            OutputShape::File,
            &[],
        );
        add(
            "group-policy",
            &["parse-file", "group-policy"],
            OutputShape::File,
            &[],
        );
        add(
            "registry-group-policy",
            &["parse-registry", "group-policy"],
            OutputShape::File,
            &[],
        );
        add(
            "powershell-history",
            &["parse-file", "powershell-history"],
            OutputShape::File,
            &[],
        );
        add(
            "powershell-transcript",
            &["parse-file", "powershell-transcript"],
            OutputShape::File,
            &[],
        );
        add(
            "shell-history",
            &["parse-file", "shell-history"],
            OutputShape::File,
            &[],
        );
        add(
            "rdp-cache",
            &["parse-file", "rdp-cache"],
            OutputShape::File,
            &[],
        );
        add(
            "thumbcache",
            &["parse-file", "thumbcache"],
            OutputShape::File,
            &[],
        );
        add(
            "remote-access-logs",
            &["parse-file", "remote-access"],
            OutputShape::File,
            &[],
        );
        add("pca", &["parse-file", "pca"], OutputShape::File, &[]);
        add(
            "clr-usage-logs",
            &["parse-file", "clr-usage-logs"],
            OutputShape::File,
            &[],
        );
        add(
            "cryptnet-url-cache",
            &["parse-file", "cryptnet-url-cache"],
            OutputShape::File,
            &[],
        );
        add(
            "wmi-repository",
            &["parse-file", "wmi-repository"],
            OutputShape::File,
            &[],
        );
        add(
            "scheduled-tasks",
            &["parse-file", "scheduled-tasks"],
            OutputShape::File,
            &[],
        );
        add(
            "firewall",
            &["parse-file", "firewall"],
            OutputShape::File,
            &[],
        );
        add(
            "notepad-tabs",
            &["parse-file", "notepad-tabs"],
            OutputShape::File,
            &[],
        );
        add(
            "shimcache",
            &["parse-registry", "shimcache"],
            OutputShape::File,
            &[],
        );
        add(
            "defender-quarantine",
            &["parse-file", "defender-quarantine"],
            OutputShape::File,
            &[],
        );
        add(
            "defender-history",
            &["parse-file", "defender-history"],
            OutputShape::File,
            &[],
        );
        add(
            "defender-logs",
            &["parse-file", "defender-logs"],
            OutputShape::File,
            &[],
        );
        add(
            "registry",
            &["parse-registry", "read"],
            OutputShape::File,
            &["--recover-deleted", "--raw-data", "--qword-as-filetime"],
        );
        add(
            "services",
            &["parse-registry", "services"],
            OutputShape::File,
            &["--all-control-sets"],
        );
        add(
            "recentdocs",
            &["parse-registry", "recent-docs"],
            OutputShape::File,
            &[],
        );
        add(
            "taskcache",
            &["parse-registry", "taskcache"],
            OutputShape::File,
            &[],
        );
        add("sam", &["parse-registry", "sam"], OutputShape::File, &[]);
        add(
            "system-info",
            &["parse-registry", "system-info"],
            OutputShape::File,
            &[],
        );
        add(
            "auditpol",
            &["parse-registry", "auditpol"],
            OutputShape::File,
            &[],
        );
        add(
            "lsa-secrets",
            &["parse-registry", "lsa-secrets"],
            OutputShape::File,
            &[],
        );
        // Metadata, and what the collected hives' DPAPI_SYSTEM opens: never passwords, never
        // --reveal.
        add("dpapi", &["parse-dpapi"], OutputShape::File, &[]);
        add(
            "persistence",
            &["parse-registry", "persistence"],
            OutputShape::File,
            &["--all-control-sets"],
        );
        add(
            "persistence-hunter",
            &["persistence-hunter"],
            OutputShape::File,
            // auto-parse already budgets parallel parser processes; prevent
            // each child from creating another CPU-sized worker pool.
            &["--min-severity", "info", "--threads", "1"],
        );
        add(
            "userassist",
            &["parse-registry", "user-assist"],
            OutputShape::File,
            &[],
        );
        add(
            "bam",
            &["parse-registry", "bam"],
            OutputShape::File,
            &["--all-control-sets"],
        );
        add(
            "shellbags",
            &["parse-registry", "shell-bags"],
            OutputShape::File,
            &["--code-page", &code_page],
        );
        add(
            "usb",
            &["parse-registry", "usb"],
            OutputShape::File,
            &["--all-control-sets"],
        );
        add(
            "muicache",
            &["parse-registry", "muicache"],
            OutputShape::File,
            &[],
        );
        add(
            "installed-programs",
            &["parse-registry", "installed-programs"],
            OutputShape::File,
            &[],
        );
        add(
            "opensavemru",
            &["parse-registry", "open-save-mru"],
            OutputShape::File,
            &["--code-page", &code_page],
        );
        add(
            "remote-access",
            &["parse-registry", "remote-access"],
            OutputShape::File,
            &[],
        );
        add("mru", &["parse-registry", "mru"], OutputShape::File, &[]);
        add(
            "app-history",
            &["parse-registry", "app-history"],
            OutputShape::File,
            &[],
        );
        add(
            "featureusage",
            &["parse-registry", "feature-usage"],
            OutputShape::File,
            &[],
        );
        add(
            "security-settings",
            &["parse-registry", "security-settings"],
            OutputShape::File,
            &["--all-control-sets"],
        );
        add(
            "office",
            &["parse-registry", "office"],
            OutputShape::File,
            &[],
        );
        add(
            "appcompat",
            &["parse-registry", "app-compat"],
            OutputShape::File,
            &[],
        );
        add("bcd", &["parse-registry", "bcd"], OutputShape::File, &[]);
        add(
            "networks",
            &["parse-registry", "networks"],
            OutputShape::File,
            &["--all-control-sets"],
        );
        drop(add);

        let mut mft_extra: Vec<&str> = Vec::new();
        if opts.output_type == AutoOutputType::Csv {
            mft_extra.extend(["--all-times", "--short-names"]);
        }
        if opts.mft_slack {
            mft_extra.push("--recover-slack");
        }
        add_file_artifact_tasks(
            &mut tasks,
            host,
            opts,
            evidence,
            &data_dir,
            &parser_data_dir,
            &host_output_dir,
            "mft",
            &["parse-ntfs", "mft"],
            inputs.mfts.clone(),
            &mft_extra,
        );
        add_file_artifact_tasks(
            &mut tasks,
            host,
            opts,
            evidence,
            &data_dir,
            &parser_data_dir,
            &host_output_dir,
            "usn-journal",
            &["parse-ntfs", "usn-journal"],
            inputs.journals.clone(),
            &[],
        );
        add_file_artifact_tasks(
            &mut tasks,
            host,
            opts,
            evidence,
            &data_dir,
            &parser_data_dir,
            &host_output_dir,
            "logfile",
            &["parse-ntfs", "logfile"],
            inputs.logfiles.clone(),
            &[],
        );
    }
    prioritize_long_tasks(&mut tasks);
    Ok(tasks)
}

type NamePredicate = fn(&str) -> bool;

/// The artifacts whose parsers choose input files by name. Disk-image staging copies the files
/// named so, and the inventory estimates each parser's work from their sizes. Keep both in one
/// place: a file a parser selects but staging leaves out would be read as an empty file.
pub(super) const NAMED_INPUTS: &[(&str, NamePredicate)] = &[
    ("amcache", crate::amcache::is_amcache_name),
    ("prefetch", crate::prefetch::is_prefetch_name),
    ("prefetch-timeline", crate::prefetch::is_prefetch_name),
    ("srum", crate::srum::is_database_name),
    ("ual", crate::ual::is_database_name),
    ("bits", crate::bits::is_database_name),
    ("gpo-analysis", crate::gpo::is_database_name),
    ("ntds", crate::ntds::is_database_name),
    ("browser", crate::browser::is_database_name),
    (
        "activities-cache",
        crate::activities_cache::is_database_name,
    ),
    (
        "capability-access",
        crate::capability_access::is_database_name,
    ),
    (
        "event-transcript",
        crate::event_transcript::is_database_name,
    ),
    ("notifications", crate::notifications::is_database_name),
    ("webcache", crate::webcache::is_database_name),
    ("wmi-repository", crate::wmi_repository::is_objects_name),
    ("windows-search", crate::windows_search::is_staged_name),
    ("outlook", crate::outlook::is_outlook_name),
    ("lnk", crate::lnk::is_lnk_name),
    ("jump-lists", crate::jump_lists::is_jump_list_name),
    ("recycle-bin", crate::recycle_bin::is_index_name),
    ("rdp-cache", crate::rdp_cache::is_cache_name),
    ("thumbcache", crate::thumbcache::is_thumbcache_name),
    ("shimcache", crate::shimcache::is_system_name),
    ("boot", crate::boot::is_boot_name),
    ("secure-sds", crate::secure_sds::is_sds_name),
];

/// Inventory each host once. Sizes describe primary inputs, excluding transaction logs and
/// enrichment hives, and are only estimates of the work a parser will perform.
#[derive(Default)]
struct InputInventory {
    /// The size of every file of the host.
    total: u64,
    sizes: BTreeMap<&'static str, u64>,
    mfts: Vec<PathBuf>,
    journals: Vec<PathBuf>,
    logfiles: Vec<PathBuf>,
    external_ntds: Option<PathBuf>,
    /// The SYSVOL folder the registry names, when it is not on the system volume.
    external_sysvol: Option<PathBuf>,
}

impl InputInventory {
    fn for_host(
        root: &Path,
        evidence: &Path,
        placeholders: Option<&HashMap<PathBuf, u64>>,
    ) -> Self {
        let mut inventory = Self::scan(root, placeholders);
        // A stale local ntds.dit can survive a move to another drive. Prefer
        // the registered file, but never cross the selected evidence boundary.
        if root != evidence
            && let Some(db) = crate::ese_replay::external_database(root)
            && db.starts_with(evidence)
        {
            let size = db.metadata().map_or(0, |m| m.len());
            // The tasks use -f for this file alone, even if other copies exist.
            inventory.sizes.insert("gpo-analysis", size);
            inventory.sizes.insert("ntds", size);
            inventory.total = inventory.total.saturating_add(size);
            inventory.external_ntds = Some(db);
        }
        if root != evidence && inventory.sizes.contains_key("gpo-analysis") {
            inventory.external_sysvol =
                crate::ese_replay::registered_sysvol(root).filter(|dir| dir.starts_with(evidence));
        }
        if root != evidence {
            for db in crate::certlog::other_volumes(root, evidence) {
                let size = db.metadata().map_or(0, |m| m.len());
                inventory.add_size("certlog", size);
                inventory.total = inventory.total.saturating_add(size);
            }
        }
        inventory
    }

    /// `placeholders`: the sizes in their images of disk-image files that were not copied
    /// (canonical paths of empty placeholder files).
    fn scan(root: &Path, placeholders: Option<&HashMap<PathBuf, u64>>) -> Self {
        let mut found = Self::default();
        for path in util::find_files(root, |_| true) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let mut size = path.metadata().map_or(0, |meta| meta.len());
            if size == 0
                && let Some(placeholders) = placeholders.filter(|p| !p.is_empty())
                && let Some(original) = path
                    .canonicalize()
                    .ok()
                    .and_then(|canonical| placeholders.get(&canonical))
            {
                size = *original;
            }
            // Cross-source hunting inspects the host's hives and filesystem
            // evidence, with optional MFT and event-log correlation.
            found.total += size;
            found.add_size("persistence-hunter", size);
            for (artifact, matches) in NAMED_INPUTS {
                if matches(&name)
                    && (*artifact != "outlook" || crate::outlook::is_directory_input(&path))
                {
                    found.add_size(artifact, size);
                }
            }
            if crate::iis::is_directory_input(&path) {
                found.add_size("iis", size);
            }
            if crate::web_access_logs::is_directory_input(&path) {
                found.add_size("web-access-logs", size);
            }
            if crate::group_policy::is_policy_file(&path) {
                found.add_size("group-policy", size);
            }
            if crate::powershell_history::is_history_path(&path) {
                found.add_size("powershell-history", size);
            }
            if crate::powershell_transcript::is_transcript_path(&path) {
                found.add_size("powershell-transcript", size);
            }
            if crate::shell_history::is_history_path(&path) {
                found.add_size("shell-history", size);
            }
            if crate::remote_access::is_log_path(&path) {
                found.add_size("remote-access-logs", size);
            }
            if crate::pca::is_log_path(&path) {
                found.add_size("pca", size);
            }
            if crate::clr_usage_logs::is_log_path(&path) {
                found.add_size("clr-usage-logs", size);
            }
            if crate::cryptnet_url_cache::is_cache_path(&path) {
                found.add_size("cryptnet-url-cache", size);
            }
            if crate::certlog::is_database_path(&path)
                || (crate::certlog::is_edb_name(&name) && crate::certlog::holds_ca_tables(&path))
            {
                found.add_size("certlog", size);
            }
            if crate::scheduled_tasks::is_task_path(&path) {
                found.add_size("scheduled-tasks", size);
            }
            if crate::dpapi::is_dpapi_path(&path) {
                found.add_size("dpapi", size);
            }
            // Windows Firewall logs, by name or by the header of a .log or .old file.
            if crate::firewall::is_directory_input(&path) {
                found.add_size("firewall", size);
            }
            if crate::notepad_tabs::is_state_path(&path) {
                found.add_size("notepad-tabs", size);
            }
            if crate::i30::is_i30_file(&path) {
                found.add_size("i30", size);
            }
            if crate::registry::is_hive_file(&path) {
                found.add_size("registry", size);
                let kind = crate::registry::hive_type_of_file(&path);
                let artifact = match kind.as_deref() {
                    Some("SYSTEM") => Some("services"),
                    Some("NTUSER.DAT") => Some("recentdocs"),
                    Some("SOFTWARE") => Some("taskcache"),
                    Some("SAM") => Some("sam"),
                    Some("SECURITY") => Some("auditpol"),
                    _ => None,
                };
                if let Some(artifact) = artifact {
                    found.add_size(artifact, size);
                }
                if kind.as_deref() == Some("SECURITY") {
                    found.add_size("lsa-secrets", size);
                }
                if kind.as_deref() == Some("NTUSER.DAT") {
                    found.add_size("userassist", size);
                    found.add_size("remote-access", size);
                    found.add_size("opensavemru", size);
                    found.add_size("office", size);
                    found.add_size("featureusage", size);
                    found.add_size("app-history", size);
                    found.add_size("mru", size);
                }
                if kind.as_deref() == Some("BCD") || name.eq_ignore_ascii_case("BCD-Template") {
                    found.add_size("bcd", size);
                }
                if matches!(
                    kind.as_deref(),
                    Some("SYSTEM" | "SOFTWARE" | "SAM" | "SECURITY")
                ) {
                    found.add_size("system-info", size);
                }
                if matches!(kind.as_deref(), Some("SOFTWARE" | "NTUSER.DAT")) {
                    found.add_size("installed-programs", size);
                    found.add_size("registry-group-policy", size);
                    found.add_size("appcompat", size);
                }
                if kind.as_deref() == Some("USRCLASS.DAT") {
                    found.add_size("muicache", size);
                }
                if matches!(kind.as_deref(), Some("NTUSER.DAT" | "USRCLASS.DAT")) {
                    found.add_size("shellbags", size);
                }
                if kind.as_deref() == Some("SYSTEM") {
                    found.add_size("bam", size);
                    found.add_size("usb", size);
                }
                if matches!(
                    kind.as_deref(),
                    Some("SOFTWARE" | "SYSTEM" | "NTUSER.DAT" | "USRCLASS.DAT")
                ) {
                    found.add_size("persistence", size);
                }
                if matches!(kind.as_deref(), Some("SOFTWARE" | "SYSTEM")) {
                    found.add_size("networks", size);
                }
                if matches!(kind.as_deref(), Some("SOFTWARE" | "SYSTEM" | "NTUSER.DAT")) {
                    found.add_size("security-settings", size);
                }
            }
            // Defender reads entry metadata, resource records, and encrypted content.
            if path.ancestors().any(|ancestor| {
                ancestor
                    .file_name()
                    .is_some_and(|name| name.eq_ignore_ascii_case("Quarantine"))
            }) {
                found.add_size("defender-quarantine", size);
            }
            // Detection history files are read wherever a DetectionHistory folder holds them.
            if crate::defender_history::is_history_path(&path) {
                found.add_size("defender-history", size);
            }
            // Defender's protection and detection logs, by name.
            if crate::defender_logs::is_log_path(&path) {
                found.add_size("defender-logs", size);
            }
            if crate::mft::is_mft_name(&name) {
                found.mfts.push(path.clone());
            }
            if crate::usn_journal::is_journal_name(&name) {
                found.journals.push(path.clone());
            }
            if crate::logfile::is_logfile_name(&name) {
                found.logfiles.push(path);
            }
        }
        found
    }

    fn add_size(&mut self, artifact: &'static str, bytes: u64) {
        let size = self.sizes.entry(artifact).or_default();
        *size = size.saturating_add(bytes);
    }
}

/// Start the usually longest parsers across every host before filling worker slots with short
/// tasks. Stable sorting preserves host and per-volume order inside each priority class.
fn prioritize_long_tasks(tasks: &mut [Task]) {
    tasks.sort_by_key(|task| match task.artifact {
        "mft" => 0,
        "usn-journal" => 1,
        "logfile" => 2,
        _ => 3,
    });
}

/// File-shaped artifacts are written directly under their category. A normal collected volume
/// has one of each (`MFT.csv`, `UsnJournal.csv`). Additional volumes use numbered sibling files.
#[allow(clippy::too_many_arguments)]
fn add_file_artifact_tasks(
    tasks: &mut Vec<Task>,
    host: &Host,
    opts: &AutoParseOptions,
    evidence: &Path,
    data_dir: &Path,
    parser_data_dir: &Path,
    host_output_dir: &Path,
    artifact: &'static str,
    command: &[&str],
    inputs: Vec<PathBuf>,
    extra: &[&str],
) {
    let inputs: Vec<(OsString, PathBuf)> = if inputs.is_empty() {
        vec![("-d".into(), host.root.clone())]
    } else {
        inputs.into_iter().map(|path| ("-f".into(), path)).collect()
    };
    for (index, (input_flag, input)) in inputs.into_iter().enumerate() {
        let input_bytes = if input_flag == "-f" {
            input.metadata().map_or(0, |meta| meta.len())
        } else {
            0
        };
        let stem = if index == 0 {
            artifact_filename(artifact).to_string()
        } else {
            format!("{}-{}", artifact_filename(artifact), index + 1)
        };
        let category = artifact_category(artifact);
        let file_name = format!("{stem}.{}", opts.output_type.as_str());
        let output = data_dir.join(category).join(&file_name);
        let mut args: Vec<OsString> = command.iter().map(OsString::from).collect();
        args.push(input_flag);
        args.push(dot_relative(evidence, &input).into_os_string());
        args.push("-o".into());
        args.push(
            parser_data_dir
                .join(category)
                .join(file_name)
                .into_os_string(),
        );
        args.push("-t".into());
        args.push(opts.output_type.as_str().into());
        args.extend(extra.iter().map(OsString::from));
        args.push("-C".into());
        args.push("-K".into());
        args.push("-q".into());
        tasks.push(Task {
            shadow: host.shadow.clone(),
            computer: host.computer.clone(),
            artifact,
            output_type: opts.output_type,
            timeline_only: false,
            input_bytes,
            args,
            output,
            log: host_output_dir
                .join(category)
                .join(format!("{stem}-logs.txt")),
        });
    }
}

fn task_output(
    host_dir: &Path,
    artifact: &str,
    output_type: AutoOutputType,
    shape: OutputShape,
) -> PathBuf {
    let category_dir = host_dir.join(artifact_category(artifact));
    let directory = matches!(shape, OutputShape::Directory)
        || (matches!(shape, OutputShape::CsvDirectory) && output_type == AutoOutputType::Csv);
    if directory {
        category_dir.join(artifact_filename(artifact))
    } else {
        category_dir.join(format!(
            "{}.{}",
            artifact_filename(artifact),
            output_type.as_str()
        ))
    }
}

/// The library retains its own native CSV names; auto-parse presents concise table names in
/// each source directory, including collections that contain multiple Amcache hives.
/// With explicit `--clobber`, remove only the exact task targets under this run's work directory.
/// Otherwise a skipped parser could leave a stale artifact from an earlier run.
fn clear_generated_outputs(tasks: &[Task], work: &Path) -> io::Result<()> {
    flat_outputs::clear_previous(work, tasks)?;
    srum_outputs::clear_previous(work, tasks)?;
    for task in tasks {
        remove_generated_path(&task.output, work)?;
        if task.artifact == "certlog" {
            remove_generated_path(&crl_output(&task.output, task.output_type), work)?;
        }
    }
    Ok(())
}

/// Defender extraction is an opt-in side output rather than a parser task target. Clear it on
/// every clobber run—even when `-x` is absent—so malware from an earlier run cannot survive as an
/// unrecorded stale result. The RDP bitmap cache images are cleared the same way, so that no
/// collage or tile of an earlier run is left beside new records.
fn clear_extractions(hosts: &[Host], output: &Path) -> io::Result<()> {
    for host in hosts {
        remove_generated_path(&rdp_cache_image_directory(output, &host.folder), output)?;
        // Keep clobber protection for the previous category and flat extraction locations.
        for path in [
            defender_extraction_directory(output, &host.folder),
            output
                .join(&host.folder)
                .join("security_products/defender-quarantined"),
            output.join(&host.folder).join("defender-quarantined"),
        ] {
            remove_generated_path(&path, output)?;
        }
    }
    Ok(())
}

fn remove_generated_path(path: &Path, root: &Path) -> io::Result<()> {
    if !path.starts_with(root) || path == root {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "generated output {} is outside {}",
                path.display(),
                root.display()
            ),
        ));
    }
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return Ok(());
    };
    if metadata.is_dir() && !metadata.file_type().is_symlink() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

fn remove_generated_file(path: &Path) -> io::Result<()> {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return Ok(());
    };
    if metadata.is_file() || metadata.file_type().is_symlink() {
        fs::remove_file(path)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a generated file but found a directory",
        ))
    }
}

fn run_tasks(
    tasks: &[Task],
    executable: &Path,
    paths: &TaskPaths,
    threads: usize,
    bar: &indicatif::ProgressBar,
    offset: crate::time_display::OutputOffset,
) -> Vec<TaskResult> {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::with_capacity(tasks.len()));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    if crate::interrupt::requested() {
                        break;
                    }
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(task) = tasks.get(index) else {
                        break;
                    };
                    bar.set_message(task_progress_message(task));
                    let result = run_task(task, executable, paths, offset);
                    results.lock().unwrap().push((index, result));
                    bar.inc(1);
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

fn task_progress_message(task: &Task) -> String {
    format!(
        "{} / {} (~{})",
        task.computer,
        task.artifact,
        util::size_display(task.input_bytes)
    )
}

/// Run `task` in the evidence directory, whose paths its arguments are relative to. Its command,
/// log and error show the program's name and the output paths from `.` (see [`TaskPaths`]).
fn run_task(
    task: &Task,
    executable: &Path,
    paths: &TaskPaths,
    offset: crate::time_display::OutputOffset,
) -> TaskResult {
    let start = Instant::now();
    let command: Vec<String> = std::iter::once(
        executable
            .file_name()
            .unwrap_or(executable.as_os_str())
            .to_string_lossy()
            .to_string(),
    )
    .chain(task.args.iter().map(|a| paths.text(&a.to_string_lossy())))
    .collect();
    let output = crate::interrupt::output(
        Command::new(executable)
            .current_dir(
                task.shadow
                    .as_ref()
                    .and_then(|s| s.view.as_ref())
                    .unwrap_or(&paths.directory),
            )
            .env(crate::ese_replay::REPORT_ENV, "1")
            .args(&task.args),
    );
    let mut error = None;
    let mut image_errors = Vec::new();
    let mut ese_log_replay = Vec::new();
    let (mut status, exit_code, stdout, stderr) = match output {
        Ok(output) => {
            let stdout = paths.text(&String::from_utf8_lossy(&output.stdout));
            let (stderr, replays) =
                ese_replay_diagnostics(&String::from_utf8_lossy(&output.stderr), paths);
            ese_log_replay = replays;
            let (stderr, problems) = image_diagnostics(&stderr, paths);
            image_errors = problems;
            let combined = format!("{stdout}{stderr}");
            let skipped = !output.status.success() && no_artifact_message(&combined);
            let status = if output.status.success() {
                TaskStatus::Succeeded
            } else if task.artifact == "wmi-repository"
                && output.status.code() == Some(crate::wmi_repository::PARTIAL_EXIT)
            {
                TaskStatus::Partial
            } else if skipped {
                TaskStatus::Skipped
            } else {
                error = Some(
                    useful_error_line(&combined)
                        .unwrap_or("parser failed")
                        .to_string(),
                );
                TaskStatus::Failed
            };
            (status, output.status.code(), stdout, stderr)
        }
        Err(e) => {
            error = Some(format!("could not start parser: {e}"));
            (TaskStatus::Failed, None, String::new(), String::new())
        }
    };
    let mut formatting_warnings = Vec::new();
    if status.has_output() {
        match timestamps::rewrite(task, offset, &paths.output_directory) {
            Ok(warnings) => formatting_warnings = warnings,
            Err(e) => {
                status = TaskStatus::Failed;
                error = Some(paths.text(&format!("could not format output timestamps: {e}")));
            }
        }
    }
    let mut log = format!("Command: {}\n", command.join(" "));
    log.push_str(&stdout);
    if !stdout.is_empty() && !stdout.ends_with('\n') {
        log.push('\n');
    }
    log.push_str(&stderr);
    for warning in formatting_warnings {
        log.push_str(&format!("\n{}\n", paths.text(&warning)));
    }
    if let Some(message) = &error {
        log.push_str(&format!("\nError: {message}\n"));
    }
    if let Some(parent) = task.log.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Err(e) = fs::write(&task.log, log) {
        error = Some(format!("could not write {}: {e}", shown(&task.log)));
    }
    TaskResult {
        shadow: task.shadow.clone(),
        computer: task.computer.clone(),
        artifact: task.artifact.to_string(),
        category: artifact_category(task.artifact),
        output_type: task.output_type.as_str(),
        purpose: if task.timeline_only {
            "json_timeline"
        } else {
            "artifact"
        },
        status: if error.is_some() && status != TaskStatus::Skipped {
            TaskStatus::Failed
        } else {
            status
        },
        duration_ms: start.elapsed().as_millis(),
        exit_code,
        command,
        output: status
            .has_output()
            .then(|| task.output.to_string_lossy().to_string()),
        output_files: if task.artifact == "certlog"
            && !task.timeline_only
            && status == TaskStatus::Succeeded
        {
            task.data_files()
                .into_iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect()
        } else {
            Vec::new()
        },
        log: task.log.to_string_lossy().to_string(),
        error: error.or_else(|| {
            (status == TaskStatus::Partial)
                .then(|| "WMI repository decoding incomplete. Check Problems in the output.".into())
        }),
        image_errors,
        ese_log_replay,
    }
}

/// Take the ESE log replay records (`crate::ese_replay::REPORT_PREFIX` lines) out of a child's
/// stderr: the parser printed the same as a note. Decoded before path sanitizing, as
/// [`image_diagnostics`] does; each record's database path is then sanitized.
fn ese_replay_diagnostics(stderr: &str, paths: &TaskPaths) -> (String, Vec<Value>) {
    let mut text = String::new();
    let mut records = Vec::new();
    for line in stderr.split_inclusive('\n') {
        let record = line
            .trim_end_matches(['\r', '\n'])
            .strip_prefix(crate::ese_replay::REPORT_PREFIX)
            .and_then(|json| serde_json::from_str::<Value>(json).ok())
            .filter(Value::is_object);
        match record {
            Some(mut record) => {
                if let Some(database) = record["Database"].as_str() {
                    record["Database"] = Value::String(paths.text(database));
                }
                records.push(record);
            }
            None => text.push_str(line),
        }
    }
    (text, records)
}

/// Decode before path sanitizing: Windows backslashes inside JSON are escaped and would not
/// match the directory spellings. Preserve ordinary and malformed diagnostic lines verbatim.
fn image_diagnostics(stderr: &str, paths: &TaskPaths) -> (String, Vec<ImageProblem>) {
    let mut text = String::new();
    let mut problems = Vec::new();
    for line in stderr.split_inclusive('\n') {
        let problem = line
            .trim_end_matches(['\r', '\n'])
            .strip_prefix(crate::image_files::PROBLEM_PREFIX)
            .and_then(|json| serde_json::from_str::<ImageProblem>(json).ok());
        if let Some(mut problem) = problem {
            problem.error = paths.text(&problem.error);
            text.push_str(&format!(
                "Image read problem at {}!/{}: {}\n",
                problem.image.escape_debug(),
                problem.path.escape_debug(),
                problem.error
            ));
            if !problems.contains(&problem) {
                problems.push(problem);
            }
        } else {
            text.push_str(&paths.text(line));
        }
    }
    (text, problems)
}

fn no_artifact_message(output: &str) -> bool {
    output.lines().any(|line| {
        let line = line.trim();
        line.starts_with("No ") && line.contains(" were found")
    })
}

fn useful_error_line(output: &str) -> Option<&str> {
    if let Some(error) = output
        .lines()
        .map(str::trim)
        .find(|line| line.to_ascii_lowercase().starts_with("error:"))
    {
        return Some(error);
    }
    if let Some(error) = output
        .lines()
        .map(str::trim)
        .find(|line| line.to_ascii_lowercase().starts_with("could not "))
    {
        return Some(error);
    }
    output.lines().rev().map(str::trim).find(|line| {
        !line.is_empty() && !line.starts_with("Elapsed time:") && !line.starts_with("End time:")
    })
}

fn json_files(output: &Path, output_type: AutoOutputType) -> Vec<PathBuf> {
    let extension = output_type.as_str();
    if output.is_file() {
        return (output
            .extension()
            .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case(extension)))
        .then(|| output.to_path_buf())
        .into_iter()
        .collect();
    }
    let mut files = Vec::new();
    let mut pending = vec![output.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path
                .extension()
                .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case(extension))
            {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn annotate_json_file(
    path: &Path,
    computer: &str,
    artifact: &str,
    output_type: AutoOutputType,
) -> io::Result<()> {
    let input = BufReader::new(File::open(path)?);
    let temporary = unused_sibling(path, "annotated")?;
    let output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let mut writer = BufWriter::new(output);
    let write_result = (|| -> io::Result<()> {
        if output_type == AutoOutputType::Jsonl {
            return annotate_jsonl(input, &mut writer, computer, artifact);
        }
        for value in serde_json::Deserializer::from_reader(input).into_iter::<Value>() {
            crate::interrupt::check()?;
            let mut value = value.map_err(io::Error::other)?;
            annotate_value(&mut value, computer, artifact);
            serde_json::to_writer_pretty(&mut writer, &value).map_err(io::Error::other)?;
            writer.write_all(b"\n")?;
        }
        writer.flush()
    })();
    if let Err(e) = write_result {
        let _ = fs::remove_file(&temporary);
        return Err(e);
    }
    replace_generated_file(path, &temporary)
}

/// Validate and label JSONL without building and serializing every object again. Juntei's JSONL
/// writers emit one object per line, so the existing object can safely become the tail of a new
/// object after the two provenance fields. A non-object is rare, but is still wrapped as `Data`.
fn annotate_jsonl(
    mut input: impl BufRead,
    writer: &mut impl Write,
    computer: &str,
    artifact: &str,
) -> io::Result<()> {
    let mut prefix = b"{\"Comp\":".to_vec();
    serde_json::to_writer(&mut prefix, computer).map_err(io::Error::other)?;
    prefix.extend_from_slice(b",\"Artifact\":");
    serde_json::to_writer(&mut prefix, artifact).map_err(io::Error::other)?;

    let mut line = Vec::new();
    loop {
        crate::interrupt::check()?;
        line.clear();
        if input.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        let start = line
            .iter()
            .position(|byte| !byte.is_ascii_whitespace())
            .unwrap_or(line.len());
        let end = line
            .iter()
            .rposition(|byte| !byte.is_ascii_whitespace())
            .map_or(start, |at| at + 1);
        let value = &line[start..end];
        if value.is_empty() {
            continue;
        }
        serde_json::from_slice::<IgnoredAny>(value).map_err(io::Error::other)?;
        let contains_provenance = [
            b"\"Comp\"".as_slice(),
            b"\"Computer\"".as_slice(),
            b"\"Artifact\"".as_slice(),
        ]
        .iter()
        .any(|key| value.windows(key.len()).any(|window| window == *key));
        if value.first() == Some(&b'{') && value.last() == Some(&b'}') && !contains_provenance {
            writer.write_all(&prefix)?;
            let inner = &value[1..value.len() - 1];
            if inner.iter().any(|byte| !byte.is_ascii_whitespace()) {
                writer.write_all(b",")?;
                writer.write_all(inner)?;
            }
            writer.write_all(b"}\n")?;
        } else {
            let mut parsed: Value = serde_json::from_slice(value).map_err(io::Error::other)?;
            annotate_value(&mut parsed, computer, artifact);
            serde_json::to_writer(&mut *writer, &parsed).map_err(io::Error::other)?;
            writer.write_all(b"\n")?;
        }
    }
    writer.flush()
}

fn annotate_value(value: &mut Value, computer: &str, artifact: &str) {
    if let Value::Object(object) = value {
        object.remove("Comp");
        object.remove("Computer");
        object.remove("Artifact");
        object.shift_insert(
            0,
            "Artifact".to_string(),
            Value::String(artifact.to_string()),
        );
        object.shift_insert(0, "Comp".to_string(), Value::String(computer.to_string()));
    } else {
        let data = std::mem::take(value);
        let mut object = Map::new();
        object.insert("Comp".to_string(), Value::String(computer.to_string()));
        object.insert("Artifact".to_string(), Value::String(artifact.to_string()));
        object.insert("Data".to_string(), data);
        *value = Value::Object(object);
    }
}

fn unused_sibling(path: &Path, label: &str) -> io::Result<PathBuf> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .map_or_else(|| "output".to_string(), |n| n.to_string_lossy().to_string());
    for number in 0..1000 {
        let candidate = parent.join(format!(".{name}.juntei-{label}-{number}"));
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("no unused temporary name next to {}", path.display()),
    ))
}

fn unused_child(parent: &Path, name: &str) -> io::Result<PathBuf> {
    for number in 0..1000 {
        let candidate = if number == 0 {
            parent.join(name)
        } else {
            parent.join(format!("{name}-{number}"))
        };
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!(
            "no unused temporary directory name under {}",
            parent.display()
        ),
    ))
}

fn temporary_work_directory(output: &Path, work: &Path) -> bool {
    work.parent() == Some(output)
        && work
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(WORK_DIR_PREFIX))
}

fn replace_generated_file(path: &Path, replacement: &Path) -> io::Result<()> {
    let backup = unused_sibling(path, "original")?;
    fs::rename(path, &backup)?;
    if let Err(e) = fs::rename(replacement, path) {
        let _ = fs::rename(&backup, path);
        return Err(e);
    }
    fs::remove_file(backup)
}

/// `host` in the manifests, its directories relative to `evidence`.
fn manifest_host(host: &Host, evidence: &Path, images: Option<&Images>) -> ManifestHost {
    ManifestHost {
        shadow: host.shadow.clone(),
        image: images.and_then(|i| i.of(&host.root)).map(str::to_string),
        computer: host.computer.clone(),
        hostname: host.hostname.clone(),
        fqdn: host.fqdn.clone(),
        hostname_source: host.source,
        evidence_root: dot_relative(evidence, &host.root)
            .to_string_lossy()
            .to_string(),
        windows_directories: host
            .windows
            .iter()
            .map(|p| dot_relative(evidence, p).to_string_lossy().to_string())
            .collect(),
        output_directory: host.folder.clone(),
    }
}

fn write_pretty_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);
    serde_json::to_writer_pretty(&mut writer, value).map_err(io::Error::other)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

/// A spreadsheet-friendly task index; the full run metadata remains in manifest.json.
fn write_manifest_csv(path: &Path, manifest: &Manifest<'_>) -> io::Result<()> {
    let mut writer = csv::Writer::from_path(path)?;
    let has_sources = manifest.hosts.iter().any(|h| h.shadow.is_some());
    let mut header = vec![
        "Comp",
        "Hostname",
        "FQDN",
        "HostnameSource",
        "EvidenceRoot",
        "Artifact",
        "Category",
        "OutputType",
        "OutputTimeZone",
        "Purpose",
        "Status",
        "DurationMs",
        "ExitCode",
        "Output",
        "OutputFiles",
        "Log",
        "Error",
        "Command",
    ];
    if has_sources {
        header.extend(shadow::FIELDS);
    }
    writer.write_record(&header)?;
    for task in manifest.tasks {
        let host = manifest.hosts.iter().find(|host| {
            host.computer == task.computer
                && host.shadow.as_ref().map(|s| &s.id) == task.shadow.as_ref().map(|s| &s.id)
        });
        let mut row = vec![
            task.computer.clone(),
            host.map_or_else(String::new, |host| host.hostname.clone()),
            host.and_then(|host| host.fqdn.clone()).unwrap_or_default(),
            host.map_or_else(String::new, |host| host.hostname_source.to_string()),
            host.map_or_else(String::new, |host| host.evidence_root.clone()),
            task.artifact.clone(),
            task.category.to_string(),
            task.output_type.to_string(),
            manifest.output_time_zone.clone(),
            task.purpose.to_string(),
            task.status.as_str().to_string(),
            task.duration_ms.to_string(),
            task.exit_code
                .map_or_else(String::new, |code| code.to_string()),
            task.output.clone().unwrap_or_default(),
            serde_json::to_string(&task.output_files).map_err(io::Error::other)?,
            task.log.clone(),
            task.error.clone().unwrap_or_default(),
            serde_json::to_string(&task.command).map_err(io::Error::other)?,
        ];
        if has_sources {
            let source = serde_json::to_value(&task.shadow)?;
            row.extend(shadow::FIELDS.map(|f| source[f].as_str().unwrap_or_default().to_owned()));
        }
        writer.write_record(row)?;
    }
    for problem in manifest.image_errors {
        let mut row = vec![String::new(); header.len()];
        row[4] = format!("{}!/{}", problem.image, problem.path);
        row[5] = "disk-image".into();
        row[10] = "failed".into();
        row[16] = problem.error.clone();
        writer.write_record(row)?;
    }
    writer.flush()
}

/// Count the regular files currently under the results directory without following symlinks.
fn output_totals(root: &Path) -> io::Result<(usize, u64)> {
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() {
                files += 1;
                bytes = bytes.checked_add(entry.metadata()?.len()).ok_or_else(|| {
                    io::Error::other("output size exceeds the supported byte count")
                })?;
            }
        }
    }
    Ok((files, bytes))
}

/// Validate staging before creating workspaces or reading an image's contents.
/// The ordinary pipeline requires its evidence tree to be outside the output.
fn validate_image_staging(opts: &AutoParseOptions) -> io::Result<()> {
    let Some(staging) = &opts.temp_dir else {
        return Ok(());
    };
    let output = absolute_candidate(&opts.output)?;
    let staging = absolute_candidate(staging)?;
    if staging.starts_with(&output) {
        return Err(io::Error::other(
            "--temp-dir must be outside the output directory",
        ));
    }
    if !staging.is_dir() {
        return Err(io::Error::other("--temp-dir must be an existing directory"));
    }
    Ok(())
}

fn output_separate_from_evidence(evidence: &Path, output: &Path) -> Result<(), String> {
    let evidence = fs::canonicalize(evidence)
        .map_err(|e| format!("Could not resolve {}: {e}", evidence.display()))?;
    let output = absolute_candidate(output)
        .map_err(|e| format!("Could not resolve {}: {e}", output.display()))?;
    if output.starts_with(&evidence) || evidence.starts_with(&output) {
        return Err(format!(
            "The output and evidence directories must not contain one another: {} and {}",
            output.display(),
            evidence.display()
        ));
    }
    Ok(())
}

pub(crate) fn absolute_candidate(path: &Path) -> io::Result<PathBuf> {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    if path.exists() {
        return fs::canonicalize(&path);
    }
    let mut suffix = Vec::new();
    let mut at = path.as_path();
    while !at.exists() {
        suffix.push(at.file_name().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "path has no existing ancestor")
        })?);
        at = at.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "path has no existing ancestor")
        })?;
    }
    let mut absolute = fs::canonicalize(at)?;
    for part in suffix.into_iter().rev() {
        absolute.push(part);
    }
    let normalized = normalize_absolute(&absolute);
    if normalized != absolute {
        // Creating a missing parent can make `new/../link/file` traversable.
        // Resolve again after removing those components, including symlinks
        // which only become reachable in the normalized path.
        absolute_candidate(&normalized)
    } else {
        Ok(normalized)
    }
}

fn normalize_absolute(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                normalized.push(component.as_os_str());
            }
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_registered_database_is_read_on_another_drive() {
        use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
        use clap::Parser;
        let case = tempfile::tempdir().unwrap();
        let evidence = case.path().join("evidence");
        let system = evidence.join("DC01/C");
        let config = system.join("Windows/System32/config");
        let database = evidence.join("DC01/D/Directory/ntds.dit");
        fs::create_dir_all(&config).unwrap();
        fs::create_dir_all(database.parent().unwrap()).unwrap();
        fs::write(&database, b"test database").unwrap();
        fs::write(evidence.join("DC01/D/ntds.dit"), b"unrelated").unwrap();
        fs::create_dir_all(system.join("Windows/NTDS")).unwrap();
        fs::write(system.join("Windows/NTDS/ntds.dit"), b"stale copy").unwrap();
        let mut tree = Node::default();
        tree.number("Select", "Current", 1);
        tree.text(
            r"ControlSet001\Services\NTDS\Parameters",
            "DSA Database file",
            r"D:\Directory\ntds.dit",
        );
        fs::write(config.join("SYSTEM"), Builder::new().hive(&tree, "SYSTEM")).unwrap();
        let hosts = discover_hosts(&evidence, 10).unwrap();
        assert_eq!(hosts.len(), 1);
        let input = InputInventory::for_host(&hosts[0].root, &evidence, None);
        assert_eq!(input.external_ntds.as_deref(), Some(database.as_path()));
        assert_eq!(input.sizes["gpo-analysis"], 13);
        // A user selecting just the system drive did not select its siblings.
        assert!(
            InputInventory::for_host(&system, &system, None)
                .external_ntds
                .is_none()
        );
        let output = case.path().join("output");
        let cli = crate::cli::Cli::parse_from([
            "juntei",
            "auto-parse",
            "-d",
            evidence.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "--no-log-replay",
        ]);
        let crate::cli::Commands::AutoParse(opts) = cli.cmd else {
            unreachable!()
        };
        let tasks = build_tasks(&hosts, &[input], &opts, &evidence, &output).unwrap();
        let gpo = tasks.iter().find(|t| t.artifact == "gpo-analysis").unwrap();
        let arg = |name: &str| {
            gpo.args
                .iter()
                .position(|a| a == name)
                .map(|i| Path::new(&gpo.args[i + 1]))
        };
        assert_eq!(arg("-f"), Some(Path::new("./DC01/D/Directory/ntds.dit")));
        assert_eq!(arg("--sysvol"), Some(Path::new("./DC01/C")));
        assert!(gpo.args.iter().any(|a| a == "--no-log-replay"));
        // The accounts are read from the same registered database, beside the GPO tables.
        let ntds = tasks.iter().find(|t| t.artifact == "ntds").unwrap();
        assert_eq!(ntds.input_bytes, 13);
        assert_eq!(&ntds.args[..2], ["parse-ese", "ntds"]);
        let f = ntds.args.iter().position(|a| a == "-f").unwrap();
        assert_eq!(
            Path::new(&ntds.args[f + 1]),
            Path::new("./DC01/D/Directory/ntds.dit")
        );
        assert!(!ntds.args.iter().any(|a| a == "-d"));
        assert!(ntds.args.iter().any(|a| a == "--no-log-replay"));
        assert_eq!(ntds.output.parent(), gpo.output.parent());

        // SYSVOL moved with the database: use the folder the registry names.
        tree.text(
            r"ControlSet001\Services\Netlogon\Parameters",
            "SysVol",
            r"D:\SYSVOL\sysvol",
        );
        fs::write(config.join("SYSTEM"), Builder::new().hive(&tree, "SYSTEM")).unwrap();
        fs::create_dir_all(evidence.join("DC01/D/SYSVOL/domain/Policies")).unwrap();
        let input = InputInventory::for_host(&hosts[0].root, &evidence, None);
        let tasks = build_tasks(&hosts, &[input], &opts, &evidence, &output).unwrap();
        let gpo = tasks.iter().find(|t| t.artifact == "gpo-analysis").unwrap();
        let sysvol = gpo.args.iter().position(|a| a == "--sysvol").unwrap();
        assert_eq!(
            Path::new(&gpo.args[sysvol + 1]),
            Path::new("./DC01/D/SYSVOL")
        );
    }

    #[test]
    fn sysvol_can_move_without_moving_the_database() {
        use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
        use clap::Parser;
        let case = tempfile::tempdir().unwrap();
        let evidence = case.path().join("evidence");
        let system = evidence.join("DC01/C");
        let config = system.join("Windows/System32/config");
        let sysvol = evidence.join("DC01/D/SYSVOL");
        for dir in [
            config.clone(),
            system.join("Windows/NTDS"),
            system.join("Windows/SYSVOL/domain/Policies"),
            sysvol.join("domain/Policies"),
        ] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::write(system.join("Windows/NTDS/ntds.dit"), b"local").unwrap();
        let mut tree = Node::default();
        tree.number("Select", "Current", 1);
        tree.text(
            r"ControlSet001\Services\NTDS\Parameters",
            "DSA Database file",
            r"%SystemRoot%\NTDS\ntds.dit",
        );
        tree.text(
            r"ControlSet001\Services\Netlogon\Parameters",
            "SysVol",
            r"D:\SYSVOL\sysvol",
        );
        fs::write(config.join("SYSTEM"), Builder::new().hive(&tree, "SYSTEM")).unwrap();
        let hosts = discover_hosts(&evidence, 10).unwrap();
        let input = InputInventory::for_host(&hosts[0].root, &evidence, None);
        assert_eq!(input.sizes["gpo-analysis"], 5);
        assert_eq!(input.external_sysvol.as_ref(), Some(&sysvol));
        assert!(
            InputInventory::for_host(&system, &system, None)
                .external_sysvol
                .is_none()
        );

        let output = case.path().join("output");
        let cli = crate::cli::Cli::parse_from([
            "juntei",
            "auto-parse",
            "-d",
            evidence.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
        ]);
        let crate::cli::Commands::AutoParse(opts) = cli.cmd else {
            unreachable!()
        };
        let tasks = build_tasks(&hosts, &[input], &opts, &evidence, &output).unwrap();
        let gpo = tasks.iter().find(|t| t.artifact == "gpo-analysis").unwrap();
        let arg = |name: &str| {
            gpo.args
                .iter()
                .position(|a| a == name)
                .map(|i| Path::new(&gpo.args[i + 1]))
        };
        assert_eq!(arg("-d"), Some(Path::new("./DC01/C")));
        assert_eq!(arg("--sysvol"), Some(Path::new("./DC01/D/SYSVOL")));
        assert_eq!(arg("--hosts"), Some(Path::new(".")));
        let ntds = tasks.iter().find(|t| t.artifact == "ntds").unwrap();
        assert_eq!(arg_value(&ntds.args, "-d"), Some(Path::new("./DC01/C")));
    }

    fn arg_value<'a>(args: &'a [OsString], name: &str) -> Option<&'a Path> {
        args.iter()
            .position(|a| a == name)
            .map(|i| Path::new(&args[i + 1]))
    }

    #[test]
    fn super_timeline_supports_every_scheduled_parser_artifact() {
        use clap::Parser;
        let root = tempfile::tempdir().unwrap();
        let evidence = root.path().join("evidence");
        let windows = evidence.join("HOST/C/Windows");
        fs::create_dir_all(windows.join("System32")).unwrap();
        for name in ["$MFT", "$J", "$LogFile", "$I30", "$Boot", "$SDS"] {
            fs::write(evidence.join("HOST/C").join(name), [0u8; 512]).unwrap();
        }
        let output = root.path().join("parsed");
        let cli = crate::cli::Cli::parse_from([
            "juntei",
            "auto-parse",
            "-d",
            evidence.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
        ]);
        let crate::cli::Commands::AutoParse(opts) = cli.cmd else {
            unreachable!()
        };
        let hosts = discover_hosts(&evidence, 10).unwrap();
        let inventories: Vec<_> = hosts
            .iter()
            .map(|host| InputInventory::scan(&host.root, None))
            .collect();
        let tasks = build_tasks(
            &hosts,
            &inventories,
            &opts,
            &evidence,
            &root.path().join("work"),
        )
        .unwrap();
        assert!(tasks.len() >= 40, "{} tasks", tasks.len());
        assert!(
            tasks
                .iter()
                .any(|task| task.artifact == "powershell-history")
        );
        for task in tasks {
            assert!(
                crate::super_timeline::supports_artifact(task.artifact),
                "Missing timeline adapter: {}",
                task.artifact
            );
            assert!(CATEGORIES.contains(&artifact_category(task.artifact)));
        }
        assert_eq!(artifact_category("pca"), "ProcessExecution");
        assert_eq!(artifact_filename("pca"), "PCA");
        assert_eq!(artifact_category("clr-usage-logs"), "ProcessExecution");
        assert_eq!(artifact_filename("clr-usage-logs"), "CLRUsageLogs");
        assert_eq!(artifact_category("cryptnet-url-cache"), "NetworkActivity");
        assert_eq!(artifact_filename("cryptnet-url-cache"), "CryptnetUrlCache");
        assert_eq!(artifact_category("firewall"), "NetworkActivity");
        assert_eq!(artifact_filename("firewall"), "FirewallLogs");
        assert_eq!(artifact_category("notepad-tabs"), "FileAndFolderOpening");
        assert_eq!(artifact_filename("notepad-tabs"), "NotepadTabs");
        assert_eq!(artifact_category("web-access-logs"), "NetworkActivity");
        assert_eq!(artifact_filename("web-access-logs"), "WebAccessLogs");
        assert_eq!(artifact_category("bits"), "NetworkActivity");
        assert_eq!(artifact_filename("bits"), "BitsJobs");
        assert_eq!(artifact_category("certlog"), "Accounts");
        assert_eq!(artifact_filename("certlog"), "CertLog");
        assert_eq!(artifact_category("dpapi"), "Accounts");
        assert_eq!(artifact_filename("dpapi"), "DPAPI");
        assert_eq!(artifact_category("capability-access"), "ProcessExecution");
        assert_eq!(artifact_filename("capability-access"), "CapabilityAccess");
        assert_eq!(artifact_category("event-transcript"), "SystemInformation");
        assert_eq!(artifact_filename("event-transcript"), "EventTranscript");
        assert_eq!(artifact_category("wmi-repository"), "Persistence");
        assert_eq!(artifact_filename("wmi-repository"), "WMIRepository");
        assert_eq!(artifact_category("scheduled-tasks"), "Persistence");
        assert_eq!(artifact_filename("scheduled-tasks"), "ScheduledTasks");
        assert_eq!(artifact_category("powershell-history"), "ShellHistory");
        assert_eq!(artifact_filename("powershell-history"), "PowerShellHistory");
        assert_eq!(artifact_category("powershell-transcript"), "ShellHistory");
        assert_eq!(
            artifact_filename("powershell-transcript"),
            "PowerShellTranscripts"
        );
        assert_eq!(artifact_category("shell-history"), "ShellHistory");
        assert_eq!(artifact_filename("shell-history"), "ShellHistory");
        assert_eq!(artifact_category("thumbcache"), "FileExistence");
        assert_eq!(artifact_filename("thumbcache"), "Thumbcache");
        assert_eq!(artifact_category("remote-access-logs"), "LateralMovement");
        assert_eq!(artifact_filename("remote-access-logs"), "RemoteAccessLogs");
        assert_eq!(artifact_category("defender-logs"), "SecurityProducts");
        assert_eq!(artifact_filename("defender-logs"), "DefenderLogs");
        let mut sorted = CATEGORIES.to_vec();
        sorted.sort_unstable();
        assert_eq!(CATEGORIES, sorted);
    }

    #[test]
    fn child_image_diagnostics_retain_provenance_and_sanitize_escaped_windows_paths() {
        let paths = TaskPaths::new(
            ".".into(),
            &[Path::new(r"C:\private\staging")],
            Path::new("output"),
        );
        let problem = ImageProblem {
            image: "./evidence.E01".into(),
            path: "Volume2/C/Example/agent.exe".into(),
            error: r"Could not read C:\private\staging\host\C\Example\agent.exe".into(),
        };
        let json = serde_json::to_string(&problem).unwrap();
        let diagnostic = format!("{}{json}\r\n", crate::image_files::PROBLEM_PREFIX);
        let stderr = format!(
            "ordinary warning\n{diagnostic}{diagnostic}{}invalid json\n",
            crate::image_files::PROBLEM_PREFIX
        );
        let (text, errors) = image_diagnostics(&stderr, &paths);
        assert!(text.starts_with("ordinary warning\n"));
        assert!(text.contains("evidence.E01!/Volume2/C/Example/agent.exe"));
        assert!(text.contains("JUNTEI_IMAGE_READ_PROBLEM: invalid json\n"));
        assert!(!text.contains("private"));
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].image, problem.image);
        assert_eq!(errors[0].path, problem.path);
        assert_eq!(
            errors[0].error,
            r"Could not read .\host\C\Example\agent.exe"
        );
    }

    #[test]
    fn metadata_discovery_bounds_client_info_and_does_not_follow_links() {
        let root = tempfile::tempdir().unwrap();
        let client = root.path().join("client_info.json");
        fs::write(&client, br#"{"hostname":"EXAMPLE-PC"}"#).unwrap();
        assert_eq!(client_info(root.path()).unwrap().0, "EXAMPLE-PC");
        File::create(&client)
            .unwrap()
            .set_len(1024 * 1024 + 1)
            .unwrap();
        assert!(client_info(root.path()).is_none());
        #[cfg(unix)]
        {
            let external = tempfile::tempdir().unwrap();
            let other = external.path().join("client_info.json");
            fs::write(&other, br#"{"hostname":"OUTSIDE-PC"}"#).unwrap();
            let linked_root = tempfile::tempdir().unwrap();
            std::os::unix::fs::symlink(other, linked_root.path().join("client_info.json")).unwrap();
            assert!(client_info(linked_root.path()).is_none());
        }
    }

    #[cfg(unix)]
    #[test]
    fn hostname_discovery_does_not_read_an_external_system_hive() {
        let outside = tempfile::tempdir().unwrap();
        let source = File::open(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/shimcache/regipy/SYSTEM.gz"),
        )
        .unwrap();
        let mut decoded = flate2::read::GzDecoder::new(source);
        let hive = outside.path().join("SYSTEM");
        io::copy(&mut decoded, &mut File::create(&hive).unwrap()).unwrap();
        let evidence = tempfile::tempdir().unwrap();
        let windows = evidence.path().join("Windows");
        fs::create_dir_all(windows.join("System32/config")).unwrap();
        std::os::unix::fs::symlink(&hive, windows.join("System32/config/SYSTEM")).unwrap();
        assert!(system_computer_name(std::slice::from_ref(&windows)).is_none());
        let second = tempfile::tempdir().unwrap();
        let second_windows = second.path().join("Windows");
        fs::create_dir_all(second_windows.join("System32")).unwrap();
        std::os::unix::fs::symlink(outside.path(), second_windows.join("System32/config")).unwrap();
        assert!(system_computer_name(&[second_windows]).is_none());
    }

    #[test]
    fn totals_include_nested_results_and_logs_without_following_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("HOST/FileSystem")).unwrap();
        fs::write(dir.path().join("manifest.csv"), b"a,b\n").unwrap();
        fs::write(dir.path().join("HOST/result.csv"), b"x\n1\n").unwrap();
        fs::write(dir.path().join("HOST/FileSystem/parser-logs.txt"), b"log\n").unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.path(), dir.path().join("HOST/loop")).unwrap();
            std::os::unix::fs::symlink(
                dir.path().join("manifest.csv"),
                dir.path().join("link.csv"),
            )
            .unwrap();
        }
        assert_eq!(output_totals(dir.path()).unwrap(), (3, 12));
    }

    #[test]
    fn discovers_client_collections_and_respects_depth() {
        let dir = tempfile::tempdir().unwrap();
        let collection = dir.path().join("case");
        let windows = collection.join("uploads/auto/C/Windows");
        fs::create_dir_all(windows.join("System32")).unwrap();
        fs::write(
            collection.join("client_info.json"),
            r#"{"hostname":"HOST-1","fqdn":"host-1.example.test"}"#,
        )
        .unwrap();
        let hosts = discover_hosts(dir.path(), 6).unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].computer, "HOST-1");
        assert_eq!(hosts[0].fqdn.as_deref(), Some("host-1.example.test"));
        assert_eq!(hosts[0].root, collection);
        assert!(discover_hosts(dir.path(), 3).unwrap().is_empty());

        let direct = windows_directories(&windows, 1).unwrap();
        assert_eq!(direct, vec![windows.clone()]);
        let direct_hosts = discover_hosts(&windows, 1).unwrap();
        assert_eq!(direct_hosts.len(), 1);
        assert_eq!(direct_hosts[0].root, windows);
    }

    #[test]
    fn ignores_profile_windows_and_merges_windows_old() {
        let dir = tempfile::tempdir().unwrap();
        let volume = dir.path().join("HOST1/C");
        let current = volume.join("Windows");
        let old = volume.join("Windows.old/Windows");
        let profile = volume.join("Users/alice/AppData/Roaming/Microsoft/Windows");
        fs::create_dir_all(current.join("System32")).unwrap();
        fs::create_dir_all(old.join("System32")).unwrap();
        fs::create_dir_all(profile.join("Recent")).unwrap();

        let hosts = discover_hosts(dir.path(), 10).unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].root, volume);
        assert_eq!(hosts[0].windows, vec![current, old]);
        assert!(!hosts[0].windows.contains(&profile));
    }

    #[test]
    fn discovers_targeted_windows_artifact_directories() {
        let dir = tempfile::tempdir().unwrap();
        let prefetch = dir.path().join("PREFETCH_ONLY/C/Windows");
        let amcache = dir.path().join("AMCACHE_ONLY/uploads/auto/C%3A/Windows");
        let profile = dir
            .path()
            .join("PROFILE/Users/alice/AppData/Roaming/Microsoft/Windows");
        fs::create_dir_all(prefetch.join("Prefetch")).unwrap();
        fs::create_dir_all(amcache.join("AppCompat/Programs")).unwrap();
        fs::create_dir_all(profile.join("Recent")).unwrap();

        let found = windows_directories(dir.path(), 10).unwrap();
        assert_eq!(found, vec![amcache.clone(), prefetch.clone()]);
        assert!(!found.contains(&profile));
        let hosts = discover_hosts(dir.path(), 10).unwrap();
        assert_eq!(hosts.len(), 2);
        assert_eq!(hosts[0].computer, "AMCACHE_ONLY");
        assert_eq!(hosts[0].root, amcache.parent().unwrap());
        assert_eq!(hosts[1].computer, "PREFETCH_ONLY");
        assert_eq!(hosts[1].root, prefetch.parent().unwrap());
    }

    #[test]
    fn output_names_follow_format_and_shape() {
        let root = Path::new("out/HOST");
        assert_eq!(
            task_output(
                root,
                "amcache",
                AutoOutputType::Csv,
                OutputShape::CsvDirectory
            ),
            root.join("FileExistence/Registry-Amcache")
        );
        assert_eq!(
            task_output(
                root,
                "amcache",
                AutoOutputType::Jsonl,
                OutputShape::CsvDirectory
            ),
            root.join("FileExistence/Registry-Amcache.jsonl")
        );
        assert_eq!(
            task_output(root, "srum", AutoOutputType::Json, OutputShape::Directory),
            root.join("SystemInformation/SRUM")
        );
    }

    #[test]
    fn annotates_and_consolidates_jsonl() {
        let dir = tempfile::tempdir().unwrap();
        let one = dir.path().join("one.jsonl");
        let two = dir.path().join("two.jsonl");
        fs::write(
            &one,
            "{\"Computer\":\"WRONG\",\"Artifact\":\"wrong\",\"value\":1}\n",
        )
        .unwrap();
        fs::write(&two, "[1,2]\n").unwrap();
        annotate_json_file(&one, "HOST1", "mft", AutoOutputType::Jsonl).unwrap();
        annotate_json_file(&two, "HOST2", "usn-journal", AutoOutputType::Jsonl).unwrap();
        let first: Value = serde_json::from_str(&fs::read_to_string(&one).unwrap()).unwrap();
        assert_eq!(first["Comp"], "HOST1");
        assert_eq!(first["Artifact"], "mft");
        let text = fs::read_to_string(&one).unwrap();
        assert_eq!(text.matches("\"Comp\"").count(), 1);
        assert_eq!(text.matches("\"Artifact\"").count(), 1);
        let wrapped: Value = serde_json::from_str(&fs::read_to_string(&two).unwrap()).unwrap();
        assert_eq!(wrapped["Comp"], "HOST2");
        assert_eq!(wrapped["Data"], serde_json::json!([1, 2]));

        let combined = dir.path().join("all.jsonl");
        timeline::write(
            &[
                DataFile {
                    linked: false,
                    path: one,
                    output_type: AutoOutputType::Jsonl,
                    artifact: "mft",
                },
                DataFile {
                    linked: false,
                    path: two,
                    output_type: AutoOutputType::Jsonl,
                    artifact: "usn-journal",
                },
            ],
            &combined,
            false,
        )
        .unwrap();
        let lines: Vec<Value> = fs::read_to_string(combined)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["Comp"], "HOST1");
        assert_eq!(lines[1]["Comp"], "HOST2");
    }

    #[test]
    fn annotates_and_exports_pretty_json_as_jsonl() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.json");
        fs::write(&source, "{\n  \"z_field\": 7,\n  \"a_field\": 8\n}\n").unwrap();
        annotate_json_file(&source, "HOST1", "registry", AutoOutputType::Json).unwrap();
        let annotated = fs::read_to_string(&source).unwrap();
        let positions: Vec<_> = ["Comp", "Artifact", "z_field", "a_field"]
            .map(|field| annotated.find(field).unwrap())
            .into();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
        let combined = dir.path().join("all.jsonl");
        timeline::write(
            &[DataFile {
                linked: false,
                path: source,
                output_type: AutoOutputType::Json,
                artifact: "registry",
            }],
            &combined,
            false,
        )
        .unwrap();
        let values: Vec<Value> = fs::read_to_string(combined)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0]["Comp"], "HOST1");
        assert_eq!(values[0]["Artifact"], "registry");
        assert_eq!(values[0]["z_field"], 7);
        assert_eq!(values[0]["a_field"], 8);
    }

    #[test]
    fn malformed_jsonl_is_rejected_without_changing_the_parser_output() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.jsonl");
        let original = "{\"valid\":true}\nnot-json\n";
        fs::write(&source, original).unwrap();
        assert!(annotate_json_file(&source, "HOST1", "mft", AutoOutputType::Jsonl).is_err());
        assert_eq!(fs::read_to_string(source).unwrap(), original);
    }

    #[test]
    fn paths_are_relative_to_the_evidence_and_output_directories() {
        let evidence = Path::new("/cases/evidence");
        assert_eq!(dot_relative(evidence, evidence), Path::new("."));
        assert_eq!(
            dot_relative(evidence, &evidence.join("HOST_C").join("C")),
            Path::new(".").join("HOST_C").join("C")
        );
        let output = Path::new("/cases/results");
        assert_eq!(
            relative_path(output, &output.join("HOST1")),
            Path::new("HOST1")
        );
        // A timeline beside the output directory
        assert_eq!(
            dot_relative(output, Path::new("/cases/timeline.jsonl")),
            Path::new("..").join("timeline.jsonl")
        );

        let paths = TaskPaths::new(
            evidence.to_path_buf(),
            &[evidence, Path::new("/private/cases/evidence")],
            output,
        );
        assert_eq!(
            paths.text("Results saved: /cases/results/HOST1/MFT.csv (1.0 KiB)"),
            "Results saved: ./HOST1/MFT.csv (1.0 KiB)"
        );
        // The longest spelling first: no `/private.` is left of the canonical one.
        assert_eq!(paths.text("/private/cases/evidence/HOST/x"), "./HOST/x");
        assert_eq!(
            paths.text("Could not create /cases/results: denied"),
            "Could not create .: denied"
        );
        // A directory whose name only begins with the output directory's is another directory.
        assert_eq!(paths.text("/cases/results2/x"), "/cases/results2/x");
    }

    #[test]
    fn refuses_output_that_contains_or_is_inside_evidence() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("case")).unwrap();
        assert!(output_separate_from_evidence(dir.path(), &dir.path().join("results")).is_err());
        assert!(output_separate_from_evidence(dir.path(), dir.path().parent().unwrap()).is_err());
        assert!(
            output_separate_from_evidence(
                dir.path(),
                &dir.path()
                    .parent()
                    .unwrap()
                    .join("missing")
                    .join("..")
                    .join(dir.path().file_name().unwrap())
                    .join("results")
            )
            .is_err()
        );
        assert!(
            output_separate_from_evidence(
                dir.path(),
                &dir.path().parent().unwrap().join("elsewhere")
            )
            .is_ok()
        );
    }

    #[test]
    fn reports_the_useful_child_error() {
        let clap = "error: a value is required\n\nFor more information, try '--help'.\n";
        assert_eq!(useful_error_line(clap), Some("error: a value is required"));
        assert_eq!(useful_error_line("first\nlast\n"), Some("last"));
        let damaged = "Could not parse ./broken.pst: truncated header\nNothing was saved: no file could be read.\nEnd time: 2026-11-11 00:00:00\nElapsed time: 00:00:00\n";
        assert_eq!(
            useful_error_line(damaged),
            Some("Could not parse ./broken.pst: truncated header")
        );
        assert_eq!(
            useful_error_line("End time: now\nElapsed time: 00:00:00\n"),
            None
        );
    }

    #[test]
    fn outlook_inventory_ignores_unrelated_message_files() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("de.msg"), b"::msgcat::mcset de label text").unwrap();
        fs::write(root.path().join("broken.pst"), b"!BDN").unwrap();
        let inventory = InputInventory::scan(root.path(), None);
        assert_eq!(inventory.sizes.get("outlook"), Some(&4));
    }

    #[test]
    fn progress_identifies_the_computer_and_artifact() {
        let task = Task {
            shadow: None,
            computer: "HOST1".into(),
            artifact: "prefetch",
            output_type: AutoOutputType::Csv,
            timeline_only: false,
            input_bytes: 2048,
            args: Vec::new(),
            output: PathBuf::new(),
            log: PathBuf::new(),
        };
        assert_eq!(task_progress_message(&task), "HOST1 / prefetch (~2.0 KiB)");
    }

    #[test]
    fn progress_sizes_group_inputs_and_keep_file_tasks_separate() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("Windows/Prefetch")).unwrap();
        fs::create_dir_all(dir.path().join("Windows/System32/config")).unwrap();
        fs::create_dir_all(dir.path().join("Quarantine/ResourceData/AA")).unwrap();
        fs::write(dir.path().join("Windows/Prefetch/A.pf"), vec![0u8; 1024]).unwrap();
        fs::write(dir.path().join("Windows/Prefetch/B.pf"), vec![0u8; 2048]).unwrap();
        fs::write(dir.path().join("unrelated.bin"), vec![0u8; 4096]).unwrap();
        fs::write(
            dir.path().join("Quarantine/ResourceData/AA/content"),
            vec![0u8; 256],
        )
        .unwrap();
        let mut hive = [0u8; 0x70];
        hive[..4].copy_from_slice(b"regf");
        fs::write(dir.path().join("Windows/System32/config/SOFTWARE"), hive).unwrap();
        fs::write(
            dir.path().join("Windows/System32/config/SOFTWARE.LOG1"),
            vec![0u8; 512],
        )
        .unwrap();
        fs::write(dir.path().join("$MFT"), vec![0u8; 64]).unwrap();
        fs::write(dir.path().join("$J"), vec![0u8; 128]).unwrap();
        fs::write(dir.path().join("$LogFile"), vec![0u8; 256]).unwrap();
        let inputs = InputInventory::scan(dir.path(), None);
        assert_eq!(inputs.sizes["prefetch"], 3072);
        assert_eq!(inputs.sizes["prefetch-timeline"], 3072);
        assert_eq!(inputs.sizes["registry"], 0x70);
        assert_eq!(inputs.sizes["taskcache"], 0x70);
        assert_eq!(inputs.sizes["persistence"], 0x70);
        assert_eq!(inputs.sizes["defender-quarantine"], 256);
        assert_eq!(inputs.mfts, vec![dir.path().join("$MFT")]);
        assert_eq!(inputs.journals, vec![dir.path().join("$J")]);
        assert_eq!(inputs.logfiles, vec![dir.path().join("$LogFile")]);
    }

    #[test]
    fn registry_progress_sizes_follow_each_readers_hive_types() {
        let dir = tempfile::tempdir().unwrap();
        let mut hive = vec![0u8; 0x70];
        hive[..4].copy_from_slice(b"regf");
        fs::write(dir.path().join("SOFTWARE"), &hive).unwrap();
        let only_machine = InputInventory::scan(dir.path(), None);
        assert_eq!(only_machine.sizes["appcompat"], 0x70);
        assert_eq!(only_machine.sizes["system-info"], 0x70);
        for user_reader in [
            "office",
            "featureusage",
            "app-history",
            "mru",
            "remote-access",
            "opensavemru",
        ] {
            assert!(
                !only_machine.sizes.contains_key(user_reader),
                "{user_reader}"
            );
        }
        hive.resize(0x90, 0);
        fs::write(dir.path().join("NTUSER.DAT"), &hive).unwrap();
        hive.resize(0xa0, 0);
        fs::write(dir.path().join("SECURITY"), &hive).unwrap();
        let mixed = InputInventory::scan(dir.path(), None);
        assert_eq!(mixed.sizes["appcompat"], 0x100);
        assert_eq!(mixed.sizes["system-info"], 0x110);
        assert_eq!(mixed.sizes["auditpol"], 0xa0);
        assert_eq!(mixed.sizes["lsa-secrets"], 0xa0);
        assert!(!mixed.sizes.contains_key("muicache"));
        assert_eq!(mixed.sizes["shellbags"], 0x90);
        hive.resize(0xb0, 0);
        fs::write(dir.path().join("UsrClass.dat"), &hive).unwrap();
        let with_classes = InputInventory::scan(dir.path(), None);
        assert_eq!(with_classes.sizes["muicache"], 0xb0);
        assert_eq!(with_classes.sizes["shellbags"], 0x140);
        for user_reader in [
            "office",
            "featureusage",
            "app-history",
            "mru",
            "remote-access",
            "opensavemru",
        ] {
            assert_eq!(mixed.sizes[user_reader], 0x90, "{user_reader}");
        }
    }

    #[test]
    fn long_tasks_are_queued_across_hosts_before_short_tasks() {
        let task = |computer: &str, artifact| Task {
            shadow: None,
            computer: computer.into(),
            artifact,
            output_type: AutoOutputType::Csv,
            timeline_only: false,
            input_bytes: 0,
            args: Vec::new(),
            output: PathBuf::new(),
            log: PathBuf::new(),
        };
        let mut tasks = vec![
            task("HOST1", "prefetch"),
            task("HOST1", "logfile"),
            task("HOST1", "mft"),
            task("HOST2", "registry"),
            task("HOST2", "usn-journal"),
            task("HOST2", "mft"),
        ];
        prioritize_long_tasks(&mut tasks);
        let order: Vec<_> = tasks
            .iter()
            .map(|task| (task.computer.as_str(), task.artifact))
            .collect();
        assert_eq!(
            order,
            vec![
                ("HOST1", "mft"),
                ("HOST2", "mft"),
                ("HOST2", "usn-journal"),
                ("HOST1", "logfile"),
                ("HOST1", "prefetch"),
                ("HOST2", "registry"),
            ]
        );
    }

    #[test]
    fn output_folder_names_are_portable_and_unique() {
        assert_eq!(safe_component("host/name"), "host_name");
        assert_eq!(safe_component("CON"), "_CON");
        assert_eq!(safe_component("lpt9"), "_lpt9");

        let host = |computer: &str| Host {
            shadow: None,
            hostname: computer.to_string(),
            computer: computer.to_string(),
            fqdn: None,
            source: "test",
            root: PathBuf::new(),
            windows: Vec::new(),
            folder: safe_component(computer),
        };
        let mut hosts = vec![host("HOST"), host("host"), host("HOST_2")];
        assign_output_folders(&mut hosts);
        let folders: HashSet<_> = hosts
            .iter()
            .map(|host| host.folder.to_ascii_lowercase())
            .collect();
        assert_eq!(folders.len(), 3);
        let computers: HashSet<_> = hosts
            .iter()
            .map(|host| host.computer.to_ascii_lowercase())
            .collect();
        assert_eq!(computers.len(), 3);
        assert_eq!(hosts[1].computer, "host_2");
        assert_eq!(hosts[1].hostname, "host");
        let manifest = manifest_host(&hosts[1], Path::new(""), None);
        assert_eq!(manifest.computer, "host_2");
        assert_eq!(manifest.hostname, "host");
    }
}
