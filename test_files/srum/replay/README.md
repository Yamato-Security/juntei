# Dirty SRUM-like database with its transaction logs

A dirty ESE database with the SRUM schema (`SruDbIdMapTable`, the `AppResourceUseInfo` and
`NetworkUsages` provider tables `{D10CA2FE-…}` and `{973F5D5C-…}`, `SruDbCheckpointTable`), its
transaction logs (`SRU.log`, `SRU00001.log` to `SRU0000B.log`) and checkpoint file (`SRU.chk`),
and `recovered/SRUDB.dat`, the same database after Windows' own soft recovery. The tests in
`tests/ese_replay_cli.rs` check that `parse-ese srum` and `ese-recover` read the dirty set as the
recovered database, and that `--no-log-replay` reads the pages as they are.

## Provenance and licence

These files are scenario `10-srum-like-4k` of ys-srum-parser's log-replay fixtures
(`ese/tests/fixtures/replay/`), copied unchanged. We generated them ourselves, on 17 December 2026,
with Windows' own ESE: Windows 11 (build 26300.10251), `esent.dll` 10.0.26100.10068 and
`esentutl.exe` 10.0.26100.8875, running the generator in ys-srum-parser's `ese/tests/generate/`.
The data is synthetic and deterministic (fixed seed 1010): the program paths, SIDs and counters
are made up, and no third-party or private data is included. The files are licensed under
RPL-1.5, like the rest of the repository.

The workload wrote hourly batches of provider rows, new id-map entries, a checkpoint-row update per
batch and pruning deletes, with 4 KB pages and 64 KB logs, then the process was killed. The
database header says Dirty Shutdown with log generations 7-12 required (checkpoint at generation
7). `recovered/SRUDB.dat` is the database after `esentutl /r SRU /l"." /s"." /d"." /o` on a copy
of the dirty set.

| `parse-ese srum` | Entries |
| --- | --- |
| dirty `SRUDB.dat`, logs replayed (the default), and `recovered/SRUDB.dat` | 330: AppResourceUseInfo 238, NetworkUsages 92 |
| dirty `SRUDB.dat` with `--no-log-replay` | 345: AppResourceUseInfo 266, NetworkUsages 79 |

The pages as they are hold rows that later batches pruned and lack rows still only in the logs.

## SHA-256 of the uncompressed files

Each file is stored compressed with `gzip -9 -n`.

| File | Size | SHA-256 |
| --- | ---: | --- |
| `SRUDB.dat` | 1048576 | `c14dd9e3098313996e12e7610a888303f914da535ed60f0c79bff9b5dc8f68a6` |
| `SRU.chk` | 8192 | `a48d000f1d1dc03aff253c64bc3a44281a160f6ad315a15b4d0fee531e5be30e` |
| `SRU.log` | 65536 | `f4b48a721608da548ae2dc603e3236b127ca9cccc54559a2372ad565652204cc` |
| `SRU00001.log` | 65536 | `ce593d3ba16179aae1caae2c3aa9d942a5f3ba741feb0b781db0f4348c7ba401` |
| `SRU00002.log` | 65536 | `470bfb865df40f952d0b94706ba8484f019cdff3a27ce2515d0751b132a8ddfb` |
| `SRU00003.log` | 65536 | `38e6614d20df598440edb3a78a5f4867f07190b7633744e7991c32f04e3c976b` |
| `SRU00004.log` | 65536 | `2dfb9d899f53be1f056790a0123599af79c9bc7a6a7f30c07109d607c99b2a2b` |
| `SRU00005.log` | 65536 | `e27ab1d50164437611f7309adf1de9a47916db5f4053de24d65177b49758af36` |
| `SRU00006.log` | 65536 | `675c28412c9703f2ef23adf053d8c163d6342aa536ae8e38650bbfb49cfebec5` |
| `SRU00007.log` | 65536 | `961700b1eb9c945eaa9c1530ef8a097d93951f3b71f937b179c69931264912a3` |
| `SRU00008.log` | 65536 | `a3b3332d84d4a76dfb480850bab21bfbf6a6856526c2c41d225a805a8f90d10a` |
| `SRU00009.log` | 65536 | `15a1c2cadad03f92232b199320d19820fd000d94fcaf30e7557d4068216d71e6` |
| `SRU0000A.log` | 65536 | `ad99c74533619fe31d7625990114ca3e2b685e28335754205c5e73813442da9b` |
| `SRU0000B.log` | 65536 | `574ec655aade587a302b83800e161820e7aacb73d4abe4d617c98e4a3e941621` |
| `recovered/SRUDB.dat` | 1048576 | `ab2c67e79bd3f93bae04b2fcf9fb8c7d37dd6f229951087dcc65652aa31ae8a5` |
