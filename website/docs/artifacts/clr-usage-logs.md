# .NET CLR Usage Logs

## What the log records

The .NET Framework 4 runtime (the CLR) keeps a small text log for each program it runs, so that
Auto NGen, the [native image task](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task),
can compile native images of the libraries programs use. The log is named after the program's image
file and kept in the profile of the account that ran it:

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

Its lines list the binding contexts and the assemblies from the global assembly cache (GAC) that
the program loaded:

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** declares a binding context and the number the other lines refer to it by. A desktop
  program's log starts with `fusion`/`GAC` (0) and `WinRT`/`NotApp` (1).
- **`3`** is an assembly the runtime loaded from its native image, with the image's path.
- **`2`** is an assembly loaded without a native image. In the `WinRT` context it is the path of a
  Windows Runtime metadata file.

The log is named after the process, not after the .NET code: a native program that hosts the
runtime, such as `powershell.exe`, gets a log under its own name. The program itself, `mscorlib`,
private DLLs loaded from the program's folder or with `Assembly.LoadFrom`, assemblies loaded from
bytes and culture-specific resource assemblies are not listed.

<span class="evidence-strength">Best conclusion:</span> a .NET Framework program with this image
file name ran as this profile's account, and its runtime shut down normally, at least once. The
lines list the GAC assemblies of the run that wrote the file last. The log has no path, command
line, hash or time.

## When the runtime writes and deletes a log

These rules come from tests on Windows 11 (version 26H2, ARM64) with the runtime's `clr.dll`
4.8.10011.0, in its x64, x86 and ARM64 builds, and from that build's code.

- **Only when the runtime shuts down normally.** The log is written once, when `Main` returns or
  the program calls `Environment.Exit`. A program that ends with an unhandled exception or
  `Environment.FailFast`, or is killed, writes no log, and a running program's log appears only
  when it exits.
- **At most once every 24 hours.** At startup and again before writing, the runtime reads the
  existing log's last write time. If the log was written less than 24 hours earlier, the run
  leaves it unchanged.
- **The whole file is replaced.** A later run writes a new log over the old one. The file keeps
  its creation time, and the lines are those of the latest run only.
- **Nothing over 32 KiB.** The lines are kept in a 32 KiB buffer. A run whose lines don't fit
  writes no log at all. In the tests, a program that loaded 440 GAC assemblies wrote a log of
  28,985 bytes, and one that loaded 500 wrote none.
- **Only with a registry value on this build.** The tested build writes logs only when the DWORD
  value `AllowPotentiallyInsecureAutoNgenBehaviors` is 1 in `HKLM\SOFTWARE\Microsoft\.NETFramework`
  (`HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` for 32-bit programs). Without it no log was
  written. Public research from 2021 describes logs on computers with default settings, so earlier
  builds wrote them without this value. Logs written before an update stay until they are deleted.
  When the runtime started to require the value was not tested.
- **Other settings.** The runtime setting `NGenAssemblyUsageLog` (a string value in
  `HKLM\SOFTWARE\Microsoft\.NETFramework` or `HKCU\SOFTWARE\Microsoft\.NETFramework`, or the
  environment variable `COMPlus_NGenAssemblyUsageLog`) replaces the profile folder: with
  `C:\Temp\ulog`, the log was written to `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs`. Public
  research reports that a folder that doesn't exist means no log at all. According to the
  runtime's code, the policy value `OptimizeUsedBinaries` set to 0 in
  `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` and the runtime setting
  `UseLegacyJit` set to 1 also turn logging off (not tested).
- **Deleted after 30 days.** According to the code of `NGenTask.exe`, which the
  `.NET Framework NGEN v4.0.30319` scheduled tasks run, the task reads the logs and then deletes
  those whose last write time is more than 30 days old, or older than the number of days in the
  policy value `MinDaysInDisuse` under
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement`. It processes either
  the profile of the account it runs as or every profile on the computer. This was not tested. An
  older log remains when the task has not processed its profile.

## Location and collection

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

The runtime writes below the `LOCALAPPDATA` folder of the process, so the profile is the account
the program ran as. The folder names the runtime: `CLR_v4.0` for x64, `CLR_v4.0_32` for x86 and
`CLR_v4.0_ARM64` for ARM64. On ARM64 Windows, an AnyCPU or x64 program ran in the x64 runtime under
emulation and wrote to `CLR_v4.0`, while the native ARM64 Windows PowerShell wrote to
`CLR_v4.0_ARM64`. A 32-bit program running as SYSTEM writes to the `SysWOW64` copy of the system
profile, because Windows redirects its file access. Packaged apps keep their logs below their
package's `AC` folder (not tested).

Collect the `AppData\Local\Microsoft\CLR_*` folders of every profile, including the system and
service profiles. Directory input and `auto-parse` read every `.log` file in a `UsageLogs` folder
of a `CLR_*` folder, whatever profile or folder it is in. `ngen.log`, beside `UsageLogs`, is the
NGen task's own log and is not read.

## Reading the times

The log holds no times, and Juntei takes none from the file system. Read the log file's times from
`$MFT` (`parse-ntfs mft`) and the USN Journal (`parse-ntfs usn-journal`):

- **Creation time:** the first normal shutdown logged for this program name in this folder. If the
  log was deleted and written again, for example after the NGen task deleted it, it is the first
  run after that.
- **Last modification time:** the run that wrote the current lines, at least 24 hours after the
  write before it.
- **Runs in between:** runs within 24 hours of a write, runs that ended abnormally and runs that
  loaded too many assemblies leave no trace in the file. Creation and modification times within a
  second of each other mean that only one logged run wrote the file.
- **The time is the end of the run.** The runtime writes the log when the program shuts down, so
  the program started earlier, by seconds or by days.
- **USN Journal records** for the file show when it was created and rewritten, while the journal
  still holds them, including writes its current times no longer show.

The access time is not a run time.

## Analyst cautions

- **The name is an image file name only.** A renamed copy gets a log under its new name, and
  programs with the same name from different folders share one log. The log gives no path or hash.
- **The profile is the account, not the person.** Services and scheduled tasks that run as SYSTEM,
  LocalService or NetworkService write to those accounts' profiles. A program started as another
  user writes to that user's profile.
- **No log proves little.** The program may not use the .NET Framework, may have been killed or
  crashed, may have run within 24 hours of an earlier logged run, may have loaded too many
  assemblies or may have run on a build that writes logs only with
  `AllowPotentiallyInsecureAutoNgenBehaviors`. The NGen task, a user or a cleanup tool may have
  deleted the log, and the runtime settings above can turn logging off.
- **The lines are from the last logged run.** Earlier runs may have loaded other assemblies.
- **Windows' own programs write logs too.** Logs of .NET programs and hosts that come with
  Windows, such as `powershell.exe.log`, are common.
- **The logs can be changed.** Each one is a text file in the account's own profile.

## Parse with Juntei

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the logs, assembly lines, runtime
folders, users and programs. Add `-C` to overwrite an existing output. The output is never
written over one of the input files, even with `-C`.

Juntei writes one record per log, in path order. A log is one record of the run that wrote it
last: the file name gives the program and the folders give the user and the runtime. Its lines
become lists. One record per line would repeat the program and user on every row and make a
program that loads many assemblies look like many events.

With `-f`, any file is read as a usage log. The user is read from the folders above the file in
its absolute path, so a log given with `-f` keeps its user. Damage does not stop the run: an empty
file, a file of NUL bytes, a cut last line, NUL padding, UTF-16 text or a byte order mark (which
the runtime doesn't write), LF line breaks, bytes that are not UTF-8, unknown line types, malformed
lines and references to undeclared contexts keep what could be read, and `Problems` says what was
wrong. A file is read up to 1 MiB.

## Output fields

| Field | Interpretation |
|---|---|
| `ExecutableName` | The log's file name without `.log`: the program's image file name, such as `powershell.exe`. |
| `User` | The account whose profile holds the log: the folder name below `Users` or `ServiceProfiles`, or `SYSTEM` for the system profile (`SYSTEM (SysWOW64)` for its 32-bit copy). Empty when the log is not below a profile's `AppData\Local`. |
| `UserSource` | `ProfilePath` when `User` was read from the folders, empty otherwise. |
| `Package` | The package folder of a packaged app's log (`Packages\<package>\AC`). |
| `Architecture` | `x64`, `x86` or `ARM64`, the runtime that writes to the folder. |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` or another `CLR_` folder name. |
| `AssemblyCount` | The number of assembly lines (`2` and `3`). |
| `NativeImageCount` | The number of assemblies loaded from native images (`3` lines). |
| `AssemblyNames` | The assemblies' simple names (or a metadata file's name), in the log's order. |
| `Assemblies` | The assemblies' display names (or metadata file paths) as written. |
| `NativeImages` | The native image paths of the `3` lines. |
| `Contexts` | The binding contexts: `0: fusion, GAC; 1: WinRT, NotApp`. |
| `SourceFile` | The log, relative to the input directory. |
| `Problems` | An empty or damaged file, another encoding, a malformed line, an undeclared context or native images of another architecture than the folder's. Do not suppress. |

The CSV joins the lists with `; `. In JSON and JSONL, `AssemblyNames`, `NativeImages` and
`Problems` are lists of strings, `Assemblies` is a list of objects with `Line`, `Assembly`, `Name`,
`Version`, `Culture`, `PublicKeyToken`, `NativeImage` and `Context` (the context number), and
`Contexts` is a list of objects with `Line`, `ID`, `Binder` and `Scope`. Empty values are `null`.

## Timeline behavior

`auto-parse` saves the records as `ProcessExecution/CLRUsageLogs.csv` (or `.json`/`.jsonl`) and
adds them to the combined `-j` timeline. `super-timeline` makes no events from them, because the
logs hold no times; the records stay in the parsed input. To put a log on a timeline, use the
`$MFT` and USN Journal records of its file.

## Investigation strategy

1. List the programs by user, and look for names that are not Windows' own .NET programs or that
   ran as an account you did not expect.
2. Read the assembly names: they show which .NET libraries a program used, such as
   `System.Management.Automation` (the PowerShell engine), `System.DirectoryServices` or
   `System.Net.Http`.
3. Find each log's creation and modification times and USN Journal records with
   `parse-ntfs mft` and `parse-ntfs usn-journal`.
4. Compare the names with [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md) and
   process creation events (Security 4688 or Sysmon 1) to find the program's path and other run
   times.

## Tested versions

The tests use logs the runtime wrote on a Windows 11 version 26H2 (build 26300, ARM64) lab VM with
`clr.dll` 4.8.10011.0, for small test programs with made-up names and for Windows PowerShell. The
programs ran from a WinRM session, the logged-on user's session, a network share and `%TEMP%`, as
SYSTEM, LocalService and NetworkService and in the x64, x86 and ARM64 runtimes. They ended normally
and abnormally, ran again within and after 24 hours and loaded from 3 to more than 500 GAC
assemblies. Synthetic logs cover damaged and converted files and a packaged app's folder. A
separate Python reader gives the same value in every field of every log. See
[Validation](../resources/validation.md#net-clr-usage-logs).

## Further Details

- [Prefetch](prefetch.md), [Amcache](amcache.md) and [BAM](bam.md): other traces of program runs
- [Master File Table ($MFT)](mft.md) and [USN Journal](usn-journal.md): the log files' times
- [Microsoft: Ngen.exe and the native image task](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
