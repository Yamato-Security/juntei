// Copyright (C) 2026 Shirofune Security Co., Ltd.
// SPDX-License-Identifier: RPL-1.5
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

//! The job and file records BITS keeps in the `Blob` columns of `qmgr.db`'s `Jobs` and `Files`
//! tables, and recovering them from the database's bytes.
//!
//! Microsoft does not document the layout. It was worked out from databases of Windows 11 (build
//! 26300) holding jobs made for the purpose, and every field read here was compared with what
//! Windows itself reports for the same jobs (`Get-BitsTransfer -AllUsers` and `bitsadmin /info
//! /verbose`, captured right after the BITS service loaded the database).
//!
//! A job record is the serialization of the job's class, bracketed by the class GUID
//! `{E10956A1-AF43-42C9-92E6-6F9856EBA7F6}` at both ends; an upload or upload-reply job is
//! wrapped in a second class, `{8F5657D0-012C-4E3E-AD2C-F4A5D7656FAF}`, around it. Integers are
//! little-endian, times FILETIMEs (UTC) and strings counted UTF-16: a 32-bit count of characters
//! including the terminating NUL, then the characters; a count of 0 is a NULL string.
//!
//! ```text
//! class GUID
//! u32 0, u32 priority, u32 state, u32 type, job GUID
//! name, description, notify program, notify parameters, owner SID (counted strings)
//! u32 notify flags
//! owner: u32 elevated, u32 integrity RID, 3 x u32, u32 n, security descriptor (n bytes)
//! transfer GUID, u32 file count, file GUIDs, transfer GUID
//! u32 error count, 21 bytes per error (u32 0, u32 HRESULT, u32 1, u32 context, u32, u8)
//! u32 transient errors, u32 retry delay, u32 no-progress timeout
//! FILETIME created, FILETIME (unknown), FILETIME modified, FILETIME transfer completed
//! 6 bytes, 2 x FILETIME (not read)
//! u8 + 16 bytes if 1, u8 (0), u8 + 16 bytes if 1 (the times of a job retrying after errors)
//! u32 proxy usage, u8 + proxy list if 1, u8 + proxy bypass list if 1
//! u32, u32 ACL flags
//! u8 custom headers: if 1, u32, u32, u32 n and n bytes (DPAPI-protected)
//! 91 bytes: u32 max download time at 32, u32 transfer policy (cost flags) at 44
//! section GUID, u8, section GUID, 21 bytes, creator program, 16 bytes, HTTP method
//! up to 16 bytes, class GUID
//! upload class only: 51 bytes, reply file name, u8, upload class GUID
//! ```
//!
//! A file record is bracketed by `{519ECFE4-D946-4397-B73E-268513051AB2}`. An upload's file
//! record has a FILETIME (the local file's last write time) right after it:
//!
//! ```text
//! file GUID [FILETIME for uploads]
//! local name, remote name, temporary name (counted strings)
//! i64 bytes transferred, i64 bytes total (-1: not known yet)
//! u8, drive, volume path (counted strings)
//! u32 drive type, u32 volume serial number, i64 remote size, u32 attributes, u32 n,
//! security descriptor (n bytes), u8
//! u32 range count, ranges (i64 offset, i64 length; -1: to the end)
//! FILETIME the remote file's last write time (downloads)
//! … file GUID
//! ```

/// The class of every job: its record starts and ends with it.
pub(crate) const JOB_CLASS: [u8; 16] = [
    0xA1, 0x56, 0x09, 0xE1, 0x43, 0xAF, 0xC9, 0x42, 0x92, 0xE6, 0x6F, 0x98, 0x56, 0xEB, 0xA7, 0xF6,
];
/// The class of upload and upload-reply jobs, around [`JOB_CLASS`].
pub(crate) const UPLOAD_CLASS: [u8; 16] = [
    0xD0, 0x57, 0x56, 0x8F, 0x2C, 0x01, 0x3E, 0x4E, 0xAD, 0x2C, 0xF4, 0xA5, 0xD7, 0x65, 0x6F, 0xAF,
];
/// The marker before and after a job's list of file GUIDs.
const TRANSFER_MARK: [u8; 16] = [
    0x36, 0xDA, 0x56, 0x77, 0x6F, 0x51, 0x5A, 0x43, 0xAC, 0xAC, 0x44, 0xA2, 0x48, 0xFF, 0xF3, 0x4D,
];
/// The marker written twice before the creator program.
const SECTION_MARK: [u8; 16] = [
    0xFB, 0x2A, 0x26, 0x60, 0xA5, 0xBF, 0x82, 0x43, 0xA0, 0xA6, 0xF1, 0x83, 0x7F, 0x9C, 0xA0, 0xA4,
];
/// The class of a file record: it starts and ends with it.
pub(crate) const FILE_CLASS: [u8; 16] = [
    0xE4, 0xCF, 0x9E, 0x51, 0x46, 0xD9, 0x97, 0x43, 0xB7, 0x3E, 0x26, 0x85, 0x13, 0x05, 0x1A, 0xB2,
];

/// Longer strings are damage: Windows paths have at most 32,767 characters.
const MAX_STRING_CHARS: u32 = 32_768;
/// A larger security descriptor is damage (Windows limits ACLs to 64 KiB).
const MAX_DESCRIPTOR: u32 = 64 * 1024;
/// A larger custom header block is damage: BITS limits the headers' text to 64 KiB, and their
/// encryption adds little to it.
const MAX_HEADERS: u32 = 1024 * 1024;
/// The errors one job record can hold that are read; a larger count is damage.
const MAX_ERRORS: u32 = 64;
/// Bytes between the fixed options and the closing class GUID that are searched for it.
const CLOSING_SEARCH: usize = 64;
/// Bytes after a file record's last known field that are searched for its closing GUID.
const FILE_CLOSING_SEARCH: usize = 512;

/// A job, as one record holds it. A field the record does not reach (damage, a cut-off copy)
/// is `None`; [`Job::problems`] says where reading stopped.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Job {
    /// The wrapping class of an upload or upload-reply job.
    pub upload_class: bool,
    pub priority: u32,
    pub state: u32,
    pub job_type: u32,
    pub id: [u8; 16],
    pub name: Option<String>,
    pub description: Option<String>,
    pub notify_program: Option<String>,
    pub notify_parameters: Option<String>,
    pub owner_sid: Option<String>,
    pub notify_flags: Option<u32>,
    pub owner_elevated: Option<bool>,
    /// The mandatory integrity level of the owner's token, as a RID (`0x3000`: high).
    pub owner_integrity: Option<u32>,
    pub file_ids: Option<Vec<[u8; 16]>>,
    /// The last error: HRESULT and context.
    pub error: Option<(u32, u32)>,
    pub transient_errors: Option<u32>,
    pub retry_delay: Option<u32>,
    pub no_progress_timeout: Option<u32>,
    pub created: Option<u64>,
    pub modified: Option<u64>,
    pub completed: Option<u64>,
    pub proxy_usage: Option<u32>,
    pub proxy_list: Option<String>,
    pub proxy_bypass: Option<String>,
    pub acl_flags: Option<u32>,
    pub custom_headers: Option<bool>,
    pub max_download_time: Option<u32>,
    pub transfer_policy: Option<u32>,
    pub creator: Option<String>,
    pub http_method: Option<String>,
    pub reply_file: Option<String>,
    /// The record's length in bytes, from its first class GUID to its last: all of it when the
    /// closing GUID was found, else as far as it was read.
    pub length: usize,
    /// Whether the record was read to its closing class GUID.
    pub complete: bool,
    pub problems: Vec<String>,
}

/// A transfer of one file, as one record holds it.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct FileRecord {
    pub local_name: Option<String>,
    pub remote_name: Option<String>,
    pub temp_name: Option<String>,
    pub bytes_transferred: Option<i64>,
    /// `-1` while the size is not known.
    pub bytes_total: Option<i64>,
    pub volume_path: Option<String>,
    pub ranges: Option<Vec<(i64, i64)>>,
    /// The last write time of the file transferred, at its source: the remote file's for a
    /// download, the local file's for an upload.
    pub source_time: Option<u64>,
    pub length: usize,
    pub complete: bool,
    pub problems: Vec<String>,
}

/// Why reading a record stopped.
#[derive(Debug)]
struct Stop(String);

type Read<T> = Result<T, Stop>;

/// A cursor over a record's bytes that never reads past them.
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize, what: &str) -> Read<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|end| *end <= self.data.len())
            .ok_or_else(|| {
                Stop(format!(
                    "the record ends inside {what} (offset {})",
                    self.pos
                ))
            })?;
        let bytes = &self.data[self.pos..end];
        self.pos = end;
        Ok(bytes)
    }

    fn u8(&mut self, what: &str) -> Read<u8> {
        Ok(self.bytes(1, what)?[0])
    }

    fn u32(&mut self, what: &str) -> Read<u32> {
        let b = self.bytes(4, what)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn u64(&mut self, what: &str) -> Read<u64> {
        let b = self.bytes(8, what)?;
        Ok(u64::from_le_bytes(b.try_into().expect("eight bytes")))
    }

    fn i64(&mut self, what: &str) -> Read<i64> {
        Ok(self.u64(what)? as i64)
    }

    fn guid(&mut self, what: &str) -> Read<[u8; 16]> {
        Ok(self.bytes(16, what)?.try_into().expect("sixteen bytes"))
    }

    fn mark(&mut self, mark: &[u8; 16], what: &str) -> Read<()> {
        let at = self.pos;
        if &self.guid(what)? == mark {
            Ok(())
        } else {
            Err(Stop(format!("{what} is missing (offset {at})")))
        }
    }

    /// A flag byte that must be 0 or 1.
    fn flag(&mut self, what: &str) -> Read<bool> {
        let at = self.pos;
        match self.u8(what)? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(Stop(format!(
                "{what} holds {other}, not 0 or 1 (offset {at})"
            ))),
        }
    }

    /// A counted UTF-16 string; `None` for a count of 0 (a NULL string).
    fn text(&mut self, what: &str, problems: &mut Vec<String>) -> Read<Option<String>> {
        let at = self.pos;
        let count = self.u32(what)?;
        if count == 0 {
            return Ok(None);
        }
        if count > MAX_STRING_CHARS {
            return Err(Stop(format!(
                "{what} claims {count} characters (offset {at})"
            )));
        }
        let raw = self.bytes(count as usize * 2, what)?;
        let units: Vec<u16> = raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let end = units.iter().position(|&u| u == 0);
        if end != Some(units.len() - 1) {
            problems.push(format!(
                "{what} (offset {at}) is not a NUL-terminated string; read up to its first NUL"
            ));
        }
        let text = &units[..end.unwrap_or(units.len())];
        let decoded = String::from_utf16_lossy(text);
        if decoded.contains('\u{FFFD}') && String::from_utf16(text).is_err() {
            problems.push(format!(
                "{what} (offset {at}) holds invalid UTF-16, shown as U+FFFD"
            ));
        }
        Ok(Some(decoded))
    }
}

/// Where `pattern` occurs in `data`, in order (overlapping occurrences included).
pub(crate) fn find_all<'a>(data: &'a [u8], pattern: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    memchr::memchr_iter(pattern.first().copied().unwrap_or(0), data)
        .filter(|_| !pattern.is_empty())
        .filter(move |&i| data.get(i..i + pattern.len()) == Some(pattern))
}

/// Read a job record from the start of `data` (its first class GUID). `None` when it does not
/// start like one: a known class GUID, then a priority, state and type in range, a job GUID and a
/// readable name.
pub(crate) fn job(data: &[u8]) -> Option<Job> {
    let (job, r) = job_header(data)?;
    Some(finish_job(job, r))
}

fn job_header(data: &[u8]) -> Option<(Job, Reader<'_>)> {
    let mut job = Job::default();
    let mut r = Reader { data, pos: 0 };
    let class = r.guid("the class GUID").ok()?;
    if class == UPLOAD_CLASS {
        job.upload_class = true;
        if r.guid("the class GUID").ok()? != JOB_CLASS {
            return None;
        }
    } else if class != JOB_CLASS {
        return None;
    }
    let _ = r.u32("the job header").ok()?;
    job.priority = r.u32("the priority").ok()?;
    job.state = r.u32("the state").ok()?;
    job.job_type = r.u32("the job type").ok()?;
    job.id = r.guid("the job GUID").ok()?;
    if job.priority > 3 || job.state > 8 || job.job_type > 2 || job.id == [0; 16] {
        return None;
    }
    let mut problems = Vec::new();
    job.name = r.text("the name", &mut problems).ok()?;
    job.name.as_ref()?;
    job.problems = problems;
    Some((job, r))
}

fn finish_job(mut job: Job, mut r: Reader<'_>) -> Job {
    if let Err(Stop(why)) = job_body(&mut r, &mut job) {
        job.problems
            .push(format!("not read past this point: {why}"));
    }
    job.length = r.pos;
    job
}

/// The fields after the name; stops at the first that cannot be read.
fn job_body(r: &mut Reader<'_>, job: &mut Job) -> Read<()> {
    let p = &mut job.problems;
    job.description = r.text("the description", p)?;
    job.notify_program = r.text("the notification program", p)?;
    job.notify_parameters = r.text("the notification parameters", p)?;
    job.owner_sid = r.text("the owner SID", p)?;
    job.notify_flags = Some(r.u32("the notification flags")?);
    let elevated = r.u32("the owner's elevation")?;
    job.owner_elevated = match elevated {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    };
    job.owner_integrity = Some(r.u32("the owner's integrity level")?);
    r.bytes(12, "the owner details")?;
    let sd = r.u32("the security descriptor length")?;
    if sd > MAX_DESCRIPTOR {
        return Err(Stop(format!("a security descriptor of {sd} bytes")));
    }
    r.bytes(sd as usize, "the security descriptor")?;
    r.mark(&TRANSFER_MARK, "the file list marker")?;
    let count = r.u32("the file count")?;
    if count as usize > (r.data.len() - r.pos) / 16 {
        return Err(Stop(format!(
            "{count} files, more than the record can hold"
        )));
    }
    // A corrupted count can still fit in the remaining bytes of a queue page. Check
    // the boundary before treating arbitrary bytes as file IDs or allocating rows.
    let ids = r.bytes(count as usize * 16, "the file list")?;
    r.mark(&TRANSFER_MARK, "the end of the file list")?;
    job.file_ids = Some(ids.as_chunks::<16>().0.to_vec());
    let errors = r.u32("the error count")?;
    if errors > MAX_ERRORS {
        return Err(Stop(format!("{errors} errors")));
    }
    for _ in 0..errors {
        r.u32("an error")?;
        let code = r.u32("an error code")?;
        r.u32("an error")?;
        let context = r.u32("an error context")?;
        r.bytes(5, "an error")?;
        job.error = Some((code, context));
    }
    job.transient_errors = Some(r.u32("the transient error count")?);
    job.retry_delay = Some(r.u32("the retry delay")?);
    job.no_progress_timeout = Some(r.u32("the no-progress timeout")?);
    let time = |t: u64| (t != 0).then_some(t);
    job.created = time(r.u64("the creation time")?);
    r.u64("a time")?;
    job.modified = time(r.u64("the modification time")?);
    job.completed = time(r.u64("the transfer completion time")?);
    r.bytes(6 + 16, "the times after the completion time")?;
    if r.flag("the first retry flag")? {
        r.bytes(16, "the first retry times")?;
    }
    if r.flag("the second retry flag")? {
        return Err(Stop("an unknown retry field is set".into()));
    }
    if r.flag("the third retry flag")? {
        r.bytes(16, "the third retry times")?;
    }
    job.proxy_usage = Some(r.u32("the proxy usage")?);
    if r.flag("the proxy list flag")? {
        job.proxy_list = r.text("the proxy list", &mut job.problems)?;
    }
    if r.flag("the proxy bypass list flag")? {
        job.proxy_bypass = r.text("the proxy bypass list", &mut job.problems)?;
    }
    r.u32("the field before the ACL flags")?;
    job.acl_flags = Some(r.u32("the ACL flags")?);
    let headers = r.flag("the custom headers flag")?;
    job.custom_headers = Some(headers);
    if headers {
        r.bytes(8, "the custom headers")?;
        let n = r.u32("the custom headers length")?;
        if n > MAX_HEADERS {
            return Err(Stop(format!("custom headers of {n} bytes")));
        }
        r.bytes(n as usize, "the custom headers")?;
    }
    let options = r.bytes(91, "the job options")?;
    let word = |at: usize| u32::from_le_bytes(options[at..at + 4].try_into().expect("4 bytes"));
    job.max_download_time = Some(word(32));
    job.transfer_policy = Some(word(44));
    r.mark(&SECTION_MARK, "the section marker")?;
    r.u8("the section")?;
    r.mark(&SECTION_MARK, "the section marker")?;
    r.bytes(21, "the section")?;
    job.creator = r.text("the creator program", &mut job.problems)?;
    r.bytes(16, "the fields after the creator program")?;
    job.http_method = r.text("the HTTP method", &mut job.problems)?;
    let rest = &r.data[r.pos..r.data.len().min(r.pos + CLOSING_SEARCH + 16)];
    let close = find_all(rest, &JOB_CLASS)
        .next()
        .ok_or_else(|| Stop("the closing class GUID is missing".into()))?;
    r.pos += close + 16;
    if job.upload_class {
        r.bytes(51, "the upload fields")?;
        job.reply_file = r.text("the reply file name", &mut job.problems)?;
        r.u8("the upload fields")?;
        r.mark(&UPLOAD_CLASS, "the closing upload class GUID")?;
    }
    job.complete = true;
    Ok(())
}

/// Read a file record from the start of `data` (its first class GUID). `None` when it does not
/// start like one: the class GUID, then a local name (after the time of an upload).
pub(crate) fn file(data: &[u8]) -> Option<FileRecord> {
    let (record, r) = file_header(data)?;
    Some(finish_file(record, r))
}

fn file_header(data: &[u8]) -> Option<(FileRecord, Reader<'_>)> {
    if data.get(..16)? != FILE_CLASS {
        return None;
    }
    // A download's local name follows the GUID; an upload's follows a FILETIME, whose low half
    // is not a plausible character count.
    let mut problems = Vec::new();
    let mut r = Reader { data, pos: 16 };
    let (record, r) = match r.text("the local name", &mut problems) {
        Ok(Some(name)) if problems.is_empty() && !name.is_empty() => (
            FileRecord {
                local_name: Some(name),
                ..FileRecord::default()
            },
            r,
        ),
        _ => {
            problems.clear();
            let mut r = Reader { data, pos: 16 };
            let time = r.u64("the local file's time").ok()?;
            let name = r.text("the local name", &mut problems).ok()??;
            if !problems.is_empty() || name.is_empty() {
                return None;
            }
            (
                FileRecord {
                    local_name: Some(name),
                    source_time: (time != 0).then_some(time),
                    ..FileRecord::default()
                },
                r,
            )
        }
    };
    Some((record, r))
}

fn finish_file(mut record: FileRecord, mut r: Reader<'_>) -> FileRecord {
    if let Err(Stop(why)) = file_body(&mut r, &mut record) {
        record
            .problems
            .push(format!("not read past this point: {why}"));
    }
    record.length = r.pos;
    record
}

fn file_body(r: &mut Reader<'_>, f: &mut FileRecord) -> Read<()> {
    let p = &mut f.problems;
    f.remote_name = r.text("the remote name", p)?;
    f.temp_name = r.text("the temporary name", p)?;
    f.bytes_transferred = Some(r.i64("the bytes transferred")?);
    f.bytes_total = Some(r.i64("the total bytes")?);
    r.u8("the field before the drive")?;
    r.text("the drive", p)?;
    f.volume_path = r.text("the volume path", p)?;
    r.bytes(4 + 4 + 8 + 4, "the volume details")?;
    let sd = r.u32("the security descriptor length")?;
    if sd > MAX_DESCRIPTOR {
        return Err(Stop(format!("a security descriptor of {sd} bytes")));
    }
    r.bytes(sd as usize, "the security descriptor")?;
    r.u8("the field before the ranges")?;
    let count = r.u32("the range count")?;
    if count as usize > (r.data.len() - r.pos) / 16 {
        return Err(Stop(format!(
            "{count} ranges, more than the record can hold"
        )));
    }
    let mut ranges = Vec::with_capacity(count as usize);
    for _ in 0..count {
        ranges.push((r.i64("a range")?, r.i64("a range")?));
    }
    f.ranges = Some(ranges);
    let time = r.u64("the remote file's time")?;
    if time != 0 && f.source_time.is_none() {
        f.source_time = Some(time);
    }
    let rest = &r.data[r.pos..r.data.len().min(r.pos + FILE_CLOSING_SEARCH + 16)];
    let close = find_all(rest, &FILE_CLASS)
        .next()
        .ok_or_else(|| Stop("the closing class GUID is missing".into()))?;
    r.pos += close + 16;
    f.complete = true;
    Ok(())
}

/// A record found in the database's bytes.
pub(crate) struct Found<T> {
    /// Where it starts in the file.
    pub offset: usize,
    pub record: T,
}

/// The opening and closing class GUIDs are identical. Only a GUID followed by a
/// credible header starts a new record. Look ahead one such header so a damaged
/// record cannot use the next one's header as its trailer or consume it as data.
/// Keep the same per-record bound as the ESE reader and stream the candidates.
fn carved<'a, T: 'a>(
    data: &'a [u8],
    class: &'static [u8; 16],
    header: fn(&'a [u8]) -> Option<(T, Reader<'a>)>,
) -> impl Iterator<Item = (usize, T, Reader<'a>)> {
    let mut starts = find_all(data, class)
        .filter_map(move |at| {
            let offset = if class == &JOB_CLASS
                && at >= 16
                && data[at - 16..at] == UPLOAD_CLASS
                && matches!(data.get(at + 28), Some(1 | 2))
            {
                // An upload's wrapper also ends in UPLOAD_CLASS. Do not attach that
                // trailer to a download that happens to start immediately after it.
                at - 16
            } else {
                at
            };
            let end = data
                .len()
                .min(offset.saturating_add(super::ROW_LONG_VALUE_LIMIT));
            let (record, r) = header(&data[offset..end])?;
            Some((offset, record, r))
        })
        .peekable();
    std::iter::from_fn(move || {
        loop {
            let (offset, record, mut r) = starts.next()?;
            if let Some((next, ..)) = starts.peek() {
                let len = next.saturating_sub(offset).min(r.data.len());
                if len < r.pos {
                    continue;
                }
                r.data = &r.data[..len];
            }
            return Some((offset, record, r));
        }
    })
}

/// Jobs in byte-offset order, including readable fragments.
pub(crate) fn carve_jobs(data: &[u8]) -> impl Iterator<Item = Found<Job>> + '_ {
    fn header(data: &[u8]) -> Option<(Job, Reader<'_>)> {
        let (job, r) = job_header(data)?;
        // Windows 11 upload trailers resemble an empty name followed by a length
        // of 0xffffffff. Require a plausible next field for an otherwise empty name.
        if job.name.as_deref() == Some("") {
            let len = u32::from_le_bytes(data.get(r.pos..r.pos + 4)?.try_into().ok()?);
            if len > MAX_STRING_CHARS {
                return None;
            }
        }
        Some((job, r))
    }
    carved(data, &JOB_CLASS, header).map(|(offset, job, r)| Found {
        offset,
        record: finish_job(job, r),
    })
}

/// Files with a GUID when the surrounding Files row still holds it inline.
pub(crate) fn carve_files(
    data: &[u8],
) -> impl Iterator<Item = (Found<FileRecord>, Option<[u8; 16]>)> + '_ {
    carved(data, &FILE_CLASS, file_header).map(|(offset, record, r)| {
        (
            Found {
                offset,
                record: finish_file(record, r),
            },
            row_file_id(data, offset),
        )
    })
}

/// The `Files` row header that precedes a file record kept inline in its row: the record's
/// fixed columns (the last fixed column is 1, no variable columns, tagged data at 21), the
/// 16-byte `Id`, the NULL bitmap, the tag of the `Blob` column (256 at offset 4) and the value's
/// flag byte.
const ROW_BEFORE_ID: [u8; 4] = [0x01, 0x7F, 0x15, 0x00];
const ROW_AFTER_ID: [u8; 6] = [0xFE, 0x00, 0x01, 0x04, 0x00, 0x01];

/// The file GUID of a record at `at` that a `Files` row holds inline: the row's `Id` column,
/// just before the record.
fn row_file_id(data: &[u8], at: usize) -> Option<[u8; 16]> {
    let start = at.checked_sub(26)?;
    let row = &data[start..at];
    (row[..4] == ROW_BEFORE_ID && row[20..] == ROW_AFTER_ID)
        .then(|| row[4..20].try_into().expect("sixteen bytes"))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn counted(value: Option<&str>) -> Vec<u8> {
        let Some(value) = value else {
            return 0u32.to_le_bytes().to_vec();
        };
        let units: Vec<u16> = value.encode_utf16().chain([0]).collect();
        let mut out = (units.len() as u32).to_le_bytes().to_vec();
        out.extend(units.into_iter().flat_map(u16::to_le_bytes));
        out
    }

    /// A download job record in the layout described above.
    pub(crate) fn job_bytes(name: &str, files: &[[u8; 16]], retrying: bool) -> Vec<u8> {
        let mut b = JOB_CLASS.to_vec();
        for v in [0u32, 2, 3, 0] {
            b.extend(v.to_le_bytes());
        }
        b.extend([0x11; 16]);
        for s in [
            Some(name),
            Some("A description"),
            Some(r"C:\Windows\System32\cmd.exe"),
            Some(r"C:\Windows\System32\cmd.exe /c echo test"),
            Some("S-1-5-18"),
        ] {
            b.extend(counted(s));
        }
        b.extend(1u32.to_le_bytes());
        for v in [1u32, 0x4000, 0, 0, 0x1234, 4] {
            b.extend(v.to_le_bytes());
        }
        b.extend([1, 0, 0, 0x80]);
        b.extend(TRANSFER_MARK);
        b.extend((files.len() as u32).to_le_bytes());
        for f in files {
            b.extend(f);
        }
        b.extend(TRANSFER_MARK);
        b.extend(1u32.to_le_bytes());
        for v in [0u32, 0x8007_2EE2, 1, 5, 3] {
            b.extend(v.to_le_bytes());
        }
        b.push(0);
        for v in [2u32, 600, 1_209_600] {
            b.extend(v.to_le_bytes());
        }
        for t in [
            0x01DD_9540_0000_0000u64,
            0x01DD_9540_0000_0001,
            0x01DD_9540_0000_0002,
            0,
        ] {
            b.extend(t.to_le_bytes());
        }
        b.extend([0; 22]);
        b.push(u8::from(retrying));
        if retrying {
            b.extend([0x22; 16]);
        }
        b.extend([0, 0]);
        b.extend(2u32.to_le_bytes());
        b.push(1);
        b.extend(counted(Some("203.0.113.5:8080")));
        b.push(0);
        b.extend([0; 4]);
        b.extend(3u32.to_le_bytes());
        b.push(0);
        let mut options = [0u8; 91];
        options[32..36].copy_from_slice(&3600u32.to_le_bytes());
        options[44..48].copy_from_slice(&0x8000_0065u32.to_le_bytes());
        b.extend(options);
        b.extend(SECTION_MARK);
        b.push(1);
        b.extend(SECTION_MARK);
        b.extend([0; 21]);
        b.extend(counted(Some(r"C:\Windows\System32\bitsadmin.exe")));
        b.extend([0; 16]);
        b.extend(counted(Some("GET")));
        b.extend([0; 10]);
        b.extend(JOB_CLASS);
        b
    }

    #[test]
    fn a_job_record_reads_field_by_field() {
        let raw = job_bytes("job", &[[7; 16], [8; 16]], true);
        let job = job(&raw).unwrap();
        assert!(job.complete, "{:?}", job.problems);
        assert_eq!(job.length, raw.len());
        assert_eq!(job.name.as_deref(), Some("job"));
        assert_eq!(job.state, 3);
        assert_eq!(job.owner_sid.as_deref(), Some("S-1-5-18"));
        assert_eq!(job.owner_integrity, Some(0x4000));
        assert_eq!(job.owner_elevated, Some(true));
        assert_eq!(job.file_ids, Some(vec![[7; 16], [8; 16]]));
        assert_eq!(job.error, Some((0x8007_2EE2, 5)));
        assert_eq!(job.transient_errors, Some(2));
        assert_eq!(job.completed, None);
        assert_eq!(job.proxy_list.as_deref(), Some("203.0.113.5:8080"));
        assert_eq!(job.acl_flags, Some(3));
        assert_eq!(job.max_download_time, Some(3600));
        assert_eq!(job.transfer_policy, Some(0x8000_0065));
        assert_eq!(
            job.creator.as_deref(),
            Some(r"C:\Windows\System32\bitsadmin.exe")
        );
        assert_eq!(job.http_method.as_deref(), Some("GET"));
        assert!(job.problems.is_empty(), "{:?}", job.problems);
    }

    #[test]
    fn every_cut_of_a_job_record_reads_without_panicking() {
        let raw = job_bytes("job", &[[7; 16]], false);
        for end in 0..raw.len() {
            if let Some(job) = job(&raw[..end]) {
                assert!(!job.complete);
                assert!(job.length <= end);
                assert!(!job.problems.is_empty());
            }
        }
        // Every byte changed in turn: never a panic.
        for at in 0..raw.len() {
            let mut damaged = raw.clone();
            damaged[at] ^= 0xFF;
            let _ = job(&damaged);
        }
    }

    #[test]
    fn records_that_do_not_start_like_a_job_are_refused() {
        let mut raw = job_bytes("job", &[], false);
        raw[20] = 9; // priority 9
        assert!(job(&raw).is_none());
        // The closing GUID followed by anything else is not a record.
        assert!(job(&JOB_CLASS).is_none());
        assert!(job(&[0xA1]).is_none());
    }

    #[test]
    fn carving_skips_the_closing_guid_and_finds_each_record_once() {
        let one = job_bytes("one", &[], false);
        let two = job_bytes("two", &[[3; 16]], false);
        let mut data = vec![0x55; 100];
        data.extend(&one);
        data.extend([0; 7]);
        data.extend(&two);
        let found: Vec<_> = carve_jobs(&data).collect();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].offset, 100);
        assert_eq!(found[1].offset, 100 + one.len() + 7);
        assert_eq!(found[1].record.name.as_deref(), Some("two"));
    }

    fn file_bytes(upload_time: Option<u64>) -> Vec<u8> {
        let mut b = FILE_CLASS.to_vec();
        if let Some(t) = upload_time {
            b.extend(t.to_le_bytes());
        }
        b.extend(counted(Some(r"C:\Temp\dl\one.txt")));
        b.extend(counted(Some("http://192.0.2.10/one.txt")));
        b.extend(counted(Some(r"C:\Temp\dl\BIT1234.tmp")));
        b.extend(10i64.to_le_bytes());
        b.extend((-1i64).to_le_bytes());
        b.push(0);
        b.extend(counted(Some(r"C:\")));
        b.extend(counted(Some(
            r"\\?\Volume{11111111-2222-4333-8444-555555555555}\",
        )));
        b.extend(3u32.to_le_bytes());
        b.extend(0x1234_5678u32.to_le_bytes());
        b.extend((-1i64).to_le_bytes());
        b.extend(0x80u32.to_le_bytes());
        b.extend(0u32.to_le_bytes());
        b.push(0);
        b.extend(2u32.to_le_bytes());
        for v in [0i64, 1024, 4096, -1] {
            b.extend(v.to_le_bytes());
        }
        b.extend(0x01DD_9540_D2E1_6385u64.to_le_bytes());
        b.extend([0; 12]);
        b.extend(FILE_CLASS);
        b
    }

    #[test]
    fn a_missing_end_marker_does_not_consume_the_next_record() {
        let mut data = job_bytes("incomplete", &[], false);
        data.truncate(data.len() - JOB_CLASS.len());
        let second = data.len();
        data.extend(job_bytes("intact", &[[1; 16]], false));
        let jobs: Vec<_> = carve_jobs(&data).collect();
        assert_eq!(jobs.len(), 2);
        assert!(!jobs[0].record.complete);
        assert!(jobs[0].record.length <= second);
        assert_eq!(jobs[1].offset, second);
        assert_eq!(jobs[1].record.name.as_deref(), Some("intact"));
        assert!(jobs[1].record.complete);
        let mut data = file_bytes(None);
        data.truncate(data.len() - FILE_CLASS.len());
        let second = data.len();
        data.extend(file_bytes(Some(0x01DD_9540_0000_0000)));
        let files: Vec<_> = carve_files(&data).collect();
        assert_eq!(files.len(), 2);
        assert!(!files[0].0.record.complete);
        assert!(files[0].0.record.length <= second);
        assert_eq!(files[1].0.offset, second);
        assert!(files[1].0.record.complete);
    }

    #[test]
    fn a_damaged_file_count_does_not_emit_unrelated_guids() {
        let mut data = job_bytes("one", &[[7; 16]], false);
        let count = find_all(&data, &TRANSFER_MARK).next().unwrap() + 16;
        data[count..count + 4].copy_from_slice(&5u32.to_le_bytes());
        let job = job(&data).unwrap();
        assert!(job.file_ids.is_none());
        assert!(!job.complete);
        assert!(!job.problems.is_empty());
    }

    #[test]
    fn file_records_of_downloads_and_uploads() {
        let raw = file_bytes(None);
        let f = file(&raw).unwrap();
        assert!(f.complete, "{:?}", f.problems);
        assert_eq!(f.length, raw.len());
        assert_eq!(f.remote_name.as_deref(), Some("http://192.0.2.10/one.txt"));
        assert_eq!(f.bytes_total, Some(-1));
        assert_eq!(f.ranges, Some(vec![(0, 1024), (4096, -1)]));
        assert_eq!(f.source_time, Some(0x01DD_9540_D2E1_6385));
        let raw = file_bytes(Some(0x01DD_9540_0000_0000));
        let f = file(&raw).unwrap();
        assert!(f.complete);
        assert_eq!(f.local_name.as_deref(), Some(r"C:\Temp\dl\one.txt"));
        assert_eq!(f.source_time, Some(0x01DD_9540_0000_0000));
        for end in 0..raw.len() {
            if let Some(f) = file(&raw[..end]) {
                assert!(!f.complete);
            }
        }
    }

    #[test]
    fn a_files_row_gives_its_id_to_a_carved_record() {
        let mut data = vec![0x44; 4];
        data.extend(ROW_BEFORE_ID);
        data.extend([9; 16]);
        data.extend(ROW_AFTER_ID);
        data.extend(file_bytes(None));
        let found: Vec<_> = carve_files(&data).collect();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1, Some([9; 16]));
        let found: Vec<_> = carve_files(&file_bytes(None)).collect();
        assert_eq!(found[0].1, None);
    }
}
