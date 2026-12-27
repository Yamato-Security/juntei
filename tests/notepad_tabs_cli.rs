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

//! `parse-file notepad-tabs` and its `auto-parse` and `super-timeline` integration, on the files
//! of `test_files/notepad_tabs/`: Notepad 11.2609's files from a lab VM, the public samples of
//! ogmini's Notepad-State-Library and AbdulRhman Alfaifi's notepad_parser, and the synthetic
//! files `make_synthetic.py` writes (whose values these tests check).

use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const LAB: &str = "test_files/notepad_tabs/windows11";
const PACKAGE: &str = "Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe";
const SYNTHETIC: &str = "test_files/notepad_tabs/synthetic";
const OGMINI: &str = "test_files/notepad_tabs/ogmini";
const ALFAIFI: &str = "test_files/notepad_tabs/notepad_parser/samples";

// The lab tabs.
const SAVED_CRLF: &str = "8f26d31e-5348-4473-a2ee-abaae49a1e9c";
const SAVED_LF: &str = "8d2607fc-9d17-41ed-8cc7-527092c1246d";
const UTF16: &str = "bd35633a-ecc9-4e68-a7e1-9478acc282c8";
const ANSI: &str = "deab0578-6675-452d-8e55-01a81ec91ecf";
const JAPANESE: &str = "84289976-45ee-4f29-99cf-82abb208d71c";
const DRAFT: &str = "a5fe7595-b7c3-4a7a-9c86-a14c41a5812d";
const EDITED: &str = "40406216-e488-4ede-9b76-9c366e8148eb";
const CLOSED: &str = "db493f68-f9d7-422e-91d2-ca158e9e3e58";
const MARKDOWN: &str = "f4d3a5a5-4d3c-4ed6-84fd-16cb30dc76c1";
const SECOND: &str = "d5ddf31b-791f-4f73-95ae-1f085a3ae359";
const WINDOW: &str = "51a0c5de-5d34-46c0-82c7-4dc615c0dfec";
const WINDOW2: &str = "2fdcbe0a-11f3-406e-a3c6-30a5225c2c6c";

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

fn run_in(dir: &Path, args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_juntei"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("juntei runs");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    }
}

fn run(args: &[&str]) -> Run {
    run_in(Path::new(env!("CARGO_MANIFEST_DIR")), args)
}

fn tabs(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "notepad-tabs"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// The records of `-t jsonl` on stdout.
fn rows(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = tabs(&all);
    assert_eq!(r.code, 0, "{}", r.all());
    r.stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn lab(name: &str) -> String {
    format!("{LAB}/{name}")
}

fn tab<'a>(rows: &'a [Value], id: &str) -> &'a Value {
    rows.iter()
        .find(|r| r["RecordType"] == "Tab" && r["TabID"] == id)
        .unwrap_or_else(|| panic!("no tab {id}"))
}

fn windows<'a>(rows: &'a [Value], id: &str) -> Vec<&'a Value> {
    rows.iter()
        .filter(|r| r["RecordType"] == "Window" && r["WindowID"] == id)
        .collect()
}

fn problems(row: &Value) -> String {
    row["Problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect::<Vec<_>>()
        .join(" | ")
}

fn csv_rows(path: &Path) -> (Vec<String>, Vec<HashMap<String, String>>) {
    let mut reader = csv::Reader::from_path(path).unwrap();
    let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
    let rows = reader
        .records()
        .map(|r| {
            header
                .iter()
                .cloned()
                .zip(r.unwrap().iter().map(String::from))
                .collect()
        })
        .collect();
    (header, rows)
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

#[test]
fn unsaved_edits_are_replayed_while_notepad_runs() {
    let rows = rows(&["-d", &lab("running")]);
    assert_eq!(rows.len(), 9);
    for row in &rows {
        assert_eq!(row["User"], "analyst");
        assert_eq!(row["UserSource"], "ProfilePath");
        assert_eq!(problems(row), "");
    }

    // An untitled tab, typed with typos erased by Backspace and a word erased by Delete.
    let draft = tab(&rows, DRAFT);
    assert_eq!(draft["TabType"], "Untitled");
    assert_eq!(draft["TabStatus"], "Unsaved");
    assert_eq!(
        draft["Text"],
        "Unsaved draft typed in the lab.\nSecond draft line with a typo\n日本語の下書きです。\nLine \
         to trim: remove word."
    );
    assert_eq!(draft["UnsavedChunks"], 113);
    assert_eq!(draft["DeletedText"], serde_json::json!([" xyz", "THIS "]));
    assert!(draft["FilePath"].is_null() && draft["FileModified"].is_null());

    // A saved LF file changed without saving: the file's size and last write time as Notepad
    // read it (set on the VM to 2026-12-20T01:02:03.4567891Z before it was opened).
    let lf = tab(&rows, SAVED_LF);
    assert_eq!(lf["TabType"], "File");
    assert_eq!(lf["TabStatus"], "Modified");
    assert_eq!(lf["FilePath"], r"C:\Temp\notepad-claude\files\saved-lf.txt");
    assert_eq!(lf["FileModified"], "2026-12-20T01:02:03.456789100Z");
    assert_eq!(lf["SavedFileSize"], 66);
    assert_eq!(lf["Encoding"], "UTF-8");
    assert_eq!(lf["LineEndings"], "LF");
    assert_eq!(
        lf["Text"],
        "Draft notes kept with LF line endings.\nThe second line ends here.\nThird line typed \
         without saving."
    );
    assert_eq!(lf["UnsavedChunks"], 32);

    // A Japanese line added to a UTF-8 file with a byte order mark.
    let japanese = tab(&rows, JAPANESE);
    assert_eq!(
        japanese["FilePath"],
        r"C:\Temp\notepad-claude\files\メモ-utf8bom.txt"
    );
    assert_eq!(japanese["Encoding"], "UTF-8 with BOM");
    assert_eq!(japanese["FileModified"], "2026-12-22T05:06:07.000000100Z");
    assert_eq!(
        japanese["Text"],
        "日本語のメモです。\nSecond line in English.\n追加した行です。"
    );

    // A file Notepad saved, then changed again: its time is the save's.
    let edited = tab(&rows, EDITED);
    assert_eq!(edited["FileModified"], "2026-12-27T09:14:11.790440500Z");
    assert_eq!(edited["SavedFileSize"], 65);
    assert_eq!(edited["IsActiveTab"], true);
    assert_eq!(edited["TabPosition"], 7);

    // Files without unsaved changes keep only their path, encoding and line endings.
    for (id, encoding) in [(SAVED_CRLF, "UTF-8"), (UTF16, "UTF-16LE"), (ANSI, "ANSI")] {
        let row = tab(&rows, id);
        assert_eq!(row["TabStatus"], "Saved", "{id}");
        assert_eq!(row["Encoding"], encoding, "{id}");
        assert_eq!(row["LineEndings"], "CRLF", "{id}");
        assert!(row["Text"].is_null(), "{id}");
        assert!(row["FileModified"].is_null() && row["SavedFileSize"].is_null());
        assert!(row["FileSHA256"].is_null());
        assert_eq!(row["UnsavedChunks"], 0);
        assert_eq!(row["WordWrap"], true);
        assert_eq!(row["Formatting"], "Unformatted");
        assert_eq!(row["Options"], "010101");
    }

    // Tabs follow the window's order.
    let order: Vec<&str> = rows
        .iter()
        .filter(|r| r["RecordType"] == "Tab")
        .map(|r| r["TabID"].as_str().unwrap())
        .collect();
    assert_eq!(
        order,
        [SAVED_CRLF, SAVED_LF, UTF16, ANSI, JAPANESE, DRAFT, EDITED]
    );

    // The window: the current copy, and the older one that still names a closed tab.
    let copies = windows(&rows, WINDOW);
    assert_eq!(copies.len(), 2);
    let current = copies[0];
    assert_eq!(current["IsCurrent"], true);
    assert_eq!(current["Sequence"], 13);
    assert_eq!(current["TabCount"], 7);
    assert_eq!(current["ActiveTabID"], EDITED);
    assert_eq!(current["ActiveTabPosition"], 7);
    assert_eq!(current["WindowLeft"], 101);
    assert_eq!(current["WindowBottom"], 569);
    assert_eq!(current["WindowWidth"], 960);
    assert_eq!(current["WindowHeight"], 468);
    assert_eq!(current["SlackBytes"], 0);
    assert!(current["MissingTabFiles"].is_null());
    assert!(
        current["SourceFile"]
            .as_str()
            .unwrap()
            .ends_with(&format!("LocalState/WindowState/{WINDOW}.1.bin"))
    );
    let older = copies[1];
    assert_eq!(older["IsCurrent"], false);
    assert_eq!(older["Sequence"], 12);
    assert_eq!(older["TabCount"], 8);
    assert_eq!(older["ActiveTabID"], CLOSED);
    assert_eq!(older["MissingTabFiles"], serde_json::json!([CLOSED]));
}

#[test]
fn closing_notepad_writes_the_edits_into_the_text_and_keeps_state_files() {
    let rows = rows(&["-d", &lab("closed")]);
    assert_eq!(rows.len(), 9);
    let draft = tab(&rows, DRAFT);
    assert_eq!(draft["UnsavedChunks"], 0);
    assert!(draft["DeletedText"].is_null());
    assert!(
        draft["Text"]
            .as_str()
            .unwrap()
            .ends_with("Line to trim: remove word.")
    );
    // The selection Notepad stores on closing.
    assert_eq!(draft["SelectionStart"], 87);
    assert_eq!(draft["SelectionEnd"], 94);
    assert_eq!(tab(&rows, SAVED_LF)["SelectionStart"], 98);

    // Tabs without new edits get a state file: its selection and settings are shown.
    let saved = tab(&rows, SAVED_CRLF);
    assert_eq!(saved["Sequence"], 0);
    assert_eq!(
        saved["StateFile"],
        format!("{PACKAGE}/LocalState/TabState/{SAVED_CRLF}.0.bin")
    );
    assert!(tab(&rows, DRAFT)["StateFile"].is_null());
}

#[test]
fn a_second_window_and_a_markdown_tab() {
    let rows = rows(&["-d", &lab("reopened")]);
    let second = tab(&rows, SECOND);
    assert_eq!(second["WindowID"], WINDOW2);
    assert_eq!(second["TabPosition"], 1);
    assert_eq!(second["IsActiveTab"], true);
    assert_eq!(second["Text"], "Second window note.");
    let window2 = windows(&rows, WINDOW2);
    assert_eq!(window2.len(), 1);
    assert_eq!(window2[0]["IsCurrent"], true);

    let markdown = tab(&rows, MARKDOWN);
    assert_eq!(markdown["Formatting"], "Markdown");
    assert_eq!(markdown["Options"], "010102");
    assert_eq!(
        markdown["Text"],
        "**Bold words** then plain words.\n\nA second formatted line.\n\n"
    );
    // Reopened and edited: the flushed text plus new edit chunks.
    let draft = tab(&rows, DRAFT);
    assert_eq!(draft["UnsavedChunks"], 21);
    assert!(
        draft["Text"]
            .as_str()
            .unwrap()
            .ends_with("remove word.\nReopened and edited.")
    );

    // After the Markdown tab and a new empty tab were closed, the older window copy names
    // only the empty tab: each copy is one change behind the other.
    let rows = self::rows(&["-d", &lab("final")]);
    assert!(rows.iter().all(|r| r["TabID"] != MARKDOWN));
    let copies = windows(&rows, WINDOW);
    assert_eq!(copies[0]["Sequence"], 23);
    assert_eq!(
        copies[1]["MissingTabFiles"],
        serde_json::json!(["5f490142-7097-49e5-a020-fc777e7a5e14"])
    );
}

#[test]
fn the_public_samples_of_other_notepad_versions() {
    // ogmini's Notepad 11.2504 files (the 1.7 MB tab is left out: the window lists it).
    let rows = rows(&["-d", OGMINI]);
    assert_eq!(rows.len(), 7);
    let state = tab(&rows, "1d971dfe-9e67-4849-a7e5-a46f4100ad0b");
    assert_eq!(state["Sequence"], 1);
    assert!(state["StateFile"].as_str().unwrap().ends_with(".1.bin"));
    assert_eq!(state["FileModified"], "2025-08-02T19:51:07.559324800Z");
    let chunks = tab(&rows, "abb3d672-e5d2-4994-9bc3-483a44805b16");
    assert_eq!(chunks["UnsavedChunks"], 70);
    assert_eq!(
        chunks["Text"],
        "This tab has never been saved and should have unsaved buffer"
    );
    let current = windows(&rows, "7e53e928-c430-4045-95f5-0619f1d906dd")[0];
    assert_eq!(current["Sequence"], 12);
    assert_eq!(
        current["MissingTabFiles"],
        serde_json::json!(["215c7345-13c2-440a-b6bb-df737db3f327"])
    );
    assert!(rows.iter().all(|r| r["User"].is_null()));

    // Alfaifi's samples: 2024 versions kept a file tab's text and SHA-256 and had two option
    // bytes; an Arabic file read right to left; a 2026 Markdown file shown as its syntax.
    let one = |path: &str| rows_of(&format!("{ALFAIFI}/{path}"));
    let arabic = one("saved/arabic/unsaved_mod/c5bf63ad-799d-4d39-a41a-fcc280410497.bin").remove(0);
    assert_eq!(arabic["RightToLeft"], true);
    assert_eq!(arabic["TabStatus"], "Modified");
    assert_eq!(arabic["UnsavedChunks"], 30);
    assert_eq!(
        arabic["FileSHA256"],
        "d1fb1dd9f2fcbb5e585756d3b2be5c9661c9e8d0d32ad73c657057ab444cb3d3"
    );
    assert_eq!(arabic["Options"], "0101");
    assert!(arabic["Formatting"].is_null());
    assert_eq!(
        arabic["Text"],
        "ملف تجربة, هذا الملف محفوظ\nتعديل على الملف غير محفوظ"
    );
    let saved = one("saved/english/rtl_unset/22bb38a5-0bf4-4ff5-8aec-b821a534b3e0.bin").remove(0);
    assert_eq!(saved["TabStatus"], "Saved");
    assert_eq!(saved["Text"], "This is a test file, this file is saved");
    assert_eq!(saved["FileModified"], "2024-08-11T16:55:41.282161800Z");
    let markdown = one("vers/26200.6584/9bad4cfd-7ba4-4b42-b219-5bb0e82464fc.bin").remove(0);
    assert_eq!(markdown["Formatting"], "Markdown");
    assert!(markdown["FileSHA256"].is_null());
}

fn rows_of(file: &str) -> Vec<Value> {
    rows(&["-f", file])
}

#[test]
fn synthetic_tabs_state_files_and_windows() {
    let rows = rows(&["-d", &format!("{SYNTHETIC}/Users")]);
    let id = |n: u32| format!("11111111-0000-4000-8000-{n:012x}");

    let typed = tab(&rows, &id(1));
    assert_eq!(typed["User"], "sample");
    assert_eq!(typed["Text"], "Shopping list: milk, rice 🍚\n牛乳");
    assert_eq!(typed["UnsavedChunks"], 27);
    assert_eq!(
        typed["DeletedText"],
        serde_json::json!(["st", "eggs, ", "bread"])
    );

    let old = tab(&rows, &id(2));
    assert_eq!(old["TabStatus"], "Saved");
    assert_eq!(old["Encoding"], "UTF-16BE");
    assert_eq!(old["LineEndings"], "CR");
    assert_eq!(old["FileModified"], "2026-12-01T08:30:00.123456700Z");
    assert_eq!(old["SavedFileSize"], 48);
    assert_eq!(
        old["FileSHA256"],
        "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
    );
    assert_eq!(old["SelectionStart"], 5);
    assert_eq!(old["SelectionEnd"], 11);
    assert_eq!(old["RightToLeft"], true);
    assert_eq!(old["IsActiveTab"], true);

    // .1.bin is newer but fails its CRC32 check: .0.bin's selection and settings are shown.
    let state = tab(&rows, &id(3));
    assert_eq!(state["TabStatus"], "Modified");
    assert_eq!(state["Encoding"], "UTF-8 with BOM");
    assert_eq!(state["Sequence"], 2);
    assert!(state["StateFile"].as_str().unwrap().ends_with(".0.bin"));
    assert_eq!(state["SelectionStart"], 9);
    assert_eq!(state["WordWrap"], false);
    assert_eq!(state["ShowUnicode"], true);
    assert!(problems(state).contains(".1.bin: The CRC32 check fails"));

    let orphan = tab(&rows, &id(4));
    assert!(orphan["TabType"].is_null());
    assert_eq!(orphan["SelectionStart"], 7);
    assert_eq!(orphan["TabPosition"], 4);
    assert!(problems(orphan).contains(&format!("No tab file {}.bin was found", id(4))));

    let mismatch = tab(&rows, &id(5));
    assert_eq!(mismatch["SelectionStart"], 5);
    assert!(mismatch["StateFile"].is_null());
    assert!(problems(mismatch).contains("belongs to a tab file of 40 bytes"));

    let window = windows(&rows, "22222222-0000-4000-8000-000000000001");
    assert_eq!(window[0]["Sequence"], 7);
    assert_eq!(window[0]["WindowLeft"], -8);
    assert_eq!(window[0]["SlackBytes"], 20);
    assert_eq!(window[0]["ActiveTabID"], id(2));
    assert_eq!(
        window[0]["MissingTabFiles"],
        serde_json::json!([id(4), id(0x99)])
    );
    assert_eq!(window[1]["IsCurrent"], false);
}

#[test]
fn damaged_files_keep_what_can_be_read() {
    let r = tabs(&["-d", &format!("{SYNTHETIC}/damaged"), "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr
            .contains("000000000007.bin: Not a Notepad state file")
    );
    assert!(r.stderr.contains("000000000008.bin: The file is empty"));
    let rows: Vec<Value> = r
        .stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let id = |n: u32| format!("33333333-0000-4000-8000-{n:012x}");
    let row = |n: u32| tab(&rows, &id(n));

    assert_eq!(row(1)["FilePath"], r"C:\Users\sample\Desktop\cut.txt");
    assert!(row(1)["TabStatus"].is_null());
    assert!(problems(row(1)).contains("The file ends inside the file size"));
    assert_eq!(row(2)["Text"], "Text th");
    assert!(problems(row(2)).contains("7 of 31 characters were read"));
    assert_eq!(row(3)["Text"], "Text that is long enough to cut here");
    assert!(problems(row(3)).contains("The tab fails its CRC32 check"));
    assert_eq!(row(4)["Text"], "abcde");
    assert!(problems(row(4)).contains("CRC32 check: 1 of 3 (chunk 2)"));
    assert_eq!(row(5)["Text"], "short!");
    assert!(problems(row(5)).contains("past the end of the text: 1"));
    assert_eq!(row(6)["TabType"], "Unknown (7)");
    assert!(
        rows.iter()
            .all(|r| r["TabID"] != id(7) && r["TabID"] != id(8))
    );
    assert!(problems(row(9)).contains("The path length (offset 4) is too long"));
    assert_eq!(row(10)["Text"], "xyzlonge");
    assert!(problems(row(10)).contains("Edit chunk 2 is cut off"));
    assert_eq!(row(11)["Text"], "ok \u{FFFD} bad");
    assert!(problems(row(11)).contains("unpaired UTF-16 surrogates"));
    assert!(row(12)["FileModified"].is_null());
    assert!(problems(row(12)).contains("out of range"));

    // Neither window copy is whole: the newer one places the tab, with its problems.
    let copies = windows(&rows, "44444444-0000-4000-8000-000000000001");
    assert_eq!(copies[0]["Sequence"], 5);
    assert_eq!(copies[0]["IsCurrent"], true);
    assert!(problems(copies[0]).contains("The active tab index 3 is outside the list of 1 tabs"));
    assert!(problems(copies[1]).contains("holds 1 of the 2 tab IDs"));
    assert!(copies[1]["SlackBytes"].is_null());
    assert_eq!(row(4)["WindowID"], "44444444-0000-4000-8000-000000000001");
    assert!(row(4)["IsActiveTab"].is_null());
    assert!(problems(row(4)).contains("damaged WindowState"));
}

#[test]
fn state_only_tab_names_the_copy_that_supplied_its_selection() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("TabState");
    std::fs::create_dir(&dir).unwrap();
    let id = "11111111-0000-4000-8000-000000000004";
    let earlier = fixture(&format!(
        "{SYNTHETIC}/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/{id}.0.bin"
    ));
    std::fs::copy(earlier, dir.join(format!("{id}.0.bin"))).unwrap();
    std::fs::copy(
        fixture(&format!("{SYNTHETIC}/exported/state-copy.dat")),
        dir.join(format!("{id}.1.bin")),
    )
    .unwrap();
    let records = rows(&["-d", temp.path().to_str().unwrap()]);
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert_eq!(record["SelectionStart"], 8);
    assert_eq!(record["StateFile"], format!("TabState/{id}.1.bin"));
    assert_eq!(record["SourceFile"], record["StateFile"]);
}

#[test]
fn files_under_other_names_are_recognized_by_their_content() {
    let exported = format!("{SYNTHETIC}/exported");
    let tab = rows_of(&format!("{exported}/tab-copy.dat")).remove(0);
    assert_eq!(tab["Text"], "Exported tab");
    assert!(tab["TabID"].is_null());
    let window = rows_of(&format!("{exported}/window-copy.dat")).remove(0);
    assert_eq!(window["RecordType"], "Window");
    assert_eq!(window["TabCount"], 1);
    assert_eq!(window["IsCurrent"], true);
    let state = rows_of(&format!("{exported}/state-copy.dat")).remove(0);
    assert_eq!(state["RecordType"], "Tab");
    assert_eq!(state["SelectionStart"], 8);
    assert_eq!(state["StateFile"], "state-copy.dat");

    // A tab file with -f brings its state files; a state file brings its tab file.
    let folder = format!("{}/{PACKAGE}/LocalState/TabState", lab("final"));
    for name in [format!("{EDITED}.bin"), format!("{EDITED}.0.bin")] {
        let rows = rows_of(&format!("{folder}/{name}"));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["SourceFile"], format!("TabState/{EDITED}.bin"));
        assert_eq!(rows[0]["StateFile"], format!("TabState/{EDITED}.1.bin"));
        assert_eq!(rows[0]["User"], "analyst");
    }
    // A WindowState file with -f brings its other copy.
    let window = format!(
        "{}/{PACKAGE}/LocalState/WindowState/{WINDOW}.0.bin",
        lab("final")
    );
    let rows = rows_of(&window);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["IsCurrent"], true);
    assert_eq!(rows[0]["SourceFile"], format!("WindowState/{WINDOW}.1.bin"));
}

#[test]
fn relative_paths_and_the_user_from_the_profile_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("evidence");
    copy_tree(&fixture(&lab("closed")), &root);
    let local = root.join(PACKAGE).join("LocalState");
    for (dir, arg, path) in [
        (&local, "-d", "."),
        (&local, "-d", "TabState"),
        (&root, "-d", "."),
    ] {
        let r = run_in(
            dir,
            &[
                "parse-file",
                "notepad-tabs",
                arg,
                path,
                "-K",
                "-q",
                "-t",
                "jsonl",
            ],
        );
        assert_eq!(r.code, 0, "{}", r.all());
        let rows: Vec<Value> = r
            .stdout
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let draft = tab(&rows, DRAFT);
        assert_eq!(draft["User"], "analyst", "{path}");
        let source = draft["SourceFile"].as_str().unwrap();
        assert!(
            !source.starts_with('/') && !source.contains(':'),
            "{source}"
        );
        assert!(source.ends_with(&format!("{DRAFT}.bin")));
    }

    // A copy outside a profile's package folder has no user: the analyst's own folders are
    // never taken for one.
    let copy = tmp.path().join("Users/examiner/Desktop/copy/TabState");
    copy_tree(&local.join("TabState"), &copy);
    let rows = rows(&["-d", copy.parent().unwrap().to_str().unwrap()]);
    assert!(rows.iter().all(|r| r["User"].is_null()));
}

#[test]
fn csv_json_and_jsonl_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let input = format!("{SYNTHETIC}/Users");
    let out = dir.path().join("tabs.csv");
    let r = tabs(&["-d", &input, "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.all());
    let (header, csv) = csv_rows(&out);
    let json = rows(&["-d", &input]);
    assert_eq!(csv.len(), json.len());
    assert_eq!(header[0], "RecordType");
    for (row, record) in csv.iter().zip(&json) {
        let keys: Vec<&String> = record.as_object().unwrap().keys().collect();
        assert_eq!(header.iter().collect::<Vec<_>>(), keys);
        for (key, value) in record.as_object().unwrap() {
            let expected = match value {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Array(items) => items
                    .iter()
                    .map(|i| i.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join("; "),
                other => other.to_string(),
            };
            assert_eq!(row[key], expected, "{key}");
        }
    }
    let pretty = dir.path().join("tabs.json");
    let r = tabs(&["-d", &input, "-o", pretty.to_str().unwrap(), "-t", "json"]);
    assert_eq!(r.code, 0, "{}", r.all());
    let text = std::fs::read_to_string(&pretty).unwrap();
    assert!(text.starts_with("{\n  \"RecordType\""));
    let pretty_rows: Vec<Value> = serde_json::Deserializer::from_str(&text)
        .into_iter()
        .map(Result::unwrap)
        .collect();
    assert_eq!(pretty_rows, json);
}

#[test]
fn the_summary_lists_tabs_with_unsaved_text() {
    let r = run(&["parse-file", "notepad-tabs", "-d", &lab("running"), "-K"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "Notepad folders with tabs or windows: 1 (analyst: 1)",
        "Tabs: 7 (File: 6, Untitled: 1)",
        "Tab status: Modified: 3, Saved: 3, Unsaved: 1",
        "WindowState files: 2",
        "Tabs with unsaved text:",
        r#"Unsaved  (untitled)  "Unsaved draft typed in the lab.", 113 unsaved edits  [analyst]"#,
        r#"Modified  C:\Temp\notepad-claude\files\saved-lf.txt  "Draft notes kept with LF line endings.", 32 unsaved edits"#,
        "To save every record, add -o <FILE>",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
}

#[test]
fn other_inputs_and_outputs_are_refused() {
    let r = tabs(&["-d", "test_files/pca"]);
    assert_eq!(r.code, 1);
    assert!(
        r.all()
            .contains("No Notepad TabState or WindowState files were found"),
        "{}",
        r.all()
    );
    let r = tabs(&["-f", "test_files/does-not-exist"]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());

    // Only empty state files: nothing to report, in the words auto-parse skips a task on.
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("LocalState/TabState");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{DRAFT}.1.bin")), b"").unwrap();
    let r = tabs(&["-d", dir.path().to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("No Notepad tabs or windows were found"),
        "{}",
        r.all()
    );

    // An input file is never the output, even with -C.
    let target = folder.join(format!("{DRAFT}.bin"));
    std::fs::copy(
        fixture(&format!(
            "{}/{PACKAGE}/LocalState/TabState/{DRAFT}.bin",
            lab("closed")
        )),
        &target,
    )
    .unwrap();
    let before = std::fs::read(&target).unwrap();
    let r = tabs(&[
        "-d",
        dir.path().to_str().unwrap(),
        "-o",
        target.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read(&target).unwrap(), before);
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "notepad-tabs", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file notepad-tabs <INPUT> [OPTIONS]",
        "TabState and WindowState",
        "--directory <DIR>",
        "--file <FILE>",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    let r = run(&["parse-file", "-h"]);
    assert!(r.stdout.contains("notepad-tabs"), "{}", r.stdout);
}

#[test]
fn auto_parse_saves_the_tabs_under_file_and_folder_opening_and_the_timelines() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    copy_tree(&fixture(&lab("running")), &evidence.join("HOST1/C"));
    std::fs::create_dir_all(evidence.join("HOST2/C/Windows/System32")).unwrap();
    std::fs::create_dir_all(evidence.join("HOST1/C/Windows/System32")).unwrap();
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
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());

    let (header, rows) = csv_rows(&output.join("HOST1/FileAndFolderOpening/NotepadTabs.csv"));
    assert_eq!(header[0], "RecordType");
    assert_eq!(rows.len(), 9);
    assert!(rows.iter().any(|row| row["TabID"] == DRAFT
        && row["User"] == "analyst"
        && row["SourceFile"].starts_with("Users/analyst/AppData/")));
    assert!(
        !output
            .join("HOST2/FileAndFolderOpening/NotepadTabs.csv")
            .exists()
    );

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let task = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| {
            task["Artifact"] == "notepad-tabs"
                && task["Purpose"] == "artifact"
                && task["Comp"] == "HOST1"
        })
        .unwrap();
    assert_eq!(task["Category"], "FileAndFolderOpening");
    assert_eq!(task["Status"], "succeeded", "{task}");
    assert_eq!(task["Command"][1], "parse-file");
    assert_eq!(task["Command"][2], "notepad-tabs");

    let combined = std::fs::read_to_string(&timeline)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|record| record["Artifact"] == "notepad-tabs")
        .count();
    assert_eq!(combined, 9);

    // super-timeline: only the three modified file tabs have a time, the file's.
    let out = dir.path().join("super.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        output.to_str().unwrap(),
        "--artifact",
        "notepad-tabs",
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
    assert_eq!(events.len(), 3);
    for event in &events {
        assert_eq!(event["Artifact"], "notepad-tabs");
        assert_eq!(
            event["TimestampType"],
            "Notepad tab stored file modification"
        );
        assert_eq!(event["User"], "analyst");
    }
    let lf = events
        .iter()
        .find(|e| e["Path"] == r"C:\Temp\notepad-claude\files\saved-lf.txt")
        .unwrap();
    assert_eq!(lf["Timestamp"], "2026-12-20T01:02:03.456789100Z");
}
