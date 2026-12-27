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

//! `gpo-analysis`: Group Policy reconstructed offline from a domain controller's `ntds.dit`,
//! with SYSVOL and collected computers when they are there, to find malicious GPOs and tell who
//! they applied to: which GPOs exist and changed (with per-attribute change times from
//! replication metadata), where they are linked, who may edit them, who they apply to (scope,
//! block inheritance, enforced links, security filtering, an estimate of WMI filters), what
//! their SYSVOL folders hold, what each collected computer says it applied, and what exists in
//! one source but not another (a GPO only in SYSVOL, a link to a missing GPO, a GPO only in the
//! transaction logs of a dirty database).

pub mod hosts;
pub mod model;
pub mod ntds;
pub mod resolve;
pub mod sysvol;
pub mod tables;
pub mod translog;
pub mod wql;

use crate::cli::{GpoAnalysisOptions, GpoOutputType};
use crate::color::JunteiColor;
use crate::ese_replay::{self, Replay};
use crate::util::{self, error_msg, fmt_num, p, p_label};
use hosts::HostIndex;
use model::*;
use resolve::{Context, GpoCounts};
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use sysvol::Folder;
use tables::{Row, Writer, list, opt, s};

/// The name `-d` looks for, in any case.
pub fn is_database_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("ntds.dit")
}

/// The database's bytes: mapped when possible.
enum Mapped {
    Map(memmap2::Mmap),
    Read(Vec<u8>),
}

impl Mapped {
    fn bytes(&self) -> &[u8] {
        match self {
            Mapped::Map(m) => m,
            Mapped::Read(d) => d,
        }
    }
}

fn open(path: &Path) -> Result<Mapped, String> {
    crate::image_files::materialize(path).map_err(|e| e.to_string())?;
    let file = File::open(path).map_err(|e| e.to_string())?;
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    if size == 0 {
        return Err("the file is empty".into());
    }
    let length = usize::try_from(size).map_err(|_| "the file is too large for this platform")?;
    // SAFETY: the evidence copy must not change while mapped; the mapping is read-only and of
    // the size read above.
    match unsafe { memmap2::MmapOptions::new().len(length).map(&file) } {
        Ok(map) => Ok(Mapped::Map(map)),
        Err(_) => std::fs::read(path)
            .map(Mapped::Read)
            .map_err(|e| e.to_string()),
    }
}

/// What a run read and found, for the summary.
#[derive(Default)]
struct Summary {
    databases: usize,
    failed: usize,
    dirty: Vec<String>,
    replays: ese_replay::Counts,
    gpos: usize,
    deleted_gpos: usize,
    links: usize,
    orphaned_links: usize,
    wmi_filters: usize,
    affected_rows: u64,
    affected_users: u64,
    affected_computers: u64,
    unexpected_editors: usize,
    sysvol_folders: usize,
    version_mismatches: usize,
    settings: usize,
    hosts: usize,
    applied_entries: usize,
    orphans: usize,
    log_hits_missing: usize,
    problems: usize,
    tables: usize,
    tag_counts: BTreeMap<String, usize>,
}

/// Default GPOs share a GUID across domains, even in the same global catalog.
fn gpo_names(dir: &model::Directory) -> HashMap<GpoId, String> {
    dir.gpos
        .iter()
        .map(|g| {
            (
                (dir.gpo_domain(g), g.key()),
                g.display_name.clone().unwrap_or_default(),
            )
        })
        .collect()
}

pub fn run(opts: &GpoAnalysisOptions) -> i32 {
    let no_color = opts.common.no_color;
    let report = |msg: &str| error_msg(no_color, msg);
    let times =
        match crate::image_metadata::SourceTimes::load(opts.image_source_metadata.as_deref()) {
            Ok(times) => times,
            Err(error) => {
                report(&error);
                return 1;
            }
        };
    if let Some(sources) = &opts.image_files
        && let Err(e) = crate::image_files::install(sources)
    {
        report(&format!("Could not read the disk image sources: {e}"));
        return 1;
    }

    // --- inputs ---------------------------------------------------------------------------
    let (databases, evidence_dir) = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report(&format!("The file does not exist: {}", f.display()));
                return 1;
            }
            (vec![f.clone()], None)
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report(&format!("The directory does not exist: {}", d.display()));
                return 1;
            }
            let found = util::find_files(d, is_database_name);
            if found.is_empty() {
                report(&format!(
                    "No Active Directory databases (ntds.dit) were found in {}",
                    d.display()
                ));
                return 1;
            }
            (found, Some(d.clone()))
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    for dir in [&opts.sysvol, &opts.hosts].into_iter().flatten() {
        if !dir.is_dir() {
            report(&format!("The directory does not exist: {}", dir.display()));
            return 1;
        }
    }
    if let Some(out) = &opts.output {
        if let Err(msg) = util::check_output(out, true, opts.clobber) {
            report(&msg);
            return 1;
        }
        let directories: Vec<&PathBuf> = evidence_dir
            .iter()
            .chain(&opts.sysvol)
            .chain(&opts.hosts)
            .collect();
        if let Err(msg) = outside_evidence(out, &directories, &databases) {
            report(&msg);
            return 1;
        }
    }

    let total: u64 = databases
        .iter()
        .map(|d| {
            d.metadata()
                .map_or(0, |m| crate::image_files::len(d, m.len()))
        })
        .sum();
    p_label(
        no_color,
        "Active Directory databases: ",
        &fmt_num(databases.len()),
    );
    p_label(no_color, "Total file size: ", &util::size_display(total));
    p(None, "", true);
    p(
        JunteiColor::Orange.rdg(no_color),
        "Analysis in progress. Please wait.",
        true,
    );
    p(None, "", true);

    // Collected computers: those of --hosts and of the evidence directory.
    let mut roots: Vec<PathBuf> = Vec::new();
    for dir in evidence_dir.iter().chain(&opts.hosts) {
        match crate::auto_parse::evidence_roots(dir, 10) {
            Ok(found) => roots.extend(found),
            Err(e) => report(&format!("Could not search {}: {e}", dir.display())),
        }
    }
    let absolute = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let mut seen = HashSet::new();
    roots.sort_by_cached_key(|r| absolute(r));
    roots.retain(|r| seen.insert(absolute(r)));

    // A controller may have only SYSVOL on a sibling volume. Stop a proximity
    // search at the collection that holds those volumes, even without an ntds.dit.
    for root in &roots {
        let system = absolute(root);
        if ese_replay::is_volume(&system)
            && let Some(parent) = system.parent()
        {
            seen.insert(parent.to_path_buf());
        }
    }

    // SYSVOL/domain/Policies does not identify a DNS domain. A controller can
    // keep an old, closer database after moving the active one to another drive.
    let mut sysvols = vec![Vec::new(); databases.len()];
    if let Some(root) = opts.sysvol.as_ref().or(evidence_dir.as_ref()) {
        let paths: Vec<_> = databases.iter().map(|p| absolute(p)).collect();
        // Only a user-supplied pairing overrides the registry. Auto-parse also
        // passes --sysvol when it needs to search a different volume.
        let explicit_pair = databases.len() == 1
            && opts.sysvol.is_some()
            && std::env::var_os(ese_replay::REPORT_ENV).is_none();
        let policies = sysvol::find_gpo_folders(root);
        let registered = if explicit_pair || seen.is_empty() || policies.is_empty() {
            RegisteredControllers::default()
        } else {
            registered_controllers(&paths)
        };
        for (path, key) in policies {
            let full = absolute(&path);
            let controller = if explicit_pair {
                // An explicit --sysvol may accompany a recovered database stored elsewhere.
                Some(0)
            } else {
                sysvol_controller(&full, &paths, &seen, &registered)
            };
            if let Some(i) = controller {
                let other_copy = match registered.sysvol.get(&i) {
                    Some(ese_replay::Sysvol::Found(dir)) => !full.starts_with(dir),
                    Some(ese_replay::Sysvol::Unresolved) => true,
                    _ => false,
                };
                sysvols[i].push((path, key, other_copy));
            } else {
                report(&format!(
                    "Skipping SYSVOL folder without an unambiguous database: {}. Use -f and --sysvol to pair them.",
                    path.display()
                ));
            }
        }
    }
    let mut folders = Vec::new();
    let mut index = HostIndex::default();
    for root in &roots {
        let host = hosts::read_host(root, &root.display().to_string());
        for (dir, key, source) in &host.folders {
            folders.push(sysvol::read_folder(
                dir,
                key,
                source,
                &host.computer,
                &times,
            ));
        }
        index.hosts.push(host);
    }

    let mut summary = Summary {
        hosts: index.hosts.len(),
        ..Summary::default()
    };
    let mut used = HashSet::new();
    let cache_count = folders.len();
    for (database, sysvol) in databases.iter().zip(sysvols) {
        folders.truncate(cache_count);
        for (path, key, other_copy) in sysvol {
            let source = sysvol::sysvol_source(&path);
            let mut folder = sysvol::read_folder(&path, &key, &source, "", &times);
            if other_copy {
                folder.outside_registered_sysvol = true;
                folder.problems.push(
                    "This copy could not be matched to the SYSVOL path registered by Netlogon. \
                     It is listed but excluded from AD comparisons. To select it explicitly, \
                     use -f and --sysvol."
                        .into(),
                );
            }
            folders.push(folder);
        }
        let out_dir = opts.output.as_ref().map(|out| {
            if databases.len() == 1 {
                out.clone()
            } else {
                let root = evidence_dir.as_deref().unwrap_or(Path::new(""));
                out.join(util::unique_name(root, database, &mut used))
            }
        });
        if let Some(dir) = &out_dir {
            if databases.len() > 1 && dir.symlink_metadata().is_ok_and(|m| !m.is_dir()) {
                report(&format!("Invalid report subdirectory: {}", dir.display()));
                return 1;
            }
            if let Err(e) = std::fs::create_dir_all(dir) {
                report(&format!("Could not create {}: {e}", dir.display()));
                return 1;
            }
        }
        match analyse(
            database,
            &folders,
            &index,
            out_dir.as_deref(),
            opts,
            &times,
            &mut summary,
        ) {
            Ok(()) => summary.databases += 1,
            Err(e) => {
                summary.failed += 1;
                report(&format!("Could not analyze {}: {e}", database.display()));
            }
        }
    }
    print_summary(&summary, opts, no_color);
    i32::from(summary.databases == 0)
}

#[derive(Default)]
struct RegisteredControllers {
    /// System volumes and registered SYSVOL folders. None denotes competing databases.
    by_root: HashMap<PathBuf, Option<usize>>,
    sysvol: HashMap<usize, ese_replay::Sysvol>,
    /// These copies are outside their controller's registered NTDS path.
    inactive: HashSet<usize>,
}

/// Match only databases supplied to this command. Compute the pairing once per
/// database, not once per policy. Two matching copies on unlabeled volumes are ambiguous.
fn registered_controllers(databases: &[PathBuf]) -> RegisteredControllers {
    let mut registered = RegisteredControllers::default();
    for (i, database) in databases.iter().enumerate() {
        let folders = match ese_replay::registration(database) {
            None => continue,
            Some(ese_replay::Registration::OtherDatabase) => {
                registered.inactive.insert(i);
                continue;
            }
            Some(ese_replay::Registration::Matched(folders)) => folders,
        };
        // Match canonical paths, including the Windows extended path prefix.
        let system = folders.system.canonicalize().unwrap_or(folders.system);
        let mut sysvol = folders.sysvol;
        let mut register = |root| {
            registered
                .by_root
                .entry(root)
                .and_modify(|entry| *entry = None)
                .or_insert(Some(i));
        };
        if let ese_replay::Sysvol::Found(dir) = &mut sysvol {
            if let Ok(full) = dir.canonicalize() {
                *dir = full;
            }
            if *dir != system {
                register(dir.clone());
            }
        }
        register(system);
        registered.sysvol.insert(i, sysvol);
    }
    registered
}

/// Prefer the registered database. If there is no registration, use the closest
/// unambiguous database without crossing the host boundary.
fn sysvol_controller(
    folder: &Path,
    databases: &[PathBuf],
    roots: &HashSet<PathBuf>,
    registered: &RegisteredControllers,
) -> Option<usize> {
    // A registration belongs to the Windows volume that holds this SYSVOL folder. The
    // computer can be found above it, as with a Velociraptor collection's uploads/auto/C%3A.
    if let Some(index) = folder
        .ancestors()
        .find_map(|parent| registered.by_root.get(parent))
    {
        return *index;
    }
    for parent in folder.ancestors() {
        let mut found = databases
            .iter()
            .enumerate()
            .filter(|(i, db)| !registered.inactive.contains(i) && db.starts_with(parent));
        if let Some((i, db)) = found.next() {
            // A partial collection may contain only a data volume, with no
            // Windows directory of its own. Never borrow another host's DB.
            if !roots.contains(parent)
                && db
                    .ancestors()
                    .take_while(|p| *p != parent)
                    .any(|p| roots.contains(p))
            {
                return None;
            }
            return found.next().is_none().then_some(i);
        }
        if roots.contains(parent) {
            return None;
        }
    }
    None
}

/// The output directory must not be, or be inside, an evidence directory that is searched (nor
/// hold one), and must not be a database given with -f.
fn outside_evidence(out: &Path, directories: &[&PathBuf], files: &[PathBuf]) -> Result<(), String> {
    let absolute =
        |p: &Path| crate::auto_parse::absolute_candidate(p).unwrap_or_else(|_| p.to_path_buf());
    let out = absolute(out);
    for dir in directories {
        let dir = absolute(dir);
        if out.starts_with(&dir) || dir.starts_with(&out) {
            return Err(format!(
                "The output directory {} must be outside the evidence ({}).",
                out.display(),
                dir.display()
            ));
        }
    }
    for file in files {
        if absolute(file) == out {
            return Err(format!("{} is an input, not a directory.", out.display()));
        }
    }
    Ok(())
}

fn status_text(gpo: &Gpo) -> &'static str {
    match gpo.flags.unwrap_or(0) & 3 {
        0 => "Enabled",
        1 => "User settings disabled",
        2 => "Computer settings disabled",
        _ => "All settings disabled",
    }
}

/// msWMI-CreationDate / msWMI-ChangeDate (CIM DATETIME `yyyymmddHHMMSS.mmmmmmsUUU`, UUU the
/// minutes from UTC) as RFC 3339 UTC.
pub fn cim_datetime(text: &str) -> Option<String> {
    let t = text.trim();
    if t.len() < 21 || !t.is_char_boundary(14) || !t.is_char_boundary(21) {
        return None;
    }
    let base = chrono::NaiveDateTime::parse_from_str(&t[..14], "%Y%m%d%H%M%S").ok()?;
    let micros: u32 = t.get(15..21)?.parse().ok()?;
    let sign = match t.get(21..22)? {
        "+" => 1,
        "-" => -1,
        _ => return None,
    };
    let offset: i64 = t.get(22..25)?.parse().ok()?;
    let utc = base - chrono::TimeDelta::minutes(sign * offset)
        + chrono::TimeDelta::microseconds(i64::from(micros));
    Some(
        utc.and_utc()
            .to_rfc3339_opts(chrono::SecondsFormat::Micros, true),
    )
}

fn rights_text(mask: u32) -> String {
    if mask & 0x000f_01ff == 0x000f_01ff {
        return "Full control".into();
    }
    let names = [
        (0x1, "Create child"),
        (0x2, "Delete child"),
        (0x4, "List contents"),
        (0x8, "Validated write"),
        (0x10, "Read property"),
        (0x20, "Write property"),
        (0x40, "Delete tree"),
        (0x80, "List object"),
        (0x100, "Control access"),
        (0x1_0000, "Delete"),
        (0x2_0000, "Read permissions"),
        (0x4_0000, "Write DACL"),
        (0x8_0000, "Write owner"),
        (0x10_0000, "Synchronize"),
        (0x100_0000, "Access system security"),
        (0x1000_0000, "Generic all"),
        (0x2000_0000, "Generic execute"),
        (0x4000_0000, "Generic write"),
        (0x8000_0000, "Generic read"),
    ];
    names
        .iter()
        .filter(|(bit, _)| mask & bit != 0)
        .map(|(_, n)| *n)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The rights of a mask that change a GPO: write and create, delete, permissions, ownership.
const EDIT_RIGHTS: u32 =
    0x1 | 0x2 | 0x20 | 0x40 | 0x1_0000 | 0x4_0000 | 0x8_0000 | 0x1000_0000 | 0x4000_0000;

fn ace_type(kind: u8) -> String {
    match kind {
        0 => "Allow".into(),
        1 => "Deny".into(),
        5 => "Object allow".into(),
        6 => "Object deny".into(),
        2 | 7 => "Audit".into(),
        other => format!("Type {other}"),
    }
}

fn ace_flags(flags: u8) -> Vec<String> {
    [
        (0x01, "Object inherit"),
        (0x02, "Container inherit"),
        (0x04, "No propagate"),
        (0x08, "Inherit only"),
        (0x10, "Inherited"),
    ]
    .iter()
    .filter(|(b, _)| flags & b != 0)
    .map(|(_, n)| (*n).to_owned())
    .collect()
}

/// The trustees that edit GPOs by default: Domain Admins and Enterprise Admins of any domain,
/// SYSTEM, and CREATOR OWNER (an inheritance template).
fn default_editor(sid: &str) -> bool {
    matches!(sid, "S-1-5-18" | "S-1-3-0")
        || (sid.starts_with("S-1-5-21-") && (sid.ends_with("-512") || sid.ends_with("-519")))
}

/// Whether an owner is one a GPO gets by default: the administrators groups, SYSTEM, Group
/// Policy Creator Owners or one of its members.
fn default_owner(dir: &Directory, sid: &str) -> (bool, &'static str) {
    if default_editor(sid) || sid == "S-1-5-32-544" {
        return (true, "");
    }
    if sid.starts_with("S-1-5-21-") && sid.ends_with("-520") {
        return (true, "");
    }
    if let Some(owner) = dir.live_by_sid(sid).next() {
        let token = resolve::token(dir, owner);
        if let Some((domain, _)) = split_rid(sid)
            && token.contains(&format!("{domain}-520"))
        {
            return (true, "the owner is a member of Group Policy Creator Owners");
        }
    }
    (false, "the owner is not a default GPO owner")
}

fn meta_of<'a>(meta: &'a [Meta], name: &str) -> Option<&'a Meta> {
    meta.iter().find(|m| m.attribute.eq_ignore_ascii_case(name))
}

fn kind_of(dir: &Directory, object: u32) -> &'static str {
    match dir.object(object).kind {
        Kind::Domain => "Domain",
        Kind::OrganizationalUnit => "OU",
        Kind::Site => "Site",
        Kind::Container => "Container",
        _ => "Other",
    }
}

/// Analyse one database and write its tables.
fn analyse(
    path: &Path,
    folders: &[Folder],
    hosts: &HostIndex,
    out: Option<&Path>,
    opts: &GpoAnalysisOptions,
    times: &crate::image_metadata::SourceTimes,
    summary: &mut Summary,
) -> Result<(), String> {
    let mapped = open(path)?;
    let data = mapped.bytes();
    let mut header = ntds::header(data);
    let mut logs = translog::find(path, times);
    let opened = ese_replay::open(data, path, !opts.no_log_replay).map_err(|e| e.to_string())?;
    if let Some(h) = &mut header {
        let (min, max) = opened.db.header.log_generations_required;
        let max = max.max(opened.db.header.log_generation_committed);
        h.required_generations = (min != 0 && max >= min).then_some((min, max));
    }
    translog::select_sibling_logs(&mut logs, path, &opened.db.header);
    let dir = ntds::read(opened.db)?;
    let shown = path.display().to_string();
    if let Some(note) = opened.replay.note(&shown) {
        p(None, &note, true);
    }
    if let Some(named_by) = &opened.logs_named_by {
        p(
            None,
            &format!("{shown}: transaction log folder named by {named_by}"),
            true,
        );
    }
    opened.replay.emit(&shown);
    summary.replays.add(&opened.replay);
    let db = Database {
        dir: &dir,
        header: header.as_ref(),
        logs: &logs,
        replay: &opened.replay,
        logs_named_by: opened.logs_named_by.as_deref(),
        shown,
    };
    write_report(&db, folders, hosts, out, opts, summary)
}

/// What one database's report is built from.
struct Database<'a> {
    dir: &'a Directory,
    header: Option<&'a ntds::DbHeader>,
    logs: &'a [translog::LogFile],
    replay: &'a Replay,
    /// The registry value that named the log folder, when it isn't beside the database.
    logs_named_by: Option<&'a str>,
    shown: String,
}

/// A GPO's identity across sources: its domain (lower-case DNS name) and GUID. Every domain's
/// Default Domain Policy and Default Domain Controllers Policy have the same GUIDs.
type GpoId = (String, String);

fn write_report(
    db: &Database,
    folders: &[Folder],
    hosts: &HostIndex,
    out: Option<&Path>,
    opts: &GpoAnalysisOptions,
    summary: &mut Summary,
) -> Result<(), String> {
    let (dir, header, logs, shown) = (db.dir, db.header, db.logs, &db.shown);
    let names = gpo_names(dir);
    let index = resolve::gpo_index(dir);
    // The domain controller's own domain; SYSVOL folders and host entries that don't name a
    // domain belong to it.
    let own = dir.own_domain().map(Domain::key).unwrap_or_default();
    let or_own = |d: String| if d.is_empty() { own.clone() } else { d };
    // A domain the database holds only partly (a global catalog's copy) or not at all: its
    // GPOs, folders and host entries are listed but not compared.
    let other_domain = |d: &str| !d.is_empty() && !dir.fully_present(d);
    let gpo_id = |g: &Gpo| -> GpoId { (dir.gpo_domain(g), g.key()) };
    // An explicit DNS domain remains authoritative even if this database has no
    // objects from that domain, e.g. SYSVOL from a different forest.
    let folder_id = |f: &Folder| -> GpoId { (or_own(f.domain.clone()), f.gpo_key.clone()) };
    let mut all_keys: HashMap<GpoId, bool> = HashMap::new();
    let mut guid_state: HashMap<String, bool> = HashMap::new();
    for g in &dir.gpos {
        let deleted = dir.object(g.object).deleted;
        all_keys
            .entry(gpo_id(g))
            .and_modify(|d| *d &= deleted)
            .or_insert(deleted);
        guid_state
            .entry(g.key())
            .and_modify(|d| *d &= deleted)
            .or_insert(deleted);
    }
    let mut problems: Vec<Row> = Vec::new();
    let mut problem = |source: &str, text: String| problems.push(vec![s(source), s(text)]);

    // A raw GUID occurrence is not proof of a committed change. Keep the source
    // state distinct from the recovered view used for policy analysis.
    let recovered = matches!(db.replay, Replay::Applied { .. });
    if let Some(note) = db.replay.note("ntds.dit") {
        problem("Transaction log replay", note);
    }
    if let Some(named_by) = db.logs_named_by {
        problem(
            "Transaction log replay",
            format!("The transaction logs are in the folder named by {named_by}."),
        );
    }
    if let Some(h) = header {
        if h.dirty() && !recovered {
            let attach = h
                .attach_time
                .clone()
                .unwrap_or_else(|| "its last attach".into());
            problem(
                "Database",
                format!(
                    "The database was not shut down cleanly (state: {}). Changes made after {attach} may exist only in the transaction logs. This report uses the original pages. Last consistent: {}.",
                    h.state_name(),
                    h.consistent_time.as_deref().unwrap_or("unknown")
                ),
            );
            summary
                .dirty
                .push(format!("{shown}: {} (attached {attach})", h.state_name()));
        }
        problem(
            "Transaction logs",
            translog::coverage(logs, h.required_generations),
        );
    }
    for p in &dir.problems {
        problem("ntds.dit", p.clone());
    }
    if dir.deactivated_links > 0 {
        problem(
            "ntds.dit",
            format!(
                "{} removed group memberships (removed or deactivated linked values) were left out",
                dir.deactivated_links
            ),
        );
    }

    // SYSVOL folders by GPO.
    let sysvol_folders: Vec<&Folder> = folders
        .iter()
        .filter(|f| f.source.starts_with("SYSVOL"))
        .collect();
    let mut by_key: BTreeMap<GpoId, Vec<&Folder>> = BTreeMap::new();
    let mut copies = HashMap::new();
    for f in &sysvol_folders {
        let id = folder_id(f);
        *copies.entry(id.clone()).or_insert(0usize) += 1;
        if !f.outside_registered_sysvol {
            by_key.entry(id).or_default().push(f);
        }
    }
    // Keep every copy in Files and Settings. A stale copy must not stand in
    // for the one registered with Netlogon, even when it has a shorter path.
    let primary = |g: &Gpo| -> Option<&Folder> {
        if dir.is_partial(g.object) {
            return None;
        }
        by_key.get(&gpo_id(g)).and_then(|v| {
            v.iter()
                .min_by_key(|f| (f.source != "SYSVOL", f.path.as_os_str().len()))
                .copied()
        })
    };
    let sysvol_versions: HashMap<u32, u32> = dir
        .gpos
        .iter()
        .filter_map(|g| Some((g.object, primary(g)?.version?)))
        .collect();

    // Permissions.
    let mut permission_rows = Vec::new();
    let mut unexpected: HashMap<usize, usize> = HashMap::new();
    for (gi, gpo) in dir.gpos.iter().enumerate() {
        let security = match &gpo.security {
            Some(Ok(s)) => s,
            Some(Err(e)) => {
                problem("Permissions", format!("{}: {e}", gpo.guid));
                continue;
            }
            None => continue,
        };
        let name = gpo.display_name.clone().unwrap_or_default();
        if let Some(owner) = &security.owner {
            let (default, note) = default_owner(dir, owner);
            if !default {
                *unexpected.entry(gi).or_default() += 1;
            }
            permission_rows.push(vec![
                s(&gpo.guid),
                s(&name),
                s(owner),
                opt(dir.sid_name(owner)),
                opt(dir.sid_class(owner)),
                s("Owner"),
                Json::Null,
                Json::Null,
                Json::Bool(true),
                Json::Null,
                s("Owner: implicit Read permissions and Write DACL"),
                Json::Null,
                Json::Null,
                Json::Null,
                Json::Bool(false),
                Json::Bool(false),
                Json::Bool(true),
                s("Write DACL (as owner)"),
                Json::Bool(default),
                Json::Bool(!default),
                s(note),
            ]);
        }
        let aces = match &security.dacl {
            Dacl::Unrestricted => {
                problem(
                    "Permissions",
                    format!(
                        "{} ({name}) has no DACL: everyone may edit and apply it",
                        gpo.guid
                    ),
                );
                *unexpected.entry(gi).or_default() += 1;
                continue;
            }
            Dacl::Entries(aces) => aces,
        };
        for ace in aces {
            let sid = ace.sid.clone().unwrap_or_default();
            let mask = ace.mask.unwrap_or(0);
            let applies = ace.applies_to_object();
            let edit = if ace.is_allow() {
                mask & EDIT_RIGHTS
            } else {
                0
            };
            let can_edit = edit != 0;
            let is_default = default_editor(&sid);
            let flagged = can_edit && applies && !is_default;
            if flagged {
                *unexpected.entry(gi).or_default() += 1;
            }
            let (read, apply) = {
                let typed = ace.object.is_some();
                (
                    mask & 0x9000_0000 != 0 || (mask & 0x10 != 0 && !typed),
                    mask & 0x1000_0000 != 0
                        || (mask & 0x100 != 0
                            && ace
                                .object
                                .as_deref()
                                .is_none_or(|o| o.eq_ignore_ascii_case(APPLY_GROUP_POLICY))),
                )
            };
            let object_name = ace.object.as_deref().map(|o| {
                if o.eq_ignore_ascii_case(APPLY_GROUP_POLICY) {
                    "Apply Group Policy".to_owned()
                } else {
                    dir.guid_names
                        .get(&o.to_ascii_lowercase())
                        .cloned()
                        .unwrap_or_default()
                }
            });
            let mut notes = Vec::new();
            if ace.mask.is_none() {
                notes.push("an entry this reader can't interpret".to_owned());
            }
            if !applies {
                notes.push("inherit only: not applied to the GPO itself".to_owned());
            }
            permission_rows.push(vec![
                s(&gpo.guid),
                s(&name),
                s(&sid),
                opt(dir.sid_name(&sid)),
                opt(dir.sid_class(&sid)),
                s(ace_type(ace.kind)),
                list(&ace_flags(ace.flags)),
                Json::Bool(ace.flags & ACE_INHERITED != 0),
                Json::Bool(applies),
                opt(ace.mask.map(|m| format!("0x{m:08x}"))),
                s(rights_text(mask)),
                opt(ace.object.clone()),
                opt(object_name.filter(|n| !n.is_empty())),
                opt(ace.inherited_object.clone()),
                Json::Bool(apply && applies),
                Json::Bool(read && applies),
                Json::Bool(can_edit),
                s(rights_text(edit)),
                Json::Bool(is_default),
                Json::Bool(flagged),
                s(notes.join("; ")),
            ]);
        }
    }

    // Links.
    let mut link_rows = Vec::new();
    let mut linked_to: HashMap<GpoId, Vec<String>> = HashMap::new();
    let mut enabled_links: HashMap<GpoId, usize> = HashMap::new();
    let mut link_refs: Vec<(GpoId, String, String)> = Vec::new(); // GPO, container dn, state
    for som in &dir.soms {
        let container = dir.object(som.object);
        let container_dn = dir.dn(som.object);
        let container_domain = or_own(dir.domain_key(som.object));
        let container_partial = dir.is_partial(som.object);
        let entries = som
            .gp_link
            .as_deref()
            .map(parse_gp_link)
            .unwrap_or_default();
        let count = entries.len();
        let gp_link_meta = meta_of(&som.meta, "gPLink");
        let gp_options_meta = meta_of(&som.meta, "gPOptions");
        let (changed_on, _) = gp_link_meta
            .map(|m| dir.originating(&m.invocation))
            .unwrap_or((None, None));
        let mut first_at: HashMap<&str, usize> = HashMap::new();
        for e in &entries {
            let duplicate_of = if e.guid.is_empty() {
                None
            } else {
                match first_at.get(e.guid.as_str()) {
                    Some(&p) => Some(p),
                    None => {
                        first_at.insert(&e.guid, e.position);
                        None
                    }
                }
            };
            // the GPO in the domain the entry's DN names
            let found = index.of_link(e, &container_domain);
            let gpo = found.map(|i| &dir.gpos[i]);
            let id: GpoId = match gpo {
                Some(g) => gpo_id(g),
                None => (
                    dn_domain(&e.dn).unwrap_or_else(|| container_domain.clone()),
                    e.guid.clone(),
                ),
            };
            let gpo_partial = gpo.is_some_and(|g| dir.is_partial(g.object));
            let target = match gpo {
                Some(_) => "GPO",
                None if e.guid.is_empty() => "Not a GPO link",
                None if all_keys.get(&id) == Some(&true) => "Deleted GPO",
                None if other_domain(&id.0) => "GPO of another domain",
                None => "Missing GPO (orphaned link)",
            };
            let applies = if container.deleted {
                "No: the container is deleted".to_owned()
            } else if container_partial {
                "Not analyzed: the container is in a global catalog's partial copy of another domain"
                    .to_owned()
            } else if container.kind == Kind::Site {
                "Not decidable offline: computers' sites are unknown".to_owned()
            } else if container.rdn_type != "OU" && container.rdn_type != "DC" {
                "No: the Group Policy client reads links only on the domain, OUs and sites"
                    .to_owned()
            } else if e.options.is_none() {
                "No: the link can't be read".to_owned()
            } else if e.disabled() {
                "No: the link is disabled".to_owned()
            } else if target == "GPO of another domain" {
                "Not decidable offline: the GPO's domain isn't fully in this database".to_owned()
            } else if target != "GPO" {
                format!("No: {}", target.to_ascii_lowercase())
            } else if gpo_partial {
                "Not decidable offline: the GPO is in a global catalog's partial copy of another domain"
                    .to_owned()
            } else {
                "Yes".to_owned()
            };
            // MS-GPOL 2.2.2: the order of the entries is the link order, and the last entry
            // has the highest precedence (link order 1).
            let link_order = count + 1 - e.position;
            if !matches!(target, "GPO" | "GPO of another domain") {
                summary.orphaned_links += 1;
            }
            if !e.guid.is_empty() {
                let mut state = format!("{container_dn} (link order {link_order}");
                if e.enforced() {
                    state.push_str(", enforced");
                }
                if e.disabled() {
                    state.push_str(", disabled");
                }
                state.push(')');
                linked_to.entry(id.clone()).or_default().push(state.clone());
                if !e.disabled() && !container.deleted && duplicate_of.is_none() {
                    *enabled_links.entry(id.clone()).or_default() += 1;
                }
                link_refs.push((id.clone(), container_dn.clone(), target.to_owned()));
            }
            link_rows.push(vec![
                s(&container_dn),
                s(kind_of(dir, som.object)),
                Json::Bool(container.deleted),
                Json::Bool(container_partial || gpo_partial),
                Json::Bool(som.blocks_inheritance()),
                opt(som.gp_options),
                Json::from(link_order),
                Json::from(e.position),
                Json::Bool(duplicate_of.is_some()),
                s(if e.guid.is_empty() {
                    String::new()
                } else {
                    format!("{{{}}}", e.guid)
                }),
                opt(gpo
                    .and_then(|g| g.display_name.clone())
                    .or_else(|| names.get(&id).cloned())),
                opt(gpo.map(status_text)),
                Json::Bool(!e.disabled() && e.options.is_some()),
                Json::Bool(e.enforced() && !e.disabled()),
                opt(e.options),
                s(&e.dn),
                s(target),
                s(applies),
                opt(gp_link_meta.and_then(|m| dstime(m.time))),
                opt(changed_on.clone()),
                opt(gp_link_meta.map(|m| m.version)),
                opt(gp_options_meta.and_then(|m| dstime(m.time))),
                s([
                    e.problem.clone(),
                    duplicate_of.map(|p| {
                        format!("the same GPO is already linked at position {p} of this gPLink")
                    }),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("; ")),
            ]);
            summary.links += 1;
        }
        if entries.is_empty() && som.gp_options.is_some() {
            link_rows.push(vec![
                s(&container_dn),
                s(kind_of(dir, som.object)),
                Json::Bool(container.deleted),
                Json::Bool(container_partial),
                Json::Bool(som.blocks_inheritance()),
                opt(som.gp_options),
                Json::Null,
                Json::Null,
                Json::Null,
                Json::Null,
                Json::Null,
                Json::Null,
                Json::Null,
                Json::Null,
                Json::Null,
                Json::Null,
                s("No links"),
                Json::Null,
                opt(gp_link_meta.and_then(|m| dstime(m.time))),
                Json::Null,
                opt(gp_link_meta.map(|m| m.version)),
                opt(gp_options_meta.and_then(|m| dstime(m.time))),
                Json::Null,
            ]);
        }
    }

    // Writers: every table exists, even when empty.
    let mut writers: Vec<(&'static str, Writer)> = Vec::new();
    if let Some(dir_out) = out {
        for (table, columns) in tables::all() {
            if table == "Affected" && opts.no_affected {
                continue;
            }
            let kind = opts.output_type.unwrap_or(GpoOutputType::Csv);
            writers.push((
                table,
                Writer::create(dir_out, table, columns, kind, opts.clobber)
                    .map_err(|e| e.to_string())?,
            ));
        }
    }
    let mut affected_writer = writers
        .iter()
        .position(|(t, _)| *t == "Affected")
        .map(|i| writers.remove(i).1);
    let mut write = |table: &str, rows: &[Row]| -> Result<(), String> {
        if let Some((_, w)) = writers.iter_mut().find(|(t, _)| *t == table) {
            for r in rows {
                w.write(r).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    };

    // Extensions the SYSVOL content needs that AD doesn't list, and halves whose AD version is 0
    // although SYSVOL holds settings for them.
    let mut consistency: HashMap<u32, (Vec<String>, Vec<String>)> = HashMap::new();
    let mut half_notes: HashMap<(u32, &'static str), String> = HashMap::new();
    for g in dir.gpos.iter().filter(|g| !dir.object(g.object).deleted) {
        let Some(folder) = primary(g) else {
            continue;
        };
        let (mut unregistered, mut tags) = (Vec::new(), Vec::new());
        for (half, list, version) in [
            (
                "Computer",
                g.machine_extensions.as_deref(),
                g.computer_version(),
            ),
            ("User", g.user_extensions.as_deref(), g.user_version()),
        ] {
            let listed = list.map(extension_guids).unwrap_or_default();
            let missing: Vec<String> = folder
                .implied
                .iter()
                .filter(|(h, cse)| h == half && !listed.contains(cse))
                .map(|(_, cse)| match extension_name(cse) {
                    Some(n) => format!("{half}: {{{cse}}} {n}"),
                    None => format!("{half}: {{{cse}}}"),
                })
                .collect();
            let has_settings = folder
                .settings
                .iter()
                .any(|(r, _)| sysvol::half_of(r) == half && sysvol::is_setting(r));
            let mut notes = Vec::new();
            if !missing.is_empty() {
                notes.push(format!(
                    "SYSVOL holds settings for extensions AD doesn't list ({}): clients normally run only the listed extensions",
                    missing.join(", ")
                ));
                unregistered.extend(missing);
            }
            if has_settings && version.unwrap_or(0) == 0 {
                tags.push("VersionZeroWithSettings".to_owned());
                notes.push(format!(
                    "the AD {} version is 0 although SYSVOL holds settings for it",
                    half.to_ascii_lowercase()
                ));
            }
            if !notes.is_empty() {
                half_notes.insert(
                    (
                        g.object,
                        if half == "Computer" {
                            "Computer"
                        } else {
                            "User"
                        },
                    ),
                    notes.join("; "),
                );
            }
        }
        if !unregistered.is_empty() {
            tags.push("UnregisteredExtension".to_owned());
        }
        consistency.insert(g.object, (unregistered, tags));
    }

    // Who each GPO applies to (streamed).
    let limit = if opts.no_affected {
        Some(0)
    } else {
        opts.affected_limit
    };
    let ctx = Context {
        dir,
        sysvol_versions: &sysvol_versions,
        hosts,
        limit,
        half_notes: &half_notes,
    };
    let counts: Vec<GpoCounts> = resolve::resolve(&ctx, |r| {
        summary.affected_rows += 1;
        if let Some(w) = &mut affected_writer {
            w.write(&vec![
                s(&r.gpo_guid),
                s(&r.gpo_name),
                s(r.half),
                s(&r.object_dn),
                s(&r.object_class),
                s(&r.sam),
                s(&r.sid),
                opt(r.enabled),
                opt(r.domain_controller),
                s(&r.status),
                opt(r.precedence),
                s(&r.link),
                opt(r.link_order),
                Json::Bool(r.link_enforced),
                s(&r.inheritance),
                s(&r.all_links),
                s(&r.allowed_by),
                s(&r.allowed_chain),
                s(&r.denied_by),
                s(&r.wmi_filter),
                s(&r.wmi_result),
                s(&r.wmi_basis),
                s(&r.host.evidence),
                s(&r.host.hosts),
                opt(r.host.host_version),
                opt(r.ad_version),
                s(&r.host.version_status),
                s(&r.notes),
            ])?;
        }
        Ok(())
    })
    .map_err(|e| e.to_string())?;

    write("Links", &link_rows)?;
    write("Permissions", &permission_rows)?;

    // WMI filters.
    let mut wmi_rows = Vec::new();
    for w in &dir.wmi_filters {
        let filter = wql::Filter::new(w.queries.as_deref());
        let key = w.key(dir);
        let used_by: Vec<String> = dir
            .gpos
            .iter()
            .filter(|g| resolve::wmi_filter_of(dir, g).is_some_and(|(k, _)| guid_key(&k) == key))
            .map(|g| {
                format!("{} {}", g.guid, g.display_name.clone().unwrap_or_default())
                    .trim()
                    .to_owned()
            })
            .collect();
        let queries = w.queries.as_deref().map(wql::parse_queries);
        let (count, problem_text) = match &queries {
            Some(Ok(q)) => (Some(q.len()), String::new()),
            Some(Err(e)) => (None, e.clone()),
            None => (None, "no msWMI-Parm2".into()),
        };
        wmi_rows.push(vec![
            opt(w.id.clone()),
            opt(w.name.clone()),
            opt(w.description.clone()),
            opt(w.author.clone()),
            s(dir.dn(w.object)),
            Json::Bool(dir.object(w.object).deleted),
            opt(w.created.as_deref().and_then(cim_datetime)),
            opt(w.changed.as_deref().and_then(cim_datetime)),
            opt(w.created.clone()),
            opt(w.changed.clone()),
            opt(count),
            s(filter.describe()),
            list(&used_by),
            s(problem_text),
        ]);
    }
    summary.wmi_filters += dir.wmi_filters.len();
    write("WMIFilters", &wmi_rows)?;

    // Replication metadata.
    let mut change_rows = Vec::new();
    let mut change = |object_type: &str, object: u32, guid: &str, name: &str, m: &Meta| {
        let (dc, status) = dir.originating(&m.invocation);
        let (status, retired) = match status.as_deref().and_then(|s| s.strip_prefix("retired ")) {
            Some(t) => ("retired".to_owned(), t.to_owned()),
            None => (status.unwrap_or_default(), String::new()),
        };
        change_rows.push(vec![
            s(object_type),
            s(dir.dn(object)),
            s(guid),
            s(name),
            s(&m.attribute),
            Json::from(m.version),
            opt(dstime(m.time)),
            opt(dc),
            s(&m.invocation),
            s(status),
            s(retired),
            Json::from(m.originating_usn),
            Json::from(m.local_usn),
            Json::Bool(dir.object(object).deleted),
        ]);
    };
    for g in &dir.gpos {
        for m in &g.meta {
            change(
                "GPO",
                g.object,
                &g.guid,
                g.display_name.as_deref().unwrap_or(""),
                m,
            );
        }
    }
    for som in &dir.soms {
        for m in &som.meta {
            change(
                kind_of(dir, som.object),
                som.object,
                "",
                &dir.object(som.object).rdn.clone(),
                m,
            );
        }
    }
    for w in &dir.wmi_filters {
        for m in &w.meta {
            change(
                "WMI filter",
                w.object,
                "",
                w.name.as_deref().unwrap_or(""),
                m,
            );
        }
    }
    write("Changes", &change_rows)?;

    // Settings and files of every GPO folder.
    let mut setting_rows = Vec::new();
    let mut file_rows = Vec::new();
    for f in folders {
        let gpo_label = if f.gpo_key.is_empty() {
            String::new()
        } else {
            format!("{{{}}}", f.gpo_key)
        };
        let (domain, key) = folder_id(f);
        let name = index
            .find(&domain, &key)
            .and_then(|i| dir.gpos[i].display_name.clone())
            .or_else(|| names.get(&(domain, key)).cloned())
            .or_else(|| f.display_name.clone())
            .unwrap_or_default();
        for (row, row_tags) in &f.settings {
            for t in row_tags {
                *summary.tag_counts.entry(t.clone()).or_default() += 1;
            }
            // `parse-file group-policy`'s columns, between the computer and GPO name and the tags
            let mut out = vec![s(&f.computer), s(&name)];
            out.extend(crate::group_policy::FILE_HEADER.iter().map(|k| match *k {
                "GPO-GUID" if !gpo_label.is_empty() => s(&gpo_label),
                k => row[k].clone(),
            }));
            out.push(list(row_tags));
            setting_rows.push(out);
        }
        for fr in &f.files {
            file_rows.push(vec![
                s(&f.source),
                s(&f.computer),
                s(&gpo_label),
                s(&name),
                s(&fr.folder),
                s(&fr.path),
                Json::from(fr.size),
                opt(fr.created.clone()),
                opt(fr.modified.clone()),
                opt(fr.accessed.clone()),
                s(&fr.sha256),
                list(&fr.tags),
                s(&fr.problem),
            ]);
        }
        for p in &f.problems {
            problem(&f.source, format!("{}: {p}", f.path.display()));
        }
    }
    summary.settings += setting_rows.len();
    summary.sysvol_folders += sysvol_folders.len();
    write("Settings", &setting_rows)?;
    write("Files", &file_rows)?;

    // What the computers applied.
    let mut applied_rows = Vec::new();
    for host in &hosts.hosts {
        for p in &host.problems {
            problem(&format!("Host {}", host.computer), p.clone());
        }
        for a in &host.applied {
            let scope = host.scopes.iter().find(|sc| sc.scope == a.scope);
            // only entries of the domain the database holds completely are compared
            let domain = or_own(host.entry_domain(a));
            let analyzed = !other_domain(&domain);
            let ad = index
                .find(&domain, &a.key)
                .map(|i| &dir.gpos[i])
                .filter(|_| analyzed);
            let ad_version = ad.and_then(|g| {
                if a.scope == "Machine" {
                    g.computer_version()
                } else {
                    g.user_version()
                }
            });
            let in_ad = if a.key.is_empty() {
                Json::Null
            } else if !analyzed {
                s("Other domain (not analyzed)")
            } else {
                s(match (ad, all_keys.get(&(domain.clone(), a.key.clone()))) {
                    (Some(_), _) => "Yes",
                    (None, Some(true)) => "Deleted",
                    _ => "No",
                })
            };
            let scope_name = scope
                .and_then(|sc| sc.dn.clone())
                .or_else(|| dir.sid_name(&a.scope))
                .unwrap_or_default();
            applied_rows.push(vec![
                s(&host.computer),
                s(&a.scope),
                s(scope_name),
                s(&a.list),
                s(&a.extension),
                s(&a.entry),
                s(&a.gpo),
                s(&a.display_name),
                s(&domain),
                in_ad,
                s(a.status()),
                opt(a.version.map(|v| format!("0x{v:08x}"))),
                opt(a.half_version()),
                opt(ad_version),
                s(hosts_version_status(a.half_version(), ad_version)),
                s(&a.link),
                opt(a.link_type.map(|t| match t {
                    0 => "None".to_owned(),
                    1 => "Local".to_owned(),
                    2 => "Site".to_owned(),
                    3 => "Domain".to_owned(),
                    4 => "OU".to_owned(),
                    other => other.to_string(),
                })),
                opt(a.options),
                opt(scope.and_then(|sc| sc.site.clone())),
                s(&a.file_sys_path),
                s(&a.extensions),
                s(&a.wmi_filter_id),
                opt(a.key_last_write.clone()),
                opt(scope.and_then(|sc| sc.processing_start.clone())),
                opt(scope.and_then(|sc| sc.processing_end.clone())),
                s(&a.source_file),
            ]);
        }
    }
    summary.applied_entries += applied_rows.len();
    write("AppliedOnHosts", &applied_rows)?;

    // Every GPO GUID any source names, and whether ntds.dit has it.
    let mut host_keys: HashMap<GpoId, Vec<String>> = HashMap::new();
    for ((domain, key), names) in hosts.listed_keys() {
        let listed = host_keys.entry((or_own(domain), key)).or_default();
        for n in names {
            if !listed.contains(&n) {
                listed.push(n);
            }
        }
    }
    // the transaction log scan looks for GUIDs, whatever their domain
    let mut referenced: BTreeMap<String, BTreeSet<&'static str>> = BTreeMap::new();
    for g in &dir.gpos {
        referenced.entry(g.key()).or_default().insert("ntds.dit");
    }
    for (_, k) in by_key.keys() {
        referenced.entry(k.clone()).or_default().insert("SYSVOL");
    }
    for f in folders
        .iter()
        .filter(|f| !f.source.starts_with("SYSVOL") && !f.gpo_key.is_empty())
    {
        referenced
            .entry(f.gpo_key.clone())
            .or_default()
            .insert("GP cache");
    }
    for ((_, k), _, _) in &link_refs {
        referenced.entry(k.clone()).or_default().insert("gPLink");
    }
    for (_, k) in host_keys.keys() {
        referenced
            .entry(k.clone())
            .or_default()
            .insert("host applied lists");
    }
    let keys: Vec<String> = referenced.keys().cloned().collect();
    let (hits, scan_problems) = translog::scan(logs, &keys);
    for p in scan_problems {
        problem("Transaction logs", p);
    }
    let mut hits_by_key: HashMap<String, u64> = HashMap::new();
    let dirty = !recovered && header.is_some_and(|h| h.dirty());
    let mut hit_rows = Vec::new();
    for h in &hits {
        *hits_by_key.entry(h.key.clone()).or_default() += h.utf16 + h.ascii;
        let in_ntds = match guid_state.get(&h.key) {
            Some(false) => "Yes",
            Some(true) => "Deleted",
            None => "No",
        };
        let meaning = match (in_ntds, dirty) {
            ("No", true) => {
                "Not in ntds.dit: the GUID occurs in an unreplayed log. It does not prove a committed change."
            }
            ("No", false) => {
                "Not in ntds.dit: a log reference alone does not prove a committed GPO."
            }
            (_, true) => {
                "The GUID occurs in an unreplayed log. The database may lack recent changes."
            }
            _ => {
                "The GUID is also in the database. This log reference alone does not prove a committed change."
            }
        };
        hit_rows.push(vec![
            s(format!("{{{}}}", h.key)),
            s(in_ntds),
            list(
                &referenced
                    .get(&h.key)
                    .map(|r| r.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
                    .unwrap_or_default(),
            ),
            s(&h.file),
            opt(h.generation),
            Json::from(h.utf16),
            Json::from(h.ascii),
            s(meaning),
        ]);
        if in_ntds == "No" {
            summary.log_hits_missing += 1;
        }
    }
    let log_rows: Vec<Row> = logs
        .iter()
        .map(|l| {
            vec![
                s(&l.name),
                s(l.role),
                opt(l.generation),
                Json::from(l.size),
                opt(l.modified.clone()),
                s(ese_replay::report_path(&l.path)),
            ]
        })
        .collect();
    write("TransactionLogs", &log_rows)?;
    write("TransactionLogHits", &hit_rows)?;

    // Cross-source findings.
    let mut orphan_rows = Vec::new();
    let sysvol_read = by_key.keys().any(|(domain, _)| !other_domain(domain));
    let linked_from = |id: &GpoId| linked_to.get(id).cloned().unwrap_or_default();
    let on_hosts = |id: &GpoId| host_keys.get(id).cloned().unwrap_or_default();
    let mut orphan = |finding: &str,
                      id: &GpoId,
                      name: String,
                      source: &str,
                      location: String,
                      detail: String| {
        orphan_rows.push(vec![
            s(finding),
            s(format!("{{{}}}", id.1)),
            s(name),
            s(&id.0),
            s(source),
            s(location),
            s(detail),
            s(match all_keys.get(id) {
                Some(false) => "Yes",
                Some(true) => "Deleted",
                None => "No",
            }),
            if sysvol_read {
                s(if by_key.contains_key(id) { "Yes" } else { "No" })
            } else {
                Json::Null
            },
            list(&linked_from(id)),
            list(&on_hosts(id)),
            opt(hits_by_key.get(&id.1).copied()),
        ]);
    };
    // Only the domain the database holds completely is compared: a global catalog's partial
    // copies of other domains, and other domains' folders and host entries, aren't orphans.
    for (key, copies) in &by_key {
        let in_ad = all_keys.get(key);
        if in_ad == Some(&false) || other_domain(&key.0) {
            continue;
        }
        for f in copies {
            orphan(
                if in_ad.is_some() {
                    "SYSVOL folder of a deleted GPO"
                } else {
                    "SYSVOL folder without a GPO in ntds.dit"
                },
                key,
                f.display_name.clone().unwrap_or_default(),
                &f.source,
                f.path.display().to_string(),
                f.version
                    .map(|v| {
                        format!(
                            "GPT.INI version {v} (user {}, computer {}); {} files",
                            v >> 16,
                            v & 0xffff,
                            f.files.len()
                        )
                    })
                    .unwrap_or_else(|| format!("{} files", f.files.len())),
            );
        }
    }
    if sysvol_read {
        for g in dir
            .gpos
            .iter()
            .filter(|g| !dir.object(g.object).deleted && !dir.is_partial(g.object))
        {
            if primary(g).is_none() {
                orphan(
                    "GPO without a SYSVOL folder",
                    &gpo_id(g),
                    g.display_name.clone().unwrap_or_default(),
                    "ntds.dit",
                    dir.dn(g.object),
                    g.file_sys_path.clone().unwrap_or_default(),
                );
            }
        }
    }
    for (key, container, target) in &link_refs {
        if target == "Missing GPO (orphaned link)" || target == "Deleted GPO" {
            orphan(
                if target == "Deleted GPO" {
                    "Link to a deleted GPO"
                } else {
                    "Link to a GPO that isn't in ntds.dit"
                },
                key,
                names.get(key).cloned().unwrap_or_default(),
                "gPLink",
                container.clone(),
                String::new(),
            );
        }
    }
    for host in &hosts.hosts {
        let mut seen = HashSet::new();
        for a in host.applied.iter().filter(|a| !a.key.is_empty()) {
            let id = (or_own(host.entry_domain(a)), a.key.clone());
            if other_domain(&id.0) || index.find(&id.0, &id.1).is_some() || !seen.insert(id.clone())
            {
                continue;
            }
            orphan(
                "Applied on a host but not in ntds.dit",
                &id,
                a.display_name.clone(),
                &format!("{} {}", host.computer, a.list),
                a.link.clone(),
                a.version
                    .map(|v| format!("applied version {}", a.half_version().unwrap_or(v)))
                    .unwrap_or_default(),
            );
        }
    }
    for f in folders
        .iter()
        .filter(|f| !f.source.starts_with("SYSVOL") && !f.gpo_key.is_empty())
    {
        let id = folder_id(f);
        if !other_domain(&id.0) && index.find(&id.0, &id.1).is_none() {
            orphan(
                "In a host's Group Policy cache but not in ntds.dit",
                &id,
                f.display_name.clone().unwrap_or_default(),
                &f.source,
                f.path.display().to_string(),
                f.version
                    .map(|v| format!("GPT.INI version {v}"))
                    .unwrap_or_default(),
            );
        }
    }
    summary.orphans += orphan_rows.len();
    write("Orphans", &orphan_rows)?;

    // GPOs.
    let cache_versions = |id: &GpoId| -> Vec<String> {
        folders
            .iter()
            .filter(|f| f.source.starts_with("GP cache") && folder_id(f) == *id)
            .filter_map(|f| Some(format!("{}={}", f.computer, f.version?)))
            .collect()
    };
    let mut gpo_rows = Vec::new();
    for (gi, g) in dir.gpos.iter().enumerate() {
        let key = g.key();
        let id = gpo_id(g);
        let c = &counts[gi];
        let deleted = dir.object(g.object).deleted;
        // a global catalog's partial copy of another domain's GPO: listed, not compared
        let partial = dir.is_partial(g.object);
        let wmi = resolve::wmi_filter_of(dir, g);
        let sysvol = primary(g);
        let mismatch = match (sysvol.and_then(|f| f.version), g.version) {
            (Some(sv), Some(ad)) if sv != ad => Some(format!(
                "Yes (AD user {}, computer {}; GPT.INI user {}, computer {})",
                ad >> 16,
                ad & 0xffff,
                sv >> 16,
                sv & 0xffff
            )),
            (Some(_), Some(_)) => Some("No".into()),
            (Some(sv), None) => Some(format!("Yes (no AD version; GPT.INI {sv})")),
            _ => None,
        };
        let mut host_versions = Vec::new();
        let (mut applied, mut denied, mut not_listed, mut differs) = (0, 0, 0, 0);
        // A computer's list names GPOs of its own domain and of other domains with the same
        // GUIDs; a computer of another domain not listing this domain's GPO says nothing.
        for host in hosts.hosts.iter().filter(|_| !partial) {
            let state = host.applied.iter().find(|a| {
                a.scope == "Machine"
                    && a.list == "State"
                    && a.key == key
                    && or_own(host.entry_domain(a)) == id.0
            });
            let has_state = or_own(host.domain()) == id.0
                && host
                    .applied
                    .iter()
                    .any(|a| a.scope == "Machine" && a.list == "State");
            match state {
                Some(a) if a.status() == "Applied" => {
                    applied += 1;
                    if let Some(v) = a.half_version() {
                        host_versions.push(format!("{}={v}", host.computer));
                        if g.computer_version().is_some_and(|ad| ad != v) {
                            differs += 1;
                        }
                    }
                }
                Some(_) => denied += 1,
                None if has_state => not_listed += 1,
                None => {}
            }
        }
        host_versions.sort();
        let mut tags = Vec::new();
        if mismatch.as_deref().is_some_and(|m| m.starts_with("Yes")) {
            tags.push("VersionMismatch".to_owned());
            summary.version_mismatches += 1;
        }
        if partial {
            tags.push("PartialReplica".to_owned());
        }
        if sysvol_read && sysvol.is_none() && !deleted && !partial {
            tags.push("NoSysvolFolder".to_owned());
        }
        // a global catalog doesn't hold every container's gPLink of other domains
        if enabled_links.get(&id).copied().unwrap_or(0) == 0 && !deleted && !partial {
            tags.push("Unlinked".to_owned());
        }
        if unexpected.get(&gi).copied().unwrap_or(0) > 0 {
            tags.push("UnexpectedEditor".to_owned());
            summary.unexpected_editors += 1;
        }
        if deleted {
            tags.push("Deleted".to_owned());
            summary.deleted_gpos += 1;
        }
        if differs > 0 {
            tags.push("HostVersionDiffers".to_owned());
        }
        if hits_by_key.contains_key(&key) {
            tags.push("InTransactionLog".to_owned());
        }
        let (unregistered, consistency_tags) =
            consistency.get(&g.object).cloned().unwrap_or_default();
        tags.extend(consistency_tags);
        let changed = |attr: &str| opt(meta_of(&g.meta, attr).and_then(|m| dstime(m.time)));
        let last_dc = [
            "versionNumber",
            "flags",
            "nTSecurityDescriptor",
            "gPCMachineExtensionNames",
            "gPCUserExtensionNames",
            "gPCWQLFilter",
            "gPCFileSysPath",
            "displayName",
        ]
        .iter()
        .filter_map(|a| meta_of(&g.meta, a))
        .max_by_key(|m| m.time)
        .and_then(|m| dir.originating(&m.invocation).0);
        let security = g.security.as_ref().and_then(|s| s.as_ref().ok());
        let owner = security.and_then(|s| s.owner.clone());
        let mut gpo_problems = Vec::new();
        if let Some(Err(e)) = &g.security {
            gpo_problems.push(format!("security descriptor: {e}"));
        }
        if let Some((key, None)) = &wmi {
            gpo_problems.push(format!("WMI filter {key} isn't in the database"));
        }
        let filter = wmi.as_ref().and_then(|(_, f)| *f);
        summary.affected_users += c.applies_users;
        summary.affected_computers += c.applies_computers;
        // not analyzed: empty rather than 0
        let count = |n: u64| if partial { Json::Null } else { Json::from(n) };
        gpo_rows.push(vec![
            s(&g.guid),
            opt(g.display_name.clone()),
            s(dir.dn(g.object)),
            opt(dir.domain_of(g.object).map(|d| d.dns_name.clone())),
            Json::Bool(partial),
            s(status_text(g)),
            opt(g.flags),
            Json::Bool(deleted),
            opt(g.last_known_parent.clone()),
            opt(g.version),
            opt(g.user_version()),
            opt(g.computer_version()),
            opt(g.file_sys_path.clone()),
            s(g.machine_extensions
                .as_deref()
                .map(extensions_text)
                .unwrap_or_default()),
            s(g.user_extensions
                .as_deref()
                .map(extensions_text)
                .unwrap_or_default()),
            opt(filter.and_then(|f| f.name.clone())),
            opt(wmi.as_ref().map(|(k, _)| k.clone())),
            s(filter
                .map(|f| wql::Filter::new(f.queries.as_deref()).describe())
                .unwrap_or_default()),
            opt(owner.clone()),
            opt(owner.as_deref().and_then(|o| dir.sid_name(o))),
            opt(g.created.and_then(dstime)),
            opt(g.changed.and_then(dstime)),
            opt(g.object_guid.clone()),
            changed("versionNumber"),
            changed("flags"),
            changed("nTSecurityDescriptor"),
            changed("gPCMachineExtensionNames"),
            changed("gPCUserExtensionNames"),
            changed("gPCWQLFilter"),
            changed("gPCFileSysPath"),
            changed("displayName"),
            opt(last_dc),
            Json::from(enabled_links.get(&id).copied().unwrap_or(0)),
            list(&linked_from(&id)),
            count(c.in_scope_users),
            count(c.in_scope_computers),
            count(c.applies_users),
            count(c.applies_computers),
            count(c.denied),
            count(c.not_granted),
            count(c.half_disabled),
            count(c.half_empty),
            count(c.wmi_pass),
            count(c.wmi_fail),
            count(c.wmi_unknown),
            count(c.rows_left_out),
            opt(sysvol.map(|f| f.path.display().to_string())),
            opt(sysvol.and_then(|f| f.version)),
            opt(sysvol.and_then(|f| f.version).map(|v| v >> 16)),
            opt(sysvol.and_then(|f| f.version).map(|v| v & 0xffff)),
            opt(mismatch),
            if sysvol_read && !partial {
                Json::from(copies.get(&id).copied().unwrap_or_default())
            } else {
                Json::Null
            },
            list(&unregistered),
            list(&cache_versions(&id)),
            count(applied),
            count(denied),
            count(not_listed),
            list(&host_versions),
            count(differs),
            opt(hits_by_key.get(&key).copied()),
            list(&tags),
            s(gpo_problems.join("; ")),
        ]);
    }
    summary.gpos += dir.gpos.len();
    write("GPOs", &gpo_rows)?;

    summary.problems += problems.len();
    write("Problems", &problems)?;
    if let Some(w) = affected_writer.take() {
        w.finish().map_err(|e| e.to_string())?;
        summary.tables += 1;
    }
    for (_, w) in writers {
        w.finish().map_err(|e| e.to_string())?;
        summary.tables += 1;
    }
    Ok(())
}

fn hosts_version_status(host: Option<u32>, ad: Option<u32>) -> String {
    match (host, ad) {
        (Some(h), Some(a)) if h == a => "Same as AD".into(),
        (Some(h), Some(a)) if h < a => format!("Older than AD (host {h}, AD {a})"),
        (Some(h), Some(a)) => format!("Newer than AD (host {h}, AD {a})"),
        _ => String::new(),
    }
}

fn print_summary(s: &Summary, opts: &GpoAnalysisOptions, no_color: bool) {
    p(None, "", true);
    p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
    p(None, "", true);
    for line in &s.dirty {
        error_msg(
            no_color,
            &format!(
                "Dirty database: {line}. Recent changes may exist only in the transaction logs; see GPO-Problems and GPO-TransactionLogHits."
            ),
        );
    }
    p_label(no_color, "Databases analyzed: ", &fmt_num(s.databases));
    s.replays.print(no_color);
    if s.failed > 0 {
        p_label(
            no_color,
            "Databases that could not be read: ",
            &fmt_num(s.failed),
        );
    }
    p_label(
        no_color,
        "GPOs: ",
        &format!("{} ({} deleted)", fmt_num(s.gpos), fmt_num(s.deleted_gpos)),
    );
    p_label(
        no_color,
        "Links: ",
        &format!(
            "{} ({} to missing or deleted GPOs)",
            fmt_num(s.links),
            fmt_num(s.orphaned_links)
        ),
    );
    p_label(no_color, "WMI filters: ", &fmt_num(s.wmi_filters));
    p_label(
        no_color,
        "GPOs with unexpected editors: ",
        &fmt_num(s.unexpected_editors),
    );
    p_label(
        no_color,
        "Affected: ",
        &format!(
            "{} user and {} computer applications ({} rows)",
            fmt_num(s.affected_users as usize),
            fmt_num(s.affected_computers as usize),
            fmt_num(s.affected_rows as usize)
        ),
    );
    p_label(
        no_color,
        "SYSVOL GPO folders: ",
        &format!(
            "{} ({} AD/SYSVOL version mismatches)",
            fmt_num(s.sysvol_folders),
            fmt_num(s.version_mismatches)
        ),
    );
    p_label(no_color, "Settings read: ", &fmt_num(s.settings));
    if !s.tag_counts.is_empty() {
        let tags: Vec<String> = s
            .tag_counts
            .iter()
            .map(|(t, n)| format!("{t} {n}"))
            .collect();
        p_label(no_color, "Setting tags: ", &tags.join(", "));
    }
    p_label(
        no_color,
        "Collected computers: ",
        &format!(
            "{} ({} applied-GPO entries)",
            fmt_num(s.hosts),
            fmt_num(s.applied_entries)
        ),
    );
    p_label(no_color, "Cross-source findings: ", &fmt_num(s.orphans));
    if s.log_hits_missing > 0 {
        error_msg(
            no_color,
            &format!(
                "{} GPO GUID(s) not in ntds.dit appear in the transaction logs: see GPO-TransactionLogHits.",
                s.log_hits_missing
            ),
        );
    }
    p_label(no_color, "Notes and problems: ", &fmt_num(s.problems));
    match &opts.output {
        Some(out) => p_label(
            no_color,
            "Results saved: ",
            &format!("{} ({} tables)", out.display(), fmt_num(s.tables)),
        ),
        None => p(None, "To save the tables, add -o <DIR>.", true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registered_dc(root: &Path, volumes: &[&str]) -> (PathBuf, Vec<PathBuf>) {
        use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
        let root = root.canonicalize().unwrap();
        let system = root.join("C");
        let config = system.join("Windows/System32/config");
        std::fs::create_dir_all(&config).unwrap();
        let mut tree = Node::default();
        tree.number("Select", "Current", 1);
        tree.text(
            r"ControlSet001\Services\NTDS\Parameters",
            "DSA Database file",
            r"D:\Directory\ntds.dit",
        );
        std::fs::write(config.join("SYSTEM"), Builder::new().hive(&tree, "SYSTEM")).unwrap();
        let mut databases = vec![system.join("Windows/NTDS/ntds.dit")];
        databases.extend(
            volumes
                .iter()
                .map(|v| root.join(v).join("Directory/ntds.dit")),
        );
        for db in &databases {
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            std::fs::write(db, b"database").unwrap();
        }
        (system, databases)
    }

    #[test]
    fn sysvol_follows_the_registered_database_over_a_stale_local_copy() {
        let case = tempfile::tempdir().unwrap();
        let (system, databases) = registered_dc(case.path(), &["D"]);
        let sysvol = system.join("Windows/SYSVOL/domain/Policies");
        let other = case.path().canonicalize().unwrap().join("DC02/C");
        let roots = HashSet::from([system, other.clone()]);
        let registered = registered_controllers(&databases);
        let controller = |folder: &Path, map: &RegisteredControllers| {
            sysvol_controller(folder, &databases, &roots, map)
        };
        assert_eq!(controller(&sysvol, &registered), Some(1));
        assert_eq!(controller(&other.join("Windows/SYSVOL"), &registered), None);
        // Without a registration, preserve the traditional local fallback.
        assert_eq!(
            controller(&sysvol, &RegisteredControllers::default()),
            Some(0)
        );
    }

    #[test]
    fn a_stale_database_alone_cannot_claim_registered_sysvol() {
        let case = tempfile::tempdir().unwrap();
        let (system, databases) = registered_dc(case.path(), &[]);
        let registered = registered_controllers(&databases);
        let sysvol = system.join("Windows/SYSVOL/domain/Policies");
        let roots = HashSet::from([system]);
        assert_eq!(
            sysvol_controller(&sysvol, &databases, &roots, &registered),
            None
        );
    }

    #[test]
    fn compare_the_registered_sysvol_even_when_a_shorter_copy_matches_ad() {
        use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
        use flate2::read::GzDecoder;
        const DDP: &str = "31B2F340-016D-11D2-945F-00C04FB984F9";
        let case = tempfile::tempdir().unwrap();
        let evidence = case.path().join("case");
        let system = evidence.join("DC01/C");
        let config = system.join("Windows/System32/config");
        let ntds = system.join("Windows/NTDS");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::create_dir_all(&ntds).unwrap();
        let museum = Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/ntds/museum");
        for name in ["ntds.dit", "edb.log", "edb.chk"] {
            let file = File::open(museum.join(format!("{name}.gz"))).unwrap();
            std::io::copy(
                &mut GzDecoder::new(file),
                &mut File::create(ntds.join(name)).unwrap(),
            )
            .unwrap();
        }
        let mut tree = Node::default();
        tree.number("Select", "Current", 1);
        tree.text(
            r"ControlSet001\Services\NTDS\Parameters",
            "DSA Database file",
            r"C:\Windows\NTDS\ntds.dit",
        );
        tree.text(
            r"ControlSet001\Services\Netlogon\Parameters",
            "SysVol",
            r"D:\Active\PoliciesShare\sysvol",
        );
        std::fs::write(config.join("SYSTEM"), Builder::new().hive(&tree, "SYSTEM")).unwrap();
        let old = system.join("Windows/SYSVOL");
        let active = evidence.join("DC01/D/Active/PoliciesShare");
        default_gpo_folder(&old.join("domain/Policies"), DDP, 3);
        default_gpo_folder(&active.join("domain/Policies"), DDP, 10);

        let analyze = |name: &str, opts: GpoAnalysisOptions| {
            let out = case.path().join(name);
            assert_eq!(
                run(&GpoAnalysisOptions {
                    output: Some(out.clone()),
                    ..opts
                }),
                0
            );
            read_table(&out, "GPOs")
                .into_iter()
                .find(|r| r["GUID"] == format!("{{{DDP}}}"))
                .unwrap()
        };
        let automatic = analyze(
            "all",
            GpoAnalysisOptions {
                directory: Some(evidence),
                ..Default::default()
            },
        );
        assert_eq!(automatic["SysvolVersion"], "10");
        assert_eq!(automatic["SysvolCopies"], "2");
        assert!(automatic["VersionMismatch"].starts_with("Yes"));
        assert!(
            read_table(&case.path().join("all"), "Files")
                .iter()
                .any(|row| Path::new(&row["Folder"]).starts_with(&old))
        );

        // An incomplete acquisition does not make the leftover copy current.
        let partial = analyze(
            "system",
            GpoAnalysisOptions {
                directory: Some(system),
                ..Default::default()
            },
        );
        assert_eq!(partial["SysvolVersion"], "");
        assert_eq!(partial["VersionMismatch"], "");
        assert!(!partial["Tags"].contains("NoSysvolFolder"));

        // An analyst can explicitly select the historical pair.
        let explicit = analyze(
            "manual",
            GpoAnalysisOptions {
                filepath: Some(ntds.join("ntds.dit")),
                sysvol: Some(old),
                ..Default::default()
            },
        );
        assert_eq!(explicit["SysvolVersion"], "3");
        assert_eq!(explicit["VersionMismatch"], "No");
    }

    #[test]
    fn duplicate_registered_paths_on_unknown_volumes_do_not_claim_sysvol() {
        let case = tempfile::tempdir().unwrap();
        let (system, databases) = registered_dc(case.path(), &["Volume-2", "Volume-3"]);
        let registered = registered_controllers(&databases);
        assert_eq!(registered.by_root.get(&system), Some(&None));
        let sysvol = system.join("Windows/SYSVOL");
        let roots = HashSet::from([system]);
        assert_eq!(
            sysvol_controller(&sysvol, &databases, &roots, &registered),
            None
        );
    }

    #[test]
    fn cim_datetimes() {
        assert_eq!(
            cim_datetime("20200918223105.123000-000").unwrap(),
            "2020-09-18T22:31:05.123000Z"
        );
        assert_eq!(
            cim_datetime("20200918223105.000000+540").unwrap(),
            "2020-09-18T13:31:05.000000Z"
        );
        assert_eq!(
            cim_datetime("20200918223105.000000-060").unwrap(),
            "2020-09-18T23:31:05.000000Z"
        );
        assert!(cim_datetime("2020").is_none());
        assert!(cim_datetime("20201318223105.000000-000").is_none());
    }

    #[test]
    fn rights_and_default_editors() {
        assert_eq!(rights_text(0x000f_01ff), "Full control");
        assert_eq!(
            rights_text(0x0002_0094),
            "List contents, Read property, List object, Read permissions"
        );
        assert_eq!(
            rights_text(0x000e_00bd & EDIT_RIGHTS),
            "Create child, Write property, Write DACL, Write owner"
        );
        assert!(default_editor("S-1-5-21-1-2-3-512"));
        assert!(default_editor("S-1-5-21-9-9-9-519"));
        assert!(default_editor("S-1-5-18"));
        assert!(!default_editor("S-1-5-21-1-2-3-1105"));
        assert!(!default_editor("S-1-5-11"));
    }

    type Table = Vec<BTreeMap<String, String>>;

    fn read_table(dir: &Path, table: &str) -> Table {
        let mut reader = csv::Reader::from_path(dir.join(format!("GPO-{table}.csv"))).unwrap();
        let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
        reader
            .records()
            .map(|r| {
                header
                    .iter()
                    .cloned()
                    .zip(r.unwrap().iter().map(String::from))
                    .collect()
            })
            .collect()
    }

    fn utf16(s: &str) -> Vec<u8> {
        let mut out = vec![0xff, 0xfe];
        out.extend(s.encode_utf16().flat_map(u16::to_le_bytes));
        out
    }

    /// A GPO folder as Windows writes the default ones: upper-case `MACHINE`, a security
    /// template and GPT.INI.
    fn default_gpo_folder(policies: &Path, guid: &str, version: u32) -> PathBuf {
        let gpo = policies.join(format!("{{{guid}}}"));
        let secedit = gpo.join("MACHINE/Microsoft/Windows NT/SecEdit");
        std::fs::create_dir_all(&secedit).unwrap();
        std::fs::create_dir_all(gpo.join("USER")).unwrap();
        std::fs::write(
            gpo.join("GPT.INI"),
            format!("[General]\r\nVersion={version}\r\n"),
        )
        .unwrap();
        std::fs::write(
            secedit.join("GptTmpl.inf"),
            utf16("[Unicode]\r\nUnicode=yes\r\n[Version]\r\nsignature=\"$CHICAGO$\"\r\nRevision=1\r\n[Privilege Rights]\r\nSeBackupPrivilege = *S-1-5-32-544,*S-1-5-32-551\r\n"),
        )
        .unwrap();
        gpo
    }

    /// A domain controller of corp.local that is also a global catalog: it holds a partial
    /// copy of child.corp.local, whose default GPOs have the same GUIDs as corp.local's.
    #[test]
    fn global_catalog_copies_and_default_gpo_guids() {
        use resolve::tests::{Builder, CHILD_SID, DDP, entry};
        const DDCP: &str = "6AC1786C-016F-11D2-945F-00C04fB984F9";
        const DDCP_EXTENSIONS: &str =
            "[{827D319E-6EAC-11D2-A4EA-00C04F79F83A}{803E14A0-B4FB-11D0-A0D0-00A0C90F574B}]";
        const DDP_EXTENSIONS: &str = "[{35378EAC-683F-11D2-A89A-00C04FBBCFA2}{53D6AB1B-2488-11D1-A28C-00C04FB94F17}][{827D319E-6EAC-11D2-A4EA-00C04F79F83A}{803E14A0-B4FB-11D0-A0D0-00A0C90F574B}][{B1BE8D72-6EAC-11D2-A4EA-00C04F79F83A}{53D6AB1B-2488-11D1-A28C-00C04FB94F17}]";

        let mut b = Builder::new();
        let child = b.domain(1, "child", "child.corp.local", CHILD_SID, true);
        // the global catalog's copies come first; their extension lists aren't replicated
        b.gpo_in(child, DDP, "Default Domain Policy", 5);
        b.gpo_in(child, DDCP, "Default Domain Controllers Policy", 2);
        let ddp = b.gpo(DDP, "Default Domain Policy", 3);
        let ddcp = b.gpo(DDCP, "Default Domain Controllers Policy", 1);
        b.dir.gpos[ddp].machine_extensions = Some(DDP_EXTENSIONS.into());
        b.dir.gpos[ddcp].machine_extensions = Some(DDCP_EXTENSIONS.into());
        let dcs = b.ou(1, "Domain Controllers");
        b.computer(dcs, "DC1", 1000);
        let desktops = b.ou(1, "Desktops");
        b.computer(desktops, "PC1", 1001);
        b.link(1, &entry(DDP, 0), None);
        b.link(dcs, &entry(DDCP, 0), None);
        b.link(
            child,
            &format!("[LDAP://cn={{{DDP}}},cn=policies,cn=system,DC=child,DC=corp,DC=local;0]"),
            None,
        );

        let root = tempfile::tempdir().unwrap();
        let policies = root.path().join("SYSVOL/domain/Policies");
        let mut folders = vec![
            sysvol::read_folder(
                &default_gpo_folder(&policies, DDP, 3),
                &guid_key(DDP),
                "SYSVOL",
                "",
                &crate::image_metadata::SourceTimes::load(None).unwrap(),
            ),
            sysvol::read_folder(
                &default_gpo_folder(&policies, DDCP, 1),
                &guid_key(DDCP),
                "SYSVOL",
                "",
                &crate::image_metadata::SourceTimes::load(None).unwrap(),
            ),
        ];
        // the Group Policy cache of a child.corp.local computer
        let cache = root
            .path()
            .join("PC9/Windows/System32/GroupPolicy/DataStore/0/sysvol/child.corp.local/Policies");
        folders.push(sysvol::read_folder(
            &default_gpo_folder(&cache, DDP, 5),
            &guid_key(DDP),
            "GP cache on PC9",
            "PC9",
            &crate::image_metadata::SourceTimes::load(None).unwrap(),
        ));
        assert!(folders.iter().all(|f| f.problems.is_empty()));

        let machine = |dn: &str| hosts::Scope {
            scope: "Machine".into(),
            dn: Some(dn.into()),
            ..hosts::Scope::default()
        };
        let state = |domain: &str, key: &str, version: u32| hosts::Applied {
            scope: "Machine".into(),
            list: "State".into(),
            domain: domain.into(),
            key: guid_key(key),
            gpo: format!("{{{key}}}"),
            version: Some(version),
            access_denied: Some(false),
            ..hosts::Applied::default()
        };
        let index = HostIndex {
            hosts: vec![
                hosts::Host {
                    computer: "PC1".into(),
                    scopes: vec![machine("CN=PC1,OU=Desktops,DC=corp,DC=local")],
                    applied: vec![state("corp.local", DDP, 0xffff_0003)],
                    ..hosts::Host::default()
                },
                hosts::Host {
                    computer: "PC9".into(),
                    scopes: vec![machine("CN=PC9,OU=Desktops,DC=child,DC=corp,DC=local")],
                    applied: vec![
                        state("child.corp.local", DDP, 0xffff_0005),
                        // no domain recorded: the computer's own
                        state("", "99999999-9999-9999-9999-999999999999", 0xffff_0001),
                    ],
                    ..hosts::Host::default()
                },
            ],
        };

        let out = root.path().join("out");
        std::fs::create_dir(&out).unwrap();
        let db = Database {
            dir: &b.dir,
            header: None,
            logs: &[],
            replay: &Replay::NotNeeded,
            logs_named_by: None,
            shown: "ntds.dit".into(),
        };
        let mut summary = Summary::default();
        write_report(
            &db,
            &folders,
            &index,
            Some(&out),
            &GpoAnalysisOptions::default(),
            &mut summary,
        )
        .unwrap();

        let gpos = read_table(&out, "GPOs");
        let gpo = |domain: &str, guid: &str| {
            gpos.iter()
                .find(|r| r["Domain"] == domain && r["GUID"] == format!("{{{guid}}}"))
                .unwrap()
                .clone()
        };
        // this domain's GPOs are matched with their own folders, not the copies' GUIDs
        let own = gpo("corp.local", DDCP);
        assert_eq!(own["PartialReplica"], "false");
        assert_eq!(own["SysvolVersion"], "1");
        assert_eq!(own["VersionMismatch"], "No");
        assert_eq!(own["UnregisteredExtensions"], "");
        assert!(
            !own["Tags"].contains("UnregisteredExtension"),
            "{}",
            own["Tags"]
        );
        assert_eq!(own["AffectedComputers"], "1");
        let own = gpo("corp.local", DDP);
        assert_eq!(own["UnregisteredExtensions"], "");
        assert_eq!(own["Tags"], "");
        assert_eq!(own["CacheVersions"], "", "the cache is child.corp.local's");
        assert_eq!(own["HostsApplied"], "1");
        assert_eq!(own["HostsNotListed"], "0", "PC9 is in another domain");
        assert_eq!(own["HostVersions"], "PC1=3");
        // the global catalog's copies: listed, not compared
        for guid in [DDP, DDCP] {
            let copy = gpo("child.corp.local", guid);
            assert_eq!(copy["PartialReplica"], "true");
            assert_eq!(copy["Tags"], "PartialReplica");
            assert_eq!(copy["SysvolFolder"], "");
            assert_eq!(copy["SysvolCopies"], "");
            assert_eq!(copy["UnregisteredExtensions"], "");
            assert_eq!(copy["AffectedUsers"], "");
            assert_eq!(copy["HostsApplied"], "");
        }

        let orphans = read_table(&out, "Orphans");
        assert!(orphans.is_empty(), "{orphans:?}");

        let applied = read_table(&out, "AppliedOnHosts");
        let on = |host: &str, guid: &str| {
            applied
                .iter()
                .find(|r| r["Host"] == host && r["GPO-GUID"] == format!("{{{guid}}}"))
                .unwrap()
                .clone()
        };
        let pc1 = on("PC1", DDP);
        assert_eq!(
            (pc1["Domain"].as_str(), pc1["InAD"].as_str()),
            ("corp.local", "Yes")
        );
        assert_eq!(pc1["VersionStatus"], "Same as AD");
        for guid in [DDP, "99999999-9999-9999-9999-999999999999"] {
            let pc9 = on("PC9", guid);
            assert_eq!(pc9["Domain"], "child.corp.local");
            assert_eq!(pc9["InAD"], "Other domain (not analyzed)");
            assert_eq!(pc9["AD-Version"], "");
        }

        let links = read_table(&out, "Links");
        let child_link = links
            .iter()
            .find(|r| r["ContainerDN"] == "DC=child,DC=corp,DC=local")
            .unwrap();
        assert_eq!(child_link["ContainerType"], "Domain");
        assert_eq!(child_link["PartialReplica"], "true");
        assert_eq!(child_link["Target"], "GPO");
        assert!(child_link["Applies"].starts_with("Not analyzed"));
        let own_link = links
            .iter()
            .find(|r| r["ContainerDN"] == "DC=corp,DC=local")
            .unwrap();
        assert_eq!(own_link["PartialReplica"], "false");
        assert_eq!(own_link["Applies"], "Yes");

        let affected = read_table(&out, "Affected");
        let pc1 = affected
            .iter()
            .find(|r| r["AccountName"] == "PC1$" && r["GPO-GUID"] == format!("{{{DDP}}}"))
            .unwrap();
        assert_eq!(pc1["HostEvidence"], "Confirmed applied");
        assert_eq!(summary.orphaned_links, 0);
    }

    #[test]
    fn sysvol_follows_the_registered_database_in_a_velociraptor_collection() {
        use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
        let case = tempfile::tempdir().unwrap();
        let evidence = case.path().canonicalize().unwrap();
        let collection = evidence.join("DC01-collection");
        let system = collection.join("uploads/auto/C%3A");
        let config = system.join("Windows/System32/config");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(
            collection.join("client_info.json"),
            r#"{"hostname":"DC01"}"#,
        )
        .unwrap();
        let mut tree = Node::default();
        tree.number("Select", "Current", 1);
        tree.text(
            r"ControlSet001\Services\NTDS\Parameters",
            "DSA Database file",
            r"D:\Directory\ntds.dit",
        );
        std::fs::write(config.join("SYSTEM"), Builder::new().hive(&tree, "SYSTEM")).unwrap();
        let stale = system.join("Windows/NTDS/ntds.dit");
        let live = collection.join("uploads/auto/D%3A/Directory/ntds.dit");
        for db in [&stale, &live] {
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            std::fs::write(db, b"database").unwrap();
        }
        let databases = vec![stale, live];
        let roots: HashSet<PathBuf> = crate::auto_parse::evidence_roots(&evidence, 10)
            .unwrap()
            .into_iter()
            .map(|r| r.canonicalize().unwrap())
            .collect();
        // The computer is found at the collection root, above its volume folders.
        assert_eq!(roots, HashSet::from([collection.clone()]));
        let registered = registered_controllers(&databases);
        let sysvol =
            system.join("Windows/SYSVOL/domain/Policies/{31B2F340-016D-11D2-945F-00C04FB984F9}");
        assert_eq!(
            sysvol_controller(&sysvol, &databases, &roots, &registered),
            Some(1)
        );
    }
}
