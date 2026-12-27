# Active Directory database test files

Kept gzipped; the tests decompress them. The files are unmodified and carry their license beside
them.

| File | Source | What `gpo-analysis` and `parse-ese ntds` read |
| --- | --- | --- |
| `museum/ntds.dit.gz` | [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)'s `Windows/NTDS/Win2012R2/StolenSzechuan/ntds.dit` (commit b26e860e0168a47870da9ce8e7681b87691c7ab7), MIT (`museum/LICENSE`) | The domain controller `CITADEL-DC01` of the domain `C137.local` (Windows Server 2012 R2, ESE format 0x620, dirty shutdown). 3,834 rows in `datatable` (1 phantom, 44 deleted objects); 97 principals (18 users of which 9 are deleted, a computer, the domain controller, 46 groups, 31 foreign security principals of which 27 are the WellKnown Security Principals of the configuration partition); 25 active `member` links. 3 GPOs: Default Domain Policy (version 3, linked to the domain), Default Domain Controllers Policy (version 1, linked to `OU=Domain Controllers`) and `RDP Available` (version 1, created 2020-09-18T22:31:05Z, not linked). No WMI filters and no site links. |
| `museum/edb.log.gz`, `museum/edb.chk.gz` | The same folder's current transaction log (generation 3) and checkpoint | The logs the dirty database needs from its attach position (generation 3). `edb.log` holds the GUID of `RDP Available` 9 times in UTF-16. The folder's older log `edb00002.log`, the reserve logs and `temp.edb` are not needed and not kept. |
| `goad/ntds.dit.gz` | [fox-it/dissect.database](https://github.com/fox-it/dissect.database)'s `tests/_data/ese/ntds/goad/ntds.dit.gz` (commit bd954cb5ca01658ad90255ee3be73791c43bbcfe, a Git LFS object kept as published), Apache-2.0 (`goad/LICENSE`, `goad/NOTICE`) | The domain controller `KINGSLANDING` of `sevenkingdoms.local`, a lab built with [GOAD](https://github.com/Orange-Cyberdefense/GOAD) (clean shutdown, no logs needed). A global catalog: it also holds a read-only partial copy of `north.sevenkingdoms.local`. 183 principals: 31 users (1 deleted), a computer, 2 domain controllers, 3 trust accounts (`NORTH$`, `SEVENKINGDOMS$`, `ESSOS$`), 102 groups, 44 foreign security principals (2 deleted); 72 of them come from the partial copy. 49 `member` values: 48 in effect and 1 removed (IUSR from `IIS_IUSRS`), which linked value replication keeps with its times. Password hashes, Kerberos keys, trust passwords, LSA secrets and the PEK are present (encrypted), which the secrets test uses. |
| `adam/adamntds.dit.gz` | The same repository and commit: `tests/_data/ese/ntds/adam/adamntds.dit.gz`, Apache-2.0 (`adam/LICENSE`, `adam/NOTICE`) | An AD LDS (ADAM) instance's database (dirty shutdown, no logs): its schema has no sAMAccountName and no userAccountControl. `parse-ese ntds` reports it as not read. |

The database comes from James Smith's [The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/),
which the museum redistributes with his explicit permission.

The GOAD and AD LDS databases are those of dissect.database's own tests. Its `large` (a 298 MB
database with 41,346 principals, 127 MB gzipped) and `fve` samples were used for the validation
below but are not kept here.

SHA-256 of the uncompressed files:

```
f52d58444ad2968cdf1781ed737a16637e40923732f37327bb2d7e7cc2736886  museum/ntds.dit
3289c67f23e88bf000fb4bf442fa38144d40f1ab375754b9fd29e244503b267a  museum/edb.log
e31957e749b6f894848648d70a11f710aa0fdd02f880564513adbcf939b76d4d  museum/edb.chk
39bb6acdae70242346bef03e902ef5d669c884087514a45f0e6a8bd2cd7c3134  goad/ntds.dit
1e62528fc29633362beabeb5a68c838a4a690a43b55c06d96ecc7d3e85e46167  adam/adamntds.dit
```

SHA-256 of the gzipped GOAD and AD LDS files as published (they match the repository's Git LFS
pointers):

```
f38cbda2b136e160f8c7e7ca2e7b4f1389975c4b40098dba1b6f944ba2c8950c  goad/ntds.dit.gz
38f32ca466a1f9430c422f335483444916693174d35952af0287745a5f290eb0  adam/adamntds.dit.gz
```

## Independent readings: `gpo-analysis`

`tests/gpo_analysis_cli.rs` checks the values below. They were compared with two readers that
share no code with Juntei's: dissect.esedb (3.18) for the tables and impacket (0.13.1) for the
security descriptors, and impacket's own ESE reader for the raw rows. Every compared value was
equal (253 of 253):

- the row count, the phantom, the DNs of the 44 deleted objects;
- the SID, sAMAccountName, userAccountControl, primaryGroupID, operating system and version of all
  97 principals, and all 25 group memberships;
- the name, flags, version (with its user and computer halves), file system path, creation and
  change times, objectGUID, owner, DN and machine extension list of the 3 GPOs;
- both `gPLink` entries with their position and options;
- the 28 DACL entries of the GPOs, in order, with their masks, object types and flags;
- the 46 replication metadata entries of the GPOs (attribute, version, time, invocation ID and
  both USNs).

What the sample shows about the formats (checked on every object):

- `whenCreated`, `whenChanged` and the times of `replPropertyMetaData` are seconds since
  1601-01-01 UTC (`whenCreated` of the Default Domain Policy: 13244838963, 2020-09-17T17:56:03Z).
- `replPropertyMetaData` is a version (1), a count, then 48-byte entries: ATTRTYP, version, time,
  originating invocation ID, originating USN and local USN.
- An object SID's last subauthority is stored big-endian (`...00 00 02 00` for RID 512).
- The originating invocation IDs are the DC's current one and the two its NTDS Settings list in
  `retiredReplDSASignatures` (retired 2020-09-18T22:24:52Z and 2020-09-19T01:22:40Z, the latter
  being the database's attach time).
- The header's consistent time is 2020-09-18T23:10:50Z and its attach time 2020-09-19T01:22:40Z,
  both flagged as UTC.

The Group Policy state values of `src/gpo/hosts.rs` (`State\Machine\GPO-List`, `History`,
`Shadow`, `Extension-List`) were checked on the same museum folder's
`Windows/Registry/Win2012R2/StolenSzechuan/StolenSzechuanRegistryHives.7z` SOFTWARE hive, which
is not kept here (45 MB): with its transaction logs replayed, it lists the Default Domain Policy
(version 3) and the Default Domain Controllers Policy (version 1) as applied to `CITADEL-DC01`,
and not `RDP Available`. The unit test rebuilds those keys in a synthetic hive.

## Independent readings: `parse-ese ntds`

`tests/ntds_cli.rs` checks values of both databases. Every column of every principal was compared
with a reading that shares no code with Juntei's: dissect.database 1.1 for the objects and their
attributes, and dissect's ESE reader for the raw rows of `link_table`, cross-checked row by row
against impacket's (0.13.1) ESE reader. `link_metadata`, `replPropertyMetaData`, the
LargeInteger times, the account and group flags and the names of the memberships were decoded by
the comparison script itself, from [MS-DRSR], [MS-ADTS] and [MS-DTYP]. dissect writes DNs in
upper case and escapes only commas, so DNs were compared unescaped and without case.

| Database | Principals | Values compared | Different |
| --- | --- | --- | --- |
| museum, as it is (`--no-log-replay`) | 97 | 4,365 (45 columns) | 0 |
| museum, logs replayed (dissect reading the copy `juntei ese-recover` wrote) | 97 | 4,365 | 0 |
| GOAD | 183 | 8,235 | 0 |
| dissect.database's `fve` sample (not kept) | 93 | 4,185 | 0 |
| dissect.database's `large` sample (not kept) | 41,346 | 1,860,570 | 0 |

The 45 columns are all but `SourceFile` and `Problems`. The two readers of `link_table` agreed on
every row (84, 137, 90 and 29,063).

What the samples show about the formats:

- `link_metadata` is 48 bytes in the layout of [MS-DRSR] VALUE_META_DATA_EXT_V1: the time the
  value was created (seconds since 1601), its version (padded to 8 bytes), the time it last
  changed, the originating invocation ID and the originating USN. A value in effect has an odd
  version; GOAD's removed IUSR value has version 2, was created at 2025-12-18T17:18:51Z and
  changed at 2025-12-18T18:27:50Z, the same second as its `link_deltime`.
- An absent `link_deltime` and `link_deactivetime` mark a value in effect. Neither sample has a
  deactivated value.
- `accountExpires` holds 0 or 0x7FFFFFFFFFFFFFFF ("never") for every account of both samples;
  `lastLogon`, `badPasswordTime` and `pwdLastSet` hold 0 for an account that never had one. Both
  stay empty in the output.
- A deleted object's isDeleted entry in `replPropertyMetaData` dates the deletion
  (robert.baratheon: 2025-12-19T18:32:29Z, the same as its whenChanged).
- Neither sample holds constrained delegation (msDS-AllowedToDelegateTo), resource-based
  constrained delegation (msDS-AllowedToActOnBehalfOfOtherIdentity) or a managed service account:
  unit tests cover those with synthetic values.
