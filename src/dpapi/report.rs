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

//! Keep report writes separate from the input evidence, including on a failed export.

use super::{DpapiOptions, Input, Kind, Records};
use crate::{registry, util};
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tempfile::{NamedTempFile, TempPath};

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

/// Only needed when replacing an existing report. The rows alone don't cover all
/// the files read by the parser. Check the auxiliary inputs by file identity too.
fn check_destination(
    path: &Path,
    opts: &DpapiOptions,
    inputs: &[Input],
    auxiliary: &HashSet<PathBuf>,
    walked: &[PathBuf],
) -> Result<(), String> {
    let metadata = match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("Could not check {}: {e}", path.display())),
        Ok(metadata) => metadata,
    };
    if !metadata.is_file() {
        return Err(format!(
            "Expected a regular output file: {}",
            path.display()
        ));
    }
    util::check_output(path, false, opts.clobber)?;
    if metadata.permissions().readonly() {
        return Err(format!("The output file is read-only: {}", path.display()));
    }
    let mut reads: Vec<_> = inputs.iter().map(|input| input.path.clone()).collect();
    reads.extend(auxiliary.iter().cloned());
    reads.extend(opts.pvk.iter().cloned());
    // Keep damaged and unpaired hives safe even when the reader skips them.
    for hive in walked.iter().filter(|p| {
        p.file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("SYSTEM") || n.eq_ignore_ascii_case("SECURITY"))
    }) {
        reads.push(hive.clone());
        reads.extend(registry::logs_next_to(hive));
    }
    // Even a single-file input can refer to a sibling policy or schema.
    let vaults: HashSet<_> = inputs
        .iter()
        .filter(|i| i.kind == Kind::VaultCredential)
        .map(|i| parent(&i.path))
        .collect();
    for dir in vaults {
        let error = |e: io::Error| format!("Could not check the inputs in {}: {e}", dir.display());
        for entry in dir.read_dir().map_err(error)? {
            let file = entry.map_err(error)?.path();
            if file
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("Policy.vpol"))
                || file
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("vsch"))
            {
                reads.push(file);
            }
        }
    }
    registry::check_not_read(path, || reads)
}

/// The name alone no longer identifies our file after an external rename or a
/// concurrent replacement with -C. Keep the original file open through the last
/// check so its file ID cannot be recycled between closing and checking.
struct Partial<'a> {
    path: &'a Path,
    file: Arc<File>,
    cleanup: bool,
}

impl Partial<'_> {
    fn still_ours(&self) -> io::Result<bool> {
        let named = match self.path.symlink_metadata() {
            Ok(named) => named,
            // Moved away or deleted.
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
        };
        if !named.is_file() {
            return Ok(false);
        }
        #[cfg(unix)]
        {
            // A metadata check works even when the output is write-only.
            use std::os::unix::fs::MetadataExt;
            let opened = self.file.metadata()?;
            Ok((named.dev(), named.ino()) == (opened.dev(), opened.ino()))
        }
        #[cfg(not(unix))]
        {
            let opened = same_file::Handle::from_file(self.file.try_clone()?)?;
            Ok(same_file::Handle::from_path(self.path)? == opened)
        }
    }

    fn finish(mut self) -> io::Result<()> {
        // The bytes were flushed. Leave the completed file and any replacement alone.
        self.cleanup = false;
        match self.still_ours() {
            Ok(true) => Ok(()),
            // A write-only drop folder may allow creation but deny reopening the file.
            // Only accept this after a successful flush, never during cleanup.
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Ok(()),
            Ok(false) => Err(io::Error::other(format!(
                "Output file was moved or replaced: {}",
                self.path.display()
            ))),
            Err(e) => Err(io::Error::new(
                e.kind(),
                format!("Could not verify output file {}: {e}", self.path.display()),
            )),
        }
    }
}

impl Drop for Partial<'_> {
    fn drop(&mut self) {
        if self.cleanup && self.still_ours().unwrap_or(false) {
            let _ = std::fs::remove_file(self.path);
        }
    }
}

enum Pending<'a> {
    /// With -C: written beside the destination, which it replaces only when complete.
    Replace(TempPath, &'a Path),
    /// Without -C: created only if the name is free, so nothing is ever replaced. No
    /// rename is needed, which some file systems (FUSE mounts, VirtualBox shared folders)
    /// can't do without replacing.
    New(Partial<'a>),
}

pub(super) struct Report<'a> {
    // Drop the buffered writer before deciding what to do with an unfinished report.
    pub(super) records: Records,
    pending: Option<Pending<'a>>,
}

impl<'a> Report<'a> {
    pub(super) fn start(
        opts: &'a DpapiOptions,
        inputs: &[Input],
        auxiliary: &HashSet<PathBuf>,
        walked: &[PathBuf],
    ) -> Result<Option<Self>, String> {
        let mut pending = None;
        let sink: Box<dyn Write> = if let Some(path) = opts.output.as_deref() {
            check_destination(path, opts, inputs, auxiliary, walked)?;
            let dir = parent(path);
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("Could not create a report in {}: {e}", dir.display()))?;
            if opts.clobber {
                // Stage beside the destination. tempfile creates owner-only files on Unix
                // even with a permissive umask. Never truncate an old inode.
                let (file, temp) = NamedTempFile::new_in(dir)
                    .map_err(|e| format!("Could not create a report in {}: {e}", dir.display()))?
                    .into_parts();
                pending = Some(Pending::Replace(temp, path));
                Box::new(BufWriter::new(file))
            } else {
                // create_new fails if the name exists, also as a link, even if another
                // writer created it after the check above.
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
                let file = options.open(path).map_err(|e| {
                    if e.kind() == io::ErrorKind::AlreadyExists {
                        util::check_output(path, false, false)
                            .err()
                            .unwrap_or_else(|| e.to_string())
                    } else {
                        format!("Could not create {}: {e}", path.display())
                    }
                })?;
                let file = Arc::new(file);
                pending = Some(Pending::New(Partial {
                    path,
                    file: Arc::clone(&file),
                    cleanup: true,
                }));
                Box::new(BufWriter::new(file))
            }
        } else if opts.data_on_stdout() {
            Box::new(BufWriter::new(io::stdout()))
        } else {
            return Ok(None);
        };
        let records = Records::new(sink, opts.output_type())
            .map_err(|e| format!("Could not write the records: {e}"))?;
        Ok(Some(Self { records, pending }))
    }

    pub(super) fn finish(self) -> io::Result<()> {
        let Self { records, pending } = self;
        // On an error, `pending` removes the temporary or partial file.
        records.finish()?;
        match pending {
            Some(Pending::Replace(temp, dest)) => {
                temp.persist(dest)
                    .map_err(|e| io::Error::other(format!("{}: {}", dest.display(), e.error)))?;
            }
            Some(Pending::New(partial)) => partial.finish()?,
            None => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn clobber_rejects_auxiliary_inputs_including_unpaired_hives_and_sibling_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = |name: &str| dir.path().join(name);
        let options = DpapiOptions {
            clobber: true,
            pvk: vec![path("auxiliary.pvk")],
            ..Default::default()
        };
        let input = Input {
            path: path("record.vcrd"),
            shown: "record.vcrd".into(),
            kind: Kind::VaultCredential,
        };
        let walked = [path("SYSTEM"), path("Security")];
        let files = [
            "SYSTEM",
            "Security",
            "SYSTEM.log1",
            "security.LOG2",
            "auxiliary.pvk",
            "Policy.VPOL",
            "schema.VSCH",
        ];
        for file in files {
            fs::write(path(file), b"inert placeholder").unwrap();
        }
        for file in files {
            let err = check_destination(
                &path(file),
                &options,
                std::slice::from_ref(&input),
                &HashSet::new(),
                &walked,
            )
            .unwrap_err();
            assert!(err.contains("input file"), "{file}: {err}");
        }
    }

    struct FlushFailure;
    impl Write for FlushFailure {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("simulated flush failure"))
        }
    }

    #[test]
    fn without_clobber_the_report_claims_its_name_and_never_replaces_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out.csv");
        let opts = DpapiOptions {
            output: Some(out.clone()),
            ..Default::default()
        };
        let report = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        // Written in place, so no rename or hard link is needed to publish it.
        assert!(out.exists());
        let second = Report::start(&opts, &[], &HashSet::new(), &[]);
        assert!(second.err().unwrap().contains("already exists"));
        report.finish().unwrap();
        assert!(fs::read_to_string(&out).unwrap().starts_with("RecordType,"));
        assert_eq!(dir.path().read_dir().unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(out.metadata().unwrap().permissions().mode() & 0o077, 0);
        }
    }

    #[test]
    fn without_clobber_a_failed_report_is_removed() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out.csv");
        let opts = DpapiOptions {
            output: Some(out.clone()),
            ..Default::default()
        };
        // A failed flush when finishing.
        let mut report = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        report.records = Records::new(Box::new(FlushFailure), opts.output_type()).unwrap();
        assert_eq!(
            report.finish().unwrap_err().to_string(),
            "simulated flush failure"
        );
        assert!(!out.exists());
        // A run that stops early, after a failed write.
        let report = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        assert!(out.exists());
        drop(report);
        assert!(!out.exists());
        assert_eq!(dir.path().read_dir().unwrap().count(), 0);
    }

    #[test]
    fn replacing_a_partial_report_does_not_let_its_old_writer_remove_the_replacement() {
        for abort in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let out = dir.path().join("out.csv");
            let opts = DpapiOptions {
                output: Some(out.clone()),
                ..Default::default()
            };
            let report = Report::start(&opts, &[], &HashSet::new(), &[])
                .unwrap()
                .unwrap();
            // Simulate an operator archiving an open file and starting a new export.
            fs::rename(&out, dir.path().join("archived.csv")).unwrap();
            fs::write(&out, b"completed replacement").unwrap();
            if abort {
                drop(report);
            } else {
                assert!(report.finish().is_err());
            }
            assert_eq!(fs::read(&out).unwrap(), b"completed replacement");
        }
    }

    #[test]
    fn a_moved_report_cannot_succeed_at_the_missing_destination() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out.csv");
        let opts = DpapiOptions {
            output: Some(out.clone()),
            ..Default::default()
        };
        let report = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        fs::rename(&out, dir.path().join("moved.csv")).unwrap();
        let error = report.finish().unwrap_err();
        assert!(error.to_string().contains("out.csv"));
        assert!(!out.exists());
    }

    #[cfg(unix)]
    #[test]
    fn failed_writer_leaves_a_completed_concurrent_clobber_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out.csv");
        let opts = DpapiOptions {
            output: Some(out.clone()),
            ..Default::default()
        };
        let first = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        let replace = DpapiOptions {
            output: Some(out.clone()),
            clobber: true,
            ..Default::default()
        };
        Report::start(&replace, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap()
            .finish()
            .unwrap();
        let expected = fs::read(&out).unwrap();
        drop(first);
        assert_eq!(fs::read(&out).unwrap(), expected);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_back_to_the_open_file_is_not_a_regular_report() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out.csv");
        let opts = DpapiOptions {
            output: Some(out.clone()),
            ..Default::default()
        };
        let report = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        let moved = dir.path().join("moved.csv");
        fs::rename(&out, &moved).unwrap();
        std::os::unix::fs::symlink(&moved, &out).unwrap();
        assert!(report.finish().is_err());
        assert_eq!(fs::read_link(&out).unwrap(), moved);
    }

    #[cfg(unix)]
    fn check_replaced_parent(replace: impl FnOnce(&Path)) {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("drop");
        let moved = dir.path().join("archive");
        let out = folder.join("out.csv");
        let opts = DpapiOptions {
            output: Some(out.clone()),
            ..Default::default()
        };
        let report = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        fs::rename(&folder, &moved).unwrap();
        replace(&folder);
        let lookup_error = out.symlink_metadata().unwrap_err();
        let error = report.finish().unwrap_err();
        assert_eq!(error.kind(), lookup_error.kind());
        assert!(error.to_string().contains("out.csv"));
        assert!(folder.symlink_metadata().is_ok());
        let saved = fs::read_to_string(moved.join("out.csv")).unwrap();
        assert!(saved.starts_with("RecordType,"));
    }

    #[cfg(unix)]
    #[test]
    fn a_file_in_place_of_the_report_folder_is_an_error() {
        check_replaced_parent(|path| fs::write(path, b"unrelated").unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_loop_in_place_of_the_report_folder_is_an_error() {
        check_replaced_parent(|path| std::os::unix::fs::symlink(path, path).unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn a_report_in_a_write_only_folder_is_still_saved() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("drop");
        fs::create_dir(&folder).unwrap();
        let out = folder.join("out.csv");
        let opts = DpapiOptions {
            output: Some(out.clone()),
            ..Default::default()
        };
        let report = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        // Like a folder where files can be created but not read back: the name can't be
        // looked up any more (unless the tests run as root), but the open file can be written.
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o200)).unwrap();
        let finished = report.finish();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
        finished.unwrap();
        assert!(fs::read_to_string(&out).unwrap().starts_with("RecordType,"));
    }

    #[test]
    fn failed_flush_keeps_the_previous_report_and_removes_the_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out.csv");
        fs::write(&out, b"previous report").unwrap();
        let opts = DpapiOptions {
            output: Some(out.clone()),
            clobber: true,
            ..Default::default()
        };
        let mut report = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        report.records = Records::new(Box::new(FlushFailure), opts.output_type()).unwrap();
        assert_eq!(
            report.finish().unwrap_err().to_string(),
            "simulated flush failure"
        );
        assert_eq!(fs::read(out).unwrap(), b"previous report");
        assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    }
}
