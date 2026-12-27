# Thumbnail cache test files

`tests/thumbcache_cli.rs` checks `parse-file thumbcache` on these caches: the DFIR Artifact
Museum's public Windows 11 caches, caches Windows 11 wrote on a lab VM for thumbnails of images
made for these tests, and synthetic caches of every format version. The cache files and indexes
of `museum/` and `windows11/` are gzip-compressed; the tests decompress them.

| Folder | Source | License | Expected (independent) |
| --- | --- | --- | --- |
| `museum/Win11/` | [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)'s `Windows/Thumbcache/Win11/RathbunVM/`, commit 3a562a90596a1d04c3dd2fca792bcfa412c1f6f7, all 15 files unmodified. Windows 11 (format version 32): 43 entries in 5 cache files, 21 of them with images (Explorer's icons of folders, documents and apps), the other 9 cache files empty | MIT, `museum/LICENSE` | [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache) (commit fd7079111735eb94b1bbb81025195075586ccacd): the same 43 entries, cache IDs, identifiers and image SHA-256s, and the same 43 index slots. The museum's Windows Search database of the same VM (`test_files/windows_search/museum/Win11-Windows.edb.gz`) holds 7 items whose `System_ThumbnailCacheId` is one of these cache IDs with its bytes reversed |
| `windows11/` | Windows 11 (version 26H2, build 26300.10251, ARM64) in a lab VM: the entries of three images made for these tests (a red circle, 800 × 800 PNG; orange text, 900 × 600 GIF; a teal banner, 2400 × 600 PNG with a transparent corner) in the 9 caches of sizes 16 to 2560, copied byte for byte from the caches Windows wrote into new cache files (see below) | RPL-1.5, like Juntei | The thumbnail IDs Windows returned for the images (`IThumbnailCache::GetThumbnail`) and their `System.ThumbnailCacheId` property: `A096407DB2E5BE98`, `A6A1C8EA0D4E20BF` and `3CD57199718B4B03` |
| `synthetic/` | Written by `python3 -I make_synthetic.py` (deterministic): a folder for each format version (20 Windows Vista, 21 Windows 7, 30 Windows 8, 31 Windows 8.1, 32 Windows 10 and 11) with every cache type, BMP and PNG images drawn by the script, JPEG headers, entries without data, a stale copy of an entry, an entry left in the free space, an index slot of a cache file that is not there and one that points to an offset without its entry, Windows Vista's extensions and times, and a user profile path; `damaged/` holds checksums that do not match, a file cut off in an entry, bytes that are not an entry, sizes past the end of an entry, a first-entry offset outside the file, an entry smaller than its header, a header cut short, a Windows 8 pre-release version, an empty file, a text file with a cache's name and an index with fewer slots than its header counts | RPL-1.5 | `synthetic/expected.json`: what the script wrote in each entry and slot |

## The lab VM's caches

On the VM, a small program run in the user's interactive session (through a one-off scheduled
task, removed afterwards) asked the shell's thumbnail cache (`IThumbnailCache::GetThumbnail`) for
thumbnails of six images made for these tests at the sizes 16, 32, 48, 96, 256, 768, 1280, 1920 and
2560, and logged each thumbnail ID and the files' `System.ThumbnailCacheId`. The cache files and
`thumbcache_idx.db` were copied from `AppData\Local\Microsoft\Windows\Explorer` afterwards; no
setting was changed.

The caches also hold thumbnails of other files, so `windows11/` keeps only the entries of three of
the images. Each entry was copied byte for byte (an entry's checksums cover only the entry
itself). Each new cache file has the original header with the offsets of the first entry and of
the free space rewritten, then the entries in their original order and a free entry of header size;
the empty caches are copied as they were. The index keeps its header (with the used slot count, the
cache files' sizes and their entry counts updated), its 202 slots and the three images' slots at
their original positions with their offsets rewritten. The files hold no computer, user or network
names: the only strings are the cache IDs that identify the entries.

## Validation

An independent Python reading of the caches, written for the comparison and sharing no code with
Juntei, finds the same values in every field (cache ID, identifier, image type and dimensions,
data size, SHA-256, both checksum results, extension, stored dimensions, version, offset, index
columns and Windows Vista times) of all 117 walked entries and index-only rows (2,548 fields) of `museum/`,
`windows11/` and `synthetic/` (except `damaged/`, which `tests/thumbcache_cli.rs` checks entry by
entry). It also agrees on 713 entries of caches that are not included here: dissect.thumbcache's
test caches of Windows Vista, 7, 8.1, 10 and 11 (AGPL-3.0), the Greendale specimens' Windows 7
caches (CC BY 4.0), the museum's Windows 10 caches and the lab VM's own caches; every header and
data checksum in them matches. dissect.thumbcache, run as a separate program, reads the same
entries as Juntei in all of these (820 entries) and the same index slots, except in Windows 8.1
indexes, where it reads each slot 4 bytes late (it takes the header for 124 bytes; the slots start
at byte 120, where the slot count and the file size put them and where their offsets point to
their entries). No caches of Windows 8.0 (format version 30) were available: its folder in
`synthetic/` follows the published layout, and its index slots are found from the end of the file.

`parse-ese windows-search` and `parse-sqlite windows-search` give `System_ThumbnailCacheId` as a
decimal number, which in hexadecimal is the cache ID. It links 7 entries of the museum's Windows 11
caches to paths in the museum's Windows Search database (`test_files/windows_search/museum/`), for
example `BA68945368055D49` to the `Videos\Captures` folder, and 5 entries of the Greendale Windows 7
specimens. `Windows.edb` stores the ID big-endian on Windows 7 and little-endian on Windows 8 and
later, like its other integers.

SHA-256 (of the decompressed files in `museum/` and `windows11/`):

```
5a00cc998e0d0285b729964afd20618cbaecfa7791fecdb843b535491a83ae21  museum/Win11/thumbcache_1280.db
c057e21f47b2e8d96f5b3d3b73a01c0f37637cb1154b71684cb10b258cd3ae12  museum/Win11/thumbcache_16.db
67219e5ad98a31e8fa8593323cd2024c1ca54d65985d895e8830ae356c7bdf1d  museum/Win11/thumbcache_1920.db
d241584a3fd4a91976fafd5ec427e88f6e60998954dec39e388af88316af3552  museum/Win11/thumbcache_2560.db
540860422519570e3c32028bb65718ef26654e5e0e8a4f875acaad8cc2431d18  museum/Win11/thumbcache_256.db
af545fd53da8deb5c35db3497525513b9012c26080e765607b37685f89007a33  museum/Win11/thumbcache_32.db
c0f99b5840888cf8832bf28c1f314c00b4d7b6e29020c9bc80a499ac75c6fa97  museum/Win11/thumbcache_48.db
bb4d233c90bdbee6ef83e40bff1149ea884efa790b3bef496164df6f90297c48  museum/Win11/thumbcache_768.db
19f421db3be1944fbd32ddcdb65c0403549769259943670d7d057204715fa5c5  museum/Win11/thumbcache_96.db
77739084a27cb320f208ac1927d3d9c3cac42748dbdf6229684ef18352d95067  museum/Win11/thumbcache_custom_stream.db
ee1ed3b49720b22d5fda63d3c46d62a96ca8838c76ab2d2f580b1e7745521aa5  museum/Win11/thumbcache_exif.db
eed70e8d80a67d6a41635a86b9ad866ae8cb0cf99834cfb3e8361c71ee0bc6fd  museum/Win11/thumbcache_idx.db
3c9002caedf0c007134a7e632c72588945a4892b6d7ad3977224a6a5a7457bf4  museum/Win11/thumbcache_sr.db
e8830e7ac4088cf3dd464caec33a0035d966a7de5ae4efc3580d59a41916ff7b  museum/Win11/thumbcache_wide_alternate.db
1b1aed169f2acfae4cf230701bda91229cb582ff2ce29a413c5b8fe3b890d289  museum/Win11/thumbcache_wide.db
e0648cacd1d94f40b49a21262c98d8d63cfb0a9a2985f258f3aa6917a5291e4b  windows11/thumbcache_1280.db
4ed1888c479bec7217d0c821e6167adca6e4b00a26f4d0cbbaea1d54fde8e1a9  windows11/thumbcache_16.db
94dd96f60b5760afa84253a23467259846d6f737bca1e002b8a547f269920bf4  windows11/thumbcache_1920.db
989ab1bbcaec727989c58f0b2d997977f062d8b500182493c0829148d6d452b8  windows11/thumbcache_2560.db
dac4912b434669b915e596663ff700d102cfa80a9e8fbd4f19757dc7a6203118  windows11/thumbcache_256.db
4c320f7f120d311ca1eb5bbac8034620987d6401460572b765b9322b22bb92e1  windows11/thumbcache_32.db
ba6ec06699122345791334e16e48ba3dfcab19c95f7f99db3d715eacb8491764  windows11/thumbcache_48.db
d924ecb05994ffc8a5528111452c1d685d89a63a959985e9caebde718c766de9  windows11/thumbcache_768.db
67f99fa7aa107fc4f0df54e3823a9f8ca0f4bf72efc922bacc40a183ae237ace  windows11/thumbcache_96.db
77739084a27cb320f208ac1927d3d9c3cac42748dbdf6229684ef18352d95067  windows11/thumbcache_custom_stream.db
ee1ed3b49720b22d5fda63d3c46d62a96ca8838c76ab2d2f580b1e7745521aa5  windows11/thumbcache_exif.db
0d65800eea5a83bfd78fa9ad482661f3a1a5b214ef852006a457cc7db96e15da  windows11/thumbcache_idx.db
3c9002caedf0c007134a7e632c72588945a4892b6d7ad3977224a6a5a7457bf4  windows11/thumbcache_sr.db
e8830e7ac4088cf3dd464caec33a0035d966a7de5ae4efc3580d59a41916ff7b  windows11/thumbcache_wide_alternate.db
1b1aed169f2acfae4cf230701bda91229cb582ff2ce29a413c5b8fe3b890d289  windows11/thumbcache_wide.db
6448dffbd981b9172461a9fcca3da1afa91dddffd4def0cf90277ba6c9bdfd51  synthetic/damaged/checksums/thumbcache_32.db
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  synthetic/damaged/empty/thumbcache_96.db
7db2d3530926e2dc32bc9bd89ab0e6c4d55c0bbad6a49833d76533e2501955e6  synthetic/damaged/first-offset/thumbcache_48.db
509c96f88532be66105a76b132676a31264b0f1bc4855b583bdce8c052d868cb  synthetic/damaged/garbage/thumbcache_96.db
6d5381bf09dbbc217b2a329ec2f5f534341372ff9adc43e89fcb86446662ae1d  synthetic/damaged/index/thumbcache_32.db
48c23a59c849128f29464f35110435b2557e3810c5a7c8cc0efb8e976ed97b93  synthetic/damaged/index/thumbcache_idx.db
dae195f631605d5103d2db46fedd04bb56362a8e3621e0a62f65fa77d86f7baf  synthetic/damaged/not-a-cache/thumbcache_notes.db
2be9b0c15e6b0242883974c1952e14fa83018065554c6a3fd34cf3ba0ebd5aaf  synthetic/damaged/prerelease/thumbcache_32.db
4a30a39380c5a7bb722535874baf9c47ae670829e238f00f5814d88454fce3d0  synthetic/damaged/short/thumbcache_32.db
1678e503e095a191a57c0e8997f2edb6ef5a33b07a52d6897c5dea99b5259964  synthetic/damaged/sizes/thumbcache_16.db
14fd8bc9bb12fd044eb194cf1a9569a51ef962173abbbbcf843915dfb023101e  synthetic/damaged/small-entry/thumbcache_96.db
3dadfa75e75b54577687a0a9a9a736065d20f003c024c683b963f44ed877dde3  synthetic/damaged/truncated/thumbcache_256.db
9a7fecdfbae3e4b81d52c4b592818ebf1f6066f598ae6955c4f0e6928ee52c83  synthetic/expected.json
1de92721415a52b4028248edca6fc3434e55d8bf2d7bbc4cb1094022cbc5fb7b  synthetic/vista/thumbcache_1024.db
19b07fad16c9d2eec6ee018ffb9479e1a62ffa1665ba545c8b9cdc1f07819874  synthetic/vista/thumbcache_256.db
e3c6511ae8b6739ccf7123eb9ad60d9d860cf4120f1fdc91db29e65116a1480f  synthetic/vista/thumbcache_32.db
41ae849176a85d96a15a7f6d7c8dd5d49abd5d8367e5b126c9c1aec53daf4685  synthetic/vista/thumbcache_96.db
b2836cda0b59c1630e058e4ca10abb50dc2eb95b74373163fd3f58362e6cfdf9  synthetic/vista/thumbcache_idx.db
8fbc82c51f76be147fd09d4394e56ea45fa3a519987b4357bdd962f3c6750300  synthetic/vista/thumbcache_sr.db
0413a7aac5b22f48dc3687edaea7c36362f94dca029fba1e9054dbb6de5a137d  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_1280.db
4df22e06b431d1996fd2d4e50d1d200251e13cba46dbf0aa9ababcde1da46b6a  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_16.db
99a0787bc929451e7c357aa210114bb5db926e27f8f1aee3616ce6f8c59af9e6  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_1920.db
76c16b8291c0e280e087bedc0385694859c176b4dda3bb93b133c2c35da22ce1  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_2560.db
d7134b5c76e0c687bf37c01b58eb399bcfccac8c4fb5416b68a41d0e4f684f60  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_256.db
6866a0ce21942a7ae1a8c8f1295e80925071f9d15c3b1a125088167c986185f4  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_32.db
3c9989d1467b4420bedfd3994d89fc35c6c8a9a7cbc2ea0a98fe31aeeb1a5260  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_48.db
e473950f51291f879117649a474372f64ba141b132bba5c49151a0e22d7c51c2  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_768.db
dbde970ec1cb986bc75d0f333598de033da77105ab2ece9c4bcc0e2917765d8e  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_96.db
50eb17acfe5ff5fa2582287a555ede6f39c1006a44fe1e6446bd0d237de93473  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_custom_stream.db
d7620d58898b549eee66b3fcdad339dae9566de3620545bb17ba3ce708659826  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_idx.db
ee5d44026d9cf44ecca13b9c4e3377852c8f5b22e8a7a0c40fe2f1a18027ad01  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_sr.db
e8830e7ac4088cf3dd464caec33a0035d966a7de5ae4efc3580d59a41916ff7b  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_wide_alternate.db
fb9e1a67643096a64b9ec94e5eea0c10db118225819e93c206f5016260bc1076  synthetic/win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer/thumbcache_wide.db
9bbf19a59469f3b813d62d3ed9273f77d9cef7e13b7f3316a3ab10891b5ec879  synthetic/win7/thumbcache_1024.db
d76ae83477347dee876d9b507d53bbc8167055f995165acc90e22e8e04e81609  synthetic/win7/thumbcache_256.db
c0b999cc584bedb2a7da12445a83bd7a03928e963ae352e7e1523f032b35e708  synthetic/win7/thumbcache_32.db
5ece8fc99621cbfb689973cab0befc09a3113c0e45a1f15b4b9f5e314613c7b8  synthetic/win7/thumbcache_96.db
541ee98e38c2bc8a5ac7f6ca8fe0217b81e4f691ffe43aed9cd8232206b908d0  synthetic/win7/thumbcache_idx.db
62ce260f5e10fc17bf63faafa39912febf61d20fad51cc11606a295801743799  synthetic/win7/thumbcache_sr.db
412cdfe6c3f0ae236c2a360793050f4f29849de3d954bbf49b4d7595d3a7a25b  synthetic/win81/thumbcache_1024.db
1d4c1d2667e3d76fac925922b85c003f9786edf530466923941e031e6b2e9963  synthetic/win81/thumbcache_1600.db
84c7ae2644182e59039a266848c123e00de63dd02a1c60cfb89182400af684cd  synthetic/win81/thumbcache_16.db
ac09f1726d5362439b521bbd8d9fad291c2215a53036b4bf46a4b576e2a1b810  synthetic/win81/thumbcache_256.db
24bb1650b4d71d253980313d0968720627f991d4ccf9472be292314f134efbcd  synthetic/win81/thumbcache_32.db
c2c073ba629b73f14641a4bbd3b2fce7eb6ad4aa97445dd29f88c8fb83ecfeb7  synthetic/win81/thumbcache_48.db
726dce6a7ce6326fec99bb04b21190ce35a2e2a87cae538644950f5c2e9c0fc7  synthetic/win81/thumbcache_96.db
86f67672a0641fd99e9bd64f889a24eb07a5c1e474388648313908c409ca94d6  synthetic/win81/thumbcache_exif.db
9e48f57ff4ce7fc00e6c9cbfb33bd46f841d26cd802472e101856ad70da906eb  synthetic/win81/thumbcache_idx.db
95244f65a1e7a9ebfbaf760d7dec030440d4e3db82859f1deab03de0f03b3e33  synthetic/win81/thumbcache_sr.db
f28f8a326354ec359c260a82d74ecb35cbe2f0532b0666767bda1fcd60fda7ad  synthetic/win81/thumbcache_wide_alternate.db
3516f252ffd64a87867e627c30a88faaa8f70ce24cca6c5bf3d7a1bfba72c3aa  synthetic/win81/thumbcache_wide.db
0a52a36e0766cb7fdb39b503fe57371f14659098bd14b556b919897d8a062577  synthetic/win8/thumbcache_1024.db
239b6be4b7b4fe2de027efafadf89546f1111fa1cf2533848ca1762466534d78  synthetic/win8/thumbcache_16.db
8401ecc6ba16cbbeb2a89033bb043edc8295b5e98eeaab9929bc86b7e27ecc3f  synthetic/win8/thumbcache_256.db
6c54afacd07d91f2a8699f08a153a6de3e7a85cc7f8ca6e39031c06c8de375c8  synthetic/win8/thumbcache_32.db
73874d69fc676952fc2a952a113b038313875f78054f3b371f3df6c035d282a0  synthetic/win8/thumbcache_48.db
65cbb12e016e8842339ab951188af2b2567304b19b89afacb0fdc063f4431250  synthetic/win8/thumbcache_96.db
b848098f4a0acee00b10831d1df65223bf40098e1daf04861ef282e6db09033c  synthetic/win8/thumbcache_exif.db
7ccb84e8c1049d2166f10f1fe265be45dcf85033d6c84f23644f2fe1b7169d5a  synthetic/win8/thumbcache_idx.db
c0620452d2f5245fc80b3980ecb3389ffad958cde151c8fad9d92f71d64fdabc  synthetic/win8/thumbcache_sr.db
ec84128f07dc9f7217a2dbc2bd0a35c7f80d66090284d3954e0406fa760a0295  synthetic/win8/thumbcache_wide.db
```
