# Unix Shell and REPL History

## What the histories record

Unix shells and the Python and Node.js prompts (REPLs) save the commands typed in them to a file
in the user's home folder. On Windows these files come from Git Bash, from Python and Node.js run
on Windows, and from the Linux file systems of WSL distributions:

| File | Written by | Times |
|---|---|---|
| `.bash_history` | bash (Git Bash, WSL, Cygwin and MSYS2) | Only when `HISTTIMEFORMAT` was set: a `#<seconds>` line before each command |
| `.sh_history` | ksh93 (a binary file), or bash in POSIX mode (text) | None |
| `.zsh_history`, `.zhistory` | zsh | Only with `EXTENDED_HISTORY`: each command's start time and how long it ran |
| `.local\share\fish\fish_history` | fish | Each command's last run (`when`), and in fish 4.8 and later its first run (`added_when`) when it was run more than once |
| `.python_history` | Python's prompt: GNU readline, libedit (as on macOS) or the new REPL of Python 3.13 and later (also on Windows) | None |
| `.node_repl_history` | The Node.js prompt (`node` without a script) | None |

<span class="evidence-strength">Best conclusion:</span> someone typed the command at a prompt of
that program in the user's account (or the WSL user's), and with a time, when the shell recorded
it. A history entry doesn't show that the command succeeded or what it did.

## Locations and collection

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

The same names are read in every one of these home folders, and in the service and system
profiles (`C:\Windows\ServiceProfiles\<account>`, `C:\Windows\System32\config\systemprofile`).
WSL 1 keeps each distribution's files in a `rootfs` folder. WSL 2 keeps them in an `ext4.vhdx`
disk, which Juntei doesn't read: copy the histories out of it (for example by mounting it in
Linux) and parse them with `-d` or `-f`.

Directory input and `auto-parse` read only these names, without regard to case, in a profile or
WSL home folder: a `.bash_history` in `Documents`, for example, is not read. `HISTFILE`,
`PYTHON_HISTORY`, `NODE_REPL_HISTORY` and the `fish_history` variable can save a history under
another name or in another place, and Cygwin and MSYS2 have home folders of their own
(`C:\cygwin64\home\<user>`, `C:\msys64\home\<user>`): parse those files with `-f`, which reads any
file and recognizes the format from its content when the name doesn't say. Kumade collects the
histories in user profiles and WSL distributions.

## Analyst cautions

- **Most entries have no time.** bash writes time stamps only when `HISTTIMEFORMAT` was set in
  the shell that saved the file (most distributions don't set it), zsh only with
  `EXTENDED_HISTORY`, and Python, Node.js and ksh93 never. Untimed entries are in the order they
  were saved. Use the file's modification time and other artifacts to place them.
- **A time is when the shell recorded the command.** bash and fish note the time a command is
  entered, before it runs, and zsh its start time with how long it ran. A fish item that was run
  several times keeps the time of its last run in `when` once fish rewrites the file, which it
  does about every 25 commands. fish 4.8 and later also keep the first run, in the
  item's `added_when`.
- **Histories are saved when the shell exits.** bash, Python, Node.js and zsh (unless
  `INC_APPEND_HISTORY` or `SHARE_HISTORY` is set) write their history when the session ends, and
  fish after each command. A window that was closed or a process that was killed can leave a
  session out, and the commands of a session still running at collection time are not in the
  file.
- **Not every command is saved.** Users can turn history off or clear it (`unset HISTFILE`,
  `history -c`, `HISTFILE=/dev/null`, `fish --private`), leave out commands that start with a
  space (bash's `HISTCONTROL`, zsh's `HIST_IGNORE_SPACE`, fish by default) or repeated ones, and
  edit or delete the file. The shells also keep only the newest entries (bash 500 by default,
  Node.js 1,000). A missing command proves nothing.
- **bash's multi-line commands.** With time stamps, the lines after a time stamp line up to the
  next one are one entry, as bash reads them when `HISTTIMEFORMAT` is set. Commands that a shell
  without `HISTTIMEFORMAT` appended later to such a file look the same and become part of the
  entry before them; read long entries line by line. Without time stamps, bash saves a multi-line
  command on one line (`cmdhist`) or, with `lithist`, on several lines that can't be told apart
  from separate commands.
- **Node.js leaves old text behind.** Node.js writes its history over the start of the file
  without shortening it, so when the history gets shorter the end of an older, longer line stays
  after the new ones: the last line can be a mix of two commands (Juntei's tests have one).
- **ksh93 writes a command run with `r` or `hist -s` twice.** It writes what was typed (`r print`),
  marks it cancelled and writes the command that ran. Juntei keeps the cancelled command as a row
  without an `EntryNumber`.
- **The user is a folder name.** `User` is the Windows profile folder (`Users\<name>`) or the
  Linux home folder (`home\<name>`, or `root`), which is the Linux account in WSL, not the Windows
  one. A profile folder name can differ from the account name.

## Parse with Juntei

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the files and entries for each shell,
how many entries have a time, the earliest and latest times and the users. Add `-C` to overwrite an
existing output. The output is never written over one of the input files, even with `-C`.

Juntei writes one record for each history entry, in file order, and reads each format the way the
program that writes it reads it back:

- **bash**: one command per line. A line that starts with `#` and a digit is a time stamp (bash
  5.3's `HIST_TIMESTAMP_START`), and the lines after it are one command. A time stamp of 0, too
  large, before 2004 (when bash began writing them) or with characters other than digits after `#`
  gives no time, as it may be a line of a command, and `Problems` says so. A time stamp without a
  command after it is a row without a command. CR before a line feed is removed. bash doesn't read
  a last line without a line feed; Juntei shows it and notes that.
- **zsh**: a line that ends with `\` goes on in the next line. `: <start>:<elapsed>;<command>`
  gives the start time and duration (a finish time, written by old versions, gives the duration
  too). zsh's metafied bytes are decoded, and `\:` at the start is a `:`. A line that starts with
  `:` but isn't in this form is shown whole (zsh reads an empty command from it).
- **fish**: each `- cmd:` item with its `when`, `added_when` and `paths` lines; `\\` and `\n`
  are the only escapes. Lines fish ignores are kept as rows without an `EntryNumber`, with the
  reason.
- **Python**: one command per line. The new REPL ends each line of a multi-line command but the
  last with CR; those lines are one command. A file that starts with `_HiStOrY_V2_` is libedit's,
  whose escapes (`\040`, `\M-`, `\^`) are decoded.
- **Node.js**: one command per line, newest first: the first line has the highest
  `EntryNumber`. Node.js 24 and later keep a multi-line command on one line, its lines in reverse
  order with CR between them; they are shown in the order typed.
- **ksh93**: a `.sh_history` that starts with byte 0x81 is ksh93's binary history: commands end
  with NUL, between command-number and cancel marks. A `.sh_history` without it is read as bash's.

With `-f`, a file whose name is not one of these is read by its content: zsh's extended lines,
bash's time stamps, fish's items, libedit's first line or ksh93's first byte. Other text is read as
one command per line, and `Problems` says the format was not recognized.

Damage doesn't stop the run. Invalid UTF-8 becomes U+FFFD, a command longer than 1 MiB is cut and
a file larger than 256 MiB is read up to that size, each with a note in `Problems`. A file without
entries (empty, or only a header) is reported and skipped.

## Output fields

| Field | Interpretation |
|---|---|
| `Time` | When the shell recorded the command (UTC): bash's time stamp, zsh's start time or fish's `when` (its last run). Empty when the file has no time for the entry. |
| `DurationSeconds` | How long the command ran, from zsh's extended history. |
| `FirstRunTime` | fish's `added_when`: when the command was first run, kept when fish merges repeated runs into one item (UTC). |
| `Shell` | `bash`, `sh` (bash's text `.sh_history`), `ksh`, `zsh`, `fish`, `python` or `node`. Empty when a file read with `-f` had no recognizable format. |
| `Command` | The command as the program reads it back, with the line feeds of a multi-line command. Empty for a time stamp without a command. |
| `EntryNumber` | The entry's number as the program counts it, from 1 for the oldest. Empty for rows the program does not count: a bash time stamp without a command, lines fish ignores, a ksh93 command that was cancelled or cut short. |
| `LineNumber` | The entry's first line in the file. Empty for ksh93's binary file. |
| `Offset` | The byte offset of the entry's first line, or of the ksh93 command. |
| `User` | The user, from the profile folder (`Users\<name>`, `SYSTEM` for the system profile) or the WSL home folder (`home\<name>`, `root`). |
| `UserSource` | `ProfilePath` (a Windows profile folder) or `HomePath` (a Linux home folder in a WSL distribution). |
| `Profile` | The Windows profile folder the file, or the WSL distribution, is in. |
| `Distribution` | The WSL distribution: the package name (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`), the folder under `AppData\Local\wsl` or another `WSL` folder, or `lxss` for the first WSL release. |
| `Paths` | The paths fish saved with the command. Separated by `; ` in CSV. |
| `SourceFile` | The file read, relative to the input directory, or its name with `-f`. |
| `Problems` | Anything that is not as the program writes it: an odd time stamp, a line the program ignores, a cancelled or cut command, a line without a line feed at the end of the file, invalid text, a format recognized from the content. Do not suppress. |

JSON and JSONL keep the same fields: `DurationSeconds`, `EntryNumber`, `LineNumber` and `Offset`
are numbers, `Paths` and `Problems` are lists and empty values are `null`.

## Timeline behavior

`auto-parse` saves the records as `ShellHistory/ShellHistory.csv` (or `.json`/`.jsonl`) and adds
them to the combined `-j` timeline. `-Z` shows the times at its offset. `super-timeline` makes an
event of each entry with a time, `<shell> command (history)` (such as `bash command (history)`),
with the command as the path, and of each `FirstRunTime`, `<shell> command first run (history)`. A
bash time stamp without a command is a `Shell history time stamp without a command` event. Entries
without a time make no event.

## Investigation strategy

1. Collect the histories from every profile, the service and system profiles and every WSL
   distribution, and copy them out of WSL 2 disks.
2. Look for downloads (`curl`, `wget`), remote access (`ssh`, `scp`), archives, credential files,
   changes to history settings and deleted files.
3. Place untimed commands between timed ones, the file's modification time and other artifacts.
4. Corroborate with [PowerShell History](powershell-history.md), process creation events,
   [Prefetch](prefetch.md) and [Amcache](amcache.md) for programs run on Windows, and the files the
   commands created.

## Tested versions

The tests use public files and files written for them:

- plaso's bash, zsh and fish samples, checked against plaso's own expected values.
- Histories that GNU bash 5.3 (with and without time stamps, and in POSIX mode), zsh 5.9 (with and
  without `EXTENDED_HISTORY`), fish 4.9, ksh 93u+m 1.0.10, Python 3.14 (the new REPL and GNU
  readline), libedit 3.1 and Node.js 22 and 24 wrote on Linux, each read back by the program that
  wrote it, which gives the same commands and times as Juntei.
- Files written for the tests: damaged and unusual files in each format.

## Further Details

- [PowerShell History](powershell-history.md): the PSReadLine history of PowerShell
- [GNU Bash manual: Bash History Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [zsh manual: History options](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [fish documentation: history](https://fishshell.com/docs/current/cmds/history.html)
- [Python documentation: the interactive interpreter's history](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Node.js documentation: REPL persistent history](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft: WSL file system](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [plaso bash history parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
