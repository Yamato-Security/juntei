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

//! `parse-file notepad-tabs`: the session files of Windows 11 Notepad, in
//! `%LOCALAPPDATA%\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState`:
//!
//! - `TabState\<GUID>.bin`: one tab. A file tab has the file's path, its size and last write
//!   time as Notepad last read or saved it, a SHA-256 (zeros in current versions), the encoding
//!   and line endings; an untitled tab has none of these. Then the selection, the settings
//!   (word wrap, right to left, show Unicode control characters, Markdown formatting), the text
//!   with CR line breaks, an unsaved flag and a CRC32. Edits Notepad has not yet written into
//!   the text follow as chunks (position, characters deleted, characters added, each with its own
//!   CRC32). Since 2024, a file tab without unsaved changes keeps no text, size or time.
//! - `TabState\<GUID>.0.bin` and `.1.bin`: the tab's newer selection and settings, written when
//!   Notepad closes, with the size of the tab file they belong to.
//! - `WindowState\<GUID>.0.bin` and `.1.bin`: one window's tab order (the tabs' GUIDs), active
//!   tab and position. The copy with the higher sequence number is current; the other one is the
//!   state before the last change, and can still name a tab that was closed since.
//!
//! Every file starts with `NP` and a sequence number; numbers are unsigned LEB128, text is
//! UTF-16LE counted in characters and CRC32s are stored big-endian. The format follows ogmini's
//! Notepad-State-Library and AbdulRhman Alfaifi's notepad_parser, checked against files written
//! by Notepad 11.2609 on a lab VM.
//!
//! One record per tab file (with its newest state file and its window position) and one per
//! WindowState file.

use crate::cli::{NotepadTabsOptions, NotepadTabsOutputType};
use crate::color::JunteiColor;
use crate::lnk::filetime;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, hex_lower, p, p_label};
use indicatif::ProgressBar;
use serde_json::{Map, Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Files that could not be read are printed up to this many; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Tabs listed in the summary.
const MAX_PRINTED_VALUES: usize = 10;
/// Larger files are not read: Notepad keeps a whole tab's text in its tab file, so a tab file
/// can be large, but not this large.
const MAX_FILE_SIZE: u64 = 128 * 1024 * 1024;
/// Replaying edit chunks moves text in a gap buffer: past this many characters moved, the
/// remaining chunks are counted but not applied (crafted files could otherwise take hours).
const MAX_REPLAY_WORK: u64 = 1 << 30;
/// `DeletedText` keeps at most this many characters.
const MAX_DELETED_TEXT: usize = 65_536;
/// Characters of a tab's text shown in the summary.
const SUMMARY_TEXT: usize = 60;
const MAGIC: &[u8] = b"NP";
const PACKAGE_PREFIX: &str = "Microsoft.WindowsNotepad_";

// --- finding the files --------------------------------------------------------------------------

fn named(path: &Path, name: &str) -> bool {
    path.file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name))
}

/// A GUID in its usual text form, `8-4-4-4-12` hexadecimal digits.
fn is_guid(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => *b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

/// The GUID (lower case) and the slot of a name Notepad gives its files: `<GUID>.bin` (no slot),
/// `<GUID>.0.bin` or `<GUID>.1.bin`.
fn split_name(name: &str) -> Option<(String, Option<u8>)> {
    let stem = name
        .get(name.len().checked_sub(4)?..)
        .filter(|ext| ext.eq_ignore_ascii_case(".bin"))
        .map(|_| &name[..name.len() - 4])?;
    let (guid, slot) = match stem.as_bytes() {
        [.., b'.', b'0'] => (&stem[..stem.len() - 2], Some(0)),
        [.., b'.', b'1'] => (&stem[..stem.len() - 2], Some(1)),
        _ => (stem, None),
    };
    is_guid(guid).then(|| (guid.to_ascii_lowercase(), slot))
}

/// The files `-d`, `auto-parse` and disk-image staging select: a file named after a GUID with
/// `.bin`, `.0.bin` or `.1.bin` in a `TabState` or `WindowState` folder.
pub(crate) fn is_state_path(path: &Path) -> bool {
    path.parent()
        .is_some_and(|folder| named(folder, "TabState") || named(folder, "WindowState"))
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(split_name)
            .is_some()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Folder {
    Tab,
    Window,
    /// A file given with `-f` outside both folders, until its content says which it is.
    Other,
}

/// One file to read.
#[derive(Clone)]
struct Input {
    path: PathBuf,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the
    /// folder and name of a file given with `-f`. Never an absolute path.
    shown: String,
    /// The tab's or window's GUID, from the file name when Notepad named it.
    guid: Option<String>,
    slot: Option<u8>,
    folder: Folder,
    /// Found by the directory walk (or beside a file given with `-f`): links are not followed.
    paired: bool,
}

/// The tab, state and window files of one `LocalState` folder.
#[derive(Default)]
struct Group {
    user: String,
    user_source: &'static str,
    /// `<GUID>.bin` files by GUID; several only when names differ in case.
    tabs: BTreeMap<String, Vec<Input>>,
    /// `<GUID>.0.bin` and `<GUID>.1.bin` of the TabState folder, by GUID.
    states: BTreeMap<String, Vec<Input>>,
    windows: BTreeMap<String, Vec<Input>>,
    /// The TabState folder was listed, so a GUID without a tab file really has none here.
    tab_folder_read: bool,
}

impl Group {
    fn inputs(&self) -> impl Iterator<Item = &Input> {
        self.tabs
            .values()
            .chain(self.states.values())
            .chain(self.windows.values())
            .flatten()
    }

    /// File it by its folder and name. A file of another name (given with `-f`) has no GUID and
    /// is filed under an empty one.
    fn add(&mut self, input: Input) {
        let guid = input.guid.clone().unwrap_or_default();
        match (input.folder, input.slot) {
            (Folder::Window, _) => self.windows.entry(guid).or_default().push(input),
            (Folder::Tab, Some(_)) => self.states.entry(guid).or_default().push(input),
            _ => self.tabs.entry(guid).or_default().push(input),
        }
    }
}

/// The profile folder above `AppData\Local\Packages\Microsoft.WindowsNotepad_*\LocalState\
/// <TabState|WindowState>\<file>`, or above the package folder when a collector kept only that.
fn profile_user(parts: &[String]) -> Option<String> {
    let folders = parts.split_last()?.1;
    let package = folders.iter().rposition(|name| {
        name.len() > PACKAGE_PREFIX.len()
            && name
                .get(..PACKAGE_PREFIX.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(PACKAGE_PREFIX))
    })?;
    match &folders[..package] {
        [.., user, data, local, packages]
            if data.eq_ignore_ascii_case("AppData")
                && local.eq_ignore_ascii_case("Local")
                && packages.eq_ignore_ascii_case("Packages") =>
        {
            Some(user.clone())
        }
        _ => None,
    }
}

/// The user from the path below the input directory, else from the absolute path, read only
/// from the folders Windows keeps the files in, so that none of the analyst's own folders is
/// taken for a user.
fn user_of(path: &Path, relative: &[String]) -> (String, &'static str) {
    let absolute = parts(&std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()));
    profile_user(relative)
        .or_else(|| {
            crate::browser::path_user(&relative.iter().collect::<PathBuf>())
                .filter(|user| !user.is_empty())
        })
        .or_else(|| profile_user(&absolute))
        .map_or((String::new(), ""), |user| (user, "ProfilePath"))
}

/// The folder a TabState or WindowState folder is in (normally `LocalState`).
fn group_key(path: &Path) -> PathBuf {
    path.parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn input_under(root: &Path, path: PathBuf, paired: bool) -> Input {
    let relative = parts(path.strip_prefix(root).unwrap_or(&path));
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(split_name);
    let folder = match path.parent() {
        Some(f) if named(f, "WindowState") => Folder::Window,
        Some(f) if named(f, "TabState") => Folder::Tab,
        _ => Folder::Other,
    };
    let (guid, slot) = name.map_or((None, None), |(g, s)| (Some(g), s));
    Input {
        shown: relative.join("/"),
        path,
        guid,
        slot,
        folder,
        paired,
    }
}

/// Every TabState and WindowState file below `dir`, by `LocalState` folder. Links to folders
/// are not followed.
fn find_groups(dir: &Path) -> Vec<Group> {
    let mut groups = BTreeMap::<PathBuf, Group>::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = d.read_dir() else {
            continue;
        };
        if named(&d, "TabState") {
            let key = d.parent().map(Path::to_path_buf).unwrap_or_default();
            groups.entry(key).or_default().tab_folder_read = true;
        }
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                stack.push(path);
            } else if is_state_path(&path) {
                groups
                    .entry(group_key(&path))
                    .or_default()
                    .add(input_under(dir, path, true));
            }
        }
    }
    groups
        .into_iter()
        .filter(|(_, group)| group.inputs().next().is_some())
        .map(|(_, mut group)| {
            // read_dir order differs between file systems.
            for list in group
                .tabs
                .values_mut()
                .chain(group.states.values_mut())
                .chain(group.windows.values_mut())
            {
                list.sort_by(|a, b| a.path.cmp(&b.path));
            }
            let first = group.inputs().next().map(|input| input.path.clone());
            if let Some(first) = first {
                let relative = parts(first.strip_prefix(dir).unwrap_or(&first));
                (group.user, group.user_source) = user_of(&first, &relative);
            }
            group
        })
        .collect()
}

/// A file given with `-f`, with the other files of its tab or window beside it (named after the
/// same GUID). Outside the TabState and WindowState folders, a file's content says what it is.
fn given_group(path: &Path) -> Group {
    let folder = path.parent().unwrap_or(Path::new(""));
    // Show the TabState or WindowState folder with the name.
    let base = if named(folder, "TabState") || named(folder, "WindowState") {
        folder.parent().unwrap_or(folder)
    } else {
        folder
    };
    let classify = |mut input: Input| {
        if input.folder == Folder::Other {
            match read_file(&input.path, input.paired)
                .ok()
                .and_then(|d| sniff(&d))
            {
                Some(Folder::Window) => input.folder = Folder::Window,
                Some(_) => {
                    input.folder = Folder::Tab;
                    input.slot = input.slot.or(Some(0));
                }
                None => {
                    input.folder = Folder::Tab;
                    input.slot = None;
                }
            }
        }
        input
    };
    let mut group = Group::default();
    let given = classify(input_under(base, path.to_path_buf(), false));
    let mut siblings_found = Vec::new();
    if let Some(guid) = &given.guid {
        let siblings = folder
            .read_dir()
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|p| p != path)
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .and_then(split_name)
                    .is_some_and(|(g, _)| &g == guid)
            });
        for sibling in siblings {
            let sibling = classify(input_under(base, sibling, true));
            // A tab's files, or a window's copies: not a window copy beside a tab file.
            if (sibling.folder == Folder::Window) == (given.folder == Folder::Window) {
                siblings_found.push(sibling);
            }
        }
    }
    siblings_found.push(given);
    siblings_found.sort_by(|a, b| a.path.cmp(&b.path));
    for input in siblings_found {
        group.add(input);
    }
    (group.user, group.user_source) = user_of(path, &[]);
    group
}

// --- reading ------------------------------------------------------------------------------------

/// A file's bytes, refused past [`MAX_FILE_SIZE`]. A paired file that is a link is refused: a copy
/// of the folders must not make the command read a file elsewhere.
fn read_file(path: &Path, paired: bool) -> io::Result<Vec<u8>> {
    let meta = if paired {
        path.symlink_metadata()?
    } else {
        path.metadata()?
    };
    if meta.is_symlink() {
        return Err(io::Error::other("symbolic links are not followed"));
    }
    if !meta.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    if meta.len() > MAX_FILE_SIZE {
        return Err(io::Error::other(format!(
            "too large for a Notepad state file ({} bytes)",
            meta.len()
        )));
    }
    let mut data = Vec::with_capacity(meta.len() as usize);
    File::open(path)?
        .take(MAX_FILE_SIZE + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 > MAX_FILE_SIZE {
        return Err(io::Error::other("grew beyond the size limit while reading"));
    }
    Ok(data)
}

/// The values of a file, read in order; every error says what was being read and where.
struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos }
    }

    fn left(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn cut(&self, what: &str) -> String {
        format!("The file ends inside {what} (offset {})", self.pos)
    }

    fn u8(&mut self, what: &str) -> Result<u8, String> {
        let value = *self.data.get(self.pos).ok_or_else(|| self.cut(what))?;
        self.pos += 1;
        Ok(value)
    }

    /// An unsigned LEB128 number of at most 64 bits.
    fn leb(&mut self, what: &str) -> Result<u64, String> {
        let start = self.pos;
        let mut value = 0u64;
        for shift in (0..70).step_by(7) {
            let Some(&byte) = self.data.get(self.pos) else {
                self.pos = start;
                return Err(self.cut(what));
            };
            self.pos += 1;
            let bits = u64::from(byte & 0x7F);
            if shift == 63 && bits > 1 || shift > 63 && bits != 0 {
                self.pos = start;
                return Err(format!("{} (offset {start}) is too large", capital(what)));
            }
            value |= bits.checked_shl(shift).unwrap_or(0);
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        self.pos = start;
        Err(format!("{} (offset {start}) is too long", capital(what)))
    }

    fn bytes(&mut self, n: usize, what: &str) -> Result<&'a [u8], String> {
        if n > self.left() {
            return Err(self.cut(what));
        }
        let bytes = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(bytes)
    }

    /// `chars` UTF-16 code units; as many as there are when the file ends first (`Err` holds them).
    fn units(&mut self, chars: u64, what: &str) -> Result<Vec<u16>, (Vec<u16>, String)> {
        let whole = (self.left() / 2) as u64;
        let n = chars.min(whole) as usize;
        let units: Vec<u16> = self.data[self.pos..self.pos + n * 2]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        self.pos += n * 2;
        if (n as u64) < chars {
            let message = format!(
                "The file ends inside {what} (offset {}): {n} of {chars} characters were read",
                self.pos
            );
            return Err((units, message));
        }
        Ok(units)
    }
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = flate2::Crc::new();
    crc.update(data);
    crc.sum()
}

/// The stored CRC32 (big-endian) after `data[start..cursor]`, and whether it matches. `None`
/// when the file ends first.
fn check_crc(c: &mut Cursor, start: usize, what: &str) -> Result<bool, String> {
    let end = c.pos;
    let stored = c.bytes(4, &format!("the CRC32 of {what}"))?;
    Ok(
        u32::from_be_bytes([stored[0], stored[1], stored[2], stored[3]])
            == crc32(&c.data[start..end]),
    )
}

/// Settings stored in tab and state files.
#[derive(Clone, Debug, Default, PartialEq)]
struct Config {
    word_wrap: u8,
    right_to_left: u8,
    show_unicode: u8,
    /// Bytes added by later versions: two (spelling and autocorrect, ogmini thinks), and since
    /// 2025 a third for Markdown formatting.
    options: Vec<u8>,
}

fn read_config(c: &mut Cursor) -> Result<Config, String> {
    let word_wrap = c.u8("the word wrap setting")?;
    let right_to_left = c.u8("the right-to-left setting")?;
    let show_unicode = c.u8("the show-Unicode setting")?;
    let count = c.leb("the number of options")?;
    let options = c
        .bytes(
            usize::try_from(count).unwrap_or(usize::MAX),
            "the option bytes",
        )?
        .to_vec();
    Ok(Config {
        word_wrap,
        right_to_left,
        show_unicode,
        options,
    })
}

// --- tab files ----------------------------------------------------------------------------------

/// A tab file as read, with its text rebuilt.
#[derive(Debug, Default)]
struct Tab {
    size: usize,
    kind: Option<u64>,
    path: Option<String>,
    saved_size: Option<u64>,
    encoding: Option<u8>,
    line_endings: Option<u8>,
    modified: Option<u64>,
    sha256: Option<Vec<u8>>,
    selection: Option<(u64, u64)>,
    config: Option<Config>,
    unsaved: Option<u8>,
    /// The text with the edit chunks applied (the stored text when there are none).
    text: Option<Vec<u16>>,
    /// The text was read (it may be empty); kept after [`Record::decode`] takes it.
    has_text: bool,
    chunks: usize,
    bad_chunks: Vec<usize>,
    deleted: Vec<Vec<u16>>,
    problems: Vec<String>,
}

/// A gap buffer: edits close to each other cost little, edits far apart cost a move of the text
/// between them. `work` counts the characters moved.
struct GapBuffer {
    buf: Vec<u16>,
    gap: usize,
    end: usize,
    work: u64,
}

impl GapBuffer {
    fn new(text: Vec<u16>) -> Self {
        let gap = text.len();
        let mut buf = text;
        let end = buf.len() + 1024;
        buf.resize(end, 0);
        Self {
            buf,
            gap,
            end,
            work: 0,
        }
    }

    fn len(&self) -> usize {
        self.buf.len() - (self.end - self.gap)
    }

    fn move_gap(&mut self, pos: usize) {
        if pos < self.gap {
            let n = self.gap - pos;
            self.buf.copy_within(pos..self.gap, self.end - n);
            self.gap = pos;
            self.end -= n;
            self.work += n as u64;
        } else if pos > self.gap {
            let n = pos - self.gap;
            self.buf.copy_within(self.end..self.end + n, self.gap);
            self.gap += n;
            self.end += n;
            self.work += n as u64;
        }
    }

    fn delete(&mut self, pos: usize, n: usize) -> Vec<u16> {
        self.move_gap(pos);
        let deleted = self.buf[self.end..self.end + n].to_vec();
        self.end += n;
        deleted
    }

    fn insert(&mut self, pos: usize, text: &[u16]) {
        self.move_gap(pos);
        if self.end - self.gap < text.len() {
            // A new gap, at least as large as the text and half the content.
            let content = self.len();
            let gap = text.len().max(content / 2).max(1024);
            let mut buf = Vec::with_capacity(content + gap);
            buf.extend_from_slice(&self.buf[..self.gap]);
            buf.resize(self.gap + gap, 0);
            buf.extend_from_slice(&self.buf[self.end..]);
            self.end = self.gap + gap;
            self.work += content as u64;
            self.buf = buf;
        }
        self.buf[self.gap..self.gap + text.len()].copy_from_slice(text);
        self.gap += text.len();
    }

    fn into_vec(mut self) -> Vec<u16> {
        self.buf.drain(self.gap..self.end);
        self.buf
    }
}

/// Deleted text, in runs: a backspace or delete right after another one at the same place
/// extends its run.
#[derive(Default)]
struct Deleted {
    runs: Vec<Vec<u16>>,
    /// Where the last pure deletion left the cursor.
    last: Option<usize>,
    total: usize,
    cut: bool,
}

impl Deleted {
    fn add(&mut self, pos: usize, mut text: Vec<u16>, pure: bool) {
        if text.is_empty() {
            if !pure {
                // An insertion ends the run.
                self.last = None;
            }
            return;
        }
        let room = MAX_DELETED_TEXT.saturating_sub(self.total);
        if room == 0 {
            self.cut = true;
            return;
        }
        if text.len() > room {
            text.truncate(room);
            self.cut = true;
        }
        self.total += text.len();
        let len = text.len();
        match (self.last, self.runs.last_mut()) {
            // Backspace: the characters before the last ones deleted.
            (Some(last), Some(run)) if pure && pos + len == last => {
                text.extend_from_slice(run);
                *run = text;
            }
            // Delete: the characters after them.
            (Some(last), Some(run)) if pure && pos == last => run.extend(text),
            _ => self.runs.push(text),
        }
        self.last = pure.then_some(pos);
    }
}

fn parse_tab(data: &[u8]) -> Tab {
    let mut tab = Tab {
        size: data.len(),
        ..Default::default()
    };
    if let Err(problem) = read_tab(data, &mut tab) {
        tab.problems.push(problem);
    }
    tab
}

fn read_tab(data: &[u8], tab: &mut Tab) -> Result<(), String> {
    let mut c = Cursor::new(data, MAGIC.len());
    c.leb("the sequence number")?;
    let start = c.pos;
    let kind = c.leb("the tab type")?;
    tab.kind = Some(kind);
    match kind {
        1 => {
            let length = c.leb("the path length")?;
            let path = c.units(length, "the path");
            let (Ok(units) | Err((units, _))) = &path;
            tab.path = Some(decode_utf16(units, &mut tab.problems, "The file path"));
            path.map_err(|(_, message)| message)?;
            tab.saved_size = Some(c.leb("the file size")?);
            tab.encoding = Some(c.u8("the encoding")?);
            tab.line_endings = Some(c.u8("the line endings")?);
            tab.modified = Some(c.leb("the file time")?);
            tab.sha256 = Some(c.bytes(32, "the SHA-256")?.to_vec());
            c.bytes(2, "the bytes after the SHA-256")?;
        }
        0 => {
            c.u8("the byte after the tab type")?;
        }
        _ => return Err(format!("Unknown tab type {kind}")),
    }
    let selection_start = c.leb("the selection start")?;
    let selection_end = c.leb("the selection end")?;
    tab.selection = Some((selection_start, selection_end));
    tab.config = Some(read_config(&mut c)?);
    let length = c.leb("the text length")?;
    let text = match c.units(length, "the text") {
        Ok(text) => text,
        Err((text, message)) => {
            tab.text = Some(text);
            return Err(message);
        }
    };
    tab.text = Some(text);
    tab.unsaved = Some(c.u8("the unsaved flag")?);
    if !check_crc(&mut c, start, "the tab")? {
        tab.problems
            .push("The tab fails its CRC32 check; its values may be damaged".into());
    }
    replay(&mut c, tab);
    Ok(())
}

/// Apply the edit chunks after the text, in order.
fn replay(c: &mut Cursor, tab: &mut Tab) {
    let mut buffer = GapBuffer::new(tab.text.take().unwrap_or_default());
    let mut deleted = Deleted::default();
    let mut clamped = 0usize;
    let mut stopped_at = None;
    while c.left() > 0 {
        let start = c.pos;
        let number = tab.chunks + 1;
        let head = (|| -> Result<(u64, u64, u64), String> {
            Ok((
                c.leb("an edit chunk's position")?,
                c.leb("an edit chunk's deletion count")?,
                c.leb("an edit chunk's insertion count")?,
            ))
        })();
        let (pos, remove, add) = match head {
            Ok(values) => values,
            Err(problem) => {
                tab.problems.push(format!("Edit chunk {number}: {problem}"));
                break;
            }
        };
        tab.chunks += 1;
        let (text, cut) = match c.units(add, "an edit chunk's text") {
            Ok(text) => (text, None),
            Err((text, problem)) => (text, Some(problem)),
        };
        let crc = if cut.is_none() {
            check_crc(c, start, "an edit chunk")
        } else {
            Err(String::new())
        };
        if stopped_at.is_none() && buffer.work > MAX_REPLAY_WORK {
            stopped_at = Some(number);
        }
        if stopped_at.is_none() {
            let len = buffer.len();
            let at = usize::try_from(pos).unwrap_or(usize::MAX).min(len);
            let count = usize::try_from(remove).unwrap_or(usize::MAX).min(len - at);
            if at as u64 != pos || count as u64 != remove {
                clamped += 1;
            }
            let removed = if count > 0 {
                buffer.delete(at, count)
            } else {
                Vec::new()
            };
            deleted.add(at, removed, text.is_empty());
            if !text.is_empty() {
                buffer.insert(at, &text);
            }
        }
        match (cut, crc) {
            (Some(problem), _) => {
                tab.problems.push(format!(
                    "Edit chunk {number} is cut off: {problem}; its readable part is applied"
                ));
                break;
            }
            (None, Ok(true)) => {}
            (None, Ok(false)) => tab.bad_chunks.push(number),
            (None, Err(problem)) => {
                tab.problems.push(format!(
                    "Edit chunk {number} has no CRC32: {problem}; it is applied"
                ));
                break;
            }
        }
    }
    if !tab.bad_chunks.is_empty() {
        let list: Vec<String> = tab
            .bad_chunks
            .iter()
            .take(10)
            .map(usize::to_string)
            .collect();
        tab.problems.push(format!(
            "Edit chunks that fail their CRC32 check: {} of {} (chunk {}{}); they are applied",
            fmt_num(tab.bad_chunks.len()),
            fmt_num(tab.chunks),
            list.join(", "),
            if tab.bad_chunks.len() > 10 {
                ", …"
            } else {
                ""
            }
        ));
    }
    if clamped > 0 {
        tab.problems.push(format!(
            "Edit chunks that point past the end of the text: {}; they are applied at the end",
            fmt_num(clamped)
        ));
    }
    if let Some(number) = stopped_at {
        tab.problems.push(format!(
            "Replaying stopped at edit chunk {number} of {}: too much text to move; the text is \
             shown as it was before that chunk",
            fmt_num(tab.chunks)
        ));
    }
    if deleted.cut {
        tab.problems.push(format!(
            "DeletedText holds only the first {} deleted characters",
            fmt_num(MAX_DELETED_TEXT)
        ));
    }
    tab.deleted = deleted.runs;
    tab.text = Some(buffer.into_vec());
}

// --- state and window files ---------------------------------------------------------------------

/// A tab's `.0.bin` or `.1.bin` file.
#[derive(Debug, Default)]
struct State {
    sequence: Option<u64>,
    tab_size: Option<u64>,
    selection: Option<(u64, u64)>,
    config: Option<Config>,
    crc_ok: bool,
    problems: Vec<String>,
}

fn parse_state(data: &[u8]) -> State {
    let mut state = State::default();
    if let Err(problem) = read_state(data, &mut state) {
        state.problems.push(problem);
    }
    state
}

fn read_state(data: &[u8], state: &mut State) -> Result<(), String> {
    let mut c = Cursor::new(data, MAGIC.len());
    state.sequence = Some(c.leb("the sequence number")?);
    let size = c.leb("the size")?;
    let body = c.pos;
    c.u8("the byte after the size")?;
    state.tab_size = Some(c.leb("the tab file's size")?);
    let selection_start = c.leb("the selection start")?;
    let selection_end = c.leb("the selection end")?;
    state.selection = Some((selection_start, selection_end));
    state.config = Some(read_config(&mut c)?);
    if (c.pos - body) as u64 != size {
        state.problems.push(format!(
            "The size field says {size} bytes; the values take {}",
            c.pos - body
        ));
    }
    state.crc_ok = check_crc(&mut c, MAGIC.len(), "the state file")?;
    if !state.crc_ok {
        state.problems.push("The CRC32 check fails".into());
    }
    if c.left() > 0 {
        state
            .problems
            .push(format!("{} bytes follow the CRC32", fmt_num(c.left())));
    }
    Ok(())
}

/// A WindowState file.
#[derive(Debug, Default)]
struct Window {
    sequence: Option<u64>,
    tabs: Vec<String>,
    active: Option<u64>,
    /// Left, top, right, bottom, width and height.
    rect: Option<[i32; 6]>,
    crc_ok: bool,
    complete: bool,
    /// Bytes after the CRC32, when the file was read to it.
    slack: Option<usize>,
    problems: Vec<String>,
}

fn parse_window(data: &[u8]) -> Window {
    let mut window = Window::default();
    if let Err(problem) = read_window(data, &mut window) {
        window.problems.push(problem);
    }
    window
}

fn guid_text(bytes: &[u8]) -> String {
    let d1 = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let d2 = u16::from_le_bytes([bytes[4], bytes[5]]);
    let d3 = u16::from_le_bytes([bytes[6], bytes[7]]);
    format!(
        "{d1:08x}-{d2:04x}-{d3:04x}-{}-{}",
        hex_lower(&bytes[8..10]),
        hex_lower(&bytes[10..16])
    )
}

fn read_window(data: &[u8], window: &mut Window) -> Result<(), String> {
    let mut c = Cursor::new(data, MAGIC.len());
    window.sequence = Some(c.leb("the sequence number")?);
    let size = c.leb("the size")?;
    let body = c.pos;
    c.u8("the byte after the size")?;
    let count = c.leb("the number of tabs")?;
    let fit = (c.left() / 16) as u64;
    for _ in 0..count.min(fit) {
        window.tabs.push(guid_text(c.bytes(16, "a tab ID")?));
    }
    if count > fit {
        return Err(format!(
            "The file holds {} of the {count} tab IDs it lists",
            fmt_num(window.tabs.len())
        ));
    }
    window.active = Some(c.leb("the active tab")?);
    let mut rect = [0i32; 6];
    for value in &mut rect {
        let bytes = c.bytes(4, "the window position")?;
        *value = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    }
    window.rect = Some(rect);
    c.u8("the byte after the window position")?;
    if (c.pos - body) as u64 != size {
        window.problems.push(format!(
            "The size field says {size} bytes; the values take {}",
            c.pos - body
        ));
    }
    window.crc_ok = check_crc(&mut c, MAGIC.len(), "the window file")?;
    if !window.crc_ok {
        window
            .problems
            .push("The window file fails its CRC32 check; its values may be damaged".into());
    }
    window.complete = true;
    window.slack = Some(c.left());
    if let Some(active) = window.active
        && active >= window.tabs.len() as u64
    {
        window.problems.push(format!(
            "The active tab index {active} is outside the list of {} tabs",
            window.tabs.len()
        ));
    }
    Ok(())
}

/// What a file of another name holds: a WindowState file or a tab's state file, when it reads
/// as one completely with a matching CRC32. `None` for anything else (read as a tab file).
fn sniff(data: &[u8]) -> Option<Folder> {
    if !data.starts_with(MAGIC) {
        return None;
    }
    let window = parse_window(data);
    // Notepad rewrites windows in place. A shorter list leaves bytes after
    // the checksum even in a valid copy exported under a different name.
    if window.complete && window.crc_ok {
        return Some(Folder::Window);
    }
    let tab = parse_tab(data);
    if tab.kind.is_some_and(|k| k <= 1) && tab.problems.is_empty() {
        return None;
    }
    let state = parse_state(data);
    (state.crc_ok && state.problems.is_empty()).then_some(Folder::Tab)
}

// --- records ------------------------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum RecordType {
    #[default]
    Tab,
    Window,
}

/// Where a tab is in a window's current tab order.
#[derive(Clone)]
struct Place {
    window: String,
    position: usize,
    active: Option<bool>,
    damaged: bool,
}

#[derive(Default)]
struct Record {
    record_type: RecordType,
    user: String,
    user_source: &'static str,
    tab_id: String,
    tab: Option<Tab>,
    /// The state file whose selection and settings are shown, and that file.
    state: Option<(String, State)>,
    place: Option<Place>,
    window_id: String,
    window: Option<Window>,
    is_current: Option<bool>,
    missing: Vec<String>,
    source: String,
    problems: Vec<String>,
    /// Set by [`Record::decode`]: the text and deleted text with LF line breaks, and the status.
    text: String,
    deleted: Vec<String>,
    status: &'static str,
}

fn decode_utf16(units: &[u16], problems: &mut Vec<String>, what: &str) -> String {
    String::from_utf16(units).unwrap_or_else(|_| {
        problems.push(format!(
            "{what} holds unpaired UTF-16 surrogates, shown as U+FFFD"
        ));
        String::from_utf16_lossy(units)
    })
}

fn utf16_text(units: &[u16], problems: &mut Vec<String>, what: &str) -> String {
    let text = decode_utf16(units, problems, what);
    // Notepad keeps CR line breaks; show them as line feeds.
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn encoding(value: u8) -> String {
    match value {
        1 => "ANSI".into(),
        2 => "UTF-16LE".into(),
        3 => "UTF-16BE".into(),
        4 => "UTF-8 with BOM".into(),
        5 => "UTF-8".into(),
        other => format!("Unknown ({other})"),
    }
}

fn line_endings(value: u8) -> String {
    match value {
        1 => "CRLF".into(),
        2 => "CR".into(),
        3 => "LF".into(),
        other => format!("Unknown ({other})"),
    }
}

fn formatting(config: &Config) -> String {
    match config.options.get(2) {
        None => String::new(),
        Some(1) => "Unformatted".into(),
        Some(2) => "Markdown".into(),
        Some(3) => "Markdown syntax".into(),
        Some(other) => format!("Unknown ({other})"),
    }
}

fn flag(value: u8) -> Json {
    match value {
        0 => json!(false),
        1 => json!(true),
        other => json!(other),
    }
}

impl Record {
    fn tab_type(&self) -> String {
        match self.tab.as_ref().and_then(|t| t.kind) {
            Some(0) => "Untitled".into(),
            Some(1) => "File".into(),
            Some(other) => format!("Unknown ({other})"),
            None => String::new(),
        }
    }

    /// Decode the text once, and drop the UTF-16 copy.
    fn decode(&mut self) {
        let Some(tab) = &mut self.tab else {
            return;
        };
        let units = tab.text.take();
        let has_text = units.as_ref().is_some_and(|t| !t.is_empty());
        // Without the unsaved flag (a cut file), only text or edits say anything.
        self.status = match tab.kind {
            Some(1) if tab.unsaved == Some(1) || tab.chunks > 0 => "Modified",
            Some(1) if tab.unsaved == Some(0) => "Saved",
            Some(0) if has_text || tab.chunks > 0 || tab.unsaved == Some(1) => "Unsaved",
            Some(0) if tab.unsaved == Some(0) => "Empty",
            _ => "",
        };
        tab.has_text = units.is_some();
        if let Some(units) = units {
            self.text = utf16_text(&units, &mut self.problems, "The text");
        }
        let runs = std::mem::take(&mut tab.deleted);
        self.deleted = runs
            .iter()
            .map(|run| utf16_text(run, &mut self.problems, "DeletedText"))
            .collect();
        if let Some(modified) = tab.modified
            && modified != 0
            && filetime(modified).is_empty()
        {
            self.problems.push(format!(
                "The stored file time is out of range (raw value {modified})"
            ));
        }
    }

    /// The selection and settings: from the newest state file when there is one for this tab
    /// file, else from the tab file.
    fn selection(&self) -> Option<(u64, u64)> {
        self.state
            .as_ref()
            .and_then(|(_, s)| s.selection)
            .or_else(|| self.tab.as_ref().and_then(|t| t.selection))
    }

    fn config(&self) -> Option<&Config> {
        self.state
            .as_ref()
            .and_then(|(_, s)| s.config.as_ref())
            .or_else(|| self.tab.as_ref().and_then(|t| t.config.as_ref()))
    }

    fn all_problems(&self) -> Vec<String> {
        let mut all = self.problems.clone();
        if let Some(tab) = &self.tab {
            all.extend(tab.problems.iter().cloned());
        }
        if let Some(window) = &self.window {
            all.extend(window.problems.iter().cloned());
        }
        all
    }
}

/// The tab's newest state file that is whole and matches its CRC32, and the problems of the
/// others. The state file is used only when it describes a tab file of this size.
fn pick_state(
    states: &[(Input, State)],
    tab_size: Option<usize>,
    problems: &mut Vec<String>,
) -> Option<(String, State)> {
    let mut best: Option<usize> = None;
    for (i, (input, state)) in states.iter().enumerate() {
        for problem in &state.problems {
            problems.push(format!("State file {}: {problem}", file_name(&input.path)));
        }
        if state.crc_ok
            && state.config.is_some()
            && best.is_none_or(|b| state.sequence > states[b].1.sequence)
        {
            best = Some(i);
        }
    }
    let (input, state) = &states[best?];
    if let (Some(size), Some(expected)) = (tab_size, state.tab_size)
        && size as u64 != expected
    {
        problems.push(format!(
            "The newest state file ({}) belongs to a tab file of {expected} bytes, not this one of \
             {size}; the tab file's selection and settings are shown",
            file_name(&input.path)
        ));
        return None;
    }
    Some((
        input.shown.clone(),
        State {
            sequence: state.sequence,
            tab_size: state.tab_size,
            selection: state.selection,
            config: state.config.clone(),
            crc_ok: state.crc_ok,
            problems: Vec::new(),
        },
    ))
}

/// What a group's files give: the records, and the files that gave nothing.
struct GroupResult {
    records: Vec<Record>,
    unreadable: Vec<(String, String)>,
    empty: usize,
}

fn read_inputs(inputs: &[Input], unreadable: &mut Vec<(String, String)>) -> Vec<(Input, Vec<u8>)> {
    let mut out = Vec::new();
    for input in inputs {
        match read_file(&input.path, input.paired) {
            Ok(data) => out.push((input.clone(), data)),
            Err(e) => unreadable.push((input.shown.clone(), format!("Could not read it: {e}"))),
        }
    }
    out
}

fn read_group(group: &Group, bar: Option<&ProgressBar>) -> GroupResult {
    let mut unreadable = Vec::new();
    let mut empty = 0usize;
    let mut records = Vec::new();
    let tick = |input: &Input| {
        if let Some(b) = bar {
            b.set_message(progress::message(&input.path));
            b.inc(1);
        }
    };
    let base = || Record {
        user: group.user.clone(),
        user_source: group.user_source,
        ..Default::default()
    };
    let unsigned = |data: &[u8]| !data.starts_with(MAGIC);

    // Windows first: their current copies place the tabs.
    let mut places = BTreeMap::<String, Vec<Place>>::new();
    let mut window_records = Vec::new();
    for (guid, inputs) in &group.windows {
        inputs.iter().for_each(tick);
        let mut copies = Vec::new();
        for (input, data) in read_inputs(inputs, &mut unreadable) {
            if data.is_empty() {
                empty += 1;
            } else if unsigned(&data) {
                unreadable.push((input.shown.clone(), not_notepad()));
            } else {
                copies.push((input, parse_window(&data)));
            }
        }
        let current = copies
            .iter()
            .enumerate()
            .filter(|(_, (_, w))| w.complete && w.crc_ok)
            .max_by_key(|(_, (_, w))| w.sequence)
            .or_else(|| {
                copies
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, w))| !w.tabs.is_empty())
                    .max_by_key(|(_, (_, w))| w.sequence)
            })
            .map(|(i, _)| i);
        if let Some(i) = current {
            let window = &copies[i].1;
            for (position, tab) in window.tabs.iter().enumerate() {
                places.entry(tab.clone()).or_default().push(Place {
                    window: guid.clone(),
                    position: position + 1,
                    active: window
                        .active
                        .filter(|&active| active < window.tabs.len() as u64)
                        .map(|active| active == position as u64),
                    damaged: !window.complete || !window.crc_ok,
                });
            }
        }
        for (i, (input, window)) in copies.into_iter().enumerate() {
            let missing = if group.tab_folder_read {
                window
                    .tabs
                    .iter()
                    .filter(|tab| !group.tabs.contains_key(*tab))
                    .cloned()
                    .collect()
            } else {
                Vec::new()
            };
            window_records.push(Record {
                record_type: RecordType::Window,
                window_id: guid.clone(),
                is_current: Some(current == Some(i)),
                missing,
                source: input.shown.clone(),
                window: Some(window),
                ..base()
            });
        }
    }

    // Tabs, with their state files; state files without a tab file make a record of their own.
    let guids: BTreeSet<&String> = group.tabs.keys().chain(group.states.keys()).collect();
    for guid in guids {
        let state_inputs = group.states.get(guid).map(Vec::as_slice).unwrap_or(&[]);
        state_inputs.iter().for_each(tick);
        let mut states = Vec::new();
        for (input, data) in read_inputs(state_inputs, &mut unreadable) {
            if data.is_empty() {
                empty += 1;
            } else if unsigned(&data) {
                unreadable.push((input.shown.clone(), not_notepad()));
            } else {
                states.push((input, parse_state(&data)));
            }
        }
        let tab_inputs = group.tabs.get(guid).map(Vec::as_slice).unwrap_or(&[]);
        tab_inputs.iter().for_each(tick);
        let place = places.get(guid.as_str());
        let mut place_problems = Vec::new();
        if let Some(list) = place.filter(|list| list.len() > 1) {
            let windows: Vec<&str> = list.iter().map(|p| p.window.as_str()).collect();
            place_problems.push(format!(
                "Listed by more than one window: {}",
                windows.join(", ")
            ));
        }
        let place = place.and_then(|list| list.first().cloned());
        if place.as_ref().is_some_and(|p| p.damaged) {
            place_problems.push("The tab position comes from a damaged WindowState copy".into());
        }
        let mut made = false;
        for (input, data) in read_inputs(tab_inputs, &mut unreadable) {
            if data.is_empty() {
                unreadable.push((input.shown.clone(), "The file is empty".into()));
                continue;
            }
            if unsigned(&data) {
                unreadable.push((input.shown.clone(), not_notepad()));
                continue;
            }
            let tab = parse_tab(&data);
            let mut problems = place_problems.clone();
            if tab_inputs.len() > 1 {
                problems.push(format!(
                    "{} files hold this tab (their names differ only in case)",
                    tab_inputs.len()
                ));
            }
            let state = if states.is_empty() {
                None
            } else {
                pick_state(&states, Some(tab.size), &mut problems)
            };
            records.push(Record {
                tab_id: guid.clone(),
                tab: Some(tab),
                state,
                place: place.clone(),
                source: input.shown.clone(),
                problems,
                ..base()
            });
            made = true;
        }
        if !made && !states.is_empty() {
            let mut problems = place_problems.clone();
            if !tab_inputs.is_empty() {
                problems.push("The tab file could not be read".into());
            } else if !guid.is_empty() {
                problems.push(format!("No tab file {guid}.bin was found"));
            }
            let state = pick_state(&states, None, &mut problems);
            let source = state
                .as_ref()
                .map_or_else(|| states[0].0.shown.clone(), |(path, _)| path.clone());
            records.push(Record {
                tab_id: guid.clone(),
                state,
                place: place.clone(),
                source,
                problems,
                ..base()
            });
        }
    }

    // Tabs in their windows' order, then the others; each window's current copy first.
    records.sort_by(|a, b| {
        let key = |r: &Record| {
            (
                r.place.is_none(),
                r.place.as_ref().map(|p| (p.window.clone(), p.position)),
            )
        };
        key(a).cmp(&key(b))
    });
    window_records.sort_by(|a, b| {
        (&a.window_id, a.is_current != Some(true), &a.source).cmp(&(
            &b.window_id,
            b.is_current != Some(true),
            &b.source,
        ))
    });
    records.extend(window_records);
    for record in &mut records {
        record.decode();
    }
    GroupResult {
        records,
        unreadable,
        empty,
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn not_notepad() -> String {
    "Not a Notepad state file: it does not start with \"NP\"".into()
}

// --- run ----------------------------------------------------------------------------------------

/// Run the command; returns the exit status.
pub fn run(opts: &NotepadTabsOptions) -> i32 {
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
    let groups = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            match std::path::absolute(f) {
                Ok(path) => vec![given_group(&path)],
                Err(e) => {
                    report_error(None, &format!("Could not resolve {}: {e}", f.display()));
                    return 1;
                }
            }
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let found = match std::path::absolute(d) {
                Ok(path) => find_groups(&path),
                Err(e) => {
                    report_error(None, &format!("Could not resolve {}: {e}", d.display()));
                    return 1;
                }
            };
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No Notepad TabState or WindowState files were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let reads = || {
        groups
            .iter()
            .flat_map(Group::inputs)
            .map(|input| input.path.clone())
            .collect()
    };
    let start_output = || {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, reads)?
            .map(|sink| Records::new(sink, opts.output_type()))
            .transpose()
            .map_err(|e| format!("Could not write the records: {e}"))
    };
    let files: usize = groups.iter().map(|g| g.inputs().count()).sum();
    if !data_on_stdout {
        let total: u64 = groups
            .iter()
            .flat_map(Group::inputs)
            .map(|input| input.path.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(no_color, "Notepad folders: ", &fmt_num(groups.len()));
        p_label(
            no_color,
            "TabState and WindowState files: ",
            &format!("{} ({})", fmt_num(files), util::size_display(total)),
        );
        p(None, "", true);
    }
    let bar = (!data_on_stdout).then(|| {
        p(
            JunteiColor::Orange.rdg(no_color),
            "Parsing in progress. Please wait.",
            true,
        );
        p(None, "", true);
        progress::progress_bar(files, no_color)
    });

    // --- read and write ---------------------------------------------------------------------
    let mut stats = Stats::default();
    let mut records = None;
    let mut started = false;
    let mut printed = 0usize;
    let fail = |bar: Option<&ProgressBar>, msg: &str| {
        if let Some(b) = bar {
            b.abandon();
        }
        report_error(None, msg);
    };
    for group in &groups {
        let result = read_group(group, bar.as_ref());
        stats.empty += result.empty;
        for (file, problem) in &result.unreadable {
            stats.unreadable += 1;
            printed += 1;
            if printed <= MAX_PRINTED_ERRORS {
                report_error(bar.as_ref(), &format!("{file}: {problem}"));
            }
        }
        if !result.records.is_empty() {
            stats.count_group(group);
        }
        for record in &result.records {
            if !started {
                started = true;
                records = match start_output() {
                    Ok(writer) => writer,
                    Err(msg) => {
                        fail(bar.as_ref(), &msg);
                        return 1;
                    }
                };
            }
            stats.count_record(record);
            if let Some(records) = records.as_mut()
                && let Err(e) = records.write(record)
            {
                fail(bar.as_ref(), &format!("Could not write the records: {e}"));
                return 1;
            }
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
    if stats.records == 0 && stats.unreadable == 0 {
        report_error(None, "No Notepad tabs or windows were found");
    }

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        print_summary(&stats, no_color);
        if stats.records > 0 {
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
    i32::from(stats.records == 0)
}

// --- output ---------------------------------------------------------------------------------

const CSV_HEADER: &[&str] = &[
    "RecordType",
    "User",
    "UserSource",
    "TabID",
    "TabType",
    "TabStatus",
    "FilePath",
    "FileModified",
    "SavedFileSize",
    "FileSHA256",
    "Encoding",
    "LineEndings",
    "Text",
    "UnsavedChunks",
    "DeletedText",
    "SelectionStart",
    "SelectionEnd",
    "WordWrap",
    "RightToLeft",
    "ShowUnicode",
    "Formatting",
    "Options",
    "WindowID",
    "TabPosition",
    "IsActiveTab",
    "TabCount",
    "TabOrder",
    "ActiveTabID",
    "ActiveTabPosition",
    "MissingTabFiles",
    "WindowLeft",
    "WindowTop",
    "WindowRight",
    "WindowBottom",
    "WindowWidth",
    "WindowHeight",
    "Sequence",
    "IsCurrent",
    "SlackBytes",
    "SourceFile",
    "StateFile",
    "Problems",
];

/// The values of a record, in [`CSV_HEADER`] order; `None` for an empty value. Numbers and flags
/// keep their type in JSON.
fn values(r: &Record) -> Vec<Json> {
    let s = |value: String| {
        if value.is_empty() {
            Json::Null
        } else {
            json!(value)
        }
    };
    let n = |value: Option<u64>| value.map_or(Json::Null, |v| json!(v));
    let list = |items: &[String]| {
        if items.is_empty() {
            Json::Null
        } else {
            json!(items)
        }
    };
    let tab = r.tab.as_ref();
    let window = r.window.as_ref();
    let config = r.config();
    let selection = r.selection();
    let is_tab = r.record_type == RecordType::Tab;
    let rect = |i: usize| {
        window
            .and_then(|w| w.rect)
            .map_or(Json::Null, |r| json!(r[i]))
    };
    let active_id = window
        .and_then(|w| {
            w.active
                .and_then(|a| usize::try_from(a).ok())
                .and_then(|a| w.tabs.get(a))
        })
        .cloned()
        .unwrap_or_default();
    let sequence = match r.record_type {
        RecordType::Window => window.and_then(|w| w.sequence),
        RecordType::Tab => r.state.as_ref().and_then(|(_, s)| s.sequence),
    };
    vec![
        json!(match r.record_type {
            RecordType::Tab => "Tab",
            RecordType::Window => "Window",
        }),
        s(r.user.clone()),
        s(r.user_source.to_owned()),
        s(r.tab_id.clone()),
        s(r.tab_type()),
        s(r.status.to_owned()),
        s(tab.and_then(|t| t.path.clone()).unwrap_or_default()),
        s(tab
            .and_then(|t| t.modified)
            .map(filetime)
            .unwrap_or_default()),
        // 0 with no time: Notepad keeps neither for a file tab without unsaved changes.
        tab.and_then(|t| {
            t.saved_size
                .filter(|&v| v != 0 || t.modified.unwrap_or(0) != 0)
        })
        .map_or(Json::Null, |v| json!(v)),
        s(tab
            .and_then(|t| t.sha256.as_ref())
            .filter(|h| h.iter().any(|&b| b != 0))
            .map(|h| hex_lower(h))
            .unwrap_or_default()),
        s(tab
            .and_then(|t| t.encoding)
            .map(encoding)
            .unwrap_or_default()),
        s(tab
            .and_then(|t| t.line_endings)
            .map(line_endings)
            .unwrap_or_default()),
        s(r.text.clone()),
        tab.filter(|t| t.has_text)
            .map_or(Json::Null, |t| json!(t.chunks)),
        list(&r.deleted),
        n(selection.map(|s| s.0)),
        n(selection.map(|s| s.1)),
        config.map_or(Json::Null, |c| flag(c.word_wrap)),
        config.map_or(Json::Null, |c| flag(c.right_to_left)),
        config.map_or(Json::Null, |c| flag(c.show_unicode)),
        s(config.map(formatting).unwrap_or_default()),
        s(config.map(|c| hex_lower(&c.options)).unwrap_or_default()),
        s(if is_tab {
            r.place
                .as_ref()
                .map(|p| p.window.clone())
                .unwrap_or_default()
        } else {
            r.window_id.clone()
        }),
        r.place.as_ref().map_or(Json::Null, |p| json!(p.position)),
        r.place.as_ref().map_or(Json::Null, |p| json!(p.active)),
        window.map_or(Json::Null, |w| json!(w.tabs.len())),
        window.map_or(Json::Null, |w| list(&w.tabs)),
        s(active_id),
        window
            .and_then(|w| w.active)
            .map_or(Json::Null, |a| json!(a.saturating_add(1))),
        list(&r.missing),
        rect(0),
        rect(1),
        rect(2),
        rect(3),
        rect(4),
        rect(5),
        n(sequence),
        r.is_current.map_or(Json::Null, |c| json!(c)),
        n(window.and_then(|w| w.slack).map(|v| v as u64)),
        s(r.source.clone()),
        s(r.state
            .as_ref()
            .map(|(name, _)| name.clone())
            .unwrap_or_default()),
        json!(r.all_problems()),
    ]
}

fn csv_row(r: &Record) -> Vec<String> {
    values(r)
        .into_iter()
        .map(|value| match value {
            Json::Null => String::new(),
            Json::String(s) => s,
            Json::Array(items) => items
                .iter()
                .filter_map(Json::as_str)
                .collect::<Vec<_>>()
                .join("; "),
            other => other.to_string(),
        })
        .collect()
}

fn json_record(r: &Record) -> Json {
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
    fn new(out: Box<dyn Write>, output_type: NotepadTabsOutputType) -> io::Result<Self> {
        Ok(match output_type {
            NotepadTabsOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            NotepadTabsOutputType::Json => Records::Json(out, true),
            NotepadTabsOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, record: &Record) -> io::Result<()> {
        match self {
            Records::Csv(csv) => csv.write_record(csv_row(record))?,
            Records::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &json_record(record), *pretty)?;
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

// --- summary --------------------------------------------------------------------------------

#[derive(Default)]
struct Stats {
    groups: usize,
    /// Notepad folders per user.
    users: BTreeMap<String, usize>,
    records: usize,
    tabs: usize,
    windows: usize,
    unreadable: usize,
    empty: usize,
    types: BTreeMap<String, usize>,
    statuses: BTreeMap<&'static str, usize>,
    problems: usize,
    /// Tabs with unsaved text: how many, and the first ones.
    unsaved: usize,
    listed: Vec<String>,
}

impl Stats {
    fn count_group(&mut self, group: &Group) {
        self.groups += 1;
        let user = if group.user.is_empty() {
            "(unknown)".to_owned()
        } else {
            group.user.clone()
        };
        *self.users.entry(user).or_default() += 1;
    }

    fn count_record(&mut self, r: &Record) {
        self.records += 1;
        match r.record_type {
            RecordType::Window => self.windows += 1,
            RecordType::Tab => {
                self.tabs += 1;
                let kind = r.tab_type();
                *self
                    .types
                    .entry(if kind.is_empty() {
                        "(state file only)".into()
                    } else {
                        kind
                    })
                    .or_default() += 1;
                let status = r.status;
                if !status.is_empty() {
                    *self.statuses.entry(status).or_default() += 1;
                }
                if matches!(status, "Modified" | "Unsaved") {
                    self.unsaved += 1;
                    if self.listed.len() < MAX_PRINTED_VALUES {
                        self.listed.push(summary_line(r, status));
                    }
                }
            }
        }
        if !r.all_problems().is_empty() {
            self.problems += 1;
        }
    }
}

fn summary_line(r: &Record, status: &str) -> String {
    let first = r.text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let mut shown: String = first.chars().take(SUMMARY_TEXT).collect();
    if first.chars().count() > SUMMARY_TEXT {
        shown.push('…');
    }
    let path = r
        .tab
        .as_ref()
        .and_then(|t| t.path.clone())
        .unwrap_or_else(|| "(untitled)".into());
    let chunks = r.tab.as_ref().map_or(0, |t| t.chunks);
    let edits = if chunks > 0 {
        format!(", {} unsaved edits", fmt_num(chunks))
    } else {
        String::new()
    };
    let who = if r.user.is_empty() {
        String::new()
    } else {
        format!("  [{}]", r.user)
    };
    format!("  {status}  {path}  \"{shown}\"{edits}{who}")
}

fn counts<K: std::fmt::Display>(map: &BTreeMap<K, usize>) -> String {
    map.iter()
        .map(|(k, n)| format!("{k}: {}", fmt_num(*n)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn print_summary(stats: &Stats, no_color: bool) {
    p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
    p_label(
        no_color,
        "Notepad folders with tabs or windows: ",
        &if stats.groups == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(stats.groups), counts(&stats.users))
        },
    );
    p_label(
        no_color,
        "Tabs: ",
        &if stats.types.is_empty() {
            fmt_num(stats.tabs)
        } else {
            format!("{} ({})", fmt_num(stats.tabs), counts(&stats.types))
        },
    );
    if !stats.statuses.is_empty() {
        p_label(no_color, "Tab status: ", &counts(&stats.statuses));
    }
    p_label(no_color, "WindowState files: ", &fmt_num(stats.windows));
    if stats.empty > 0 {
        p_label(
            no_color,
            "Empty state files (normal for .1.bin): ",
            &fmt_num(stats.empty),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    if stats.problems > 0 {
        p_label(
            no_color,
            "Records with problems (see Problems): ",
            &fmt_num(stats.problems),
        );
    }
    if !stats.listed.is_empty() {
        p(None, "", true);
        p(
            JunteiColor::Orange.rdg(no_color),
            "Tabs with unsaved text:",
            true,
        );
        for line in &stats.listed {
            p(None, line, true);
        }
        if stats.unsaved > stats.listed.len() {
            p(
                None,
                &format!(
                    "  … and {} more",
                    fmt_num(stats.unsaved - stats.listed.len())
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

    fn leb(mut value: u64) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let byte = (value & 0x7F) as u8;
            value >>= 7;
            if value == 0 {
                out.push(byte);
                return out;
            }
            out.push(byte | 0x80);
        }
    }

    fn utf16(text: &str) -> Vec<u8> {
        text.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    fn with_crc(mut data: Vec<u8>, start: usize) -> Vec<u8> {
        let crc = crc32(&data[start..]);
        data.extend(crc.to_be_bytes());
        data
    }

    /// An untitled tab with `text` and the edit chunks `(position, deleted, added)`.
    fn untitled(text: &str, chunks: &[(u64, u64, &str)]) -> Vec<u8> {
        let mut d = b"NP".to_vec();
        d.extend(leb(0));
        let mut body = leb(0);
        body.push(1);
        body.extend(leb(0));
        body.extend(leb(0));
        body.extend([1, 0, 0]);
        body.extend(leb(3));
        body.extend([1, 1, 1]);
        body.extend(leb(text.encode_utf16().count() as u64));
        body.extend(utf16(text));
        body.push(1);
        d.extend(body);
        let mut d = with_crc(d, 3);
        for (pos, del, add) in chunks {
            let mut chunk = leb(*pos);
            chunk.extend(leb(*del));
            chunk.extend(leb(add.encode_utf16().count() as u64));
            chunk.extend(utf16(add));
            d.extend(with_crc(chunk, 0));
        }
        d
    }

    fn text_of(tab: &Tab) -> String {
        String::from_utf16(tab.text.as_ref().unwrap()).unwrap()
    }

    #[test]
    fn folders_do_not_need_a_character_boundary_at_the_package_prefix_length() {
        let folder = format!("{}資料", "a".repeat(PACKAGE_PREFIX.len() - 1));
        assert!(profile_user(&[folder, "TabState".into(), "tab.bin".into()]).is_none());
    }

    #[test]
    fn damaged_utf16_in_a_file_path_is_reported() {
        let mut bytes = b"NP\x00\x01\x02".to_vec();
        bytes.extend(0xd800u16.to_le_bytes());
        bytes.extend(utf16("Z"));
        let tab = parse_tab(&bytes);
        assert_eq!(tab.path.as_deref(), Some("\u{fffd}Z"));
        assert!(tab.problems.iter().any(|p| p.contains("unpaired UTF-16")));
    }

    #[test]
    fn names_follow_notepads_pattern() {
        let guid = "8f26d31e-5348-4473-a2ee-abaae49a1e9c";
        assert_eq!(
            split_name(&format!("{guid}.bin")),
            Some((guid.into(), None))
        );
        assert_eq!(
            split_name(&format!("{}.1.BIN", guid.to_uppercase())),
            Some((guid.into(), Some(1)))
        );
        assert_eq!(split_name(&format!("{guid}.2.bin")), None);
        assert_eq!(split_name("settings.dat"), None);
        assert_eq!(split_name(".bin"), None);
        assert!(is_state_path(Path::new(&format!(
            "LocalState/TabState/{guid}.0.bin"
        ))));
        assert!(is_state_path(Path::new(&format!(
            "LocalState/windowstate/{guid}.1.bin"
        ))));
        assert!(!is_state_path(Path::new(&format!("LocalState/{guid}.bin"))));
    }

    #[test]
    fn leb128_numbers_are_bounded() {
        assert_eq!(Cursor::new(&[0xE5, 0x8E, 0x26], 0).leb("x"), Ok(624_485));
        let max = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01];
        assert_eq!(Cursor::new(&max, 0).leb("x"), Ok(u64::MAX));
        let over = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x02];
        assert!(
            Cursor::new(&over, 0)
                .leb("x")
                .unwrap_err()
                .contains("too large")
        );
        let long = [0x80; 11];
        assert!(Cursor::new(&long, 0).leb("x").is_err());
        assert!(
            Cursor::new(&[0x80], 0)
                .leb("x")
                .unwrap_err()
                .contains("ends")
        );
    }

    #[test]
    fn typing_backspace_and_delete_are_replayed() {
        // "Hello world" typed, "x" typed and erased with Backspace, then two characters
        // deleted with Delete, and a word typed over a selection.
        let data = untitled(
            "Hello world",
            &[
                (11, 0, "x"),
                (11, 1, ""),
                (0, 1, ""),
                (0, 1, ""),
                (0, 3, "Je"),
            ],
        );
        let tab = parse_tab(&data);
        assert!(tab.problems.is_empty(), "{:?}", tab.problems);
        assert_eq!(tab.chunks, 5);
        assert_eq!(text_of(&tab), "Je world");
        let deleted: Vec<String> = tab
            .deleted
            .iter()
            .map(|r| String::from_utf16(r).unwrap())
            .collect();
        assert_eq!(deleted, ["x", "He", "llo"]);
    }

    #[test]
    fn consecutive_backspaces_make_one_run() {
        let data = untitled("abcdef", &[(5, 1, ""), (4, 1, ""), (3, 1, "")]);
        let tab = parse_tab(&data);
        assert_eq!(text_of(&tab), "abc");
        assert_eq!(String::from_utf16(&tab.deleted[0]).unwrap(), "def");
    }

    #[test]
    fn damaged_chunks_are_reported_and_applied() {
        let mut data = untitled("abc", &[(3, 0, "d"), (4, 0, "e")]);
        let at = data.len() - 5;
        data[at] ^= 0xFF; // the second chunk's text
        let tab = parse_tab(&data);
        assert_eq!(tab.bad_chunks, [2]);
        assert_eq!(tab.chunks, 2);
        assert!(
            tab.problems[0].contains("CRC32 check: 1 of 2"),
            "{:?}",
            tab.problems
        );

        // Past the end: clamped and reported.
        let tab = parse_tab(&untitled("abc", &[(99, 5, "z")]));
        assert_eq!(text_of(&tab), "abcz");
        assert!(
            tab.problems[0].contains("past the end"),
            "{:?}",
            tab.problems
        );

        // Cut inside the last chunk's text: its readable part is applied.
        let data = untitled("abc", &[(3, 0, "def")]);
        let tab = parse_tab(&data[..data.len() - 5]);
        assert_eq!(text_of(&tab), "abcde");
        assert!(tab.problems[0].contains("cut off"), "{:?}", tab.problems);
    }

    #[test]
    fn cut_headers_keep_what_was_read() {
        let data = untitled("Some text", &[]);
        for len in 2..data.len() {
            let tab = parse_tab(&data[..len]);
            assert!(!tab.problems.is_empty(), "{len}");
        }
        // Without the unsaved flag, the CRC32 and the last character.
        let tab = parse_tab(&data[..data.len() - 7]);
        assert_eq!(text_of(&tab), "Some tex");
        let mut bad = data.clone();
        let last = bad.len() - 1;
        bad[last] ^= 1;
        assert!(parse_tab(&bad).problems[0].contains("CRC32"));
    }

    #[test]
    fn the_gap_buffer_matches_plain_splicing() {
        let mut plain: Vec<u16> = "0123456789".encode_utf16().collect();
        let mut gap = GapBuffer::new(plain.clone());
        let mut seed = 7u64;
        for i in 0..2000 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let len = plain.len();
            let at = (seed >> 33) as usize % (len + 1);
            let del = ((seed >> 20) as usize % 4).min(len - at);
            // Now and then a paste larger than the gap.
            let size = if i % 300 == 150 {
                3000
            } else {
                (seed >> 40) as usize % 3
            };
            let add: Vec<u16> = (0..size).map(|i| b'a' as u16 + (i % 26) as u16).collect();
            let removed: Vec<u16> = plain.splice(at..at + del, add.clone()).collect();
            assert_eq!(gap.delete(at, del), removed);
            gap.insert(at, &add);
            assert_eq!(gap.len(), plain.len());
        }
        assert_eq!(gap.into_vec(), plain);
    }

    #[test]
    fn window_files_list_the_tabs_in_order() {
        let mut d = b"NP".to_vec();
        d.extend(leb(5));
        let mut body = vec![0];
        body.extend(leb(2));
        body.extend([0x11; 16]);
        body.extend([0x22; 16]);
        body.extend(leb(1));
        for v in [-8i32, 0, 952, 460, 960, 468] {
            body.extend(v.to_le_bytes());
        }
        body.push(0);
        d.extend(leb(body.len() as u64));
        d.extend(body);
        let mut d = with_crc(d, 2);
        d.extend([0xAA; 3]);
        let w = parse_window(&d);
        assert!(w.problems.is_empty(), "{:?}", w.problems);
        assert_eq!(w.sequence, Some(5));
        assert_eq!(w.tabs[0], "11111111-1111-1111-1111-111111111111");
        assert_eq!(w.active, Some(1));
        assert_eq!(w.rect, Some([-8, 0, 952, 460, 960, 468]));
        assert_eq!(w.slack, Some(3));
        assert_eq!(sniff(&d), Some(Folder::Window));
        assert_eq!(sniff(&d[..d.len() - 3]), Some(Folder::Window));
    }
}
