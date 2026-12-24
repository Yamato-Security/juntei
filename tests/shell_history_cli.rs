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

//! `parse-file shell-history` and its `auto-parse` and `super-timeline` integration, on the files
//! in `test_files/shell_history/`: plaso's samples checked against plaso's own expected values,
//! history files that bash, zsh, fish, ksh93, Python, libedit and Node.js wrote (each checked
//! against what the program reads back from it), and damaged files written for these tests.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const FIXTURES: &str = "test_files/shell_history";
const LAB: &str = "test_files/shell_history/lab";
const UBUNTU: &str = "C/Users/analyst/AppData/Local/Packages/CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc/LocalState/rootfs";

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Run {
    fn all(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

fn run(args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_juntei"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("juntei runs");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    }
}

fn histories(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "shell-history"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

#[cfg(unix)]
#[test]
fn a_symlink_is_not_another_users_history() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Users/analyst");
    std::fs::create_dir_all(&root).unwrap();
    let other = tmp.path().join("private.txt");
    std::fs::write(&other, "echo unrelated\n").unwrap();
    let link = root.join(".bash_history");
    std::os::unix::fs::symlink(&other, &link).unwrap();
    for (option, path) in [("-d", &root), ("-f", &link)] {
        let r = histories(&[option, path.to_str().unwrap(), "-t", "jsonl"]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(r.stdout.is_empty(), "{}", r.all());
        assert!(r.stderr.contains("symbolic link"), "{}", r.all());
    }
}

/// The records of `-t jsonl` on stdout.
fn rows(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = histories(&all);
    assert_eq!(r.code, 0, "{}", r.all());
    r.stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The records of one fixture file.
fn file_rows(path: &str) -> Vec<Value> {
    rows(&["-f", fixture(path).to_str().unwrap()])
}

fn csv_rows(path: &Path) -> (Vec<String>, Vec<HashMap<String, String>>) {
    let mut reader = csv::Reader::from_path(path).unwrap();
    let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
    let rows = reader
        .records()
        .map(|record| {
            let record = record.unwrap();
            header
                .iter()
                .cloned()
                .zip(record.iter().map(String::from))
                .collect()
        })
        .collect();
    (header, rows)
}

fn text<'a>(row: &'a Value, field: &str) -> &'a str {
    row[field].as_str().unwrap_or_default()
}

fn commands<'a>(rows: impl IntoIterator<Item = &'a Value>) -> Vec<&'a str> {
    rows.into_iter().map(|row| text(row, "Command")).collect()
}

fn problems(row: &Value) -> Vec<&str> {
    row["Problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect()
}

fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(FIXTURES)
        .join(path)
}

/// Every file under `dir` with its SHA-256.
fn hashes(dir: &Path) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let digest = Sha256::digest(std::fs::read(&path).unwrap());
                out.insert(path, digest.iter().map(|b| format!("{b:02x}")).collect());
            }
        }
    }
    out
}

fn copy_tree(from: &Path, to: &Path) {
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            std::fs::create_dir_all(&target).unwrap();
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn plaso_samples_give_plasos_values() {
    // tests/parsers/text_plugins/bash_history.py: four entries; plaso joins the lines of the
    // multi-line command with spaces, where this command keeps the line feeds.
    let bash = file_rows("plaso/bash_history");
    assert_eq!(bash.len(), 4);
    assert_eq!(text(&bash[0], "Command"), "/usr/lib/plaso");
    assert_eq!(text(&bash[0], "Time"), "2013-10-01T12:36:17Z");
    let multi = text(&bash[3], "Command");
    assert_eq!(
        multi,
        "binary argument1 \"--params=\\\nparam1=foo,\nparam2=bar\n\" argument2"
    );
    assert_eq!(
        multi.replace('\n', " "),
        "binary argument1 \"--params=\\ param1=foo, param2=bar \" argument2"
    );
    assert_eq!(text(&bash[3], "Time"), "2021-06-10T22:30:36Z");
    assert_eq!(bash[3]["LineNumber"], 8);
    for row in &bash {
        assert_eq!(text(row, "Shell"), "bash");
        assert!(problems(row).is_empty(), "{row}");
    }

    // The desynchronized file: a command before the first time stamp, then the same entries.
    let desync = file_rows("plaso/bash_history_desync");
    assert_eq!(desync.len(), 5);
    assert_eq!(text(&desync[0], "Command"), "/sbin/reboot");
    assert!(desync[0]["Time"].is_null());
    assert_eq!(text(&desync[1], "Command"), "/usr/lib/plaso");
    assert_eq!(text(&desync[1], "Time"), "2013-10-01T12:36:17Z");
    assert_eq!(text(&desync[4], "Command"), multi);
    assert_eq!(text(&desync[4], "Time"), "2021-06-10T22:30:36Z");

    // tests/parsers/text_plugins/zsh_extended_history.py: four entries.
    let zsh = file_rows("plaso/zsh_extended_history.txt");
    assert_eq!(zsh.len(), 4);
    assert_eq!(text(&zsh[0], "Shell"), "zsh");
    assert_eq!(text(&zsh[0], "Command"), "cd plaso");
    assert_eq!(text(&zsh[0], "Time"), "2016-03-12T08:26:50Z");
    assert_eq!(zsh[0]["DurationSeconds"], 0);
    // A line that ends with a backslash goes on in the next line, as zsh reads it.
    assert_eq!(
        text(&zsh[2], "Command"),
        "echo dfgdfg \\\n& touch /tmp/afile"
    );
    assert_eq!(zsh[3]["LineNumber"], 5);

    // tests/parsers/fish_history.py: ten entries.
    let fish = file_rows("plaso/fish_history");
    assert_eq!(fish.len(), 10);
    assert_eq!(text(&fish[0], "Shell"), "fish");
    assert_eq!(text(&fish[0], "Command"), "ll");
    assert_eq!(text(&fish[0], "Time"), "2021-04-29T22:53:00Z");
    assert_eq!(text(&fish[3], "Command"), "cp *.txt test");
    assert_eq!(fish[3]["Paths"], serde_json::json!(["test"]));
    assert!(fish[..9].iter().all(|row| problems(row).is_empty()));
    // The file ends without a line feed after the last item's path, which fish does not read.
    assert_eq!(fish[9]["Paths"], serde_json::json!(["plaso"]));
    assert_eq!(
        problems(&fish[9]),
        [
            "the file ends without a line feed (it may have been cut short): fish does not read \
          this last line"
        ]
    );
}

#[test]
fn files_the_shells_wrote_are_read_as_the_shells_read_them() {
    let rows = rows(&["-d", LAB]);
    assert_eq!(rows.len(), 99);
    let of = |path: &str| -> Vec<&Value> {
        rows.iter()
            .filter(|row| text(row, "SourceFile") == path)
            .collect()
    };

    // bash without HISTTIMEFORMAT: one command per line, no times.
    let plain = of("C/Users/analyst/.bash_history");
    assert_eq!(plain.len(), 13);
    assert!(plain.iter().all(|row| row["Time"].is_null()));
    assert_eq!(
        text(plain[5], "Command"),
        "for host in host01 host02; do   ping -c 1 \"$host\"; done"
    );
    assert_eq!(text(plain[11], "Command"), "echo 日本語");
    assert_eq!(text(plain[0], "User"), "analyst");
    assert_eq!(text(plain[0], "UserSource"), "ProfilePath");
    assert_eq!(text(plain[0], "Profile"), "analyst");
    assert!(plain[0]["Distribution"].is_null());

    // bash with time stamps and lithist: multi-line commands in one entry.
    let timed = of(&format!("{UBUNTU}/home/analyst/.bash_history"));
    assert_eq!(timed.len(), 10);
    assert!(timed.iter().all(|row| !row["Time"].is_null()));
    assert_eq!(text(timed[1], "Command"), "cd ~/cases");
    assert_eq!(text(timed[1], "Time"), "2026-12-24T05:03:27Z");
    assert_eq!(timed[1]["LineNumber"], 4);
    assert_eq!(
        text(timed[5], "Command"),
        "for host in host01 host02; do\n  ping -c 1 \"$host\"\ndone"
    );
    assert_eq!(
        text(timed[6], "Command"),
        "cat <<'EOF' > run.sh\n#!/bin/sh\nwhoami\nEOF\n"
    );
    assert_eq!(text(timed[0], "User"), "analyst");
    assert_eq!(text(timed[0], "UserSource"), "HomePath");
    assert_eq!(text(timed[0], "Profile"), "analyst");
    assert_eq!(
        text(timed[0], "Distribution"),
        "CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc"
    );

    // zsh with EXTENDED_HISTORY: start times and durations.
    let zsh = of(&format!("{UBUNTU}/home/analyst/.zsh_history"));
    assert_eq!(zsh.len(), 11);
    assert_eq!(text(zsh[3], "Command"), "sleep 2");
    assert_eq!(text(zsh[3], "Time"), "2026-12-24T05:07:24Z");
    assert_eq!(zsh[3]["DurationSeconds"], 2);
    assert_eq!(
        text(zsh[4], "Command"),
        ": a command that starts with a colon"
    );
    assert_eq!(text(zsh[2], "Command"), "echo 日本語のメモ");
    assert_eq!(text(zsh[8], "Command"), "echo 'line one' \\\n'line two'");
    assert_eq!(zsh[8]["LineNumber"], 11);
    // Without EXTENDED_HISTORY, the same commands without times.
    let zhistory = of("C/Users/analyst/AppData/Local/lxss/home/analyst/.zhistory");
    assert_eq!(
        commands(zhistory.iter().copied())[1..],
        commands(zsh.iter().copied())[1..]
    );
    assert!(zhistory.iter().all(|row| row["Time"].is_null()));
    assert_eq!(text(zhistory[0], "Distribution"), "lxss");

    // fish: times, paths and escapes.
    let fish = of(&format!(
        "{UBUNTU}/home/analyst/.local/share/fish/fish_history"
    ));
    assert_eq!(fish.len(), 8);
    assert_eq!(text(fish[0], "Command"), "cd cases");
    assert_eq!(fish[0]["Paths"], serde_json::json!(["cases"]));
    assert_eq!(text(fish[3], "Command"), "echo 'back\\slash'");
    assert_eq!(text(fish[4], "Command"), "for i in 1 2\necho $i\nend");
    assert_eq!(text(fish[7], "Time"), "2026-12-24T05:09:13Z");
    assert_eq!(text(fish[0], "User"), "analyst");

    // ksh93's binary file: r writes a command, cancels it and writes the command that ran.
    let ksh = of(&format!("{UBUNTU}/root/.sh_history"));
    assert_eq!(ksh.len(), 8);
    assert_eq!(text(ksh[0], "Shell"), "ksh");
    assert_eq!(text(ksh[4], "Command"), "r print");
    assert!(ksh[4]["EntryNumber"].is_null());
    assert!(problems(ksh[4])[0].contains("ksh cancelled this command"));
    assert_eq!(text(ksh[5], "Command"), "print hello");
    assert_eq!(ksh[5]["EntryNumber"], 5);
    assert!(ksh.iter().all(|row| row["LineNumber"].is_null()));
    assert_eq!(ksh[1]["Offset"], 14);
    assert_eq!(text(ksh[0], "User"), "root");
    assert_eq!(text(ksh[0], "UserSource"), "HomePath");
    // bash in POSIX mode also writes .sh_history, as text.
    let sh = of("C/Users/analyst/AppData/Local/lxss/root/.sh_history");
    assert_eq!(
        commands(sh.iter().copied()),
        [
            "id",
            "uname -a",
            "for f in *; do   echo \"$f\"; done",
            "exit"
        ]
    );
    assert_eq!(text(sh[0], "Shell"), "sh");

    // Python 3.13 and later: a multi-line command in one entry.
    let pyrepl = of("C/Users/analyst/.python_history");
    assert_eq!(pyrepl.len(), 5);
    assert_eq!(
        text(pyrepl[1], "Command"),
        "def double(x):\n    return x * 2\n    "
    );
    assert_eq!(pyrepl[2]["LineNumber"], 5);
    // GNU readline: one line per entry.
    let readline = of(&format!("{UBUNTU}/home/analyst/.python_history"));
    assert_eq!(readline.len(), 7);
    assert_eq!(text(readline[3], "Command"), "    return x * 2");
    // libedit: escaped characters, in a UTF-8 locale and in the C locale.
    let libedit =
        of("C/Users/analyst/AppData/Local/wsl/Debian/rootfs/home/analyst/.python_history");
    assert_eq!(libedit.len(), 6);
    assert_eq!(text(libedit[0], "Command"), "import os");
    assert_eq!(libedit[0]["LineNumber"], 2);
    assert_eq!(text(libedit[1], "Command"), "print('日本語')");
    assert_eq!(text(libedit[2], "Command"), "x = 'tab\there'");
    assert_eq!(
        text(libedit[3], "Command"),
        "path = \"C:\\\\Users\\\\analyst\""
    );
    assert_eq!(
        text(libedit[4], "Command"),
        "for i in range(3):\n    print(i)"
    );
    assert_eq!(text(libedit[0], "Distribution"), "Debian");
    let c_locale = of("C/Users/analyst/AppData/Local/wsl/Debian/rootfs/root/.python_history");
    assert_eq!(
        commands(c_locale.iter().copied()),
        ["print('日本語')", "s = 'a b'"]
    );
    assert_eq!(text(c_locale[0], "User"), "root");

    // Node.js: newest first. Node.js 22 keeps each line of a function; 24 keeps it whole.
    let node22 = of("C/Users/analyst/.node_repl_history");
    assert_eq!(node22.len(), 8);
    assert_eq!(text(node22[0], "Command"), ".exit");
    assert_eq!(node22[0]["EntryNumber"], 8);
    assert_eq!(text(node22[7], "Command"), "const os = require('os')");
    assert_eq!(node22[7]["EntryNumber"], 1);
    let node24 = of("C/WSL/kali-linux/rootfs/home/analyst/.node_repl_history");
    assert_eq!(node24.len(), 6);
    assert_eq!(
        text(node24[3], "Command"),
        "function double(x) {\n  return x * 2\n}"
    );
    assert_eq!(node24[3]["EntryNumber"], 3);
    // A distribution imported to a folder of its own (wsl --import) names no Windows profile.
    assert_eq!(text(node24[0], "Distribution"), "kali-linux");
    assert!(node24[0]["Profile"].is_null());
    assert_eq!(text(node24[0], "User"), "analyst");

    // Only the bash file with time stamps, zsh's extended file and fish have times.
    let timed: usize = rows.iter().filter(|row| !row["Time"].is_null()).count();
    assert_eq!(timed, 10 + 11 + 8);
    for row in &rows {
        let source = text(row, "SourceFile");
        assert!(!source.contains('\\') && !Path::new(source).is_absolute());
    }

    // A file under another name, read with -f: Node.js left the end of an older line behind.
    let stale = file_rows("lab/other/stale-tail.node_repl_history");
    assert_eq!(
        commands(&stale),
        [
            ".exit",
            "2 + 2re('fs').readFileSync('/etc/hostname', 'utf8')"
        ]
    );
    assert!(stale[0]["User"].is_null());
}

#[test]
fn damaged_and_unusual_files_are_read_and_reported() {
    // bash: odd time stamps get no time, and every odd thing is in Problems.
    let bash = file_rows("synthetic/edge.bash_history");
    assert_eq!(bash.len(), 11);
    assert_eq!(text(&bash[0], "Command"), "# a comment typed at the prompt");
    assert_eq!(text(&bash[1], "Command"), "uptime");
    assert_eq!(text(&bash[2], "Command"), "ls -la");
    assert_eq!(text(&bash[2], "Time"), "2026-12-24T05:03:27Z");
    assert!(problems(&bash[3])[0].contains("has more than digits after #"));
    assert!(bash[3]["Time"].is_null());
    // A time stamp without a command after it.
    assert!(bash[4]["Command"].is_null());
    assert!(bash[4]["EntryNumber"].is_null());
    assert_eq!(text(&bash[4], "Time"), "2026-12-24T05:03:40Z");
    assert!(problems(&bash[5])[0].contains("invalid UTF-8"));
    assert!(problems(&bash[6])[0].contains("the time stamp is 0"));
    assert!(problems(&bash[7])[0].contains("too large"));
    assert!(problems(&bash[8])[0].contains("before 2004"));
    assert_eq!(
        text(&bash[9], "Command"),
        "cat <<'EOF' > run.sh\n#!/bin/sh\n\nEOF"
    );
    assert!(problems(&bash[10])[0].contains("bash does not read this last line"));
    assert_eq!(bash[10]["EntryNumber"], 10);

    // zsh.
    let zsh = file_rows("synthetic/edge.zsh_history");
    assert_eq!(zsh.len(), 9);
    assert_eq!(text(&zsh[0], "Command"), ": not an extended line");
    assert!(problems(&zsh[0])[0].contains("zsh reads an empty command"));
    assert!(zsh[2]["Time"].is_null());
    assert!(problems(&zsh[2])[0].contains("start time is 0"));
    assert_eq!(text(&zsh[3], "Time"), "1970-01-01T00:00:15Z");
    // An old file's finish time becomes a duration.
    assert_eq!(zsh[4]["DurationSeconds"], 5);
    assert!(problems(&zsh[5])[0].contains("invalid UTF-8"));
    assert_eq!(text(&zsh[6], "Command"), ": plain with a colon");
    assert!(problems(&zsh[7])[0].contains("zsh stops reading the file here"));
    assert!(problems(&zsh[8])[0].contains("drops this command"));

    // fish.
    let fish = file_rows("synthetic/edge.fish_history");
    assert_eq!(fish.len(), 9);
    assert_eq!(text(&fish[0], "Command"), "printf 'a\\nb'\nprintf done");
    assert_eq!(text(&fish[1], "Time"), "2026-12-24T05:09:50Z");
    assert_eq!(text(&fish[1], "FirstRunTime"), "2026-12-24T05:08:30Z");
    assert!(
        problems(&fish[2])
            .iter()
            .any(|p| p.contains("fish cuts it"))
    );
    assert!(
        problems(&fish[2])
            .iter()
            .any(|p| p.contains("not a number"))
    );
    assert_eq!(text(&fish[3], "Command"), "stray text line");
    assert!(fish[3]["EntryNumber"].is_null());
    assert_eq!(fish[4]["Paths"], serde_json::json!(["notes.txt"]));
    assert!(problems(&fish[4])[0].contains("colour"));
    assert!(problems(&fish[5])[0].contains("NUL"));
    assert!(problems(&fish[6])[0].contains("without a colon"));
    assert!(problems(&fish[7])[0].contains("no when line"));
    assert!(problems(&fish[8])[0].contains("fish does not read this last line"));

    // libedit's escapes.
    let libedit = file_rows("synthetic/libedit.python_history");
    assert_eq!(
        commands(&libedit),
        [
            "print(\"tab\tand space\")",
            "日",
            "bad\\400octal",
            "bad\\Mxmeta",
            "trailing\\",
            "xAy",
        ]
    );
    assert!(libedit[0]["Shell"].is_null() || text(&libedit[0], "Shell") == "python");
    assert!(problems(&libedit[2])[0].contains("libedit cannot read the escape at byte 3"));

    // The new Python REPL, and Windows line breaks.
    let unfinished = file_rows("synthetic/unfinished.python_history");
    assert_eq!(
        commands(&unfinished),
        ["import sys", "for i in range(2):\n    print(i)"]
    );
    assert!(problems(&unfinished[1])[0].contains("the REPL drops it"));
    let crlf = file_rows("synthetic/crlf.python_history");
    assert_eq!(commands(&crlf), ["import os", "os.listdir('.')"]);
    assert!(problems(&crlf[0])[0].contains("CR LF"));
    let node = file_rows("synthetic/crlf.node_repl_history");
    assert_eq!(commands(&node), [".exit", "1 + 1", "const a = 1"]);
    assert!(node.iter().all(|row| problems(row).is_empty()));

    // ksh93.
    let ksh = file_rows("synthetic/edge.sh_history");
    assert_eq!(commands(&ksh), ["ls", "r ls", "ls", "whoami", "cut sho"]);
    let numbers: Vec<&Value> = ksh.iter().map(|row| &row["EntryNumber"]).collect();
    assert_eq!(
        numbers,
        [
            &Value::from(1),
            &Value::Null,
            &Value::from(2),
            &Value::from(3),
            &Value::Null
        ]
    );
    assert!(problems(&ksh[4])[0].contains("no NUL after it"));
    let marks = file_rows("synthetic/marks.sh_history");
    assert_eq!(commands(&marks), ["id", "pwd"]);
    assert!(problems(&marks[0])[0].contains("has no command before it"));
    let version = file_rows("synthetic/version7.sh_history");
    assert!(problems(&version[0])[0].contains("version 7"));

    // Other names: the content decides.
    let log = file_rows("synthetic/history.log");
    assert_eq!(text(&log[0], "Shell"), "zsh");
    assert_eq!(text(&log[0], "Time"), "2026-12-24T05:11:40Z");
    let notes = file_rows("synthetic/notes.txt");
    assert!(notes[0]["Shell"].is_null());
    assert_eq!(commands(&notes), ["ls", "whoami"]);
    assert!(problems(&notes[0])[0].contains("not a history file name"));

    let long = file_rows("synthetic/long-line.bash_history");
    assert_eq!(text(&long[0], "Command").len(), 70_005);
    assert_eq!(text(&long[1], "Command"), "ls");

    // Files without entries say why.
    let r = histories(&[
        "-f",
        fixture("synthetic/header-only.sh_history")
            .to_str()
            .unwrap(),
    ]);
    assert_eq!(r.code, 1);
    assert!(
        r.all()
            .contains("header-only.sh_history: the file ends inside ksh's two-byte header"),
        "{}",
        r.all()
    );
    assert!(
        r.all().contains("No shell history entries were found"),
        "{}",
        r.all()
    );
    let r = histories(&[
        "-f",
        fixture("synthetic/empty.bash_history").to_str().unwrap(),
    ]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("empty.bash_history: the file is empty"),
        "{}",
        r.all()
    );
}

#[test]
fn a_command_longer_than_one_mebibyte_is_cut_and_reported() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".bash_history");
    let mut data = b"echo ".to_vec();
    data.extend(std::iter::repeat_n(b'x', 1_200_000));
    data.extend(b"\nid\n");
    std::fs::write(&path, &data).unwrap();
    let rows = rows(&["-f", path.to_str().unwrap()]);
    assert_eq!(rows.len(), 2);
    assert_eq!(text(&rows[0], "Command").len(), 1 << 20);
    assert_eq!(
        problems(&rows[0]),
        ["the command is longer than 1048576 bytes: its last 151429 bytes are not shown"]
    );
    assert_eq!(text(&rows[1], "Command"), "id");
}

#[test]
fn csv_and_json_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("histories.csv");
    let r = histories(&["-d", FIXTURES, "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "History files: 13",
        "History files read: 13 (bash: 2, fish: 1, ksh: 1, node: 2, python: 4, sh: 1, zsh: 2)",
        "Entries: 99 (bash: 23, fish: 8, ksh: 8, node: 14, python: 20, sh: 4, zsh: 22)",
        "Entries with a time: 29 of 99",
        "Earliest and latest times: 2026-12-24T05:03:27Z – 2026-12-24T05:09:13Z",
        "Entries with problems (see Problems): 1",
        "analyst (WSL: CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc) (36 entries)",
        "root (WSL: lxss) (4 entries)",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    let (header, csv) = csv_rows(&out);
    assert_eq!(
        header,
        [
            "Time",
            "DurationSeconds",
            "FirstRunTime",
            "Shell",
            "Command",
            "EntryNumber",
            "LineNumber",
            "Offset",
            "User",
            "UserSource",
            "Profile",
            "Distribution",
            "Paths",
            "SourceFile",
            "Problems",
        ]
    );
    let json = rows(&["-d", FIXTURES]);
    assert_eq!(csv.len(), json.len());
    assert_eq!(csv.len(), 99);
    for (row, record) in csv.iter().zip(&json) {
        for column in &header {
            let value = &record[column];
            let want = match value {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Array(list) => list
                    .iter()
                    .map(|v| v.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join("; "),
                other => other.to_string(),
            };
            assert_eq!(row[column], want, "{column}");
        }
        assert!(row["SourceFile"].starts_with("lab/"));
    }

    // -t json writes the same records, pretty-printed.
    let pretty = histories(&["-d", FIXTURES, "-t", "json"]);
    assert_eq!(pretty.code, 0, "{}", pretty.all());
    let records: Vec<Value> = serde_json::Deserializer::from_str(&pretty.stdout)
        .into_iter::<Value>()
        .map(Result::unwrap)
        .collect();
    assert_eq!(records, json);
}

#[test]
fn other_folders_and_files_are_refused_and_leave_output_alone() {
    let dir = tempfile::tempdir().unwrap();
    // A history file name outside a profile or home folder is not a shell's history file.
    let documents = dir.path().join("C/Users/analyst/Documents");
    std::fs::create_dir_all(&documents).unwrap();
    std::fs::write(documents.join(".bash_history"), "ls\n").unwrap();
    let r = histories(&["-d", dir.path().to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("No shell history files"), "{}", r.all());
    assert!(r.all().contains("were found"), "{}", r.all());

    let home = dir.path().join("C/Users/bob");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join(".zsh_history"), []).unwrap();
    let saved = dir.path().join("report.csv");
    std::fs::write(&saved, b"existing report").unwrap();
    let r = histories(&[
        "-d",
        dir.path().to_str().unwrap(),
        "-o",
        saved.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains(".zsh_history: the file is empty"),
        "{}",
        r.all()
    );
    assert!(
        r.all().contains("No shell history entries were found"),
        "{}",
        r.all()
    );
    assert_eq!(std::fs::read(&saved).unwrap(), b"existing report");

    let r = histories(&["-f", dir.path().join("missing").to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "shell-history", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file shell-history <INPUT> [OPTIONS]",
        ".bash_history",
        "fish_history",
        ".node_repl_history",
        "--directory <DIR>",
        "--file <FILE>",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    let r = run(&["parse-file", "-h"]);
    assert!(r.stdout.contains("shell-history"), "{}", r.stdout);
}

#[test]
fn auto_parse_saves_the_histories_under_shell_history_and_the_timelines() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    let host1 = evidence.join("HOST1");
    copy_tree(&fixture("lab"), &host1);
    // Only the folders the programs use are read: not other/.
    let host2 = evidence.join("HOST2/C/Users/bob");
    std::fs::create_dir_all(&host2).unwrap();
    std::fs::write(host2.join(".bash_history"), []).unwrap();
    for host in ["HOST1", "HOST2"] {
        std::fs::create_dir_all(evidence.join(host).join("C/Windows/System32")).unwrap();
    }
    let before = hashes(&evidence);
    let output = dir.path().join("parsed");
    let timeline = dir.path().join("timeline.jsonl");
    let r = run(&[
        "auto-parse",
        "-d",
        evidence.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-j",
        timeline.to_str().unwrap(),
        "-Z",
        "+09:00",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(hashes(&evidence), before);

    let (header, rows) = csv_rows(&output.join("HOST1/ShellHistory/ShellHistory.csv"));
    assert_eq!(header[0], "Time");
    assert_eq!(rows.len(), 99);
    assert!(
        rows.iter()
            .all(|row| row["SourceFile"].starts_with("Users/analyst/")
                || row["SourceFile"].starts_with("WSL/kali-linux/")),
        "{:?}",
        rows.iter()
            .map(|row| &row["SourceFile"])
            .collect::<Vec<_>>()
    );
    // Times are shown at the offset -Z gives.
    let sleep = rows
        .iter()
        .find(|row| row["Command"] == "sleep 2" && !row["Time"].is_empty())
        .unwrap();
    assert_eq!(sleep["Time"], "2026-12-24T14:07:24+09:00");
    assert!(!output.join("HOST2/ShellHistory/ShellHistory.csv").exists());

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let tasks: Vec<&Value> = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|task| task["Artifact"] == "shell-history" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(tasks.len(), 2);
    for task in &tasks {
        assert_eq!(task["Category"], "ShellHistory");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..4], ["parse-file", "shell-history", "-d"]);
        if task["Comp"] == "HOST2" {
            assert_eq!(task["Status"], "skipped", "{task}");
        } else {
            assert_eq!(task["Status"], "succeeded", "{task}");
        }
    }

    for path in hashes(&output).into_keys() {
        let content = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
        let root = dir.path().to_string_lossy().into_owned();
        assert!(!content.contains(&root), "{} names {root}", path.display());
    }

    // super-timeline: one event per entry with a time.
    let out = dir.path().join("super.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        output.to_str().unwrap(),
        "--artifact",
        "shell-history",
        "-o",
        out.to_str().unwrap(),
        "-t",
        "jsonl",
        "-C",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events: Vec<Value> = std::fs::read_to_string(&out)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let timed = rows.iter().filter(|row| !row["Time"].is_empty()).count();
    assert_eq!(timed, 29);
    assert_eq!(events.len(), timed);
    let mut types: BTreeMap<String, usize> = BTreeMap::new();
    for event in &events {
        assert_eq!(event["Artifact"], "shell-history");
        assert_eq!(event["Comp"], "HOST1");
        assert_eq!(event["User"], "analyst");
        *types
            .entry(text(event, "TimestampType").to_owned())
            .or_default() += 1;
    }
    assert_eq!(types["bash command (history)"], 10);
    assert_eq!(types["zsh command (history)"], 11);
    assert_eq!(types["fish command (history)"], 8);
    let sleep = events.iter().find(|e| e["Path"] == "sleep 2").unwrap();
    assert_eq!(text(sleep, "Timestamp"), "2026-12-24T05:07:24.000000000Z");
}

#[test]
fn super_timeline_shows_first_runs_and_stamps_without_commands() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("evidence/HOST/C/Users/analyst");
    std::fs::create_dir_all(profile.join(".local/share/fish")).unwrap();
    std::fs::create_dir_all(dir.path().join("evidence/HOST/C/Windows/System32")).unwrap();
    std::fs::copy(
        fixture("synthetic/edge.fish_history"),
        profile.join(".local/share/fish/fish_history"),
    )
    .unwrap();
    std::fs::copy(
        fixture("synthetic/edge.bash_history"),
        profile.join(".bash_history"),
    )
    .unwrap();
    let output = dir.path().join("parsed");
    let r = run(&[
        "auto-parse",
        "-d",
        dir.path().join("evidence").to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let out = dir.path().join("super.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        output.to_str().unwrap(),
        "--artifact",
        "shell-history",
        "-o",
        out.to_str().unwrap(),
        "-t",
        "jsonl",
        "-C",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events: Vec<Value> = std::fs::read_to_string(&out)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let mut ssh: Vec<(&str, &str)> = events
        .iter()
        .filter(|e| e["Path"] == "ssh analyst@host01")
        .map(|e| (text(e, "Timestamp"), text(e, "TimestampType")))
        .collect();
    ssh.sort_unstable();
    assert_eq!(
        ssh,
        [
            (
                "2026-12-24T05:08:30.000000000Z",
                "fish command first run (history)"
            ),
            ("2026-12-24T05:09:50.000000000Z", "fish command (history)")
        ]
    );
    let stamp: Vec<&Value> = events
        .iter()
        .filter(|e| e["TimestampType"] == "Shell history time stamp without a command")
        .collect();
    assert_eq!(stamp.len(), 1);
    assert_eq!(
        text(stamp[0], "Timestamp"),
        "2026-12-24T05:03:40.000000000Z"
    );
    // Entries without a time are not in the timeline.
    assert!(!events.iter().any(|e| e["Path"] == "uptime"));
    assert!(events.iter().all(|e| e["User"] == "analyst"));
}
