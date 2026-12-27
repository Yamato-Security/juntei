# Notepad Tabs

## What the files record

Windows 11 Notepad, the Microsoft Store app, opens with the tabs it had when it was last closed,
unsaved text included. It keeps that session in two folders of its package folder:

- **`TabState`**: one `<GUID>.bin` file per tab. A tab opened from a file holds the file's path,
  its size and last write time as Notepad read or saved it, its encoding and line endings. Every
  tab holds the selection, the settings (word wrap, right to left, Unicode control characters
  and, in versions with Markdown support, the formatting) and the text. While Notepad runs, each
  change is added after the text as an edit chunk: where it starts, how many characters were
  deleted and the characters typed or pasted. When Notepad closes, it writes the changed text over
  the old text and drops the chunks. Next to a tab file, Notepad can keep two small state files
  (`<GUID>.0.bin` and `<GUID>.1.bin`) with a newer selection and settings for it.
- **`WindowState`**: two copies, `<GUID>.0.bin` and `<GUID>.1.bin`, per window. Each lists the
  window's tabs in order by their IDs, the active tab and the window's position and size. Notepad
  writes the copies in turn, so the older one is one change behind and can still list a tab that
  was just closed.

Notepad keeps unsaved text nowhere else: a note typed in an untitled tab, or changes to a file
that were never saved, are only in these files. Every part of the files ends with a CRC32 checksum.

<span class="evidence-strength">Best conclusion:</span> when Notepad last wrote its session, this
user's Notepad had these tabs open with this text, and these files were open in it. The files do
not say when a tab was opened or when the text was typed.

## Location and collection

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

Collect both folders for every profile. Directory input and `auto-parse` read every file named
after a GUID (`<GUID>.bin`, `<GUID>.0.bin` and `<GUID>.1.bin`) in a folder named `TabState` or
`WindowState`, and read the two folders under the same `LocalState` folder together. The user is
the profile folder the package folder is in.

When a tab is closed, Notepad deletes its files, after asking whether to save unsaved text. A
closed tab's file can remain as a deleted file in the `$MFT`, the USN Journal or unallocated
space, and the older WindowState copy can still name it. Notepad's settings are in the package's
`Settings\settings.dat`, which this command does not read. The classic Notepad of Windows 10 and
earlier keeps no session, and other editors such as Notepad++ keep theirs elsewhere.

## Analyst cautions

- **Only the last session.** Text that was saved, discarded or closed is gone from these files,
  and so are the edits Notepad wrote into the text when it last closed. In tests, edit chunks were
  in the files only while Notepad ran, so files collected from a running computer can have them.
  Juntei replays them, so `Text` is what the tab showed.
- **A tab of a saved file without changes holds no text.** Recent Notepad versions keep no text, size
  or time for such a tab: the text is in the file. Versions of 2024
  kept the text and a SHA-256 of the file too. For a tab with unsaved changes, `Text` holds the
  changes and the file on disk can differ.
- **`FileModified` is the file's time, not the user's.** It is the file's last write time when
  Notepad read it or last saved it, to the 100 nanoseconds, which Notepad keeps to notice when the
  file changes on disk. Recent versions keep it only while the tab has unsaved changes. If the
  file's `$MFT` last write time differs, the file changed after Notepad read it.
- **Deleted text is a reconstruction.** `DeletedText` lists the characters the edit chunks
  removed, in order: a run of Backspace or Delete presses is one entry, and text that was selected
  and typed over is another. It includes every typo, and it covers only the edits since Notepad
  last closed. Markdown tabs have no edit chunks: Notepad writes their whole text again.
- **Line breaks and positions.** Notepad keeps line breaks as CR inside the tab; Juntei shows them
  as LF. The file's own line endings are in `LineEndings`. Selections count UTF-16 code units,
  with a line break as one. In tests, `LineEndings` was CRLF for a file whose line breaks were CR
  only.
- **The window can be one change behind.** The current WindowState copy is the newer one that is
  whole and passes its CRC32 check. A tab that no window lists has no position; check whether all
  the WindowState files were collected.
- **Damage keeps what can be read.** A tab file that is cut short or fails a CRC32 check keeps the
  values read before the damage, and `Problems` says what is wrong. A damaged edit chunk is applied
  as read. Check such text against other sources.
- **The user comes from the folder.** A copy outside a profile's package folder has no user.

## Parse with Juntei

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the Notepad folders by user, the tabs
by type and status, the WindowState files and every tab with unsaved text, with the start of its
text and its number of unsaved edits. Add `-C` to overwrite an existing output. The output is
never written over one of the input files, even with `-C`.

With `-f`, Juntei also reads the files of the same tab (or the other copy of the same window) in
the same folder, so a tab file brings its state files and a state file brings its tab file. A file
under another name, such as an exported copy, is recognized by its content. Files larger than
128 MiB are not read. Damage does not stop the run: a file that is not Notepad's, or is empty, is
listed as not read, and everything else keeps what could be read.

## Output fields

Each tab file (or state file without a tab file) is a `Tab` row, and each WindowState copy is a
`Window` row. Tab rows follow their window's tab order; Window rows come after them, the current
copy first.

| Field | Interpretation |
|---|---|
| `RecordType` | `Tab` or `Window`. |
| `User`, `UserSource` | The profile the folders are in, and `ProfilePath`. Empty for a copy outside a profile. |
| `TabID` | The tab's GUID, from its file name. |
| `TabType` | `File` (opened from or saved to a file) or `Untitled`. Empty for a state file without a tab file. |
| `TabStatus` | `Saved` (a file tab without unsaved changes), `Modified` (a file tab with unsaved changes), `Unsaved` (an untitled tab with text) or `Empty` (an untitled tab without text). Empty when the file is cut before Notepad's unsaved flag. |
| `FilePath` | The file of a `File` tab, as Notepad wrote it. |
| `FileModified` | The file's last write time in UTC when Notepad read or saved it. See the cautions above. |
| `SavedFileSize` | The file's size in bytes when Notepad read or saved it. Empty when Notepad stored no size and time. |
| `FileSHA256` | The SHA-256 of the file, in versions of 2024; recent versions store none. |
| `Encoding` | `ANSI`, `UTF-16LE`, `UTF-16BE`, `UTF-8 with BOM` or `UTF-8`. |
| `LineEndings` | `CRLF`, `CR` or `LF`, as Notepad recorded them for the file. |
| `Text` | The tab's text with the unsaved edits replayed and line breaks as LF. Empty for a saved file tab that holds no text. |
| `UnsavedChunks` | The number of edit chunks after the text: edits since Notepad last closed. |
| `DeletedText` | The text the edit chunks removed, one entry per run of deletions, up to 65,536 characters. |
| `SelectionStart`, `SelectionEnd` | The selection or cursor position, in UTF-16 code units. |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | The tab's word wrap, right-to-left reading order and Unicode control characters settings. |
| `Formatting` | `Unformatted`, `Markdown` or `Markdown syntax`, in versions with Markdown support. |
| `Options` | The option bytes after the settings, in hexadecimal, as stored. |
| `WindowID` | The window's GUID: on a Tab row, the window whose current copy lists the tab. |
| `TabPosition`, `IsActiveTab` | The tab's place in that window, from 1, and whether it was the active tab. |
| `TabCount`, `TabOrder` | On a Window row: how many tabs it lists, and their IDs in order. |
| `ActiveTabID`, `ActiveTabPosition` | The active tab, and its place from 1. |
| `MissingTabFiles` | Tabs the window lists without a tab file in the `TabState` folder read with it, such as a tab closed after the older copy was written. |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | The window's position and size in pixels, as stored. A maximized window can start at negative values such as -8. |
| `Sequence` | The state file's or WindowState copy's sequence number: the highest is the newest. |
| `IsCurrent` | Whether this WindowState copy is the one used to place the tabs. |
| `SlackBytes` | Bytes after a WindowState copy's checksum. Notepad does not shrink the files, so they can hold parts of older tab lists; Juntei counts them and does not decode them. |
| `SourceFile` | The tab file, state file or WindowState copy, relative to the input directory. |
| `StateFile` | The state file whose selection and settings are shown. Empty when they come from the tab file. |
| `Problems` | Failed CRC32 checks, cut files and edit chunks, values out of range, state files that belong to another version of the tab file and tabs a window lists that have no file. Do not suppress. |

JSON and JSONL keep the same fields: counts, positions and window values are numbers, settings are
`true` or `false`, `DeletedText`, `TabOrder`, `MissingTabFiles` and `Problems` are lists and empty
values are `null`.

## Timeline behavior

`auto-parse` saves the records as `FileAndFolderOpening/NotepadTabs.csv` (or `.json`/`.jsonl`) and
adds them to the combined `-j` timeline. `super-timeline` makes one event from each tab's
`FileModified`, labeled `Notepad tab stored file modification`, with `FilePath` as the path and the
user. The times the tab files themselves were written come from the `$MFT`
([`parse-ntfs mft`](mft.md)), not from this command.

## Investigation strategy

1. Read the summary: the tabs with unsaved text and the start of each are listed by user.
2. Read the `Text` of `Unsaved` and `Modified` tabs, then `DeletedText` for what was removed
   since Notepad last closed.
3. Use `FilePath` as a list of files the user had open in Notepad, and compare it with
   [Jump Lists](jump-lists.md), [LNK Shortcuts](lnk.md), [RecentDocs](recentdocs.md) and the
   `$MFT`. Compare `FileModified` with the file's own times.
4. Look at the older WindowState copy and `MissingTabFiles` for a recently closed tab, and at the
   `$MFT` and USN Journal for deleted `TabState` files and the times Notepad wrote the files.

## Tested versions

The tests use files Notepad 11.2609 wrote on Windows 11 (build 26300) in a lab VM: file tabs in
every encoding with CRLF and LF line endings, saved and changed without saving, an untitled tab
with Backspace and Delete edits and a Japanese line, a tab closed without saving, a Markdown tab and
a second window, copied while Notepad ran and after it closed. Public test files cover Notepad
11.2504 (ogmini's Notepad-State-Library), versions of 2024 with right-to-left Arabic text and build
26200 with Markdown (AbdulRhman Alfaifi's notepad_parser). Synthetic and damaged files cover the
rest. An independent Python reader and notepad_parser give the same values. See
[Validation](../resources/validation.md#notepad-tabs).

## Further Details

- [ogmini's Notepad-State-Library](https://github.com/ogmini/Notepad-State-Library) and
  [blog posts on Windows Notepad](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/)
  and [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) and [LNK Shortcuts](lnk.md): other traces of files a user opened
- [$MFT](mft.md): the tab files' own times and deleted tab files
