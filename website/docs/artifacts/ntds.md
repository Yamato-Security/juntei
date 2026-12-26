# Active Directory Accounts

## What the database records

A domain controller keeps its copy of Active Directory in `ntds.dit`, an ESE database. Every
object of the domain is a row of its `datatable`: users, computers, groups, managed service
accounts, trust accounts and foreign security principals, which stand for accounts of other
domains and well-known identities. A global catalog also holds a read-only partial copy of the
other domains of the forest. Group memberships are rows of `link_table`, one per value of each
group's `member` attribute.

`parse-ese ntds` lists every security principal in the database, deleted ones included, with:

- its identity: account name, UPN, SID, RID, distinguished name and object GUID
- its account state: `userAccountControl` flags by name, `adminCount`, primary group, group scope
  and kind, SPNs and delegation
- its description, host name and operating system
- its times: created, changed, password set, both kinds of last logon, last bad password, expiry
  and deletion
- its direct group memberships by name and SID, with the time each was added, and the
  memberships since removed with the time of removal

It answers questions such as: which accounts were created or deleted around an intrusion, which
accounts may delegate, which ones are marked as protected by `adminCount`, which accounts
logged on to this domain controller and when, and who was added to a privileged group and when.

Password hashes, password histories, Kerberos keys, trust passwords and other secrets are never
read. See [Secrets](#secrets).

## Location and collection

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

The database's folder can differ: the domain controller's `SYSTEM` hive names it in
`Services\NTDS\Parameters`, with the folders of its transaction logs and checkpoint, which can be
on another volume. Collect the whole folder with the logs. The database is open while the domain
controller runs, so a copy taken from a volume shadow copy is usually dirty: its newest changes
are only in the logs. Juntei replays them in memory as described in
[ESE Log Replay](../commands/ese-recover.md). An install-from-media copy (`ntdsutil ifm`) is
already consistent.

The database holds every password hash of the domain, encrypted with a key kept in the `SYSTEM`
hive. Juntei never reads them, but the file still holds them: store and share it as the most
sensitive part of the evidence.

Each domain controller has its own copy. Replicated attributes agree between them once
replication has caught up; the attributes that are not replicated, such as `lastLogon` and
`badPasswordTime`, differ, so collect every domain controller when logons matter.

An AD LDS (ADAM) instance keeps its directory in `adamntds.dit`. Its schema has no account
attributes, so `parse-ese ntds` reports it as not read instead of listing its objects.

## Analyst cautions

- **Times differ in what they mean.** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration` and `DeletionTime` are replicated: each domain controller has the same
  value. `LastLogon` and `BadPasswordTime` are this domain controller's alone, and `Changed` is
  when this domain controller last wrote the object, also for a replicated change.
- **`LastLogonTimestamp` lags.** Windows updates it only when the stored value is older than
  `msDS-LogonTimeSyncInterval` (14 days by default, less a random part of up to 5 days), so it
  can be up to 14 days behind the latest logon. It is for finding stale accounts, not for dating
  a logon.
- **An empty time can mean 0.** Windows writes 0 for a logon or bad password that never happened
  and for an `accountExpires` that never comes, which 0x7FFFFFFFFFFFFFFF also means. Juntei
  leaves these empty instead of writing 1601 or 30828. A `PasswordLastSet` of 0 means the
  password was never set or must be changed at the next logon.
- **Deleted objects lose attributes.** Without the AD Recycle Bin, a deleted object becomes a
  tombstone that keeps only some attributes (among them its SID, account name and last parent)
  and loses its group memberships. With the Recycle Bin, a deleted object keeps its attributes
  for the deleted object lifetime (180 days by default) and then becomes a tombstone. Tombstones
  are removed after the tombstone lifetime (180 days by default). `Deleted` is `true` for both.
- **A partial copy is partial.** A global catalog's copy of another domain holds only the
  attributes of the partial attribute set. By default that leaves out `PasswordLastSet`,
  `LastLogon`, `BadPasswordTime`, `AdminCount` and the operating system, and only universal
  groups keep their members. `PartialReplica` marks these principals; read the other domain's own
  domain controller for the rest.
- **Membership times need linked value replication.** Memberships added before the forest used
  linked value replication (Windows Server 2003 forest functional level) have no times. A removed
  membership stays in the database until the tombstone lifetime has passed.
- **`adminCount` is sticky.** It is set to 1 when an account was in a protected group, and
  Windows does not clear it when the account leaves the group. It is a lead, not current
  membership.
- **A delegation setting is a configuration.** It says what Kerberos allows for the account, not
  that delegation was used. Check the Security event logs of the domain controllers (events 4769
  and 4624) for its use.
- **Group memberships are direct.** Membership through nested groups and the primary group are
  not expanded: follow `MemberOf` to the groups' records, and read `PrimaryGroup`.

## Parse with Juntei

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

CSV is the default file format. With `-t json` or `-t jsonl` and no `-o`, records go to stdout.
Without either option, only a summary is displayed:

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

The summary also says whether the logs were replayed and lists AD LDS databases, files that are
not Active Directory databases and problems. Add `-C` to overwrite an existing output. The
output is never written over one of the input files, even with `-C`.

Juntei writes one record per security principal, in the database's order, database by database.
The kind comes from the object's classes and, for accounts, from `userAccountControl`: a
computer with `server_trust_account` is a domain controller and one with
`partial_secrets_account` a read-only domain controller, and a user with
`interdomain_trust_account` is a trust account. Objects of other classes, such as contacts and
`trustedDomain` objects, are not security principals and are left out.

A database that cannot be fully read keeps what was read: a cut-short or damaged file gives the
principals on the pages that could be read, or a message saying why it is not an Active
Directory database. Juntei never stops on damage.

## Output fields

Lists are joined with `|` in CSV and are arrays in JSON and JSONL. Times are UTC in RFC 3339.

| Field | Interpretation |
|---|---|
| `Domain` | The DNS name of the domain the principal belongs to. Empty for the well-known security principals of the configuration partition. |
| `AccountName` | `sAMAccountName`. Computer, managed service and trust accounts end with `$`. Empty for foreign security principals. |
| `UserPrincipalName` | `userPrincipalName`, when set. |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` or `Foreign security principal`. |
| `ObjectClass` | The object's most specific class, such as `user`, `inetOrgPerson`, `computer` or `msDS-GroupManagedServiceAccount`. |
| `SID` | `objectSid`. |
| `RID` | The SID's relative identifier, for SIDs with two or more subauthorities. |
| `DistinguishedName` | The object's DN, built from the database's tree, with commas and other special characters escaped. A deleted object's DN is under `CN=Deleted Objects` with `\0ADEL:<GUID>` in its name. |
| `ObjectGUID` | `objectGUID`. |
| `Deleted` | `true` for a deleted object (`isDeleted`), whether it is a tombstone or in the Recycle Bin. |
| `Enabled` | `false` when `userAccountControl` has `disabled`. Empty for groups and foreign security principals. |
| `UserAccountControlFlags` | The `userAccountControl` flags by name: `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account` and `use_aes_keys`. Other bits are written in hex. Windows computes `locked_out` and `password_expired` when asked and does not keep them up to date in the stored value. |
| `UserAccountControl` | The stored value as a number. |
| `AdminCount` | `adminCount`: 1 when the account is or was in a protected group. |
| `PrimaryGroupID` | `primaryGroupID`: the RID of the account's primary group (513 Domain Users, 515 Domain Computers, 516 Domain Controllers). |
| `PrimaryGroup` | The primary group's name, when the database holds it. |
| `GroupType` | A group's scope and kind: `builtin`, `global`, `domain_local` or `universal` (and `app_basic` or `app_query`), then `security` or `distribution`. |
| `ServicePrincipalNames` | `servicePrincipalName`. A user account with an SPN can be asked for a service ticket by any domain user. |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (`msDS-AllowedToDelegateTo` is set) and `resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` is set). |
| `AllowedToDelegateTo` | The services of constrained delegation, from `msDS-AllowedToDelegateTo`. |
| `AllowedToActOnBehalfOf` | Resource-based constrained delegation: the principals that the security descriptor in `msDS-AllowedToActOnBehalfOfOtherIdentity` grants the control access right to, as `name (SID)`, or the SID alone when the database does not name it. A principal denied by name, or as Everyone, in an earlier entry is left out. Group memberships and conditional entries are not evaluated and can still change who is allowed. |
| `Description` | `description`. |
| `HostName` | A computer's `dNSHostName`. |
| `OperatingSystem`, `OperatingSystemVersion` | A computer's `operatingSystem` and `operatingSystemVersion`, as the computer last wrote them. |
| `Created` | `whenCreated`: when the object was created, on the domain controller that created it (whole seconds). |
| `Changed` | `whenChanged`: when this domain controller last wrote the object (whole seconds). |
| `PasswordLastSet` | `pwdLastSet`. Empty for 0: never set, or must be changed at the next logon. |
| `LastLogon` | `lastLogon`: the last logon this domain controller handled. Not replicated. |
| `LastLogonTimestamp` | `lastLogonTimestamp`: a replicated last logon, up to 14 days behind. |
| `BadPasswordTime` | `badPasswordTime`: the last wrong password tried against this domain controller. Not replicated. |
| `AccountExpiration` | `accountExpires`, when it is a date. Empty for 0 and for "never" (0x7FFFFFFFFFFFFFFF). |
| `DeletionTime` | When the object was deleted: the time in the replication metadata of its `isDeleted` attribute, from the domain controller where it was deleted (whole seconds). |
| `LastKnownParent` | A deleted object's container before deletion. |
| `MemberOf`, `MemberOfSID` | The groups the principal is a direct member of now, by name and SID. Names are `DOMAIN\name` for domain principals, `BUILTIN\name` for built-in groups and, for well-known identities, the name Windows shows. |
| `MemberOfAddedTime` | For each group in `MemberOf`, when the membership was last added (the replication metadata of the `member` value). Empty for a membership added before linked value replication. |
| `RemovedFrom`, `RemovedFromSID` | The groups the principal was removed from, whose removed values the database still keeps. A deactivated value (`link_deactivetime`), which no public sample has, is listed here too. |
| `RemovedFromAddedTime` | For each group in `RemovedFrom`, when the membership was first added. |
| `RemovedFromTime` | For each group in `RemovedFrom`, when the membership was removed. Empty for a deactivated value. |
| `Members`, `MemberSID` | A group's direct members now, by name and SID. A member from another domain or a well-known identity is stored as a foreign security principal: Juntei names it after the account with the same SID when the database holds one (in a global catalog's partial copy), by its well-known name, or else by its SID. |
| `PartialReplica` | `true` for a principal from a global catalog's read-only partial copy of another domain. |
| `SourceDC` | The domain controller whose database this is. |
| `SourceFile` | The database, relative to the input directory. |
| `Problems` | A value that could not be read, such as a damaged delegation security descriptor or replication metadata. Do not suppress. |

JSON and JSONL keep the same fields: `RID`, `UserAccountControl`, `AdminCount` and
`PrimaryGroupID` are numbers, `Deleted`, `Enabled` and `PartialReplica` are Booleans, lists are
arrays and empty values are `null`.

## Secrets { #secrets }

Juntei leaves the columns of these attributes out of every table it reads and blanks them in every
row, before any value is decoded: `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword` and the LAPS
passwords (`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword` and
`msLAPS-EncryptedDSRMPasswordHistory`). The
tests check that none of their values reach the CSV, JSON or JSONL output or the summary.

## Automatic parsing

`auto-parse` runs `parse-ese ntds` on every collected computer that holds an `ntds.dit` and
saves the records as `LateralMovement/NTDS.csv` (or `.json`/`.jsonl`), beside the `GPO-<Table>`
tables of [`gpo-analysis`](../commands/gpo-analysis.md). When the computer's `SYSTEM` hive names a
database on another volume of the collection, that database is read. VHDX and E01 images stage
the database and its logs.

## Timeline behavior

`super-timeline` makes these events for each principal, with its account name as the user (for
accounts), its DN as the path and its kind, domain, SID, flags and delegation in the details:

| Event | From |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`, only when it is a date |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` and `BadPasswordTime` stay in the records but make no events. An expiry date is a
configured deadline, not an event that happened.

## Investigation strategy

1. Sort by `Created` and `DeletionTime` around the incident: accounts made and removed by an
   intruder, and unexpected computer accounts (by default any domain user can add ten).
2. Read the membership times of the privileged groups (Domain Admins, Enterprise Admins,
   Administrators, Backup Operators, DnsAdmins and the like), both `MemberOfAddedTime` and the
   `RemovedFrom` columns: a short-lived membership leaves only a removed value.
3. Check delegation: `unconstrained` outside domain controllers, `protocol_transition`, and
   `AllowedToActOnBehalfOf` on computers, which an intruder can set to take over a computer.
4. Check user accounts with `ServicePrincipalNames` (Kerberoasting targets), `dont_require_preauth`
   (AS-REP roasting), `password_not_required` and `dont_expire_password`.
5. Compare `LastLogon` across the domain controllers' databases, and confirm logons with their
   Security event logs (4624, 4768 and 4769).
6. Correlate account changes with events 4720, 4726, 4728, 4732, 4756 and 4738 on the domain
   controllers, and with [Group Policy in Active Directory](group-policy-ad.md) for policy
   changes made at the same time.

## Tested versions

Two public databases are in the tests: the DFIR Artifact Museum's Windows Server 2012 R2 domain
controller (dirty, with its transaction log) and the GOAD lab domain controller of
dissect.database's tests (Windows Server 2019, a global catalog with a partial copy of a child
domain, three trusts, deleted objects and a removed group membership). Every column of every
principal in both, and in dissect.database's `large` and `fve` samples (41,439 more
principals), matches an independent reading with dissect.database, with impacket's ESE reader
cross-checking the rows of `link_table`. An AD LDS database and damaged copies are tested too.
See [Parser Validation](../resources/validation.md#active-directory-accounts).

No public database holds constrained or resource-based delegation, a group managed service
account or an account with an expiry date. Unit tests cover them with synthetic values.

## Further Details

- [Group Policy in Active Directory](group-policy-ad.md): the GPOs in the same database
- [ESE Log Replay](../commands/ese-recover.md): how the transaction logs are found and replayed
- [SAM Local Accounts](sam.md): local accounts of member servers and workstations
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
