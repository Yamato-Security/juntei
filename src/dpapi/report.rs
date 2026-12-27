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
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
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

pub(super) struct Report<'a> {
    pub(super) records: Records,
    pending: Option<(TempPath, &'a Path)>,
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
            // Stage beside the destination. tempfile creates owner-only files
            // on Unix even with a permissive umask. Never truncate an old inode.
            let (file, temp) = std::fs::create_dir_all(dir)
                .and_then(|_| NamedTempFile::new_in(dir))
                .map_err(|e| format!("Could not create a report in {}: {e}", dir.display()))?
                .into_parts();
            pending = Some((temp, path));
            Box::new(BufWriter::new(file))
        } else if opts.data_on_stdout() {
            Box::new(BufWriter::new(io::stdout()))
        } else {
            return Ok(None);
        };
        let records = Records::new(sink, opts.output_type())
            .map_err(|e| format!("Could not write the records: {e}"))?;
        Ok(Some(Self { records, pending }))
    }

    pub(super) fn finish(self, clobber: bool) -> io::Result<()> {
        self.records.finish()?;
        if let Some((temp, dest)) = self.pending {
            let saved = if clobber {
                temp.persist(dest)
            } else {
                temp.persist_noclobber(dest)
            };
            saved.map_err(|e| io::Error::other(format!("{}: {}", dest.display(), e.error)))?;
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

    #[test]
    fn no_clobber_still_applies_if_another_writer_finishes_first() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out.csv");
        let opts = DpapiOptions {
            output: Some(out.clone()),
            ..Default::default()
        };
        let report = Report::start(&opts, &[], &HashSet::new(), &[])
            .unwrap()
            .unwrap();
        assert!(!out.exists());
        fs::write(&out, b"other report").unwrap();
        assert!(report.finish(false).is_err());
        assert_eq!(fs::read(out).unwrap(), b"other report");
        assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    }

    #[test]
    fn failed_flush_keeps_the_previous_report_and_removes_the_temporary_file() {
        struct FlushFailure;
        impl Write for FlushFailure {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                Ok(bytes.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Err(io::Error::other("simulated flush failure"))
            }
        }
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
            report.finish(true).unwrap_err().to_string(),
            "simulated flush failure"
        );
        assert_eq!(fs::read(out).unwrap(), b"previous report");
        assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    }
}
