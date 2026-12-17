# Active Directory database test files

Kept gzipped; the tests decompress them. The files are unmodified and carry their license beside
them.

| File | Source | What `gpo-analysis` reads |
| --- | --- | --- |
| `museum/ntds.dit.gz` | [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)'s `Windows/NTDS/Win2012R2/StolenSzechuan/ntds.dit` (commit b26e860e0168a47870da9ce8e7681b87691c7ab7), MIT (`museum/LICENSE`) | The domain controller `CITADEL-DC01` of the domain `C137.local` (Windows Server 2012 R2, ESE format 0x620, dirty shutdown). 3,834 rows in `datatable` (1 phantom, 44 deleted objects); 97 principals (18 users of which 7 are deleted, 2 computers, 46 groups, 31 foreign security principals); 25 active `member` links. 3 GPOs: Default Domain Policy (version 3, linked to the domain), Default Domain Controllers Policy (version 1, linked to `OU=Domain Controllers`) and `RDP Available` (version 1, created 2020-09-18T22:31:05Z, not linked). No WMI filters and no site links. |
| `museum/edb.log.gz`, `museum/edb.chk.gz` | The same folder's current transaction log (generation 3) and checkpoint | The logs the dirty database needs from its attach position (generation 3). `edb.log` holds the GUID of `RDP Available` 9 times in UTF-16. The folder's older log `edb00002.log`, the reserve logs and `temp.edb` are not needed and not kept. |

The database comes from James Smith's [The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/),
which the museum redistributes with his explicit permission.

SHA-256 of the uncompressed files:

```
f52d58444ad2968cdf1781ed737a16637e40923732f37327bb2d7e7cc2736886  museum/ntds.dit
3289c67f23e88bf000fb4bf442fa38144d40f1ab375754b9fd29e244503b267a  museum/edb.log
e31957e749b6f894848648d70a11f710aa0fdd02f880564513adbcf939b76d4d  museum/edb.chk
```

## Independent readings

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
