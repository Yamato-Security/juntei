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

//! Original filesystem times for staged image inputs. A missing entry is an
//! error: never fall back to a temporary file's creation/access timestamps.

#[cfg(target_os = "linux")]
use rustix::fs::{AtFlags, CWD, Statx, StatxFlags, makedev, statx};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{File, Metadata};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Snapshot {
    #[serde(rename = "Files")]
    files: HashMap<PathBuf, [u64; 3]>,
}

impl Snapshot {
    pub(crate) fn insert(&mut self, path: &Path, times: [u64; 3]) -> io::Result<()> {
        self.files.insert(path.canonicalize()?, times);
        Ok(())
    }
}

pub(crate) struct SourceTimes(Option<Snapshot>);

impl SourceTimes {
    pub(crate) fn load(path: Option<&Path>) -> Result<Self, String> {
        let snapshot = path
            .map(|path| -> io::Result<Snapshot> {
                serde_json::from_reader(BufReader::new(File::open(path)?)).map_err(io::Error::other)
            })
            .transpose()
            .map_err(|e| format!("Could not read original image metadata: {e}"))?;
        Ok(Self(snapshot))
    }

    pub(crate) fn for_file(
        &self,
        path: &Path,
        metadata: &Metadata,
    ) -> Result<[Option<SystemTime>; 3], String> {
        match &self.0 {
            None => Ok([
                created(path, metadata),
                metadata.modified().ok(),
                metadata.accessed().ok(),
            ]),
            Some(snapshot) => {
                let path = path.canonicalize().map_err(|e| e.to_string())?;
                let times = snapshot
                    .files
                    .get(&path)
                    .ok_or("Original image metadata is missing for this file")?;
                Ok(times.map(system_time))
            }
        }
    }
}

/// Prefer the creation time from the original metadata. On Linux, musl builds
/// may need to ask the kernel for it separately.
fn created(path: &Path, metadata: &Metadata) -> Option<SystemTime> {
    metadata
        .created()
        .ok()
        .or_else(|| birth_time(path, metadata))
}

#[cfg(target_os = "linux")]
fn birth_time(path: &Path, metadata: &Metadata) -> Option<SystemTime> {
    // Follow links like Path::metadata.
    let flags = StatxFlags::BTIME | StatxFlags::INO | StatxFlags::CTIME;
    if let Ok(stat) = statx(CWD, path, AtFlags::empty(), flags)
        && StatxFlags::from_bits_retain(stat.stx_mask).contains(StatxFlags::BTIME)
    {
        return statx_birth_time(&stat, metadata);
    }
    ntfs_3g_birth_time(path, metadata)
}

#[cfg(target_os = "linux")]
fn statx_birth_time(stat: &Statx, metadata: &Metadata) -> Option<SystemTime> {
    use std::os::unix::fs::MetadataExt;

    // The path may have changed while the file was parsed. Also compare the
    // change time when available, since a deleted file's inode can be reused.
    let mask = StatxFlags::from_bits_retain(stat.stx_mask);
    if !mask.contains(StatxFlags::BTIME | StatxFlags::INO)
        || stat.stx_ino != metadata.ino()
        || makedev(stat.stx_dev_major, stat.stx_dev_minor) != metadata.dev()
        || (mask.contains(StatxFlags::CTIME)
            && (stat.stx_ctime.tv_sec != metadata.ctime()
                || i64::from(stat.stx_ctime.tv_nsec) != metadata.ctime_nsec()))
    {
        return None;
    }
    // statx nanoseconds must be below one second. Reject times outside the
    // range that the output formatters can represent, too.
    let time = stat.stx_btime;
    if time.tv_nsec >= 1_000_000_000 {
        return None;
    }
    chrono::DateTime::from_timestamp(time.tv_sec, time.tv_nsec).map(SystemTime::from)
}

/// ntfs-3g can expose the original NTFS creation time through a system
/// attribute even when FUSE omits the birth time from statx.
#[cfg(target_os = "linux")]
fn ntfs_3g_birth_time(path: &Path, metadata: &Metadata) -> Option<SystemTime> {
    use rustix::fs::{Mode, OFlags, fgetxattr, open, statfs};
    use std::os::unix::fs::MetadataExt;

    // Only probe regular files on FUSE (FUSE_SUPER_MAGIC).
    if !metadata.is_file() || statfs(path).ok()?.f_type != 0x6573_5546 {
        return None;
    }
    // Read the attribute and check identity on the same handle. Avoid blocking
    // if a different file has taken the path since the first lookup.
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = File::from(open(path, flags, Mode::empty()).ok()?);
    let current = file.metadata().ok()?;
    if current.dev() != metadata.dev()
        || current.ino() != metadata.ino()
        || current.ctime() != metadata.ctime()
        || current.ctime_nsec() != metadata.ctime_nsec()
    {
        return None;
    }
    let mut bytes = [0; 8];
    let len = fgetxattr(&file, "system.ntfs_crtime_be", &mut bytes[..]).ok()?;
    ntfs_crtime(&bytes[..len])
}

#[cfg(target_os = "linux")]
fn ntfs_crtime(bytes: &[u8]) -> Option<SystemTime> {
    system_time(u64::from_be_bytes(bytes.try_into().ok()?))
}

#[cfg(not(target_os = "linux"))]
fn birth_time(_: &Path, _: &Metadata) -> Option<SystemTime> {
    None
}

pub(crate) fn system_time(value: u64) -> Option<SystemTime> {
    if value == 0 || value > 2_650_467_743_999_999_999 {
        return None;
    }
    let ticks = i128::from(value) - 116_444_736_000_000_000i128;
    let magnitude = ticks.unsigned_abs();
    let duration = Duration::new(
        (magnitude / 10_000_000) as u64,
        ((magnitude % 10_000_000) * 100) as u32,
    );
    if ticks >= 0 {
        UNIX_EPOCH.checked_add(duration)
    } else {
        UNIX_EPOCH.checked_sub(duration)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_invalid_native_times_never_become_staging_times() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("input");
        std::fs::write(&path, b"data").unwrap();
        let metadata = path.metadata().unwrap();
        let mut snapshot = Snapshot::default();
        snapshot
            .insert(&path, [116_444_736_000_000_000, 0, u64::MAX])
            .unwrap();
        let source = SourceTimes(Some(snapshot));
        assert_eq!(
            source.for_file(&path, &metadata).unwrap(),
            [Some(UNIX_EPOCH), None, None]
        );
        assert!(
            SourceTimes(Some(Snapshot::default()))
                .for_file(&path, &metadata)
                .is_err()
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn replacement_file_cannot_supply_the_creation_time() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("input");
        std::fs::write(&path, b"original").unwrap();
        let metadata = path.metadata().unwrap();
        // Keep the original inode alive while another file takes its place.
        std::fs::rename(&path, dir.path().join("old")).unwrap();
        std::fs::write(&path, b"replacement").unwrap();
        assert_eq!(birth_time(&path, &metadata), None);
        let [created, _, _] = SourceTimes(None).for_file(&path, &metadata).unwrap();
        assert_eq!(created, metadata.created().ok());
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn creation_time_follows_links_when_available() {
        fn parts(time: SystemTime) -> (i64, u32) {
            let t = chrono::DateTime::<chrono::Utc>::from(time);
            (t.timestamp(), t.timestamp_subsec_nanos())
        }

        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("input");
        std::fs::write(&target, b"data").unwrap();
        let path = dir.path().join("link");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let metadata = path.metadata().unwrap();
        // Creation time availability depends on both the kernel and filesystem.
        let flags = StatxFlags::BTIME | StatxFlags::INO;
        let expected = statx(CWD, &target, AtFlags::empty(), flags)
            .ok()
            .filter(|s| StatxFlags::from_bits_retain(s.stx_mask).contains(flags))
            .map(|s| (s.stx_btime.tv_sec, s.stx_btime.tv_nsec))
            .or_else(|| ntfs_3g_birth_time(&target, &metadata).map(parts));
        let fallback = birth_time(&path, &metadata);
        assert_eq!(fallback.map(parts), expected);
        let [created, modified, accessed] = SourceTimes(None).for_file(&path, &metadata).unwrap();
        assert_eq!(created, metadata.created().ok().or(fallback));
        assert_eq!(modified, metadata.modified().ok());
        assert_eq!(accessed, metadata.accessed().ok());
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn ntfs_3g_requires_a_complete_big_endian_filetime() {
        let ticks = 116_444_736_000_000_001u64.to_be_bytes();
        assert_eq!(
            ntfs_crtime(&ticks),
            Some(UNIX_EPOCH + Duration::from_nanos(100))
        );
        assert_eq!(ntfs_crtime(&ticks[..7]), None);
        assert_eq!(ntfs_crtime(&[0; 8]), None);
        assert_eq!(ntfs_crtime(&[0xff; 8]), None);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn statx_rejects_missing_or_mismatched_times() {
        use std::os::unix::fs::MetadataExt;

        let file = tempfile::NamedTempFile::new().unwrap();
        let metadata = file.path().metadata().unwrap();
        let Ok(mut stat) = statx(CWD, file.path(), AtFlags::empty(), StatxFlags::BASIC_STATS)
        else {
            return; // No statx support on this kernel.
        };
        // Supply known fields even on filesystems that don't report all of them.
        stat.stx_ino = metadata.ino();
        stat.stx_mask = StatxFlags::INO.bits();
        stat.stx_btime.tv_sec = -1;
        stat.stx_btime.tv_nsec = 999_999_999;
        assert_eq!(statx_birth_time(&stat, &metadata), None);
        stat.stx_mask = StatxFlags::BTIME.bits();
        assert_eq!(statx_birth_time(&stat, &metadata), None);
        stat.stx_mask |= StatxFlags::INO.bits();
        assert_eq!(
            statx_birth_time(&stat, &metadata),
            Some(UNIX_EPOCH - Duration::from_nanos(1))
        );
        let mut changed = stat;
        changed.stx_dev_minor ^= 1;
        assert_eq!(statx_birth_time(&changed, &metadata), None);
        let mut reused = stat;
        reused.stx_mask |= StatxFlags::CTIME.bits();
        reused.stx_ctime.tv_sec = metadata.ctime();
        reused.stx_ctime.tv_nsec = (metadata.ctime_nsec() as u32) ^ 1;
        assert_eq!(statx_birth_time(&reused, &metadata), None);
        stat.stx_btime.tv_nsec = 1_000_000_000;
        assert_eq!(statx_birth_time(&stat, &metadata), None);
        stat.stx_btime.tv_nsec = 0;
        stat.stx_btime.tv_sec = i64::MAX;
        assert_eq!(statx_birth_time(&stat, &metadata), None);
    }
}
