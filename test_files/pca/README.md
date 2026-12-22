# Program Compatibility Assistant log test files

Public Program Compatibility Assistant (PCA) logs of Windows 11, unmodified, each set with its
license beside it, and a set written for these tests. `tests/pca_cli.rs` checks `parse-file pca`
against what other tools read from the same files.

| Folder | Source | License | Expected (independent) |
| --- | --- | --- | --- |
| `museum/` | [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum), commit b26e860e0168a47870da9ce8e7681b87691c7ab7, `Windows/Amcache/Win11/RathbunVM/`: Windows 11 Pro 22H2, the VM of Andrew Rathbun's write-up on these files. The launch dictionary is ANSI text and the general databases UTF-16LE without a byte order mark; the repository stores the lines with LF endings | MIT, `museum/LICENSE` | Andrew Rathbun's [PCAParser](https://github.com/AndrewRathbun/PCAParser) (commit of 2023-07-03): its 55, 51 and 125 rows, every field equal. The general databases' times use the launch dictionary's clock: `K:\MusicBee\MusicBee.exe` was launched at 16:07:48.304 and its PCA resolve record is at 16:07:48.536 |
| `plaso/` | [plaso](https://github.com/log2timeline/plaso)'s `test_data/`, commit 34d63daad1beee52006f93de75ff17934700e3af (stored as 8-bit text) | Apache-2.0, `plaso/LICENSE` and `plaso/NOTICE` | plaso's PCA parsers (`tests/parsers/winpca.py`): 4 launch dictionary entries and 3 general database entries, and the values of the first of each |
| `synthetic/C/Windows/appcompat/pca/` | Written for these tests in the formats Sygnia's research describes: the launch dictionary in CP-1252 with CRLF, with a path holding `é`, a line cut at a character outside CP-1252 and a date that does not exist; a general database in UTF-16LE with CRLF, with one record of each type 0 to 4 and a line cut short; and an empty general database. The messages of types 0 and 4 are left empty, as no example of them is published | RPL-1.5, like Juntei | Its own values |

SHA-256:

```
6224bac82a7c49897521f15ee76fd1ede07289c5d155c3d4274d9adab2b90c50  museum/PcaAppLaunchDic.txt
49a0a1c7462ef752196ab5dc1e4d7f4e4d205d2a472f80f95b2fe07e34cba5d3  museum/PcaGeneralDb0.txt
3a1ed5d3374768485ebd1d7461cb7692fd959def1ec38a6b3812385989acac98  museum/PcaGeneralDb1.txt
ef1aba3b6e4ba8cae5b4a55e64e169c3758e19993158c2c3347ef04d81e59417  plaso/PcaAppLaunchDic.txt
64a1b129a3ba922b1ad0da01d79afc72b5a7a9519a7cfb39b9f69e1324b9e870  plaso/PcaGeneralDb0.txt
bb9bd3f83e594676015d79fdbc9f08eedc0233a75bc6d63bf1a16d2c9e3373e6  synthetic/C/Windows/appcompat/pca/PcaAppLaunchDic.txt
4a4ca187e4ccfeb21cb8f74ff5a53ea3980d2bce386e017a15f6a2750a6a334f  synthetic/C/Windows/appcompat/pca/PcaGeneralDb0.txt
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  synthetic/C/Windows/appcompat/pca/PcaGeneralDb1.txt
```
