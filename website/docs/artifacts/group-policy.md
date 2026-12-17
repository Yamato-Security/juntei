# Group Policy { #group-policy }

**Which policy could have delivered a startup script to this computer?**

Windows can retain a link even when the local cache is incomplete. A registered script alone does not prove execution.

## Where to look { #sources }

Keep the directory tree so Juntei can identify the policy and scope. Preserve adjacent hive logs for automatic replay. A domain controller may also hold the templates in SYSVOL.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## Parse both sources { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — Local policies, cached templates, registry settings, security templates, preferences and script registrations
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — Machine and user links, policy lists, history, domain controllers and processing times

## Read the results { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

Match the policy GUID and domain across sources, then separate machine and user records. A preference item or extension has its own identifier. Blank fields mean the source lacks that detail.

### Group Policy files { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. Inspect the command and parameters together. Order is the script slot, policy entry index or INI line number. Juntei never runs the command.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. Review the proposed setting and its action. A policy may remove a value. Check the original item, including any targeting filters, before assuming who received it.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. The upper and lower halves of the template version count user and computer changes respectively.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### Group Policy registry state { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. A link identifies a possible policy. Check the list, processing history, disabled flags, access checks and WMI filter result separately. Only a recorded controller name identifies the controller.
- `Version` → `ContainerVersion`, `FileSystemVersion`. The registry list compares the directory and file-system versions for one scope. A difference deserves investigation.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

The timeline distinguishes a preference edit in UTC, the containing key's last write and processing start and end times. The original refresh string has no reliable offset. It stays out of the timeline, as do untimed script registrations.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

Check the source path, transaction log status and parsing problems. Raw details preserve additional settings. Password attributes are masked in preference XML, but arguments and registry data may still contain secrets.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

A trace in the registry and no matching file can be consistent with a partial collection or a cache refresh. Look for process creation events on that host before reporting execution.

File parsing accepts UTF-8 and UTF-16 text. It reports files over 32 MiB and rejects XML with DTDs. The registry view covers active keys. For deleted entries, use the general hive reader.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## Further details { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
