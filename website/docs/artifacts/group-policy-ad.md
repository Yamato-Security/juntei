# Group Policy in Active Directory

## How Group Policy is stored

A Group Policy object (GPO) has two parts:

- the **Group Policy container** (GPC), a `groupPolicyContainer` object in the domain partition of
  Active Directory, under `CN=Policies,CN=System,<domain>`. It holds the GPO's name (its GUID), its
  display name, its status (`flags`: 1 disables the user settings, 2 the computer settings), its
  version (`versionNumber`: the user version in the high 16 bits, the computer version in the low
  16 bits), the client-side extensions each half needs (`gPCMachineExtensionNames`,
  `gPCUserExtensionNames`), its WMI filter (`gPCWQLFilter`) and its permissions;
- the **Group Policy template** (GPT), a folder `Policies\{GUID}\` in SYSVOL, replicated to every
  domain controller. It holds `GPT.INI` (the same version) and the settings: `Registry.pol`,
  scripts, the security template `GptTmpl.inf`, Group Policy Preferences XML files and software
  installation packages.

A GPO does nothing until it is linked. The `gPLink` attribute of a domain, an OU or a site lists
its GPOs as `[LDAP://<GPO DN>;<options>]` entries: option 1 disables a link, option 2 enforces
it. The last entry has link order 1, the highest precedence. `gPOptions` 1 on a container blocks
inheritance: links of the containers above it no longer apply, except enforced ones. A computer or
user is in scope of the links on its domain and on each OU above it; the Group Policy client
doesn't read links on `CN=` containers such as `CN=Users` and `CN=Computers`.

A GPO in scope applies to an account only if its permissions grant that account both **Read** and
the **Apply Group Policy** extended right (security filtering), and, when it has a WMI filter, if
every query of the filter returns something on the computer. By default, Authenticated Users have
both rights, and Domain Admins, Enterprise Admins and SYSTEM may edit the GPO.

<span class="evidence-strength">Best conclusion:</span> the database says which GPOs existed, how
they were linked, who could apply and edit them and when each attribute last changed, as of the
copy. It shows which accounts were in scope by these rules; that a GPO actually ran on a computer
is shown by that computer's own evidence.

## What the computers record

Each computer records the result of its last Group Policy processing in its `SOFTWARE` hive, under
`Microsoft\Windows\CurrentVersion\Group Policy`:

| Key | What it holds |
|---|---|
| `State\Machine` and `State\<user SID>` | The account's DN and site at the last processing, and its start and end (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | Every GPO processed: its GUID, display name, version and link, and whether it was denied by security filtering (`AccessDenied`) or by its WMI filter (`WQLFilterPass`) |
| `History\{CSE}\<n>` and `Shadow\{CSE}\<n>` | The GPOs each client-side extension applied to the computer |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | The same for a user |

The Group Policy cache (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
keeps copies of the GPO folders a computer applied, and `C:\Windows\System32\GroupPolicy\` holds
local policy. Juntei reads them like SYSVOL. The
[Group Policy guide for files and registry state](group-policy.md) describes these keys and files;
`gpo-analysis` reads them with the same parsers. The event log counterpart is the
`Microsoft-Windows-GroupPolicy/Operational` log: events 5312 and 5313 list the GPOs applied and
those filtered out with the reason, such as `Denied (WMI Filter)` or `Denied (Security)`. Analyze
it with [Hayabusa](https://github.com/Yamato-Security/hayabusa); `gpo-analysis` doesn't read event
logs.

## Location and collection

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

The database's folder can differ (its path is in the `SYSTEM` hive of the domain controller,
`Services\NTDS\Parameters`). Collect the whole folder: the database is open while the domain
controller runs, and its newest changes are only in the transaction logs until they are written to
the database. Collect SYSVOL from the same domain controller, and from the other computers their
`SOFTWARE` and `NTUSER.DAT` hives with their transaction logs and their `System32\GroupPolicy`
folder. See [A dirty database](../commands/gpo-analysis.md#a-dirty-database) for a copy whose
logs were not replayed.

The same key names the folders of the transaction logs (`Database log files path`) and of the checkpoint (`DSA Working Directory`), which can be on another volume. Collect them too. When the collection holds the `SYSTEM` hive, Juntei finds the logs there.

## Reading the tables

### GPOs

- `Domain` is the GPO's domain. `PartialReplica` marks a global catalog's read-only copy of
  another domain's GPO: it is listed, but its counts and its SYSVOL and host columns stay empty
  (see the interpretation limits of [gpo-analysis](../commands/gpo-analysis.md)).
- `Status`, `Flags`, `VersionNumber`, `UserVersion` and `ComputerVersion` as AD holds them. A half
  whose version is 0 has no settings for the client (`HalfEmpty` counts the accounts this leaves
  out).
- `MachineExtensions` and `UserExtensions` name the client-side extensions the halves need. A
  client normally runs only these.
- `Created` and `Changed` are `whenCreated` and `whenChanged`. `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged` and `NameChanged` are the last change of each
  attribute from replication metadata; `LastChangeDC` made the latest of them.
- `Links` counts the enabled links and `LinkedTo` lists every link. `InScopeUsers` and
  `InScopeComputers` count the accounts under the links; `AffectedUsers` and `AffectedComputers`
  those the GPO applies to. `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled` and
  `HalfEmpty` count the others; `WMI-FilterPass`, `WMI-FilterFail` and `WMI-FilterUnknown` the
  WMI filter estimates.
- With SYSVOL: `SysvolFolder`, `SysvolVersion` (with its halves) and `VersionMismatch`; a
  `GPT.INI` version different from AD's can mean SYSVOL was edited without the Group Policy tools.
  `UnregisteredExtensions` lists extensions the SYSVOL content needs that AD doesn't list.
- With collected computers: `CacheVersions` (the version in each computer's cache),
  `HostsApplied`, `HostsDenied`, `HostsNotListed` and `HostVersions`; `HostVersionDiffers` counts
  computers that applied a version other than AD's, which helps date a change.
- `Tags`: `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`.

### Links

One row per `gPLink` entry, in stored order (`Position`). `LinkOrder` is the order GPMC shows (1 =
the highest precedence, the last entry). `LinkEnabled`, `Enforced`, `BlockInheritance` (the
container's `gPOptions`) and `Applies`, which says whether the client uses the link: links on
deleted containers, on `CN=` containers, disabled links and links to missing or deleted GPOs
don't apply, and site links can't be decided offline. `DuplicateLink` marks a GPO listed again in
the same `gPLink` (only its first entry counts). `PartialReplica` marks a link on a container of a
global catalog's copy of another domain, or to a GPO of one, which isn't analyzed; a link to a GPO
of a domain the database doesn't hold has the target `GPO of another domain`. `LinksChanged`,
`LinksChangedOn` and `LinksVersion` are the last change of the container's `gPLink`;
`BlockInheritanceChanged` that of its `gPOptions`.

### Permissions

One row per DACL entry, in order, and one for the owner. `ApplyGroupPolicy` and `Read` say whether
the entry grants the rights security filtering needs; `CanEdit` and `EditRights` whether it lets
the trustee change the GPO (write, create, delete, change permissions or owner). `UnexpectedEditor`
marks an editor other than Domain Admins, Enterprise Admins, SYSTEM and CREATOR OWNER, or an owner
other than these, the Administrators group, Group Policy Creator Owners and its members.
Entries marked `Inherit only` don't apply to the GPO itself. Editing a GPO's settings also needs
write access to its SYSVOL folder, which the database doesn't record.

### Affected

One row per GPO half and account: computer settings for computers, user settings for users.
`Status` is `Applies`, or `Denied (Apply Group Policy)` or `Denied (Read)` when a deny entry
excludes the account (accounts that are simply not granted are only counted). `Precedence` ranks
the GPOs that apply to the account (1 wins conflicts). `Link`, `LinkOrder`, `LinkEnforced`,
`Inheritance` and `AllLinks` say how the GPO reaches the account; `AllowedBy` and `AllowedChain`
which trustee grants Apply Group Policy and through which groups, such as
`alice -> CORP\Helpdesk -> CORP\IT`. `WMI-FilterResult` is `Pass (estimated from AD)`,
`Fail (estimated from AD)`, `Unknown: <reason>` or `No WMI filter`, and `WMI-FilterBasis` lists the
values compared. `HostEvidence` is `Confirmed applied`, `Denied on host (security filtering)`,
`Denied on host (WMI filter)`, `Disabled on host`, `Applied earlier (extension history only)`, `Not in the host's
applied list` or `No host evidence`, with `HostVersion` and `HostVersionStatus` against
`AD-Version`.

### Changes

One row per attribute of a GPO, a linking container (`gPLink`, `gPOptions` only) or a WMI filter.
`Version` counts the attribute's changes (1: never changed since it was set). `Changed` and
`OriginatingDC` say when and where the last change was made. `InvocationState` is `retired` when
the domain controller has since been given a new invocation ID (after a restore or a reverted
virtual machine snapshot), with `InvocationRetiredTime`.

### Settings and Files

`Settings` holds the records of `parse-file group-policy` for every GPO folder, with the same
columns (see [Group Policy files](group-policy.md#files)), after `Host` (the computer of a cache or
local policy) and `GPO` (the GPO's name in AD), and before `Tags`. `RecordType` says what was read:
`Preference` (with the item in `Section` and a task's `Command` and `Parameters`), `Script`,
`RegistryPolicy`, `SecurityTemplate`, `PolicyMetadata` and so on. `Changed` is the time a
preference item was last changed, UTC by MS-GPPREF. `Tags` name what a setting is
(`ImmediateTask`, `ScheduledTask`, `Script`, `LocalAdminChange`, `LocalAccount`, `LocalGroup`,
`cpassword`, `UserRight`, `GroupMembership`, `Service`, `FileCopy`, `Autostart`, `DefenderPolicy`,
`FirewallPolicy`, `CredentialSetting`, `RemoteDesktop`, `Loopback`, `Shortcut`, `DriveMap`); they
say nothing about intent. `Files` lists every file of the folders, with `Source` (`SYSVOL`,
`SYSVOL (DfsrPrivate copy)`, `GP cache on <computer>` or `Local policy on <computer>`), its SHA-256,
the times of the collected copy and the tags `ExecutableOrScript` and `SoftwareInstallation`; for
the files' own NTFS times, use the volume's `$MFT`.

### AppliedOnHosts, Orphans and the transaction logs

`AppliedOnHosts` has one row per GPO in a computer's lists, from the records of
`parse-registry group-policy` (`List`: `State`, `History`, `Shadow`, `DataStore`,
`User History`), with the GPO's `Domain`, the applied version against AD's, the link, the
computer's site, the key's last write time and the last processing times. `InAD` is `Yes`,
`Deleted`, `No` or, for a GPO of a domain the database doesn't hold completely,
`Other domain (not analyzed)`. `Orphans` lists, with the GPO's `Domain`, `SYSVOL folder without a
GPO in ntds.dit`, `SYSVOL folder of a deleted GPO`, `GPO without a SYSVOL folder`, `Link to a GPO that
isn't in ntds.dit`, `Link to a deleted GPO`, `Applied on a host but not in ntds.dit` and `In a
host's Group Policy cache but not in ntds.dit`. For a malicious GPO such a row can be the only
evidence. `TransactionLogHits` counts each GPO GUID in each transaction log, in UTF-16 and ASCII;
for a GUID that `ntds.dit` doesn't have, the GPO's object may exist only in the unreplayed log.

## Analyst cautions

- The tables reflect the database copy. Removed group memberships, earlier links and earlier
  values are gone; replication metadata keeps only the last change of each attribute.
- A domain controller's clock and replication delay affect every directory time. `OriginatingDC`
  names the domain controller where a change was made, not the account that made it; the
  Security event log (event 5136 with auditing of directory changes) can.
- `Affected` estimates scope offline. Sites, loopback processing, item-level targeting and most
  WMI filters can't be decided, and a computer that was off or offline didn't apply anything.
- GPP `cpassword` values are encrypted with a key Microsoft published (MS14-025): treat any
  `cpassword` row as an exposed credential, whatever the date.
- Deleted GPOs remain in `CN=Deleted Objects` with few attributes until they are purged; their
  SYSVOL folder is usually deleted with them.
