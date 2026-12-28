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

//! Command line definition (clap derive). Option letters and help headings follow Hayabusa so a
//! user of the sibling tools finds the same flags in the same places.

use clap::{ArgAction, ArgGroup, Args, Parser, Subcommand, ValueEnum};
use std::ops::RangeInclusive;
use std::path::PathBuf;

/// The version that the banner, every help screen and `--version` show: the version from
/// Cargo.toml and the release name after it. Change the release name with each release.
pub const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), " (Christmas Release)");
const AUTHOR: &str =
    "Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)";

#[derive(Parser)]
#[command(name = "juntei", next_display_order = None)]
#[command(version = VERSION)]
#[command(author = AUTHOR)]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Commands,
}

// Commands are grouped by the storage source of the supported artifact format.
#[allow(clippy::enum_variant_names)]
#[derive(Subcommand)]
pub enum Commands {
    /// Discover and parse Windows evidence
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    AutoParse(AutoParseOptions),

    /// Carve event-log chunks from disk images and memory
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei carve-evtx -f <FILE> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    CarveEvtx(crate::carve_evtx::Options),

    /// Write a recovered copy of a dirty ESE database (its transaction logs replayed)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    EseRecover(EseRecoverOptions),

    /// Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    GpoAnalysis(GpoAnalysisOptions),

    /// Mount a VHDX or E01 disk image read-only (FUSE)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei mount <IMAGE> <MOUNTPOINT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Mount(MountOptions),

    /// Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    ParseDpapi(DpapiOptions),

    /// Parse ESE databases
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ese <COMMAND> [OPTIONS]\n\n{all-args}",
        subcommand_required = true,
        arg_required_else_help = true,
        disable_version_flag = true
    )]
    ParseEse(EseCommand),

    /// Parse file artifacts
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file <COMMAND> [OPTIONS]\n\n{all-args}",
        subcommand_required = true,
        arg_required_else_help = true,
        disable_version_flag = true
    )]
    ParseFile(FileCommand),

    /// Parse NTFS artifacts
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ntfs <COMMAND> [OPTIONS]\n\n{all-args}",
        subcommand_required = true,
        arg_required_else_help = true,
        disable_version_flag = true
    )]
    ParseNtfs(NtfsCommand),

    /// Parse registry hives
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry <COMMAND> [OPTIONS]\n\n{all-args}",
        subcommand_required = true,
        arg_required_else_help = true,
        disable_version_flag = true
    )]
    ParseRegistry(RegistryCommand),

    /// Parse SQLite databases
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-sqlite <COMMAND> [OPTIONS]\n\n{all-args}",
        subcommand_required = true,
        arg_required_else_help = true,
        disable_version_flag = true
    )]
    ParseSqlite(SqliteCommand),

    /// Hunt offline Windows persistence
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei persistence-hunter -d <EVIDENCE> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    PersistenceHunter(PersistenceHunterOptions),

    /// Build a forensic timeline (optionally sorted)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei super-timeline <INPUT> -o <FILE> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    SuperTimeline(SuperTimelineOptions),

    /// Scan collected files with local or YARA Forge rules
    #[command(author = AUTHOR, version = VERSION, disable_help_flag = true,
        disable_version_flag = true)]
    YaraScan(crate::yara_scan::Options),
}

#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimelineOutputType {
    #[default]
    Csv,
    Jsonl,
}

#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimelineProfile {
    #[default]
    Native,
    Timesketch,
}

fn parse_timeline_memory(value: &str) -> Result<usize, String> {
    value
        .parse::<usize>()
        .ok()
        .filter(|n| (8..=1_048_576).contains(n))
        .ok_or_else(|| "memory limit must be a whole number of MiB from 8 to 1048576".into())
}

fn parse_record_limit(value: &str) -> Result<usize, String> {
    value
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=4096).contains(n))
        .ok_or_else(|| "record limit must be a whole number of MiB from 1 to 4096".into())
}

fn parse_assumed_offset(value: &str) -> Result<String, String> {
    let b = value.as_bytes();
    if b.len() == 6
        && matches!(b[0], b'+' | b'-')
        && b[3] == b':'
        && [b[1], b[2], b[4], b[5]].iter().all(u8::is_ascii_digit)
        && (b[1] - b'0') * 10 + b[2] - b'0' < 24
        && (b[4] - b'0') * 10 + b[5] - b'0' < 60
    {
        return Ok(value.into());
    }
    Err("use a quoted signed offset, for example --assume-offset \"+09:00\" or \"-01:00\"".into())
}

#[derive(Args, Clone, Debug)]
#[command(group(ArgGroup::new("input").args(["directory", "filepath", "hayabusa"]).required(true).multiple(true)))]
pub struct SuperTimelineOptions {
    /// Auto-parse output directory containing manifest.json
    #[arg(
        help_heading = "Input",
        short = 'd',
        long,
        value_name = "DIR",
        conflicts_with = "filepath",
        display_order = 100
    )]
    pub directory: Option<PathBuf>,
    /// Native combined JSONL, JSON, or a standalone CSV export
    #[arg(
        help_heading = "Input",
        short = 'f',
        long = "file",
        value_name = "FILE",
        display_order = 101
    )]
    pub filepath: Option<PathBuf>,
    /// Hayabusa JSONL timeline to include (repeatable)
    #[arg(help_heading = "Input", long, value_name = "FILE", display_order = 102)]
    pub hayabusa: Vec<PathBuf>,
    /// Artifact identifier for an untagged standalone input
    #[arg(
        help_heading = "Input",
        long,
        value_name = "ID",
        requires = "filepath",
        display_order = 103
    )]
    pub input_artifact: Option<String>,
    /// Computer name when an input has no computer metadata
    #[arg(help_heading = "Input", long, value_name = "NAME", display_order = 104)]
    pub computer: Option<String>,
    /// Offset for timestamps without a time zone; date-only values retain day precision
    #[arg(help_heading = "Input", long, value_name = "OFFSET", value_parser = parse_assumed_offset, allow_hyphen_values = true, display_order = 105)]
    pub assume_offset: Option<String>,
    /// Write the timeline (gzip by default; adds .gz if needed)
    #[arg(
        help_heading = "Output",
        short = 'o',
        long,
        value_name = "FILE",
        display_order = 200
    )]
    pub output: PathBuf,
    /// Timeline output type: csv or jsonl
    #[arg(
        help_heading = "Output",
        short = 't',
        long = "output-type",
        value_enum,
        default_value = "csv",
        display_order = 201
    )]
    pub output_type: TimelineOutputType,
    /// Native PascalCase or Timesketch-compatible field names
    #[arg(
        help_heading = "Output",
        long,
        value_enum,
        default_value = "native",
        display_order = 202
    )]
    pub profile: TimelineProfile,
    /// Replace an existing timeline
    #[arg(help_heading = "Output", short = 'C', long, display_order = 203)]
    pub clobber: bool,
    /// Sort chronologically and consolidate duplicate timestamp projections
    #[arg(help_heading = "Output", long, display_order = 204)]
    pub sort: bool,
    /// Write one row for a record's events at the same time, listing every TimestampType
    #[arg(help_heading = "Output", long, display_order = 205)]
    pub merge_times: bool,
    /// Keep all details, messages, and separate MFT short-name events
    #[arg(
        help_heading = "Output",
        long,
        conflicts_with = "merge_times",
        display_order = 206
    )]
    pub full: bool,
    /// Write an uncompressed timeline to the specified filename
    #[arg(help_heading = "Output", long, display_order = 207)]
    pub no_compression: bool,
    /// Include only these artifact identifiers (comma separated; repeatable)
    #[arg(
        help_heading = "Filtering",
        long = "artifact",
        value_delimiter = ',',
        value_name = "ID",
        display_order = 300
    )]
    pub artifacts: Vec<String>,
    /// Earliest included event time, with an explicit UTC offset or Z
    #[arg(
        help_heading = "Filtering",
        long,
        value_name = "TIME",
        display_order = 301
    )]
    pub timeline_start: Option<String>,
    /// Latest included event time, with an explicit UTC offset or Z
    #[arg(
        help_heading = "Filtering",
        long,
        value_name = "TIME",
        display_order = 302
    )]
    pub timeline_end: Option<String>,
    /// Include collection-side filesystem times, labeled separately
    #[arg(help_heading = "Records", long, display_order = 320)]
    pub include_collection_times: bool,
    /// Include generic registry QWORD values interpreted as FILETIME
    #[arg(help_heading = "Records", long, display_order = 321)]
    pub include_interpreted_times: bool,
    /// Add all IIS request and HTTPERR rows alongside Sigma alert rows
    #[arg(help_heading = "Records", long, display_order = 322)]
    pub include_iis_requests: bool,
    /// Add all Apache, Nginx and Tomcat request rows alongside Sigma alert rows
    #[arg(help_heading = "Records", long, display_order = 323)]
    pub include_web_requests: bool,
    /// Maximum parallel input workers
    #[arg(help_heading = "Performance", short = 'T', long, value_name = "N", value_parser = parse_auto_threads, display_order = 350)]
    pub threads: Option<usize>,
    /// Sort-buffer budget in MiB with --sort (not a process memory limit)
    #[arg(help_heading = "Performance", long, value_name = "MIB", default_value = "256", value_parser = parse_timeline_memory, display_order = 351)]
    pub memory_limit: usize,
    /// Maximum input record size in MiB
    #[arg(help_heading = "Performance", long, value_name = "MIB", default_value = "16", value_parser = parse_record_limit, display_order = 352)]
    pub max_record_size: usize,
    /// Directory for temporary event files
    #[arg(
        help_heading = "Performance",
        long,
        value_name = "DIR",
        display_order = 353
    )]
    pub temp_dir: Option<PathBuf>,
    #[command(flatten)]
    pub common: CommonOptions,
}

#[derive(ValueEnum, Clone, Copy, Debug, Default)]
pub enum PersistenceSeverity {
    Info,
    Low,
    #[default]
    Medium,
    High,
}

impl PersistenceSeverity {
    pub fn rank(self) -> u8 {
        match self {
            Self::Info => 0,
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
        }
    }
}

#[derive(Args, Clone, Debug, Default)]
pub struct PersistenceHunterOptions {
    /// Internal: collection label already assigned to this host by auto-parse.
    #[arg(long, hide = true, requires = "directory")]
    pub auto_computer: Option<String>,

    /// Internal: the disk images of staged files that were not copied, read on demand.
    #[arg(long = "image-files", hide = true)]
    pub image_files: Option<PathBuf>,

    /// Evidence directory (a mounted Windows volume or a collection of hosts)
    #[arg(help_heading = "Input", short = 'd', long, value_name = "DIR", required_unless_present_any = ["filepath", "list_checks"], conflicts_with = "filepath", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// One registry hive (filesystem checks need a directory)
    #[arg(
        help_heading = "Input",
        short = 'f',
        long = "file",
        value_name = "FILE",
        display_order = 101
    )]
    pub filepath: Option<PathBuf>,

    /// Read dirty hives without replaying transaction logs
    #[arg(help_heading = "Input", long, display_order = 102)]
    pub no_logs: bool,

    /// Replace the bundled allow/block profile with a YAML profile
    #[arg(
        help_heading = "Filtering",
        long,
        value_name = "FILE",
        display_order = 200
    )]
    pub profile: Option<PathBuf>,

    /// Minimum classification to include: info, low, medium, high
    #[arg(
        help_heading = "Filtering",
        long,
        value_enum,
        default_value = "medium",
        display_order = 201
    )]
    pub min_severity: PersistenceSeverity,

    /// Run only these check or ATT&CK IDs (comma separated; repeatable)
    #[arg(
        help_heading = "Filtering",
        long = "check",
        visible_alias = "technique",
        value_delimiter = ',',
        value_name = "ID",
        display_order = 202
    )]
    pub checks: Vec<String>,

    /// Show every available check and its ATT&CK technique
    #[arg(help_heading = "General Options", long, display_order = 11)]
    pub list_checks: bool,

    /// Skip MFT and event-log timestamp correlation
    #[arg(help_heading = "Analysis", long, display_order = 250)]
    pub no_timeline: bool,

    /// MFT to use for timestamp correlation (one host only)
    #[arg(
        help_heading = "Analysis",
        long,
        value_name = "FILE",
        conflicts_with = "no_timeline",
        display_order = 251
    )]
    pub mft: Option<PathBuf>,

    /// Worker threads (default: logical CPU count)
    #[arg(help_heading = "Performance", short = 'T', long, value_name = "N", value_parser = parse_auto_threads, display_order = 270)]
    pub threads: Option<usize>,

    /// Save findings to a file
    #[arg(
        help_heading = "Output",
        short = 'o',
        long,
        value_name = "FILE",
        display_order = 300
    )]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl; without -o, write data to stdout
    #[arg(
        help_heading = "Output",
        short = 't',
        long = "output-type",
        value_enum,
        display_order = 301
    )]
    pub output_type: Option<RegistryOutputType>,

    /// Save per-check coverage and errors to CSV
    #[arg(
        help_heading = "Output",
        long,
        value_name = "FILE",
        display_order = 302
    )]
    pub coverage: Option<PathBuf>,

    /// Overwrite output files
    #[arg(help_heading = "Output", short = 'C', long, display_order = 303)]
    pub clobber: bool,

    #[command(flatten)]
    pub common: CommonOptions,
}

impl PersistenceHunterOptions {
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `gpo-analysis` writes: one file per table.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpoOutputType {
    /// One CSV file per table
    Csv,
    /// One pretty-printed JSON object per row, a file per table
    Json,
    /// One JSON object per line, a file per table
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct GpoAnalysisOptions {
    /// Internal: original timestamps of staged disk image files.
    #[arg(long, hide = true)]
    pub image_source_metadata: Option<PathBuf>,

    /// Internal: the disk images of staged files that were not copied, read on demand.
    #[arg(long = "image-files", hide = true)]
    pub image_files: Option<PathBuf>,

    /// Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one ntds.dit (the transaction logs beside it are searched as well)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
    #[arg(help_heading = Some("Input"), long, value_name = "DIR", display_order = 102)]
    pub sysvol: Option<PathBuf>,

    /// Collected computers whose registry and Group Policy cache confirm what applied
    #[arg(help_heading = Some("Input"), long, value_name = "DIR", display_order = 103)]
    pub hosts: Option<PathBuf>,

    /// Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs
    #[arg(help_heading = Some("Input"), long, display_order = 104)]
    pub no_log_replay: bool,

    /// Directory to save the tables in
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "DIR", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<GpoOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 302)]
    pub clobber: bool,

    /// Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
    #[arg(help_heading = Some("Output"), long, value_name = "N", display_order = 303)]
    pub affected_limit: Option<u64>,

    /// Leave out the Affected table (the counts in GPOs stay complete)
    #[arg(help_heading = Some("Output"), long, conflicts_with = "affected_limit", display_order = 304)]
    pub no_affected: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

/// What `parse-dpapi` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DpapiOutputType {
    /// One row per master key, CREDHIST entry, credential, vault file, Wi-Fi profile and browser key
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

/// A password, hash or key given on the command line: never shown by `Debug`.
#[derive(Clone, Default)]
pub struct SecretArg(pub String);

impl std::str::FromStr for SecretArg {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(SecretArg(s.to_owned()))
    }
}

impl std::fmt::Debug for SecretArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretArg(hidden)")
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct DpapiOptions {
    /// Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Directory to search for master keys as well (repeatable)
    #[arg(help_heading = Some("Input"), long = "master-keys", value_name = "DIR", action = ArgAction::Append, display_order = 102)]
    pub master_keys: Vec<PathBuf>,

    /// A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
    #[arg(help_heading = Some("Keys"), long, value_name = "[USER=]PASSWORD", action = ArgAction::Append, display_order = 200)]
    pub password: Vec<SecretArg>,

    /// A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
    #[arg(help_heading = Some("Keys"), long = "ntlm-hash", value_name = "[USER=]HASH", action = ArgAction::Append, display_order = 201)]
    pub ntlm_hash: Vec<SecretArg>,

    /// Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
    #[arg(help_heading = Some("Keys"), long, value_name = "FILE", action = ArgAction::Append, display_order = 202)]
    pub pvk: Vec<PathBuf>,

    /// A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
    #[arg(help_heading = Some("Keys"), long = "master-key", value_name = "GUID:HEX", action = ArgAction::Append, display_order = 203)]
    pub master_key: Vec<SecretArg>,

    /// DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds
    #[arg(help_heading = Some("Keys"), long = "dpapi-system", value_name = "HEX", action = ArgAction::Append, display_order = 204)]
    pub dpapi_system: Vec<SecretArg>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<DpapiOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    /// Write decrypted passwords and keys to the Secret column (otherwise only their length)
    #[arg(help_heading = Some("Output"), long, display_order = 303)]
    pub reveal: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl DpapiOptions {
    pub fn output_type(&self) -> DpapiOutputType {
        self.output_type.unwrap_or(DpapiOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args)]
#[command(next_display_order = None)]
pub struct NtfsCommand {
    #[command(subcommand)]
    pub cmd: NtfsCommands,
}

#[derive(Subcommand)]
pub enum NtfsCommands {
    /// Parse the NTFS boot sector
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ntfs boot <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Boot(BootOptions),

    /// Parse directory indexes
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ntfs i30 <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    I30(I30Options),

    /// Parse the NTFS transaction log
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ntfs logfile <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Logfile(LogfileOptions),

    /// Parse the Master File Table
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ntfs mft <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Mft(MftOptions),

    /// Parse the security descriptors ($Secure:$SDS)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ntfs secure-sds <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    SecureSds(SecureSdsOptions),

    /// Parse the USN journal
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ntfs usn-journal <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    UsnJournal(UsnJournalOptions),
}

#[derive(Args)]
#[command(next_display_order = None)]
pub struct SqliteCommand {
    #[command(subcommand)]
    pub cmd: SqliteCommands,
}

#[derive(Subcommand)]
pub enum SqliteCommands {
    /// Parse Windows Timeline databases (ActivitiesCache.db)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-sqlite activities-cache <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    ActivitiesCache(ActivitiesCacheOptions),

    /// Parse browser history, downloads, cookies and form history
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-sqlite browser <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Browser(BrowserOptions),

    /// Parse the Capability Access Manager databases (camera, microphone and location use)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-sqlite capability-access <INPUT> [OPTIONS]\n\nRead which apps and programs used the camera, microphone, location and other capabilities, and\nwhen (CapabilityAccessManager.db of Windows 11), and the privacy settings (CapabilityConsentStorage.db).\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    CapabilityAccess(CapabilityAccessOptions),

    /// Parse the diagnostic data that Diagnostic Data Viewer shows (EventTranscript.db)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-sqlite event-transcript <INPUT> [OPTIONS]\n\nRead the diagnostic data events Windows kept for Diagnostic Data Viewer (EventTranscript.db),\nwith their time, name, producer, logging binary, user SID, tags and JSON payload.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    EventTranscript(EventTranscriptOptions),

    /// Parse Windows notification databases (wpndatabase.db)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-sqlite notifications <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Notifications(NotificationsOptions),

    /// Parse the Windows Search index of Windows 11 22H2 and later (Windows.db)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-sqlite windows-search <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    WindowsSearch(SqliteWindowsSearchOptions),
}

#[derive(Args)]
#[command(next_display_order = None)]
pub struct EseCommand {
    #[command(subcommand)]
    pub cmd: EseCommands,
}

#[derive(Subcommand)]
pub enum EseCommands {
    /// Parse BITS job queues (qmgr.db of Windows 10 and later)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ese bits <INPUT> [OPTIONS]\n\nRead the Background Intelligent Transfer Service's job queue: each file of each job with the job's\nowner, state, notification command line, proxy, errors and times, and older records carved from it.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Bits(BitsOptions),

    /// Parse AD CS certification authority databases (CertLog)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ese certlog <INPUT> [OPTIONS]\n\nRead an Active Directory Certificate Services CA database (<CA name>.edb in Windows\\System32\\CertLog):\none record per certificate request, joined with its issued certificate, request attributes and extensions.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Certlog(CertLogOptions),

    /// Parse the accounts, computers and groups of a domain controller's database (ntds.dit)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ese ntds <INPUT> [OPTIONS]\n\nList every user, computer, group, managed service account, trust account and foreign security\nprincipal, deleted ones included, with account flags, delegation, times and direct group\nmemberships. Password hashes and other secrets are never read.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Ntds(NtdsOptions),

    /// Parse SRUM databases
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ese srum <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Srum(SrumOptions),

    /// Parse User Access Logging (UAL) databases
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ese ual <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Ual(UalOptions),

    /// Parse Internet Explorer and legacy Edge's WebCache databases
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ese webcache <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Webcache(WebCacheOptions),

    /// Parse Windows Search indexes of Windows 7 to Windows 11 21H2 (Windows.edb)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-ese windows-search <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    WindowsSearch(WindowsSearchOptions),
}

#[derive(Args)]
#[command(next_display_order = None)]
pub struct FileCommand {
    #[command(subcommand)]
    pub cmd: FileCommands,
}

#[derive(Subcommand)]
pub enum FileCommands {
    /// Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
    #[command(author = AUTHOR, version = VERSION, disable_help_flag = true)]
    Iis(crate::iis::Options),

    /// Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
    #[command(
        name = "clr-usage-logs",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]\n\nRead the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\\<program>.log in the\nCLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\\Local\\Microsoft. One row\nper log, with the program it is named after, the user from the profile path and the GAC assemblies\nand native images the program loaded. The logs hold no times.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    ClrUsageLogs(ClrUsageLogsOptions),

    /// Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
    #[command(
        name = "cryptnet-url-cache",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]\n\nRead the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP\nresponse details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    CryptnetUrlCache(CryptnetUrlCacheOptions),

    /// Parse Defender detection history
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file defender-history <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    DefenderHistory(DefenderHistoryOptions),

    /// Parse Defender MPLog and MPDetection logs
    #[command(
        name = "defender-logs",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file defender-logs <INPUT> [OPTIONS]\n\nRead the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in\nProgramData\\Microsoft\\Windows Defender\\Support.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    DefenderLogs(DefenderLogsOptions),

    /// Parse Defender quarantine
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file defender-quarantine <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    DefenderQuarantine(DefenderQuarantineOptions),

    /// Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
    #[command(
        name = "firewall",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file firewall <INPUT> [OPTIONS]\n\nRead Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in\nWindows\\System32\\LogFiles\\Firewall, or a log at another path. One row per allowed connection,\ndropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in\nthe computer's local time.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Firewall(FirewallOptions),

    /// Read cached, local and SYSVOL Group Policy files
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file group-policy <INPUT> [OPTIONS]\n\nRead GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    GroupPolicy(GroupPolicyOptions),

    /// Parse Jump Lists
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file jump-lists <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    JumpLists(JumpListOptions),

    /// Parse shortcuts
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file lnk <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Lnk(LnkOptions),

    /// Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
    #[command(
        name = "notepad-tabs",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file notepad-tabs <INPUT> [OPTIONS]\n\nRead the files Windows 11 Notepad keeps its session in (LocalState\\TabState and WindowState in its\npackage folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and\neach window's tab order and position.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    NotepadTabs(NotepadTabsOptions),

    /// Parse Outlook PST, OST, MSG and OFT files
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file outlook <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Outlook(OutlookOptions),

    /// Parse PowerShell command history (PSReadLine)
    #[command(
        name = "powershell-history",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file powershell-history <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    PowerShellHistory(PowerShellHistoryOptions),

    /// Parse PowerShell transcripts (Start-Transcript and transcription policy)
    #[command(
        name = "powershell-transcript",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file powershell-transcript <INPUT> [OPTIONS]\n\nRead the transcripts that Start-Transcript and transcription policy write\n(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    PowerShellTranscript(PowerShellTranscriptOptions),

    /// Parse Windows 11 Program Compatibility Assistant logs
    #[command(
        name = "pca",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file pca <INPUT> [OPTIONS]\n\nRead PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt\n(abnormal exits and other compatibility events) in C:\\Windows\\appcompat\\pca.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Pca(PcaOptions),

    /// Parse Prefetch files
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file prefetch <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Prefetch(PrefetchOptions),

    /// Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file rdp-cache <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    RdpCache(RdpCacheOptions),

    /// Parse Recycle Bin index files ($I files)
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file recycle-bin <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    RecycleBin(RecycleBinOptions),

    /// Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
    #[command(
        name = "remote-access",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file remote-access <INPUT> [OPTIONS]\n\nRead connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,\nConnections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),\nthe logs in a RustDesk folder, Atera's package logs (Packages\\AgentPackage*\\log.txt) and a
ScreenConnect client's user.config.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    RemoteAccess(RemoteAccessOptions),

    /// Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
    #[command(
        name = "shell-history",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file shell-history <INPUT> [OPTIONS]\n\nRead .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in\n.local\\share\\fish), .python_history and .node_repl_history in user profiles and WSL home folders:\none row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,\nfish).\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    ShellHistory(ShellHistoryOptions),

    /// Parse Windows thumbnail caches (thumbcache_*.db) and save their images
    #[command(
        name = "thumbcache",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file thumbcache <INPUT> [OPTIONS]\n\nRead Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,\nthumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from\nWindows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum\nresults. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Thumbcache(ThumbcacheOptions),
    /// Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
    #[command(
        name = "web-access-logs",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]\n\nRead the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and\nCombined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one\nrequest per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    WebAccessLogs(crate::web_access_logs::Options),

    /// Inventory WMI repository classes, instances and permanent event subscriptions
    #[command(
        name = "wmi-repository",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file wmi-repository <INPUT> [OPTIONS]\n\nRead offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to\nMAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID\nwhen both can be identified. A subscription record does not establish execution.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    WmiRepository(crate::wmi_repository::Options),

    /// Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
    #[command(
        name = "scheduled-tasks",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]\n\nRead the Task Scheduler's task definitions (the XML files in Windows\\System32\\Tasks), Task Scheduler 1.0's\n.job files (Windows\\Tasks) and exported task XML: one record per action, with the task's registration details,\nprincipal, settings and triggers, and a .job file's last run time, exit code and status.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    ScheduledTasks(ScheduledTasksOptions),
}

/// What `auto-parse` writes.
#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutoOutputType {
    /// Separate CSV files and tables under each computer directory
    #[default]
    Csv,
    /// Pretty JSON records with Comp and Artifact fields
    Json,
    /// One JSON object per line, with Comp and Artifact fields
    Jsonl,
}

impl AutoOutputType {
    pub fn as_str(self) -> &'static str {
        match self {
            AutoOutputType::Csv => "csv",
            AutoOutputType::Json => "json",
            AutoOutputType::Jsonl => "jsonl",
        }
    }

    pub fn is_json(self) -> bool {
        matches!(self, AutoOutputType::Json | AutoOutputType::Jsonl)
    }
}

fn parse_auto_depth(value: &str) -> Result<usize, String> {
    let depth = value
        .parse::<usize>()
        .map_err(|_| "depth must be a whole number from 1 to 100".to_string())?;
    (1..=100)
        .contains(&depth)
        .then_some(depth)
        .ok_or_else(|| "depth must be from 1 to 100".to_string())
}

fn parse_auto_threads(value: &str) -> Result<usize, String> {
    let threads = value
        .parse::<usize>()
        .map_err(|_| "threads must be a positive whole number".to_string())?;
    (threads > 0)
        .then_some(threads)
        .ok_or_else(|| "threads must be at least 1".to_string())
}

#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageLayout {
    #[default]
    Auto,
    Disk,
    Collection,
}

/// auto-parse scans the IIS and the Apache, Nginx and Tomcat requests with the same rules.
#[derive(Args, Debug, Default, Clone)]
pub struct WebSigmaOptions {
    /// Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
    #[arg(long, help_heading = "Web Server Sigma")]
    pub sigma: bool,
    /// Also load webserver rules from a YAML file or directory (enables the scan)
    #[arg(long, value_name = "PATH", help_heading = "Web Server Sigma")]
    pub sigma_rules: Option<PathBuf>,
}

#[derive(Args, Clone, Debug)]
pub struct AutoParseOptions {
    #[command(flatten)]
    pub web_sigma: WebSigmaOptions,

    #[arg(skip)]
    pub(crate) image_source_metadata: Option<PathBuf>,

    #[arg(skip)]
    pub(crate) image_files: Option<PathBuf>,

    #[arg(skip)]
    pub(crate) image_indexes: Option<PathBuf>,

    /// Source layout for native directory indexes (auto detects Windows at the volume root)
    #[arg(help_heading = Some("Input"), long, value_enum, value_name = "LAYOUT", display_order = 105, default_value_t = ImageLayout::Auto)]
    pub image_layout: ImageLayout,

    /// Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
    #[arg(help_heading = Some("Input"), long, value_name = "LETTER=VOLUME", display_order = 106, value_parser = parse_drive_override)]
    pub map_drive: Vec<vhdx_mount::drives::DriveOverride>,

    /// Read ESE databases without replaying transaction logs
    #[arg(help_heading = Some("Input"), long, display_order = 107)]
    pub no_log_replay: bool,

    /// Save RDP bitmap cache collages (off for the JSONL timeline's second run of the parsers)
    #[arg(skip = true)]
    pub(crate) rdp_cache_images: bool,

    /// Evidence directory containing one or more collected Windows systems
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "EVIDENCE", display_order = 100)]
    pub directory: PathBuf,

    /// Maximum directory depth at which to discover a Windows directory
    #[arg(help_heading = Some("Input"), long, value_name = "DEPTH", default_value_t = 10, value_parser = parse_auto_depth, display_order = 101)]
    pub max_depth: usize,

    /// Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
    #[arg(help_heading = Some("Input"), long, display_order = 102)]
    pub vhdx: bool,

    /// Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
    #[arg(help_heading = Some("Input"), long, display_order = 103)]
    pub e01: bool,
    /// Directory for private image staging (default: output filesystem)
    #[arg(help_heading = Some("Input"), long, value_name = "DIR", display_order = 104)]
    pub temp_dir: Option<PathBuf>,

    /// New directory in which to create per-computer results
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "DIR", display_order = 200)]
    pub output: PathBuf,

    /// Output type: csv (default), json, or jsonl
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, default_value_t = AutoOutputType::Csv, hide_possible_values = true, display_order = 201)]
    pub output_type: AutoOutputType,

    /// Display parsed timestamps using a fixed UTC offset (UTC by default)
    #[arg(help_heading = Some("Output"), short = 'Z', long = "timezone", value_name = "OFFSET", default_value = "+00:00", allow_hyphen_values = true, display_order = 202)]
    pub timezone: crate::time_display::OutputOffset,

    /// Create a single JSONL timeline to import into a SIEM
    #[arg(help_heading = Some("Output"), short = 'j', long, value_name = "FILE", display_order = 202)]
    pub json_timeline: Option<PathBuf>,

    /// Overwrite outputs in an existing directory (never deletes unrelated files)
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 203)]
    pub clobber: bool,

    /// Extract Defender-quarantined files
    #[arg(help_heading = Some("Output"), short = 'x', long, display_order = 204)]
    pub extract_defender_quarantined: bool,

    /// Save each RDP bitmap cache tile as a BMP image too, not only the collages
    #[arg(help_heading = Some("Output"), long, display_order = 205)]
    pub extract_rdp_tiles: bool,

    /// Parser processes to run at once (default: logical CPU count)
    #[arg(help_heading = Some("Performance"), short = 'T', long, value_name = "N", value_parser = parse_auto_threads, display_order = 300)]
    pub threads: Option<usize>,

    /// Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU
    #[arg(help_heading = Some("Parsing"), long, value_name = "NUMBER", default_value_t = 1252, display_order = 400)]
    pub code_page: u16,

    /// Recover the file names left in the slack of $MFT records
    #[arg(help_heading = Some("Parsing"), long, display_order = 401)]
    pub mft_slack: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

#[derive(Args, Clone, Debug, Default)]
pub struct CommonOptions {
    /// Show the help menu
    #[clap(help_heading = Some("General Options"), short = 'h', long = "help", action = ArgAction::Help, required = false, display_order = 10)]
    pub help: Option<bool>,

    /// Disable color output
    #[arg(help_heading = Some("Display Settings"), short = 'K', long = "no-color", global = true, display_order = 400)]
    pub no_color: bool,

    /// Quiet mode: do not display the launch banner
    #[arg(help_heading = Some("Display Settings"), short, long, global = true, display_order = 401)]
    pub quiet: bool,
}

/// What `parse-registry amcache` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputType {
    /// One CSV table per record type (summary, files, devices); needs -o <DIR>
    Csv,
    /// One pretty-printed JSON document per hive
    Json,
    /// One JSON object per line: summary, files, devices
    Jsonl,
    /// The human-readable report
    Text,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct AmcacheOptions {
    /// Directory to search recursively for Amcache hives (Amcache.hve)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one Amcache.hve
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Include every inventoried executable (InventoryApplicationFile)
    #[arg(help_heading = Some("Records"), long, display_order = 200)]
    pub files: bool,

    /// Include every inventoried PnP device (InventoryDevicePnp)
    #[arg(help_heading = Some("Records"), long, display_order = 201)]
    pub devices: bool,

    /// Include executables and devices (default for -o and for json, jsonl, csv)
    #[arg(help_heading = Some("Records"), short = 'a', long, display_order = 202)]
    pub all: bool,

    /// Save the results to a file (text, json, jsonl) or a directory (csv)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "PATH", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default with -o), json, jsonl, text (default on the terminal)
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<OutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl AmcacheOptions {
    /// The output type: `-t`, otherwise csv when saving with `-o` and text on the terminal.
    pub fn output_type(&self) -> OutputType {
        self.output_type.unwrap_or(if self.output.is_some() {
            OutputType::Csv
        } else {
            OutputType::Text
        })
    }

    /// Which detailed records to include: the selectors, otherwise every record except for the
    /// text report on the terminal (inventory summary).
    pub fn records(&self) -> (bool, bool) {
        if self.all || (!self.files && !self.devices && self.saves_records_by_default()) {
            (true, true)
        } else {
            (self.files, self.devices)
        }
    }

    fn saves_records_by_default(&self) -> bool {
        self.output.is_some() || self.output_type() != OutputType::Text
    }

    /// Structured output (json, jsonl) on stdout: nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && matches!(self.output_type(), OutputType::Json | OutputType::Jsonl)
    }
}

/// What `parse-ntfs mft` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MftOutputType {
    /// One row per file name and per alternate data stream
    Csv,
    /// One row per entry (the columns of the ys-ntfs-parser command, formerly ys-mft-parser;
    /// upstream's mft_dump)
    #[value(aliases = ["ys-mft-parser-csv", "mft-dump-csv"])]
    YsNtfsParserCsv,
    /// One pretty-printed JSON object per entry
    Json,
    /// One JSON object per line
    Jsonl,
}

impl MftOutputType {
    pub fn extension(&self) -> &'static str {
        match self {
            MftOutputType::Csv | MftOutputType::YsNtfsParserCsv => "csv",
            MftOutputType::Json => "json",
            MftOutputType::Jsonl => "jsonl",
        }
    }
}

/// Entry numbers to parse: `0-15,30`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryRanges(pub Vec<RangeInclusive<u64>>);

impl EntryRanges {
    /// How many entry numbers the ranges hold.
    pub fn len(&self) -> u64 {
        self.0
            .iter()
            .map(|r| r.end().saturating_sub(*r.start()).saturating_add(1))
            .fold(0u64, u64::saturating_add)
    }
}

fn parse_ranges(s: &str) -> Result<EntryRanges, String> {
    let mut ranges = Vec::new();
    for part in s.split(',').map(str::trim) {
        let number = |n: &str| {
            n.trim()
                .parse::<u64>()
                .map_err(|_| format!("'{part}' is not an entry number or a range (ex: 0-15,30)"))
        };
        let range = match part.split_once('-') {
            Some((a, b)) => number(a)?..=number(b)?,
            None => {
                let n = number(part)?;
                n..=n
            }
        };
        if range.is_empty() {
            return Err(format!(
                "'{part}' is an empty range (the start is after the end)"
            ));
        }
        ranges.push(range);
    }
    Ok(EntryRanges(ranges))
}

/// An MFT entry: its number and, optionally, the sequence number references to it carry
/// (`624`, `0x270`, `624-5`, `0x270-0x5`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntrySpec {
    pub entry: u64,
    pub sequence: Option<u16>,
}

impl std::fmt::Display for EntrySpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.sequence {
            Some(sequence) => write!(f, "{}-{sequence}", self.entry),
            None => write!(f, "{}", self.entry),
        }
    }
}

/// A decimal or `0x` hexadecimal number.
fn parse_number<T: TryFrom<u64>>(s: &str) -> Option<T> {
    let s = s.trim();
    let value = match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16).ok()?,
        None => s.parse::<u64>().ok()?,
    };
    T::try_from(value).ok()
}

pub fn parse_entry_spec(s: &str) -> Result<EntrySpec, String> {
    let invalid = || {
        format!("'{s}' is not an entry: give its number, or entry-sequence (ex: 624, 0x270, 624-5)")
    };
    let (entry, sequence) = match s.split_once('-') {
        Some((entry, sequence)) => (
            entry,
            Some(parse_number::<u16>(sequence).ok_or_else(invalid)?),
        ),
        None => (s, None),
    };
    Ok(EntrySpec {
        entry: parse_number(entry).ok_or_else(invalid)?,
        sequence,
    })
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct MftOptions {
    /// Directory to search recursively for $MFT files
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one $MFT
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Parse only these entry numbers (ex: 0-15,30)
    #[arg(help_heading = Some("Filtering"), short = 'r', long, value_name = "RANGES", value_parser = parse_ranges, display_order = 200)]
    pub ranges: Option<EntryRanges>,

    /// Save every entry to a file (with -d: a directory with one file per $MFT)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "PATH", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), ys-ntfs-parser-csv, json, jsonl. Without -o, the entries are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<MftOutputType>,

    /// Write the resident $DATA streams (the content of small files and alternate data streams) to files in DIR
    #[arg(help_heading = Some("Output"), short = 'e', long = "extract-resident-streams", value_name = "DIR", display_order = 302)]
    pub extract: Option<PathBuf>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 303)]
    pub clobber: bool,

    /// Write every $FILE_NAME time, not only those that differ from $STANDARD_INFORMATION
    #[arg(help_heading = Some("CSV Output"), short = 'a', long, display_order = 400)]
    pub all_times: bool,

    /// Write rows for DOS (8.3) names too
    #[arg(help_heading = Some("CSV Output"), short = 's', long, display_order = 401)]
    pub short_names: bool,

    /// Only records whose $STANDARD_INFORMATION created or modified time is on or after DATE, in UTC unless an offset is given (ex: 2025-10-19, 2025-10-19T13:45:30Z)
    #[arg(help_heading = Some("CSV Output"), long, value_name = "DATE", value_parser = crate::mft_csv::parse_cutoff, display_order = 402)]
    pub cutoff: Option<i64>,

    /// Recover the file names left in the slack of FILE records (past their attributes): rows marked FromSlack, or SlackFileNames in JSON
    #[arg(help_heading = Some("Records"), short = 'x', long, display_order = 450)]
    pub recover_slack: bool,

    /// Include resident $DATA (the content of small files and of alternate data streams such as Zone.Identifier) in the CSV
    #[arg(help_heading = Some("Resident Data"), short = 'i', long, display_order = 500)]
    pub include_resident_data: bool,

    /// With -i: only files with these extensions (ex: ps1,bat,vbs,js)
    #[arg(help_heading = Some("Resident Data"), short = 'E', long, value_name = "EXT", value_delimiter = ',', requires = "include_resident_data", display_order = 501)]
    pub resident_extensions: Vec<String>,

    /// With -i: only resident data of at most this many bytes
    #[arg(help_heading = Some("Resident Data"), short = 'M', long, value_name = "BYTES", requires = "include_resident_data", display_order = 502)]
    pub resident_max_size: Option<u64>,

    /// Show one entry in full detail: header, every attribute, data runs, slack and the record's bytes (ex: 624, 0x270, 624-5)
    #[arg(help_heading = Some("Inspection"), short = 'D', long, value_name = "ENTRY", value_parser = parse_entry_spec, conflicts_with = "list_directory", display_order = 600)]
    pub dump_entry: Option<EntrySpec>,

    /// List the contents of a directory, in use and deleted (ex: 5, 624-5, \Windows\System32)
    #[arg(help_heading = Some("Inspection"), short = 'L', long, value_name = "ENTRY|PATH", display_order = 601)]
    pub list_directory: Option<String>,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl MftOptions {
    /// The options of the CSV.
    pub fn csv_options(&self) -> crate::mft_csv::Options {
        crate::mft_csv::Options {
            all_times: self.all_times,
            short_names: self.short_names,
            cutoff: self.cutoff,
            recover_slack: self.recover_slack,
            resident: self.include_resident_data.then(|| {
                crate::mft_csv::ResidentFilter::new(
                    &self.resident_extensions,
                    self.resident_max_size,
                )
            }),
        }
    }

    /// Whether an option of the CSV is given.
    pub fn has_csv_options(&self) -> bool {
        self.all_times || self.short_names || self.cutoff.is_some() || self.include_resident_data
    }

    /// Whether an inspection option (`-D`, `-L`) is given: one entry or directory shown, nothing
    /// saved.
    pub fn inspects(&self) -> bool {
        self.dump_entry.is_some() || self.list_directory.is_some()
    }

    pub fn output_type(&self) -> MftOutputType {
        self.output_type.unwrap_or(MftOutputType::Csv)
    }

    /// Entries on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file powershell-transcript` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerShellTranscriptOutputType {
    /// One row per header, command, block of output and footer
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct PowerShellTranscriptOptions {
    /// Directory to search recursively for PowerShell_transcript.*.txt
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one PowerShell transcript (any name)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<PowerShellTranscriptOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl PowerShellTranscriptOptions {
    pub fn output_type(&self) -> PowerShellTranscriptOutputType {
        self.output_type
            .unwrap_or(PowerShellTranscriptOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file cryptnet-url-cache` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CryptnetUrlCacheOutputType {
    /// One row per cache entry
    Csv,
    /// One pretty-printed JSON object per entry
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct CryptnetUrlCacheOptions {
    /// Directory to search recursively for CryptnetUrlCache folders
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one MetaData file (its Content file is read from ..\Content)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<CryptnetUrlCacheOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl CryptnetUrlCacheOptions {
    pub fn output_type(&self) -> CryptnetUrlCacheOutputType {
        self.output_type.unwrap_or(CryptnetUrlCacheOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file shell-history` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellHistoryOutputType {
    /// One row per history entry
    Csv,
    /// One pretty-printed JSON object per entry
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct ShellHistoryOptions {
    /// Directory to search recursively for history files in user profiles and WSL home folders
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one history file (another name is recognized by its content)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<ShellHistoryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl ShellHistoryOptions {
    pub fn output_type(&self) -> ShellHistoryOutputType {
        self.output_type.unwrap_or(ShellHistoryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file scheduled-tasks` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScheduledTasksOutputType {
    /// One row per action of each task
    Csv,
    /// One pretty-printed JSON object per action
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct ScheduledTasksOptions {
    /// Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one task file, .job file or exported task XML
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<ScheduledTasksOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl ScheduledTasksOptions {
    pub fn output_type(&self) -> ScheduledTasksOutputType {
        self.output_type.unwrap_or(ScheduledTasksOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file pca` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PcaOutputType {
    /// One row per log line
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct PcaOptions {
    /// Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<PcaOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl PcaOptions {
    pub fn output_type(&self) -> PcaOutputType {
        self.output_type.unwrap_or(PcaOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file prefetch` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefetchOutputType {
    /// One row per prefetch file (or per execution with -T)
    Csv,
    /// One pretty-printed JSON object per prefetch file (or per execution with -T)
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct PrefetchOptions {
    /// Directory to search recursively for prefetch files (*.pf)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one prefetch file
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// One record per execution (the last 8 run times of every file), sorted by time
    #[arg(help_heading = Some("Records"), short = 'T', long, display_order = 200)]
    pub timeline: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<PrefetchOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl PrefetchOptions {
    pub fn output_type(&self) -> PrefetchOutputType {
        self.output_type.unwrap_or(PrefetchOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-ntfs usn-journal` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsnOutputType {
    /// One row per record
    Csv,
    /// One pretty-printed JSON object per record (range-tracking records included)
    Json,
    /// One JSON object per line
    Jsonl,
}

impl UsnOutputType {
    pub fn extension(&self) -> &'static str {
        match self {
            UsnOutputType::Csv => "csv",
            UsnOutputType::Json => "json",
            UsnOutputType::Jsonl => "jsonl",
        }
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct UsnJournalOptions {
    /// Directory to search recursively for USN journals ($J)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one USN journal ($J), or with --carve any file
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The volume's $MFT, for paths (default: the $MFT next to the journal's $Extend directory)
    #[arg(help_heading = Some("Input"), short = 'm', long = "mft", value_name = "FILE", conflicts_with = "directory", display_order = 102)]
    pub mft: Option<PathBuf>,

    /// Carve records out of a disk image, unallocated space or any other file that is not a journal
    #[arg(help_heading = Some("Input"), long, conflicts_with = "directory", display_order = 103)]
    pub carve: bool,

    /// Save every record to a file (with -d: a directory with one file per journal)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "PATH", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<UsnOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl UsnJournalOptions {
    pub fn output_type(&self) -> UsnOutputType {
        self.output_type.unwrap_or(UsnOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

fn parse_ntfs_size(value: &str) -> Result<u32, String> {
    let size = value
        .parse::<u32>()
        .map_err(|_| "size must be a power of two from 512 to 2097152 bytes".to_string())?;
    if (512..=2_097_152).contains(&size) && size.is_power_of_two() {
        Ok(size)
    } else {
        Err("size must be a power of two from 512 to 2097152 bytes".to_string())
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct LogfileOptions {
    /// Directory to search recursively for $LogFile files (also LogFile, $LogFile.bin and $LogFile exports prefixed with a volume name)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one NTFS $LogFile
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The same volume's $MFT for current paths (default: matching adjacent export, respecting its volume prefix); requires -f
    #[arg(help_heading = Some("Input"), short = 'm', long, value_name = "FILE", requires = "filepath", display_order = 102)]
    pub mft: Option<PathBuf>,

    /// Volume cluster size in bytes; otherwise read from checkpoints or inferred
    #[arg(help_heading = Some("Parsing"), long, value_name = "BYTES", value_parser = parse_ntfs_size, display_order = 200)]
    pub cluster_size: Option<u32>,

    /// MFT record size in bytes (default: 1024); supply the volume's actual size if different
    #[arg(help_heading = Some("Parsing"), long, value_name = "BYTES", value_parser = parse_ntfs_size, display_order = 201)]
    pub record_size: Option<u32>,

    /// Include redo, undo and unknown client data as hex (can substantially increase output size)
    #[arg(help_heading = Some("Output"), long, display_order = 300)]
    pub raw_data: bool,

    /// Save every record to a file; directory inputs are combined with SourceFile on every row
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 301)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 302)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 303)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl LogfileOptions {
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-ntfs i30` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum I30OutputType {
    /// One row per index entry
    Csv,
    /// One pretty-printed JSON object per index entry
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum I30InputKind {
    #[default]
    Auto,
    Index,
    Raw,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct I30Options {
    /// Private map of native image index streams supplied by auto-parse.
    #[arg(long, hide = true)]
    pub(crate) image_indexes: Option<PathBuf>,

    /// Directory to search recursively for named $I30 exports or files starting with an INDX record
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one $I30 file (a directory's $INDEX_ALLOCATION:$I30 stream), or any file holding INDX records (a disk image, unallocated space)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Standalone input kind: auto (by filename), index (one directory per file), or raw (chunked carving)
    #[arg(help_heading = Some("Input"), long, value_name = "KIND", value_enum, hide_possible_values = true, default_value = "auto", display_order = 102)]
    pub input_kind: I30InputKind,

    /// Only the entries found in slack (possible deleted or renamed file names, and copies of entries in use)
    #[arg(help_heading = Some("Filtering"), long, display_order = 200)]
    pub slack_only: bool,

    /// Leave out the slack entries that copy an entry in use (same name, file, directory and times)
    #[arg(help_heading = Some("Filtering"), long, display_order = 201)]
    pub no_copies: bool,

    /// Save every entry to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the entries are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<I30OutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl I30Options {
    pub fn output_type(&self) -> I30OutputType {
        self.output_type.unwrap_or(I30OutputType::Csv)
    }

    /// Entries on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-ntfs boot` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootOutputType {
    /// One row per boot sector
    Csv,
    /// One pretty-printed JSON object per boot sector
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct BootOptions {
    /// Directory to search recursively for $Boot files (named $Boot, or starting with an NTFS boot sector)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one $Boot file, or an NTFS volume image (its first sector)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every boot sector to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the boot sectors are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<BootOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl BootOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        match self.output_type {
            None | Some(BootOutputType::Csv) => RegistryOutputType::Csv,
            Some(BootOutputType::Json) => RegistryOutputType::Json,
            Some(BootOutputType::Jsonl) => RegistryOutputType::Jsonl,
        }
    }

    /// Boot sectors on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-ntfs secure-sds` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecureSdsOutputType {
    /// One row per security descriptor
    Csv,
    /// One pretty-printed JSON object per security descriptor
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct SecureSdsOptions {
    /// Directory to search recursively for $SDS streams (with $SDS in their name, or starting with an $SDS entry)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one $Secure:$SDS stream (often exported as $Secure_$SDS)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every security descriptor to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the security descriptors are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<SecureSdsOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl SecureSdsOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        match self.output_type {
            None | Some(SecureSdsOutputType::Csv) => RegistryOutputType::Csv,
            Some(SecureSdsOutputType::Json) => RegistryOutputType::Json,
            Some(SecureSdsOutputType::Jsonl) => RegistryOutputType::Jsonl,
        }
    }

    /// Descriptors on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-ese srum` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SrumOutputType {
    /// One CSV table per provider in a directory
    Csv,
    /// One pretty-printed JSON object per entry
    Json,
    /// One JSON object per line
    Jsonl,
}

impl SrumOutputType {
    pub fn extension(&self) -> &'static str {
        match self {
            SrumOutputType::Csv => "csv",
            SrumOutputType::Json => "json",
            SrumOutputType::Jsonl => "jsonl",
        }
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct SrumOptions {
    /// Directory to search recursively for SRUM databases (SRUDB.dat)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SRUM database (SRUDB.dat)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The SOFTWARE hive, for account and Wi-Fi names (default: config/SOFTWARE of the same Windows, or a SOFTWARE next to the database)
    #[arg(help_heading = Some("Input"), short = 'r', long = "software", value_name = "FILE", conflicts_with = "directory", display_order = 102)]
    pub software: Option<PathBuf>,

    /// Read a dirty database as it is, without replaying its transaction logs (SRU*.log, SRU.chk)
    #[arg(help_heading = Some("Input"), long, display_order = 103)]
    pub no_log_replay: bool,

    /// Save every entry: a directory of CSV tables, or a file (json, jsonl; with -d a directory with one file per database)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "PATH", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl entries are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<SrumOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 302)]
    pub clobber: bool,

    /// With -t json or jsonl: how each database value was read (_value_state: parsed, null, absent, unsupported, damaged) and its bytes in hex (_raw)
    #[arg(help_heading = Some("Output"), long, display_order = 303)]
    pub include_value_state: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl SrumOptions {
    pub fn output_type(&self) -> SrumOutputType {
        self.output_type.unwrap_or(SrumOutputType::Csv)
    }

    /// Entries on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there. CSV tables need a directory.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(SrumOutputType::Json | SrumOutputType::Jsonl)
            )
    }
}

#[derive(Args, Clone, Debug, Default)]
pub struct EseRecoverOptions {
    /// The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 100)]
    pub filepath: PathBuf,

    /// Override log discovery with this folder (.log/.chk or .jtx/.jcp)
    #[arg(help_heading = Some("Input"), short = 'l', long = "logs", value_name = "DIR", display_order = 101)]
    pub logs: Option<PathBuf>,

    /// The recovered copy to write (never one of the inputs, which are only read)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: PathBuf,

    /// Overwrite the output file
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 301)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

#[derive(Args, Clone, Debug, Default)]
pub struct MountOptions {
    /// The disk image (VHDX or E01; a split E01 image from its first segment)
    #[arg(help_heading = Some("Input"), value_name = "IMAGE", display_order = 100)]
    pub image: PathBuf,

    /// An existing directory to mount its NTFS volumes at, read-only, until Ctrl+C
    #[arg(help_heading = Some("Input"), value_name = "MOUNTPOINT", display_order = 101)]
    pub mount_point: PathBuf,

    #[clap(flatten)]
    pub common: CommonOptions,
}

/// What `parse-ese bits` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitsOutputType {
    /// One CSV row per file of each job
    Csv,
    /// One pretty-printed JSON object per file of each job
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct BitsOptions {
    /// Directory to search recursively for BITS queue databases (qmgr.db)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one qmgr.db
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Read a dirty qmgr.db as it is, without replaying its transaction logs (edb*.log, edb.chk)
    #[arg(help_heading = Some("Input"), long, display_order = 102)]
    pub no_log_replay: bool,

    /// Save every record to this file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<BitsOutputType>,

    /// Overwrite the output file when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl BitsOptions {
    pub fn output_type(&self) -> BitsOutputType {
        self.output_type.unwrap_or(BitsOutputType::Csv)
    }

    /// Records on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(BitsOutputType::Json | BitsOutputType::Jsonl)
            )
    }
}

/// What `parse-ese ntds` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum NtdsOutputType {
    /// One CSV row per security principal
    Csv,
    /// One pretty-printed JSON object per security principal
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct NtdsOptions {
    /// Directory to search recursively for Active Directory databases (ntds.dit)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one ntds.dit
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Read ntds.dit without replaying its transaction logs (edb*.log, edb.chk)
    #[arg(help_heading = Some("Input"), long, display_order = 102)]
    pub no_log_replay: bool,

    /// Save every security principal to this file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<NtdsOutputType>,

    /// Overwrite the output file when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl NtdsOptions {
    pub fn output_type(&self) -> NtdsOutputType {
        self.output_type.unwrap_or(NtdsOutputType::Csv)
    }

    /// Records on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(NtdsOutputType::Json | NtdsOutputType::Jsonl)
            )
    }
}

/// What `parse-ese certlog` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CertLogOutputType {
    /// One CSV row per certificate request
    Csv,
    /// One pretty-printed JSON object per certificate request
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct CertLogOptions {
    /// Directory to search recursively for CA databases (.edb files in CertLog folders and other .edb files with the CA tables)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one CA database (<CA name>.edb), whatever its name
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Read a dirty database as it is, without replaying its transaction logs (edb*.log, edb.chk)
    #[arg(help_heading = Some("Input"), long, display_order = 102)]
    pub no_log_replay: bool,

    /// Save every certificate request to this file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Also save certificate revocation lists to a separate file in the same format
    #[arg(help_heading = Some("Output"), long, value_name = "FILE", requires = "output", display_order = 301)]
    pub crl_output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 302)]
    pub output_type: Option<CertLogOutputType>,

    /// Overwrite the output file when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 303)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl CertLogOptions {
    pub fn output_type(&self) -> CertLogOutputType {
        self.output_type.unwrap_or(CertLogOutputType::Csv)
    }

    /// Records on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(CertLogOutputType::Json | CertLogOutputType::Jsonl)
            )
    }
}

/// What `parse-ese windows-search` and `parse-sqlite windows-search` write.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsSearchOutputType {
    /// One CSV row per indexed item
    Csv,
    /// One pretty-printed JSON object per indexed item, with every property
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct WindowsSearchOptions {
    /// Directory to search recursively for Windows Search indexes (Windows.edb; the SQLite Windows.db of Windows 11 22H2 and later is named for parse-sqlite windows-search)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one Windows.edb
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Read Windows.edb without replaying transaction logs (.log/.chk or .jtx/.jcp)
    #[arg(help_heading = Some("Input"), long, display_order = 102)]
    pub no_log_replay: bool,

    /// auto-parse: read the SQLite index of Windows 11 22H2 and later too, into the same output
    #[arg(long, hide = true)]
    pub include_sqlite: bool,

    /// Save every indexed item to this file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<WindowsSearchOutputType>,

    /// Overwrite the output file when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl WindowsSearchOptions {
    pub fn output_type(&self) -> WindowsSearchOutputType {
        self.output_type.unwrap_or(WindowsSearchOutputType::Csv)
    }

    /// Records on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(WindowsSearchOutputType::Json | WindowsSearchOutputType::Jsonl)
            )
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct SqliteWindowsSearchOptions {
    /// Directory to search recursively for Windows Search indexes (Windows.db with Windows-gather.db in the same folder; Windows.edb is named for parse-ese windows-search)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one Windows.db or Windows-gather.db (the other one and each one's -wal file next to it are read too)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every indexed item to this file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<WindowsSearchOutputType>,

    /// Overwrite the output file when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl SqliteWindowsSearchOptions {
    /// The same options, as the shared reader of both index formats takes them.
    pub fn as_windows_search(&self) -> WindowsSearchOptions {
        WindowsSearchOptions {
            directory: self.directory.clone(),
            filepath: self.filepath.clone(),
            no_log_replay: false,
            include_sqlite: false,
            output: self.output.clone(),
            output_type: self.output_type,
            clobber: self.clobber,
            common: self.common.clone(),
        }
    }
}

/// What `parse-ese ual` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UalOutputType {
    /// One CSV table per UAL table in a directory
    Csv,
    /// One pretty-printed JSON object per row
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct UalOptions {
    /// Directory to search recursively for UAL databases (Current.mdb, {GUID}.mdb, SystemIdentity.mdb)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one UAL database (role names come from the SystemIdentity.mdb next to it)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Read dirty databases as they are, without replaying their transaction logs (Svc*.log, Svc.chk)
    #[arg(help_heading = Some("Input"), long, display_order = 102)]
    pub no_log_replay: bool,

    /// Save every row: a directory of CSV tables, or a file (json, jsonl)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "PATH", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<UalOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl UalOptions {
    pub fn output_type(&self) -> UalOutputType {
        self.output_type.unwrap_or(UalOutputType::Csv)
    }

    /// Rows on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there. CSV tables need a directory.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(UalOutputType::Json | UalOutputType::Jsonl)
            )
    }
}

/// What `parse-ese webcache` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebCacheOutputType {
    /// One CSV table each for history, downloads, cookies, other entries and containers, in a directory
    Csv,
    /// One pretty-printed JSON object per row
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct WebCacheOptions {
    /// Directory to search recursively for WebCache databases (WebCacheV01.dat)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one WebCache database (a dirty one is read with the transaction logs beside it)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Read a dirty database as it is, without replaying its transaction logs (V01*.log, V01.chk)
    #[arg(help_heading = Some("Input"), long, display_order = 102)]
    pub no_log_replay: bool,

    /// Save every row: a directory of CSV tables, or a file (json, jsonl)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "PATH", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<WebCacheOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl WebCacheOptions {
    pub fn output_type(&self) -> WebCacheOutputType {
        self.output_type.unwrap_or(WebCacheOutputType::Csv)
    }

    /// Rows on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there. CSV tables need a directory.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(WebCacheOutputType::Json | WebCacheOutputType::Jsonl)
            )
    }
}

/// What `parse-file outlook` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlookOutputType {
    /// One CSV table each for files, folders, items, recipients, attachments, contacts, calendar items and tasks (and properties), in a directory
    Csv,
    /// One pretty-printed JSON object per row
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
#[clap(group(ArgGroup::new("destination").args(["output", "extract_attachments"]).multiple(true)))]
pub struct OutlookOptions {
    /// Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese)
    #[arg(help_heading = Some("Input"), long = "code-page", value_name = "CP", default_value_t = 1252, display_order = 102)]
    pub code_page: u16,

    /// Save every row: a directory of CSV tables, or a file (json, jsonl)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "PATH", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<OutlookOutputType>,

    /// Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
    #[arg(help_heading = Some("Output"), long, display_order = 302)]
    pub properties: bool,

    /// Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
    #[arg(help_heading = Some("Output"), long = "extract-attachments", value_name = "DIR", display_order = 303)]
    pub extract_attachments: Option<PathBuf>,

    /// Overwrite files when saving or extracting
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "destination", display_order = 304)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl OutlookOptions {
    pub fn output_type(&self) -> OutlookOutputType {
        self.output_type.unwrap_or(OutlookOutputType::Csv)
    }

    /// Rows on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there. CSV tables need a directory.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(OutlookOutputType::Json | OutlookOutputType::Jsonl)
            )
    }
}

/// What `parse-sqlite browser` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrowserOutputType {
    /// One CSV table each for history, downloads, cookies and form history, in a directory
    Csv,
    /// One pretty-printed JSON object per row
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct BrowserOptions {
    /// Directory to search recursively for browser databases (History, Cookies, Web Data, places.sqlite, cookies.sqlite, formhistory.sqlite, ...)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one browser database (its -wal file next to it is read too)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every row: a directory of CSV tables, or a file (json, jsonl)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "PATH", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<BrowserOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl BrowserOptions {
    pub fn output_type(&self) -> BrowserOutputType {
        self.output_type.unwrap_or(BrowserOutputType::Csv)
    }

    /// Rows on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there. CSV tables need a directory.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(BrowserOutputType::Json | BrowserOutputType::Jsonl)
            )
    }
}

/// What `parse-sqlite activities-cache` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivitiesCacheOutputType {
    /// One CSV row per activity and pending operation
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct ActivitiesCacheOptions {
    /// Directory to search recursively for Windows Timeline databases (ActivitiesCache.db)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one ActivitiesCache.db (its -wal file next to it is read too)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to this file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<ActivitiesCacheOutputType>,

    /// Overwrite the output file when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl ActivitiesCacheOptions {
    pub fn output_type(&self) -> ActivitiesCacheOutputType {
        self.output_type.unwrap_or(ActivitiesCacheOutputType::Csv)
    }

    /// Records on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(ActivitiesCacheOutputType::Json | ActivitiesCacheOutputType::Jsonl)
            )
    }
}

/// What `parse-sqlite capability-access` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapabilityAccessOutputType {
    /// One CSV row per capability use, prompt, identity and privacy setting
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct CapabilityAccessOptions {
    /// Directory to search recursively for CapabilityAccessManager.db and CapabilityConsentStorage.db
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one of the databases (its -wal file next to it is read too)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to this file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<CapabilityAccessOutputType>,

    /// Overwrite the output file when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl CapabilityAccessOptions {
    pub fn output_type(&self) -> CapabilityAccessOutputType {
        self.output_type.unwrap_or(CapabilityAccessOutputType::Csv)
    }

    /// Records on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(CapabilityAccessOutputType::Json | CapabilityAccessOutputType::Jsonl)
            )
    }
}

/// What `parse-sqlite event-transcript` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventTranscriptOutputType {
    /// One CSV row per event, with its payload as compact JSON
    Csv,
    /// One pretty-printed JSON object per event, with its payload as a JSON object
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct EventTranscriptOptions {
    /// Directory to search recursively for EventTranscript.db
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to EventTranscript.db (its -wal file next to it is read too)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to this file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<EventTranscriptOutputType>,

    /// Overwrite the output file when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl EventTranscriptOptions {
    pub fn output_type(&self) -> EventTranscriptOutputType {
        self.output_type.unwrap_or(EventTranscriptOutputType::Csv)
    }

    /// Records on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(EventTranscriptOutputType::Json | EventTranscriptOutputType::Jsonl)
            )
    }
}

/// What `parse-sqlite notifications` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationsOutputType {
    /// One CSV row per notification, handler and push channel
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct NotificationsOptions {
    /// Directory to search recursively for Windows notification databases (wpndatabase.db)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one wpndatabase.db (its -wal file next to it is read too)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to this file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<NotificationsOutputType>,

    /// Overwrite the output file when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl NotificationsOptions {
    pub fn output_type(&self) -> NotificationsOutputType {
        self.output_type.unwrap_or(NotificationsOutputType::Csv)
    }

    /// Records on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(NotificationsOutputType::Json | NotificationsOutputType::Jsonl)
            )
    }
}

/// What `parse-file lnk` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LnkOutputType {
    /// One row per shortcut
    Csv,
    /// One pretty-printed JSON object per shortcut (shell items, property store, every block)
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct LnkOptions {
    /// Internal snapshot of original source timestamps for image parsing.
    #[arg(long = "image-source-metadata", hide = true)]
    pub image_source_metadata: Option<PathBuf>,

    /// Directory to search recursively for shortcuts (*.lnk)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one shortcut
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese)
    #[arg(help_heading = Some("Input"), long = "code-page", value_name = "CP", default_value_t = 1252, display_order = 102)]
    pub code_page: u16,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<LnkOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl LnkOptions {
    pub fn output_type(&self) -> LnkOutputType {
        self.output_type.unwrap_or(LnkOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file powershell-history` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerShellHistoryOutputType {
    /// One row per line of each history file
    Csv,
    /// One pretty-printed JSON object per line of each history file
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct PowerShellHistoryOptions {
    /// Internal snapshot of original source timestamps for image parsing.
    #[arg(long = "image-source-metadata", hide = true)]
    pub image_source_metadata: Option<PathBuf>,

    /// Directory to search recursively for PSReadLine history files (PSReadLine\*_history.txt)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one history file (ConsoleHost_history.txt)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<PowerShellHistoryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl PowerShellHistoryOptions {
    pub fn output_type(&self) -> PowerShellHistoryOutputType {
        self.output_type.unwrap_or(PowerShellHistoryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file rdp-cache` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RdpCacheOutputType {
    /// One row per tile
    Csv,
    /// One pretty-printed JSON object per tile
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
#[clap(group(ArgGroup::new("destination").args(["output", "extract"]).multiple(true)))]
pub struct RdpCacheOptions {
    /// Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one RDP bitmap cache file
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every tile's record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RdpCacheOutputType>,

    /// Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
    #[arg(help_heading = Some("Output"), short = 'x', long, value_name = "DIR", display_order = 302)]
    pub extract: Option<PathBuf>,

    /// With --extract, save only the collages
    #[arg(help_heading = Some("Output"), long, requires = "extract", display_order = 303)]
    pub collage_only: bool,

    /// Tiles per row of the collages
    #[arg(help_heading = Some("Output"), long, value_name = "N", requires = "extract", default_value_t = 64, value_parser = clap::value_parser!(u16).range(1..=1024), display_order = 304)]
    pub collage_width: u16,

    /// The directory as TileImage, RemnantImage and Collage show it, in place of --extract's
    /// (auto-parse gives it from its output directory, so that its results name no absolute path)
    #[arg(
        long = "extract-shown-as",
        value_name = "DIR",
        requires = "extract",
        hide = true
    )]
    pub extract_shown_as: Option<PathBuf>,

    /// Overwrite files when saving or extracting
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "destination", display_order = 305)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RdpCacheOptions {
    pub fn output_type(&self) -> RdpCacheOutputType {
        self.output_type.unwrap_or(RdpCacheOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file thumbcache` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThumbcacheOutputType {
    /// One row per cache entry
    Csv,
    /// One pretty-printed JSON object per cache entry
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
#[clap(group(ArgGroup::new("destination").args(["output", "extract"]).multiple(true)))]
pub struct ThumbcacheOptions {
    /// Directory to search recursively for thumbnail caches (thumbcache_*.db)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every entry's record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<ThumbcacheOutputType>,

    /// Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
    #[arg(help_heading = Some("Output"), short = 'x', long, value_name = "DIR", display_order = 302)]
    pub extract: Option<PathBuf>,

    /// The directory as ImageFile shows it, in place of --extract's
    #[arg(
        long = "extract-shown-as",
        value_name = "DIR",
        requires = "extract",
        hide = true
    )]
    pub extract_shown_as: Option<PathBuf>,

    /// Overwrite files when saving or extracting
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "destination", display_order = 303)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl ThumbcacheOptions {
    pub fn output_type(&self) -> ThumbcacheOutputType {
        self.output_type.unwrap_or(ThumbcacheOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file recycle-bin` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecycleBinOutputType {
    /// One row per deleted item
    Csv,
    /// One pretty-printed JSON object per deleted item
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RecycleBinOptions {
    /// Directory to search recursively for Recycle Bin index files ($I files)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one $I file
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RecycleBinOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RecycleBinOptions {
    pub fn output_type(&self) -> RecycleBinOutputType {
        self.output_type.unwrap_or(RecycleBinOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file jump-lists` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum JumpListOutputType {
    /// Two tables in a directory: AutomaticDestinations.csv and CustomDestinations.csv
    Csv,
    /// One pretty-printed JSON object per jump list (every entry, link and property)
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct JumpListOptions {
    /// Internal snapshot of original source timestamps for image parsing.
    #[arg(long = "image-source-metadata", hide = true)]
    pub image_source_metadata: Option<PathBuf>,

    /// Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one jump list
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese)
    #[arg(help_heading = Some("Input"), long = "code-page", value_name = "CP", default_value_t = 1252, display_order = 102)]
    pub code_page: u16,

    /// Save every entry: a directory of CSV tables, or a file (json, jsonl)
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "PATH", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<JumpListOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl JumpListOptions {
    pub fn output_type(&self) -> JumpListOutputType {
        self.output_type.unwrap_or(JumpListOutputType::Csv)
    }

    /// Records on stdout (`-t json` or `-t jsonl` without `-o`): nothing but the data may be
    /// printed there. CSV tables need a directory.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none()
            && matches!(
                self.output_type,
                Some(JumpListOutputType::Json | JumpListOutputType::Jsonl)
            )
    }
}

/// What `parse-registry shimcache` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShimcacheOutputType {
    /// One row per entry
    Csv,
    /// One pretty-printed JSON object per entry
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct ShimcacheOptions {
    /// Directory to search recursively for SYSTEM hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SYSTEM hive, or an AppCompatCache value saved to a file
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs (SYSTEM.LOG1, SYSTEM.LOG2)
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 102)]
    pub no_logs: bool,

    /// Save every entry to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the entries are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<ShimcacheOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl ShimcacheOptions {
    pub fn output_type(&self) -> ShimcacheOutputType {
        self.output_type.unwrap_or(ShimcacheOutputType::Csv)
    }

    /// Entries on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file defender-history` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefenderHistoryOutputType {
    /// One row per resource of each detection (and per detection without resources)
    Csv,
    /// One pretty-printed JSON object per record, with every typed value
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct DefenderHistoryOptions {
    /// Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one detection history file (DetectionHistory\<nn>\<GUID>)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<DefenderHistoryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl DefenderHistoryOptions {
    pub fn output_type(&self) -> DefenderHistoryOutputType {
        self.output_type.unwrap_or(DefenderHistoryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file defender-logs` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefenderLogsOutputType {
    /// One row per log entry
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct DefenderLogsOptions {
    /// Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one Defender log (MPLog-*.log or MPDetection-*.log)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<DefenderLogsOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl DefenderLogsOptions {
    pub fn output_type(&self) -> DefenderLogsOutputType {
        self.output_type.unwrap_or(DefenderLogsOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file notepad-tabs` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotepadTabsOutputType {
    /// One row per tab and per window file
    Csv,
    /// One pretty-printed JSON object per tab or window file
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct NotepadTabsOptions {
    /// Directory to search recursively for Notepad's TabState and WindowState folders
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one tab or WindowState file (the files of the same tab or window beside it are read too)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<NotepadTabsOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl NotepadTabsOptions {
    pub fn output_type(&self) -> NotepadTabsOutputType {
        self.output_type.unwrap_or(NotepadTabsOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file clr-usage-logs` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClrUsageLogsOutputType {
    /// One row per log
    Csv,
    /// One pretty-printed JSON object per log
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct ClrUsageLogsOptions {
    /// Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one CLR usage log
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<ClrUsageLogsOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl ClrUsageLogsOptions {
    pub fn output_type(&self) -> ClrUsageLogsOutputType {
        self.output_type.unwrap_or(ClrUsageLogsOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file firewall` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirewallOutputType {
    /// One row per log line
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct FirewallOptions {
    /// Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one Windows Firewall log
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<FirewallOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl FirewallOptions {
    pub fn output_type(&self) -> FirewallOutputType {
        self.output_type.unwrap_or(FirewallOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file remote-access` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteAccessOutputType {
    /// One row per event (and per line with --all-lines)
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RemoteAccessOptions {
    /// Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Include every log line, not only connections, sessions, addresses and file transfers
    #[arg(help_heading = Some("Input"), short = 'a', long = "all-lines", display_order = 102)]
    pub all_lines: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RemoteAccessOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RemoteAccessOptions {
    pub fn output_type(&self) -> RemoteAccessOutputType {
        self.output_type.unwrap_or(RemoteAccessOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// What `parse-file defender-quarantine` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefenderQuarantineOutputType {
    /// One row per resource quarantined (and per content or record no entry holds)
    Csv,
    /// One pretty-printed JSON object per record, with every field and stream
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
#[clap(group(ArgGroup::new("destination").args(["output", "extract"]).multiple(true)))]
pub struct DefenderQuarantineOptions {
    /// Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one quarantine entry (Quarantine\Entries\{GUID})
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<DefenderQuarantineOutputType>,

    /// Write quarantined files (likely malware, never run) with a .quarantined extension
    #[arg(help_heading = Some("Output"), long, value_name = "DIR", display_order = 302)]
    pub extract: Option<PathBuf>,

    /// The directory as ExtractedFile shows it, in place of --extract's (auto-parse gives it from
    /// its output directory, so that its results name no absolute path)
    #[arg(
        long = "extract-shown-as",
        value_name = "DIR",
        requires = "extract",
        hide = true
    )]
    pub extract_shown_as: Option<PathBuf>,

    /// Overwrite files when saving or extracting
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "destination", display_order = 303)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl DefenderQuarantineOptions {
    pub fn output_type(&self) -> DefenderQuarantineOutputType {
        self.output_type
            .unwrap_or(DefenderQuarantineOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

/// `parse-registry`'s subcommands.
#[derive(Args, Clone, Debug)]
#[command(next_display_order = None)]
pub struct RegistryCommand {
    #[command(subcommand)]
    pub cmd: RegistryCommands,
}

#[derive(Subcommand, Clone, Debug)]
pub enum RegistryCommands {
    /// Parse Amcache inventories
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry amcache <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Amcache(AmcacheOptions),

    /// Parse Open and Save As dialog history
    #[command(
        alias = "opensavemru",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry open-save-mru <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    OpenSaveMru(RegistryOpenSaveMruOptions),

    /// Parse outbound RDP, PuTTY, WinSCP and mapped drive connections
    #[command(
        name = "remote-access",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry remote-access <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    RemoteAccess(RegistryRemoteAccessOptions),

    /// Read Group Policy history, links and processing state from SOFTWARE and NTUSER.DAT
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry group-policy <INPUT> [OPTIONS]\n\nRead the SOFTWARE and NTUSER.DAT hives with adjacent transaction logs.\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    GroupPolicy(RegistryGroupPolicyOptions),

    /// Parse system information
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry system-info <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    SystemInfo(RegistrySystemInfoOptions),

    /// Parse most-recently-used lists
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry mru <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Mru(RegistryMruOptions),

    /// Parse third-party tools' traces
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry app-history <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    AppHistory(RegistryAppHistoryOptions),

    /// Parse Explorer use counts and pins
    #[command(
        alias = "featureusage",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry feature-usage <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    FeatureUsage(RegistryFeatureUsageOptions),

    /// Parse security settings: Defender, UAC, credentials, RDP, firewall, logging
    #[command(
        name = "security-settings",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry security-settings <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    SecuritySettings(RegistrySecuritySettingsOptions),

    /// Parse Office recent files, trusted documents and macro settings
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry office <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Office(RegistryOfficeOptions),

    /// Parse the audit policy
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry auditpol <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Auditpol(RegistryAuditpolOptions),

    /// Parse application compatibility data
    #[command(
        alias = "appcompat",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry app-compat <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    AppCompat(RegistryAppCompatOptions),

    /// Parse boot configuration
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry bcd <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Bcd(RegistryBcdOptions),

    /// Parse LSA secrets' names and times
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry lsa-secrets <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    LsaSecrets(RegistryLsaSecretsOptions),

    /// Parse network profiles, interfaces, shares, port proxies and routes
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry networks <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Networks(RegistryNetworksOptions),

    /// Parse autostart locations
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry persistence <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Persistence(RegistryPersistenceOptions),

    /// Read keys and values
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry read <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Read(RegistryReadOptions),

    /// Parse recent documents
    #[command(
        alias = "recentdocs",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry recent-docs <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    RecentDocs(RegistryRecentDocsOptions),

    /// Parse local accounts
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry sam <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Sam(RegistrySamOptions),

    /// Parse services
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry services <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Services(RegistryServicesOptions),

    /// Parse ShellBags (folders opened in Explorer)
    #[command(
        alias = "shellbags",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry shell-bags <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    ShellBags(RegistryShellBagsOptions),

    /// Parse ShimCache entries
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry shimcache <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Shimcache(ShimcacheOptions),

    /// Parse scheduled tasks
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry taskcache <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Taskcache(RegistryTaskCacheOptions),

    /// Parse USB devices and volumes
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry usb <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Usb(RegistryUsbOptions),

    /// Parse UserAssist entries
    #[command(
        alias = "userassist",
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry user-assist <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    UserAssist(RegistryUserAssistOptions),

    /// Parse BAM and DAM last runs
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry bam <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Bam(RegistryBamOptions),

    /// Parse installed programs
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry installed-programs <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    InstalledPrograms(RegistryInstalledProgramsOptions),

    /// Parse MuiCache program names
    #[command(
        author = AUTHOR,
        version = VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  juntei parse-registry muicache <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    Muicache(RegistryMuiCacheOptions),
}

/// What `parse-registry read` writes.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryOutputType {
    /// One row per value, and per key without values or with damage
    Csv,
    /// One pretty-printed JSON object per record
    Json,
    /// One JSON object per line
    Jsonl,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryReadOptions {
    /// Directory to search recursively for registry hives (every file that is one, logs aside)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one registry hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Only the key at this path (in any case; ex: Microsoft\Windows\CurrentVersion\Run). It may start with HKLM\ and the hive's name, and CurrentControlSet is the control set Windows used last
    #[arg(help_heading = Some("Filtering"), short = 'k', long, value_name = "PATH", display_order = 200)]
    pub key: Option<String>,

    /// Only keys whose path matches REGEX (ignoring case)
    #[arg(help_heading = Some("Filtering"), long, value_name = "REGEX", display_order = 201)]
    pub key_regex: Option<String>,

    /// Only the value named NAME (in any case; "" is the key's default value). With --key or --key-regex, a key without it gives an absent_value record
    #[arg(help_heading = Some("Filtering"), long, value_name = "NAME", display_order = 202)]
    pub value: Option<String>,

    /// Only values whose name matches REGEX (ignoring case; the default value's name is empty)
    #[arg(help_heading = Some("Filtering"), long, value_name = "REGEX", display_order = 203)]
    pub value_regex: Option<String>,

    /// Only values whose data, as written, matches REGEX (ignoring case, so a GUID matches in any case; binary data in hex)
    #[arg(help_heading = Some("Filtering"), long, value_name = "REGEX", display_order = 204)]
    pub data_regex: Option<String>,

    /// Only keys last written on or after DATE, in UTC unless an offset is given (ex: 2025-10-19, 2025-10-19T13:45:30Z)
    #[arg(help_heading = Some("Filtering"), long, value_name = "DATE", value_parser = crate::mft_csv::parse_cutoff, display_order = 205)]
    pub timeline_start: Option<i64>,

    /// Only keys last written on or before DATE
    #[arg(help_heading = Some("Filtering"), long, value_name = "DATE", value_parser = crate::mft_csv::parse_cutoff, display_order = 206)]
    pub timeline_end: Option<i64>,

    /// Also deleted keys and values: in free cells, the slack of cells in use and the data past the hive bins, and what only the transaction logs kept (allocation_status says how complete; recovered_from where found)
    #[arg(help_heading = Some("Filtering"), long, display_order = 207)]
    pub recover_deleted: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Write every value's bytes in hex (value_data_raw), not only those that don't decode as their type
    #[arg(help_heading = Some("Output"), long, display_order = 302)]
    pub raw_data: bool,

    /// Also write REG_QWORD values as FILETIMEs (value_filetime_utc), keeping the number (value_data, value_u64)
    #[arg(help_heading = Some("Output"), long, display_order = 303)]
    pub qword_as_filetime: bool,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 304)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryReadOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryServicesOptions {
    /// Directory to search recursively for SYSTEM hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SYSTEM hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Only the service of this name (its key's name, in any case)
    #[arg(help_heading = Some("Filtering"), long, value_name = "NAME", display_order = 200)]
    pub service: Option<String>,

    /// Every control set (ControlSet001, ControlSet002, ...), not only the one Windows used last
    #[arg(help_heading = Some("Filtering"), long, display_order = 201)]
    pub all_control_sets: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryServicesOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryRecentDocsOptions {
    /// Directory to search recursively for NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryRecentDocsOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryTaskCacheOptions {
    /// Directory to search recursively for SOFTWARE hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SOFTWARE hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Only the task of this name, in any case: its whole name (\Microsoft\Windows\Defrag\ScheduledDefrag) or its last part (ScheduledDefrag)
    #[arg(help_heading = Some("Filtering"), long, value_name = "NAME", display_order = 200)]
    pub task: Option<String>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryTaskCacheOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistrySamOptions {
    /// Directory to search recursively for SAM hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SAM hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Only the account with this RID (ex: 500, the built-in Administrator)
    #[arg(help_heading = Some("Filtering"), long, value_name = "RID", display_order = 200)]
    pub rid: Option<u32>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistrySamOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryPersistenceOptions {
    /// Directory to search recursively for SOFTWARE, SYSTEM, NTUSER.DAT and UsrClass.dat hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SOFTWARE, SYSTEM, NTUSER.DAT or UsrClass.dat hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Every control set of a SYSTEM hive (ControlSet001, ControlSet002, ...), not only the one Windows used last
    #[arg(help_heading = Some("Filtering"), long, display_order = 200)]
    pub all_control_sets: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryPersistenceOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryUsbOptions {
    /// Directory to search recursively for SYSTEM hives (each system's SOFTWARE and users' NTUSER.DAT hives are read with it)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SYSTEM hive (its system's SOFTWARE and users' NTUSER.DAT hives are read with it)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The SYSTEM hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The SYSTEM hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read dirty hives as they are, without their transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Every control set (ControlSet001, ControlSet002, ...), not only the one Windows used last
    #[arg(help_heading = Some("Filtering"), long, display_order = 200)]
    pub all_control_sets: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryUsbOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryUserAssistOptions {
    /// Directory to search recursively for NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryBamOptions {
    /// Directory to search recursively for SYSTEM hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SYSTEM hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Every control set (ControlSet001, ControlSet002, ...), not only the one Windows used last
    #[arg(help_heading = Some("Filtering"), long, display_order = 200)]
    pub all_control_sets: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryBamOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

impl RegistryUserAssistOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryShellBagsOptions {
    /// Directory to search recursively for UsrClass.dat and NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one UsrClass.dat or NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Windows code page for the ANSI names of shell items (8.3 names, network shares)
    #[arg(help_heading = Some("Parsing"), long, value_name = "NUMBER", default_value_t = 1252, display_order = 200)]
    pub code_page: u16,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryShellBagsOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryMuiCacheOptions {
    /// Directory to search recursively for UsrClass.dat hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one UsrClass.dat hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryMuiCacheOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryInstalledProgramsOptions {
    /// Directory to search recursively for SOFTWARE and NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SOFTWARE or NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryInstalledProgramsOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryOpenSaveMruOptions {
    /// Directory to search recursively for NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Code page of shell item names that aren't Unicode (8.3 names, network shares): the system's ANSI code page (932 for Japanese)
    #[arg(help_heading = Some("Input"), long = "code-page", value_name = "CP", default_value_t = 1252, display_order = 105)]
    pub code_page: u16,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryOpenSaveMruOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryRemoteAccessOptions {
    /// Directory to search recursively for NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryRemoteAccessOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistrySystemInfoOptions {
    /// Directory to search recursively for SYSTEM, SOFTWARE, SAM and SECURITY hives (those in one directory are one system's)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to a SYSTEM, SOFTWARE, SAM or SECURITY hive of one system; repeat for each (the others are looked for next to them)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", action = ArgAction::Append, display_order = 101)]
    pub filepath: Vec<PathBuf>,

    /// Read dirty hives as they are, without their transaction logs (default: <hive>.LOG, .LOG1 and .LOG2 next to each are replayed)
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistrySystemInfoOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryMruOptions {
    /// Directory to search recursively for NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Only these lists (comma separated): runmru, typedpaths, wordwheelquery, typedurls, paint, wordpad
    #[arg(help_heading = Some("Filtering"), long, value_name = "LISTS", value_enum, value_delimiter = ',', ignore_case = true, hide_possible_values = true, display_order = 200)]
    pub list: Vec<RegistryMruList>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryMruOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryMruList {
    /// Commands typed into the Run dialog (Explorer\RunMRU)
    Runmru,
    /// Paths typed into Explorer's address bar (Explorer\TypedPaths)
    Typedpaths,
    /// Terms searched for in Explorer (Explorer\WordWheelQuery)
    Wordwheelquery,
    /// Addresses typed into Internet Explorer, with TypedURLsTime
    Typedurls,
    /// Files Paint opened last (Applets\Paint\Recent File List)
    Paint,
    /// Files WordPad opened last (Applets\Wordpad\Recent File List)
    Wordpad,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryAppHistoryOptions {
    /// Directory to search recursively for NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryAppHistoryOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryFeatureUsageOptions {
    /// Directory to search recursively for NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryFeatureUsageOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistrySecuritySettingsOptions {
    /// Directory to search recursively for SOFTWARE, SYSTEM and NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SOFTWARE, SYSTEM or NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Every control set of a SYSTEM hive (ControlSet001, ControlSet002, ...), not only the one Windows used last
    #[arg(help_heading = Some("Filtering"), long, display_order = 200)]
    pub all_control_sets: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistrySecuritySettingsOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryOfficeOptions {
    /// Directory to search recursively for NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryOfficeOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryAuditpolOptions {
    /// Directory to search recursively for SECURITY hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SECURITY hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryAuditpolOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryAppCompatOptions {
    /// Directory to search recursively for SOFTWARE and NTUSER.DAT hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SOFTWARE or NTUSER.DAT hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryAppCompatOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryBcdOptions {
    /// Directory to search recursively for BCD hives (and BCD-Template)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one BCD hive (\Boot\BCD, \EFI\Microsoft\Boot\BCD)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryBcdOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryLsaSecretsOptions {
    /// Directory to search recursively for SECURITY hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SECURITY hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryLsaSecretsOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct RegistryNetworksOptions {
    /// Directory to search recursively for SOFTWARE and SYSTEM hives
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one SOFTWARE or SYSTEM hive
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,

    /// Every control set of a SYSTEM hive (ControlSet001, ControlSet002, ...), not only the one Windows used last
    #[arg(help_heading = Some("Filtering"), long, display_order = 200)]
    pub all_control_sets: bool,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl RegistryNetworksOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input").args(["directory", "filepath"]).required(true).multiple(false)))]
pub struct GroupPolicyOptions {
    /// Directory to search recursively for Group Policy evidence
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    pub directory: Option<PathBuf>,

    /// Path to one input file
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    pub filepath: Option<PathBuf>,

    /// Save every record to a file
    #[arg(help_heading = Some("Output"), short = 'o', long, value_name = "FILE", display_order = 300)]
    pub output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, hide_possible_values = true, display_order = 301)]
    pub output_type: Option<RegistryOutputType>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long, requires = "output", display_order = 302)]
    pub clobber: bool,

    #[clap(flatten)]
    pub common: CommonOptions,
}

impl GroupPolicyOptions {
    pub fn output_type(&self) -> RegistryOutputType {
        self.output_type.unwrap_or(RegistryOutputType::Csv)
    }

    /// Records on stdout (`-t` without `-o`): nothing but the data may be printed there.
    pub fn data_on_stdout(&self) -> bool {
        self.output.is_none() && self.output_type.is_some()
    }
}

#[derive(Args, Clone, Debug, Default)]
pub struct RegistryGroupPolicyOptions {
    #[clap(flatten)]
    pub input: GroupPolicyOptions,

    /// The hive's first transaction log (.LOG1), for -f. With --log1 or --log2, only the logs given are replayed (default: <hive>.LOG, .LOG1 and .LOG2 next to it)
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 102)]
    pub log1: Option<PathBuf>,

    /// The hive's second transaction log (.LOG2), for -f
    #[arg(help_heading = Some("Input"), long, value_name = "FILE", conflicts_with_all = ["directory", "no_logs"], display_order = 103)]
    pub log2: Option<PathBuf>,

    /// Read a dirty hive as it is, without its transaction logs
    #[arg(help_heading = Some("Input"), long = "no-logs", display_order = 104)]
    pub no_logs: bool,
}

/// `D=Volume-3`, or `D=Volume3` as the staged folder of an unassigned volume is named.
fn parse_drive_override(value: &str) -> Result<vhdx_mount::drives::DriveOverride, String> {
    let dashed = value.split_once('=').and_then(|(letter, volume)| {
        let number = volume
            .get(..6)
            .filter(|name| name.eq_ignore_ascii_case("Volume"))
            .and_then(|_| volume.get(6..))
            .filter(|n| n.starts_with(|c: char| c.is_ascii_digit()))?;
        Some(format!("{letter}=Volume-{number}"))
    });
    dashed
        .as_deref()
        .unwrap_or(value)
        .parse()
        .map_err(|error: &str| error.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    fn parse(args: &[&str]) -> AmcacheOptions {
        let mut argv = vec!["juntei", "parse-registry", "amcache"];
        argv.extend_from_slice(args);
        match Cli::try_parse_from(argv).unwrap().cmd {
            Commands::ParseRegistry(RegistryCommand {
                cmd: RegistryCommands::Amcache(opts),
            }) => opts,
            _ => panic!("not parse-registry amcache"),
        }
    }

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn source_groups_require_an_artifact_and_reject_other_source_types() {
        use clap::error::ErrorKind;

        for (source, wrong_artifact) in [
            ("parse-ntfs", "amcache"),
            ("parse-registry", "mft"),
            ("parse-ese", "prefetch"),
            ("parse-file", "srum"),
        ] {
            let err = Cli::try_parse_from(["juntei", source]).err().unwrap();
            assert_eq!(
                err.kind(),
                ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
            );
            assert!(
                err.to_string()
                    .contains(&format!("juntei {source} <COMMAND>"))
            );
            let err = Cli::try_parse_from(["juntei", source, wrong_artifact, "-f", "input"])
                .err()
                .unwrap();
            assert_eq!(err.kind(), ErrorKind::InvalidSubcommand);
        }
    }

    #[test]
    fn auto_parse_options_and_validation() {
        let parse = |args: &[&str]| {
            let mut argv = vec!["juntei", "auto-parse"];
            argv.extend_from_slice(args);
            Cli::try_parse_from(argv).map(|cli| match cli.cmd {
                Commands::AutoParse(options) => options,
                _ => panic!("not auto-parse"),
            })
        };
        let options = parse(&["-d", "evidence", "-o", "results"]).unwrap();
        assert_eq!(options.max_depth, 10);
        assert_eq!(options.output_type, AutoOutputType::Csv);
        assert_eq!(options.threads, None);
        assert_eq!(options.json_timeline, None);
        assert!(!options.extract_defender_quarantined);

        let options = parse(&[
            "-d",
            "evidence",
            "-o",
            "results",
            "-t",
            "jsonl",
            "-j",
            "timeline.jsonl",
            "-T",
            "4",
            "-x",
            "--max-depth",
            "20",
        ])
        .unwrap();
        assert_eq!(options.output_type, AutoOutputType::Jsonl);
        assert_eq!(options.threads, Some(4));
        assert_eq!(options.max_depth, 20);
        assert_eq!(options.json_timeline, Some(PathBuf::from("timeline.jsonl")));
        assert!(options.extract_defender_quarantined);

        assert!(parse(&["-d", "evidence"]).is_err());
        assert!(parse(&["-o", "results"]).is_err());
        assert!(parse(&["-d", "evidence", "-o", "results", "-T", "0"]).is_err());
        assert!(parse(&["-d", "evidence", "-o", "results", "-j"]).is_err());
        assert!(parse(&["-d", "evidence", "-o", "results", "-s"]).is_err());
        assert!(parse(&["-d", "evidence", "-o", "results", "--single-file"]).is_err());
        for mode in ["csv", "json", "jsonl"] {
            assert!(
                parse(&[
                    "-d",
                    "evidence",
                    "-o",
                    "results",
                    "-t",
                    mode,
                    "--json-timeline",
                    "siem.jsonl"
                ])
                .is_ok()
            );
        }
        assert!(parse(&["-d", "evidence", "-o", "results", "--max-depth", "101"]).is_err());
    }

    #[test]
    fn entry_specs() {
        let spec = |entry, sequence| Ok(EntrySpec { entry, sequence });
        assert_eq!(parse_entry_spec("624"), spec(624, None));
        assert_eq!(parse_entry_spec("0x270"), spec(624, None));
        assert_eq!(parse_entry_spec("624-5"), spec(624, Some(5)));
        assert_eq!(parse_entry_spec("0x270-0x5"), spec(624, Some(5)));
        for bad in ["", "abc", "5-", "-5", "5-70000", "\\Windows", "1-2-3"] {
            assert!(parse_entry_spec(bad).is_err(), "{bad}");
        }
        assert_eq!(parse_entry_spec("624-5").unwrap().to_string(), "624-5");
    }

    #[test]
    fn input_is_one_file_or_one_directory() {
        let p = |a: &[&str]| {
            let mut argv = vec!["juntei", "parse-registry", "amcache"];
            argv.extend_from_slice(a);
            Cli::try_parse_from(argv)
        };
        assert!(p(&["-f", "a", "-d", "b"]).is_err());
        assert!(p(&[]).is_err());
        assert!(p(&["-d", "b"]).is_ok());
        assert!(p(&["-f", "a", "-C"]).is_err(), "-C needs -o");
    }

    #[test]
    fn entry_ranges() {
        assert_eq!(
            parse_ranges("1-15,30").unwrap(),
            EntryRanges(vec![1..=15, 30..=30])
        );
        assert_eq!(parse_ranges("7").unwrap().len(), 1);
        assert_eq!(parse_ranges("0-9, 20-29").unwrap().len(), 20);
        assert!(parse_ranges("abc").is_err());
        assert!(parse_ranges("1-2-3").is_err());
        assert!(parse_ranges("9-3").is_err());
        assert!(parse_ranges("").is_err());
    }

    #[test]
    fn mft_output_defaults() {
        let parse = |a: &[&str]| {
            let mut argv = vec!["juntei", "parse-ntfs", "mft"];
            argv.extend_from_slice(a);
            match Cli::try_parse_from(argv).unwrap().cmd {
                Commands::ParseNtfs(NtfsCommand {
                    cmd: NtfsCommands::Mft(o),
                }) => o,
                _ => panic!(),
            }
        };
        let o = parse(&["-f", "MFT"]);
        assert_eq!(o.output_type(), MftOutputType::Csv);
        assert!(!o.data_on_stdout());
        assert!(parse(&["-f", "MFT", "-t", "jsonl"]).data_on_stdout());
        assert!(!parse(&["-f", "MFT", "-o", "x.json", "-t", "json"]).data_on_stdout());
        assert_eq!(parse(&["-f", "MFT", "-r", "0-3"]).ranges.unwrap().len(), 4);
    }

    #[test]
    fn output_type_and_record_defaults() {
        let o = parse(&["-f", "a"]);
        assert_eq!(o.output_type(), OutputType::Text);
        assert_eq!(o.records(), (false, false));
        assert!(!o.data_on_stdout());
        let o = parse(&["-f", "a", "--files"]);
        assert_eq!(o.records(), (true, false));
        let o = parse(&["-f", "a", "-o", "out"]);
        assert_eq!(o.output_type(), OutputType::Csv);
        assert_eq!(o.records(), (true, true));
        let o = parse(&["-f", "a", "-o", "out.txt", "-t", "text", "--devices"]);
        assert_eq!(o.records(), (false, true));
        let o = parse(&["-f", "a", "-t", "jsonl"]);
        assert_eq!(o.records(), (true, true));
        assert!(o.data_on_stdout());
        let o = parse(&["-f", "a", "-t", "csv"]);
        assert!(
            !o.data_on_stdout(),
            "csv cannot go to stdout: an error is printed instead"
        );
        let o = parse(&["-f", "a", "-t", "text", "-a"]);
        assert_eq!(o.records(), (true, true));
    }

    #[test]
    fn prefetch_output_defaults() {
        let parse = |a: &[&str]| {
            let mut argv = vec!["juntei", "parse-file", "prefetch"];
            argv.extend_from_slice(a);
            match Cli::try_parse_from(argv).unwrap().cmd {
                Commands::ParseFile(FileCommand {
                    cmd: FileCommands::Prefetch(o),
                }) => o,
                _ => panic!(),
            }
        };
        let o = parse(&["-d", "Prefetch"]);
        assert_eq!(o.output_type(), PrefetchOutputType::Csv);
        assert!(!o.data_on_stdout());
        assert!(!o.timeline);
        assert!(parse(&["-d", "Prefetch", "-t", "csv", "-T"]).data_on_stdout());
        assert!(!parse(&["-f", "A.pf", "-o", "a.json", "-t", "json"]).data_on_stdout());
        let argv = ["juntei", "parse-file", "prefetch", "-f", "A.pf", "-C"];
        assert!(Cli::try_parse_from(argv).is_err(), "-C needs -o");
    }

    #[test]
    fn usn_journal_options() {
        let parse = |a: &[&str]| {
            let mut argv = vec!["juntei", "parse-ntfs", "usn-journal"];
            argv.extend_from_slice(a);
            Cli::try_parse_from(argv).map(|c| match c.cmd {
                Commands::ParseNtfs(NtfsCommand {
                    cmd: NtfsCommands::UsnJournal(o),
                }) => o,
                _ => panic!(),
            })
        };
        let o = parse(&["-f", "$J"]).unwrap();
        assert_eq!(o.output_type(), UsnOutputType::Csv);
        assert!(!o.data_on_stdout());
        assert!(
            parse(&["-f", "$J", "-t", "jsonl"])
                .unwrap()
                .data_on_stdout()
        );
        assert!(parse(&["-f", "$J", "-m", "$MFT", "--carve"]).is_ok());
        assert!(
            parse(&["-d", "triage", "-m", "$MFT"]).is_err(),
            "-m needs -f"
        );
        assert!(
            parse(&["-d", "triage", "--carve"]).is_err(),
            "--carve needs -f"
        );
    }

    #[test]
    fn srum_options() {
        let parse = |a: &[&str]| {
            let mut argv = vec!["juntei", "parse-ese", "srum"];
            argv.extend_from_slice(a);
            Cli::try_parse_from(argv).map(|c| match c.cmd {
                Commands::ParseEse(EseCommand {
                    cmd: EseCommands::Srum(o),
                }) => o,
                _ => panic!(),
            })
        };
        let o = parse(&["-f", "SRUDB.dat"]).unwrap();
        assert_eq!(o.output_type(), SrumOutputType::Csv);
        assert!(!o.data_on_stdout());
        assert!(
            parse(&["-f", "SRUDB.dat", "-t", "jsonl"])
                .unwrap()
                .data_on_stdout()
        );
        assert!(
            !parse(&["-f", "SRUDB.dat", "-t", "csv"])
                .unwrap()
                .data_on_stdout(),
            "csv cannot go to stdout: an error is printed instead"
        );
        assert!(parse(&["-f", "SRUDB.dat", "-r", "SOFTWARE"]).is_ok());
        assert!(
            parse(&["-d", "triage", "-r", "SOFTWARE"]).is_err(),
            "-r needs -f"
        );
    }

    #[test]
    fn lnk_options() {
        let parse = |a: &[&str]| {
            let mut argv = vec!["juntei", "parse-file", "lnk"];
            argv.extend_from_slice(a);
            Cli::try_parse_from(argv).map(|c| match c.cmd {
                Commands::ParseFile(FileCommand {
                    cmd: FileCommands::Lnk(o),
                }) => o,
                _ => panic!(),
            })
        };
        let o = parse(&["-d", "Recent"]).unwrap();
        assert_eq!((o.output_type(), o.code_page), (LnkOutputType::Csv, 1252));
        assert!(!o.data_on_stdout());
        assert!(
            parse(&["-f", "a.lnk", "-t", "jsonl"])
                .unwrap()
                .data_on_stdout()
        );
        assert_eq!(
            parse(&["-f", "a.lnk", "--code-page", "932"])
                .unwrap()
                .code_page,
            932
        );
        assert!(parse(&["-f", "a.lnk", "-C"]).is_err(), "-C needs -o");
        assert!(parse(&["-f", "a.lnk", "--code-page", "x"]).is_err());
    }

    #[test]
    fn jump_list_options() {
        let parse = |a: &[&str]| {
            let mut argv = vec!["juntei", "parse-file", "jump-lists"];
            argv.extend_from_slice(a);
            Cli::try_parse_from(argv).map(|c| match c.cmd {
                Commands::ParseFile(FileCommand {
                    cmd: FileCommands::JumpLists(o),
                }) => o,
                _ => panic!(),
            })
        };
        let o = parse(&["-d", "Recent"]).unwrap();
        assert_eq!(
            (o.output_type(), o.code_page),
            (JumpListOutputType::Csv, 1252)
        );
        assert!(!o.data_on_stdout());
        // CSV tables need a directory: never on stdout
        assert!(
            !parse(&["-d", "Recent", "-t", "csv"])
                .unwrap()
                .data_on_stdout()
        );
        assert!(
            parse(&["-f", "a.automaticDestinations-ms", "-t", "jsonl"])
                .unwrap()
                .data_on_stdout()
        );
        assert!(parse(&["-f", "a", "-C"]).is_err(), "-C needs -o");
        assert!(parse(&["-f", "a", "-d", "b"]).is_err());
        assert!(parse(&[]).is_err());
    }

    #[test]
    fn map_drive_accepts_the_staged_folder_name() {
        for value in ["D=Volume-3", "D=Volume3", "d=volume3"] {
            assert_eq!(
                parse_drive_override(value),
                "D=Volume-3"
                    .parse::<vhdx_mount::drives::DriveOverride>()
                    .map_err(str::to_owned),
                "{value}"
            );
        }
        for value in ["D=Volume", "D=Volume0", "D=Volumes3", "D=3", "D=Volume-03"] {
            assert!(parse_drive_override(value).is_err(), "{value}");
        }
    }
}
