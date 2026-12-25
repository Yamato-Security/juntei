# Recycle Bin test files

Openly licensed Recycle Bin index files from other projects' test data for `parse-file recycle-bin`.
The files are unchanged. `tests/cli.rs` reads them, and they were compared with
[rifiuti2](https://github.com/abelcheung/rifiuti2) and with the values Plaso's tests expect.

## rifiuti2

From [abelcheung/rifiuti2](https://github.com/abelcheung/rifiuti2) `test/samples` (`40f185b`).

| File | What it is | Rows |
| --- | --- | --- |
| `dir-sample1/` | Windows Vista to 8.1 `$I` files (version 1) and two `$R` files; two `$I` files are 543 bytes long | 15 |
| `dir-win10-01/` | Windows 10 `$I` files (version 2) with three `$R` files; a 246-character path, characters outside the BMP and a 12 GiB size | 7 |
| `dir-2019-uncpath/` | Windows 10 or later `$I` files (version 2) with UNC paths | 3 |
| `dir-mixed/` | A version 1 and a version 2 `$I` file in one folder | 2 |
| `dir-badfiles/` | Damaged version 2 `$I` files: a header without a path, a truncated path, a deletion time in 1990 | 4 |
| `dir-bad-uni/` | Version 1 `$I` files whose paths contain unpaired UTF-16 surrogates | 4 |

Licence: BSD-3-Clause (`rifiuti2/LICENSE`).

## Plaso

From [log2timeline/plaso](https://github.com/log2timeline/plaso) `test_data/recycler` (`f75784e`).

| File | What it is | Rows |
| --- | --- | --- |
| `$II3DF3L.zip` | Windows Vista `$I` file (version 1) | 1 |
| `$I103S5F.jpg` | Windows 10 `$I` file (version 2) | 1 |

Licence: Apache-2.0 (`plaso/LICENSE`).
