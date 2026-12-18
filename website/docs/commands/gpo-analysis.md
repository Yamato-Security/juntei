# Group Policy Analysis

Attackers who control a domain often use Group Policy to reach every computer at once: an
immediate scheduled task, a startup script or a new local administrator in a GPO runs on every
computer the GPO applies to at its next policy refresh. `juntei gpo-analysis` reconstructs Group
Policy offline from a domain controller's `ntds.dit`, with SYSVOL and collected computers when you
have them, to answer:

- which GPOs exist, which changed, when each setting changed and on which domain controller;
- what they do (scheduled tasks, scripts, local groups, services, registry values, user rights);
- where they are linked, and who may edit them;
- who they apply to, and what each collected computer says it applied;
- what exists in one source but not in another (a GPO only in SYSVOL, a link to a missing GPO, a
  GPO only in the transaction logs of a dirty database).

The [Group Policy guide](../artifacts/group-policy-ad.md) explains the evidence, every table and how
far each value can be trusted.

## Usage

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Examples

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## Inputs

- `-f` reads one `ntds.dit` and looks for its transaction logs and checkpoint.
- `-d` reads every `ntds.dit` under the directory (one subfolder of the output per database when
  there are several), the GPO folders of SYSVOL (`Policies\{GUID}`, also under `SYSVOL_DFSR`) and
  every collected computer, found as `auto-parse` finds them.
- `--sysvol` names SYSVOL when it is elsewhere: a `Policies` folder, the `SYSVOL` folder or a
  collection that holds it. Copies in DFS Replication's private folders (`DfsrPrivate`) are read
  and labeled as such.
- `--hosts` names a collection of computers. Juntei reads each computer's `SOFTWARE` hive, its
  users' `NTUSER.DAT`, its Group Policy cache and its local policy (`System32\GroupPolicy`), with
  the hives' transaction logs replayed.

`auto-parse` follows the SYSVOL path in `Netlogon\Parameters\SysVol` even when `ntds.dit` and SYSVOL are on different drives. Select the folder containing the controller's volumes. `gpo-analysis -d` lists other copies in `Files` and `Settings` and explains exclusions in `Problems`. To compare a specific pair, use `-f` with `--sysvol`.

The policy files and the computers' Group Policy state are read with the parsers of
`parse-file group-policy` and `parse-registry group-policy`; see the
[Group Policy guide for files and registry state](../artifacts/group-policy.md).

Nothing is decrypted: password hashes and the database's encryption key are never read, and a
Group Policy Preferences `cpassword` is reported as present without its value. The inputs are only
read, and the output directory must be outside them.

## Output tables

Every run writes the same 13 tables, `GPO-<Table>.csv` (or `.json` or `.jsonl`), even when one is
empty (only the Affected table can be left out on request):

| Table | One row per |
|---|---|
| `GPOs` | GPO: status, versions, extensions, WMI filter, owner, times of the last change of each important attribute, links, counts of who it applies to, SYSVOL and host comparisons, tags |
| `Links` | `gPLink` entry on a domain, OU or site: link order, enabled, enforced, block inheritance, whether the client applies it and when the container's links last changed |
| `Permissions` | Entry of a GPO's DACL, and its owner: Apply Group Policy, Read, the rights that can edit the GPO and the editors that are not the default ones |
| `WMIFilters` | WMI filter: name, author, queries, times, the GPOs that use it |
| `Affected` | GPO half and user or computer it applies to (or that a deny entry excludes), with the link, the group chain that grants it, the WMI filter estimate and the host's confirmation |
| `Changes` | Attribute of a GPO, of a linking container (`gPLink`, `gPOptions`) or of a WMI filter, from replication metadata: when it last changed, its version and the originating domain controller |
| `Settings` | Record of `parse-file group-policy` for a GPO folder of SYSVOL, of a computer's Group Policy cache or of local policy, with the GPO's name and tags |
| `Files` | File of those folders, with its size, times as found and SHA-256 |
| `AppliedOnHosts` | GPO a collected computer lists as applied or denied, for the computer or a user |
| `Orphans` | GPO GUID found in one source but missing from another |
| `TransactionLogs` | File of the transaction log set beside the database |
| `TransactionLogHits` | GPO GUID found in a transaction log |
| `Problems` | Problem met: the database state, missing logs, damaged records, unreadable files |

## Investigation workflow

1. Read `GPO-Problems` first. A database in dirty shutdown state can lack its latest changes: see
   [A dirty database](#a-dirty-database).
2. In `GPOs`, sort by `Created`, `Changed` and the `*Changed` columns to find new and recently
   changed GPOs. Read `Tags`: `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog` and `NoSysvolFolder` deserve a look.
3. In `Changes`, follow the attributes that matter (`gPLink` of a container, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) with the domain controller that made each
   change.
4. In `Permissions`, look for `UnexpectedEditor` rows: accounts that can edit a GPO but are not
   the default editors.
5. In `Settings`, filter on the tags `ImmediateTask`, `ScheduledTask`, `Script`,
   `LocalAdminChange`, `cpassword`, `UserRight`, `Autostart` and `DefenderPolicy`, and compare
   `Changed` with the times in `Changes`.
6. In `Orphans` and `TransactionLogHits`, look for GPOs that only SYSVOL, a computer or the
   transaction logs know.
7. In `Affected`, see who a GPO applies to, then confirm it with `HostEvidence` and
   `AppliedOnHosts`, and with the Group Policy event logs of the computers (analyzed with
   [Hayabusa](https://github.com/Yamato-Security/hayabusa)).
8. Build a [super timeline](super-timeline.md) to place GPO creation, link changes and
   preference changes among the other evidence.

## Interpretation limits

- Group membership, account state and links are as of the database copy, not as of the time a
  GPO was applied.
- Replication metadata gives only the last change of each attribute, with its version (how many
  times it changed).
- Computers' sites aren't recorded in the domain partition: site links are listed but not
  resolved, so a GPO linked to a site has no `Affected` rows.
- Loopback processing isn't resolved. A loopback setting is tagged `Loopback` in `Settings`.
- WMI filters are estimated from the computer object only for simple queries on
  `Win32_OperatingSystem` and `Win32_ComputerSystem`; the result says so, and users get `Unknown`.
  A `Fail` estimate keeps its row.
- Security filtering models the account, its groups (nested, the primary group), Everyone,
  Authenticated Users and, for domain controllers, ENTERPRISE DOMAIN CONTROLLERS and the domain's
  BUILTIN groups. Logon-session SIDs (INTERACTIVE, NETWORK, This Organization) aren't modeled.
- Clients normally process only the client-side extensions that the GPO's AD extension lists
  name; a GPO whose SYSVOL holds settings for an unlisted extension may never have run. The host
  evidence and the Group Policy event logs decide.
- A domain controller that is a global catalog also holds read-only copies of the forest's other
  domains, with only the attributes of the partial attribute set. Their GPOs, containers and links
  are listed with `PartialReplica` set, but they aren't compared with SYSVOL or with the
  computers, and their users and computers aren't resolved. Analyze each domain with the database
  of one of its own domain controllers.
- Every domain has its own Default Domain Policy and Default Domain Controllers Policy, with the
  same GUIDs in every domain, so GPO folders and the computers' entries are matched by domain and
  GUID. `SYSVOL\domain\Policies` is taken as the domain controller's own domain;
  `SYSVOL\<domain>\Policies` and the cache's `sysvol\<domain>\Policies` name the domain. A
  computer's entry takes its domain from the GPO's `DSPath`, its SYSVOL path or its link, else
  from the computer's own DN. Entries for domains the database doesn't hold completely are
  listed in `AppliedOnHosts` as `Other domain (not analyzed)`; they aren't counted and aren't
  orphans.

## A dirty database { #a-dirty-database }

Recent Group Policy changes can exist only in the logs. Juntei first checks the folders named in the domain controller’s registry (`NTDS\Parameters`), then the folder containing `ntds.dit` (usually `Windows\NTDS`). Without a matching registry configuration, it can also use `Windows\Logs`. It replays them in memory and leaves the evidence unchanged. If replay is unsafe or you use `--no-log-replay`, Juntei reads the original pages. It still searches the logs for GPO GUIDs. A GUID alone does not establish that a transaction committed.

To get a consistent copy, recover a copy of the whole folder on a Windows computer. Never run
this on the original evidence:

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

The second header dump must say `State: Clean Shutdown`. Then run `gpo-analysis` on the
recovered copy. If the logs were not collected, the changes that only they held are lost to this
method.

## In auto-parse and super-timeline

[`auto-parse`](auto-parse.md) runs `gpo-analysis` on every collected computer that holds an
`ntds.dit`, with `--hosts` set to the whole evidence, so every collected computer confirms what
applied. The tables are in `LateralMovement` as `GPO-<Table>.csv` (JSON in
`LateralMovement/GPO/`), with `GPO-logs.txt`. [`super-timeline`](super-timeline.md) labels GPO
and WMI filter creation and change and the last change of each attribute. Preference edits and
each computer's Group Policy processing come from the policy files and registry state that
`auto-parse` also parses for every computer.
