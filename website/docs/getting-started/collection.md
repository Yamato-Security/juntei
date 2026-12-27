# Collecting Evidence

Juntei parses files already collected from Windows. Use a trusted acquisition tool and preserve original metadata where possible.

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## Common locations

| Artifact | Typical location |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | NTFS volume metadata file `C:\$MFT` |
| `$LogFile` | NTFS volume metadata file `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| USN Journal | NTFS metadata stream `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| User Access Logging (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer and legacy Edge (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| Windows Search index | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` (Windows 7 to 11 21H2; `Windows.db` and `Windows-gather.db` from 22H2) |
| Windows Timeline | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db` with its `-wal` and `-shm` files |
| Windows notifications | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` with its `-wal` and `-shm` files |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`, `%USERPROFILE%\Documents\Outlook Files\*.pst` (`%LOCALAPPDATA%\Microsoft\Outlook\*.pst` before Outlook 2010), `%APPDATA%\Microsoft\Templates\*.oft`, and `.msg` files wherever they were saved |
| Web browsers | `%LOCALAPPDATA%\Google\Chrome\User Data\`, `%LOCALAPPDATA%\Microsoft\Edge\User Data\`, `%APPDATA%\Mozilla\Firefox\Profiles\` and the other browsers' profile folders |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` and other user/system locations |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` and `CustomDestinations` |
| RDP bitmap cache | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| Recycle Bin | `$Recycle.Bin\<SID>\$I*` and `$R*` on every volume |
| ShimCache | `SYSTEM` hive: `...\Session Manager\AppCompatCache\AppCompatCache` |
| Defender quarantine | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| Active Directory database (domain controllers) | `C:\Windows\NTDS\ntds.dit` with `edb*.log` and `edb.chk` |
| SYSVOL (domain controllers) | `C:\Windows\SYSVOL\domain\Policies\` (`SYSVOL_DFSR` on migrated domains) |
| Group Policy cache and local policy | `C:\Windows\System32\GroupPolicy\` |
| Machine registry | `C:\Windows\System32\config\SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` |
| User registry | `%USERPROFILE%\NTUSER.DAT`, `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## Files that must travel together

For the ESE databases below, Juntei attempts to replay transaction logs in memory by default.
Collect the complete matching log sequence and checkpoint with each database. If replay is
refused, Juntei reports why and reads the original database. Check the replay status before
assuming the latest changes are present.

- Collect registry hives with adjacent `.LOG`, `.LOG1`, and `.LOG2` files. Juntei can replay logs
  for registry commands and ShimCache when the hive is dirty.
- Collect SRUM's `SRUDB.dat` with the `SRU*.log` transaction logs and `SRU.chk` beside it. When the
  database is dirty, records that exist only in the logs are unavailable without successful replay.
- Collect `$MFT` beside `$Extend/$J` when possible. The USN record stores parent file references,
  not a complete path; the MFT improves path resolution.
- Collect `$LogFile` with the same volume's `$MFT` as close in time as possible. `$LogFile` wraps
  rapidly; later collection can lose the earlier redo/undo records entirely.
- Collect SRUM with the matching `SOFTWARE` hive to resolve account and Wi-Fi profile names.
- Collect the whole User Access Logging `Sum` directory: `SystemIdentity.mdb` gives the role names
  and lists the yearly `{GUID}.mdb` databases. Include the `Svc*.log` transaction logs and
  `Svc.chk` for replay.
- Collect browser databases with the `-wal` files beside them (`places.sqlite-wal`,
  `cookies.sqlite-wal`): the newest changes, and the older page versions deleted entries are
  recovered from, are only there until the browser checkpoints.
- Collect `ActivitiesCache.db` with the `ActivitiesCache.db-wal` file beside it. The service keeps
  the newest activities in the `-wal` file, and on Windows 11 every table can be there while the
  database file is an empty page.
- Collect `wpndatabase.db` with the `wpndatabase.db-wal` file beside it: the newest notifications,
  and the older page versions that deleted notifications are recovered from, stay in the `-wal`
  file until SQLite copies the log into the database, by default once it holds about 1,000 pages.
- Collect the whole `WebCache` folder: Windows keeps `WebCacheV01.dat` open while the user is
  logged on, and its newest changes can be present only in the `V01*.log` transaction logs.
- Collect Windows Search's whole `Applications\Windows` folder from an image, a volume shadow
  copy, or after stopping the `WSearch` service: `Windows.edb` is open while the service runs, and
  its newest changes can be present only in the `MSS*.log` transaction logs. On
  Windows 11 22H2 and later, the newest changes of `Windows.db` and `Windows-gather.db` are in
  their `-wal` files, which Juntei reads: collect them too.
- Collect Outlook's OST and PST files with Outlook closed, or from a disk image or a volume shadow
  copy: Outlook keeps them open while it runs. Look for PSTs beyond the default folders too: users
  move archives to other folders, drives and file shares.
- Collect the whole Defender `Quarantine` tree so Entries, ResourceData, and Resources can be matched.
- Collect a domain controller's whole NTDS folder (`ntds.dit`, every `edb*.log` and `edb.chk`) at
  one point in time, with SYSVOL from the same domain controller. The database's newest changes
  can be present only in the logs. See
  [A dirty database](../commands/gpo-analysis.md#a-dirty-database).

## Live-system cautions

Open files can change during a copy. Registry hives and ESE databases may be internally dirty.
ShimCache may not flush its newest in-memory entries until shutdown. A forensic collection tool
that uses volume snapshots or raw access is preferable to an ordinary file copy.

## Safety

Evidence can contain malware, exploit samples, malicious LNK files, and spreadsheet-formula text.
Analyze on an isolated system, do not execute recovered streams, and use `--extract` only when you
intend to handle dangerous content. Preserve the untouched source separately.
