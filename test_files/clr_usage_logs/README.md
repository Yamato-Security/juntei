# CLR usage log test files

`tests/clr_usage_logs_cli.rs` checks `parse-file clr-usage-logs` on these logs: logs the .NET
Framework 4 runtime wrote on a Windows 11 lab VM for these tests, and synthetic logs.

| Folder | Source | License | Expected (independent) |
| --- | --- | --- | --- |
| `windows11/` | Windows 11 (version 26H2, build 26300, ARM64) in a lab VM with the .NET Framework's `clr.dll` 4.8.10011.0: 19 logs as the runtime wrote them in five profiles and the x64 (`CLR_v4.0`), x86 (`CLR_v4.0_32`) and ARM64 (`CLR_v4.0_ARM64`) folders | RPL-1.5, like Juntei | Their own lines |
| `synthetic/` | Written by `python3 -I make_synthetic.py` (deterministic): an empty log, a log of NUL bytes, a cut log, a NUL-padded log, bytes that are not UTF-8, UTF-16LE and UTF-8 copies with a byte order mark, LF line breaks, a 60,000-character line, malformed lines, x86 native images in the x64 folder, a packaged app's log below `Packages\<package>\AC`, a log outside a `CLR_*` folder and an `ngen.log` that is not a usage log | RPL-1.5 | Their own values |

## The lab VM's logs

The programs are small console and window programs written for these tests and compiled on the VM
with the .NET Framework's own `csc.exe`. Their names are made up. `QuillSorter` uses `System.Xml`;
`LedgerSweep` loads the first N assemblies of the GAC; `RunHidden` starts another program without a
window; `WinRtProbe` uses Windows Runtime types. Copies of them were renamed to show who or what ran
each one:

| Log | How the program ran |
| --- | --- |
| `QuillSorter.exe.log` | AnyCPU console program from a WinRM session (elevated, session 0). On ARM64 Windows it runs in the x64 runtime, so its log is in `CLR_v4.0` |
| `QuillSorterW.exe.log` | The same compiled as a window program (`/target:winexe`) |
| `QuillSorter32.exe.log` | The same compiled for x86 (`/platform:x86`): `CLR_v4.0_32` |
| `ExitProbe.exe.log` | Ended with `Environment.Exit(3)`: a normal shutdown, so the log is written |
| `HelperProbe.exe.log` | Loaded a private DLL beside it with `Assembly.LoadFrom`: the DLL is not listed |
| `MemoryProbe.exe.log` | Loaded the same DLL from bytes with `Assembly.Load(byte[])`: not listed either |
| `RenamedTool.exe.log` | A renamed copy: the log has the copy's name |
| `ShareRunner.exe.log` | Run from a network share path (`\\127.0.0.1\C$\...`) |
| `TempRunner.exe.log` | Run from the user's `%TEMP%` folder |
| `RunHidden.exe.log` | Run by a one-off scheduled task in the logged-on user's session |
| `RewriteDemo.exe.log` | `LedgerSweep` run once with 3 assemblies (247 bytes), its log's last write time moved back 25 hours, then run with 40: the runtime replaced the file with the second run's 12 lines (1,958 bytes) and kept its creation time. Moved back 23 hours, a log was not rewritten |
| `Sweep440.exe.log` | `LedgerSweep` with 440 assemblies: 28,985 bytes, 182 assembly lines. The 263 culture-specific resource assemblies it loaded are not listed. With 500 or more assemblies the lines did not fit in the runtime's 32 KiB buffer and no log was written |
| `WinRtProbe.exe.log` | Windows Runtime metadata files in the `WinRT` context (`2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1`) |
| `CLR_v4.0_32\powershell.exe.log` | Windows PowerShell 5.1 from `SysWOW64`, started from WinRM |
| `SysRunner.exe.log` | A copy of `QuillSorter` run by a scheduled task as SYSTEM: `Windows\System32\config\systemprofile` |
| `SysRunner32.exe.log` | The x86 copy as SYSTEM: `Windows\SysWOW64\config\systemprofile`, `CLR_v4.0_32` |
| `LocalSvcRunner.exe.log` | Run by a scheduled task as LocalService: `Windows\ServiceProfiles\LocalService` |
| `CLR_v4.0_ARM64\powershell.exe.log` | The ARM64 Windows PowerShell run by a scheduled task as LocalService |
| `NetSvcRunner32.exe.log` | The x86 copy run by a scheduled task as NetworkService |

A program named `Prüfstand-Ω.exe` got a log named `Prüfstand-Ω.exe.log`, byte for byte the same
as `QuillSorter.exe.log`. The test writes that file under its name at run time instead of keeping a
non-ASCII file name in the repository. Programs that ended with an unhandled exception, with
`Environment.FailFast` or by being killed wrote no log, and a running program's log appeared only
when it exited.

This build of the runtime writes usage logs only when the DWORD value
`AllowPotentiallyInsecureAutoNgenBehaviors` is 1 in `HKLM\SOFTWARE\Microsoft\.NETFramework`. It
was set to 1 there and in `HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` for these runs and
removed afterwards, with the programs, the logs and the tasks.

The logs were copied without changes. Only the user's profile folder name was replaced with
`analyst` in the paths. The logs hold no computer or user names: their lines name GAC assemblies
and `C:\WINDOWS` paths only.

## Validation

An independent Python reading of the logs (Python's `csv` module for the values and regular
expressions for the runtime's three line formats), written for the comparison and sharing no code
with Juntei, finds the same values in every column of all 31 rows of `windows11/` and `synthetic/`
(19 VM logs and 12 synthetic logs selected with `-d`), in CSV, JSON and JSONL alike, and reports
problems for exactly the logs Juntei reports problems for.

SHA-256:

```
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/ExitProbe.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/HelperProbe.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/MemoryProbe.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/QuillSorter.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/QuillSorterW.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/RenamedTool.exe.log
e0949dede967342f73832abae42e4cf1e07500a20c410f662013fdf9137df252  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/RewriteDemo.exe.log
5e2b1b249bc0375016332f47c28a0e3fb785d12ffa06bae324c0109e1777a151  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/RunHidden.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/ShareRunner.exe.log
35a394f705780a0831bdeb7c0ecf2c21e1e32e4fa3a59dfcc7f96882d12be8d9  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/Sweep440.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/TempRunner.exe.log
bc969db5b237ccd55e05d214d147fb60e2a5db40b746678bde9197fca4ceea32  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/WinRtProbe.exe.log
76a910f6373a24380809fb94e4c83abb5a7008a70c8c9e01d895916f9da42dab  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/QuillSorter32.exe.log
98b2c3b8894e7e5a46a530faa5647b0ebcd57e058486881819d977c1e5df2947  windows11/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/powershell.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Windows/ServiceProfiles/LocalService/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/LocalSvcRunner.exe.log
f49cd1570cb8792a775712dfb42a59a71351fc81ec7e387aed8fbf35a87ae579  windows11/C/Windows/ServiceProfiles/LocalService/AppData/Local/Microsoft/CLR_v4.0_ARM64/UsageLogs/powershell.exe.log
76a910f6373a24380809fb94e4c83abb5a7008a70c8c9e01d895916f9da42dab  windows11/C/Windows/ServiceProfiles/NetworkService/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/NetSvcRunner32.exe.log
76a910f6373a24380809fb94e4c83abb5a7008a70c8c9e01d895916f9da42dab  windows11/C/Windows/SysWOW64/config/systemprofile/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/SysRunner32.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  windows11/C/Windows/System32/config/systemprofile/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/SysRunner.exe.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/empty.exe.log
14fa4696df59fce5c67dcf9c54af5d73f2a4b46c90138697e1a50cac30c4f837  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/lf-only.exe.log
92da1191975f8a02d1a19ba67ffa76f9853ab0c99b370275b828d932467c967b  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/long-line.exe.log
3ab2339c863d5a8ee241b3f09f9a0ae84ca8b64fd0be7691d77e6ff1c9f52ad1  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/malformed.exe.log
7d76f9be45905bf8386fc784f18aa857ddfe8ecb574ca2b6ae85942f92b43837  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/mixed-architecture.exe.log
acc04eac1f92da223fe2aaa2b489450dc18c92d8247a6577708210fc6f78369b  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/non-utf8.exe.log
ad7facb2586fc6e966c004d7d1d16b024f5805ff7cb47c7a85dabd8b48892ca7  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/nul-filled.exe.log
631f0a6ba03cabed31af2c613f652aef3fbd3efee7678d4ae5cc54626b95bf5d  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/nul-padded.exe.log
818169190e101f2f09edb4ad5c1612926f4b84c1598b43290a08a1e2b3fa5141  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/truncated.exe.log
2a07cc39d1de8b2c9a68d2e727dab10afa0cc4b8edaf396be2d73d34574a4127  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/utf16le-bom.exe.log
141fe050bdf29eec53f862330c5483aac54253a14411768fa52d76d09507a521  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/utf8-bom.exe.log
a538fa5d66f8ab36c2c1a0759bbafd1db25cba72976b45190d514423b954ab34  synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/ngen.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  synthetic/C/Users/analyst/AppData/Local/Packages/Example.Ledger_1a2b3c4d5e6f7/AC/Microsoft/CLR_v4.0/UsageLogs/Ledger.exe.log
5a43180faca497425486380ec361e5aca83c9ca4c33959469c3365325b0a7984  synthetic/loose/UsageLogs/Loose.exe.log
```
