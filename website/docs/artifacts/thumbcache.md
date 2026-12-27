# Thumbnail Cache

## What the thumbnail cache records

Explorer saves the thumbnails it shows of pictures, videos, documents, folders and other files in
a cache in each user's profile, so that it doesn't have to make them again. Open and Save As
dialogs and other programs that ask the shell for thumbnails use the same cache. Each thumbnail is
kept as the image Windows made (BMP, JPEG or PNG) under a 64-bit cache ID. Windows Search stores
the same ID for every file it indexes (`System.ThumbnailCacheId`), which links a thumbnail to its
file's path.

A thumbnail stays in the cache after its file is deleted or moved, or the drive that held it is
removed, until the cache is cleared (Disk Cleanup's *Thumbnails* option, for example) or Windows
rebuilds it. It shows what the file looked like when the thumbnail was made.

| Windows | Format version | Cache files |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | The same as Windows Vista |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Windows 8's, with `_1600` and `_wide_alternate` added |
| Windows 10 and 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

The number is the largest size of the thumbnails in that file: their longer side is at most that
many pixels. Microsoft doesn't document what `sr`, `wide`, `exif`, `wide_alternate` and
`custom_stream` hold. Every version also has `thumbcache_idx.db`, an index that gives, for each
cache ID, the entry's offset in each cache file. Windows Vista's index also keeps the last
modification time of the file each thumbnail was made from. The `iconcache_*.db` files in the same
folder hold icons, not thumbnails, and Juntei doesn't read them.

<span class="evidence-strength">Best conclusion:</span> a program running as the user, usually
Explorer, asked for a thumbnail of a file or folder that had this content at the time. The cache
records neither when that was nor, for most entries, where the file was: the Windows Search index
can give the path.

## Locations and collection

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

Collect the whole `Explorer` folder of every profile, also from volume shadow copies: an older
copy can hold thumbnails the current files no longer have. Collect the Windows Search index
(`Windows.edb`, or `Windows.db` on Windows 11 22H2 and later) with it, to link the thumbnails to
paths. Explorer writes to the files while the user is signed in.

## Analyst cautions

- The caches have no times. Only Windows Vista's index has one, the source file's last
  modification time (`FileModified`), which is neither when the thumbnail was made nor when it was
  shown. The `$MFT` and USN Journal records of the cache files show when they changed.
- A cache ID identifies a file, not an image: Windows gives the same ID to all of a file's
  thumbnails, one in each size. It is not a hash of the image. Windows Search stores it for the
  indexed file, so a thumbnail of a file that was never indexed can't be linked to a path this way.
- `Identifier` is usually the cache ID in lowercase hexadecimal without leading zeros. For some
  items Windows writes something else: a drive (`C:\`), a shell folder's class identifier
  (`::{645FF040-5081-101B-9F08-00AA002F954E}` is the Recycle Bin), or the volume's label, its
  serial number and the file's NTFS file reference number in hexadecimal, separated by `?`
  (`?180b1e67?1000000006353` is MFT entry 0x6353 with sequence number 1 on a volume without a label
  whose serial number is 180B-1E67). Yogesh Khatri found that Windows 8 and later can also write
  a file name or a UNC path for files on removable drives and network shares and for some deleted
  files. These identifiers are leads even when Windows Search has nothing.
- `HeaderChecksum` and `DataChecksum` are the CRC-64 checksums Windows wrote. `invalid` means the
  entry was damaged or changed after Windows wrote it. For data longer than 1,024 bytes, Windows'
  checksum covers only the first 1,024 bytes and 4 bytes of every 400 after them, so `valid` doesn't
  prove that every byte is unchanged. `SHA256` covers the whole image.
- `Width` and `Height` come from the image itself; from Windows 8, `StoredWidth` and
  `StoredHeight` are what the entry's header says. They are the same in every cache Windows wrote
  that was tested.
- `InIndex` is `false` when the index doesn't point to the entry: for example an older copy of a
  thumbnail left in the file, or an index copied at a different time from the cache file.
  A row without `Cache` is an index entry whose cache entries were not read: the cache files were
  not collected, or no longer hold the thumbnail.
- Carved entries (`Carved` is `true`) were found in a cache file's free space or after damage:
  thumbnails Windows no longer uses. None of the caches Windows wrote that were tested had any.
- Windows 8.1 and later write `IndexFlags` values that often hold the size of the source image
  (`0x0000000000384258` for a 900 × 600 picture), but not reliably. Juntei shows them as written.

## Parse with Juntei

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the cache files and indexes read,
the entries with image data and those carved, the index entries without a cache entry, the
entries with a checksum mismatch and the entries by user. The output is never written over one of
the input files, even with `-C`.

With `-d`, Juntei reads the files named `thumbcache_*.db`, folder by folder, and matches each
folder's cache files with its `thumbcache_idx.db`. A file with a thumbnail cache's name that is
not one is counted in the summary and skipped. With `-f`, Juntei reads the file whatever its name,
and a cache file is read with the `thumbcache_idx.db` beside it, if there is one.

Damage does not stop the run. Juntei follows the entries from the first one; where an entry can't
be followed, it searches the rest of the file for entries whose header checksum matches, and it
searches the free space the same way. An entry that is cut short, claims more bytes than the file
has, or has an identifier or image that runs past its end keeps what could be read, and `Problems`
says what was wrong. Cache files larger than 4 GiB, indexes larger than 64 MiB and Windows 8
pre-release caches (versions 26 and 28) are not read.

### Images

`--extract` creates a folder for each cache file that has image data, `<DIR>/<user>/<cache file>/`,
or `<DIR>/<cache file>/` when the path names no user. When two cache files would share one, such
as a cache file and its copy from a volume shadow copy, the second folder is numbered
(`thumbcache_256.db_2`). Each image is saved as Windows stored it, named after its cache file and
`EntryIndex`: `thumbcache_256.db_0007.jpg`, with `.bmp`, `.jpg` or `.png` by its type, or `.bin`
when the data is not an image Juntei recognizes. Entries without data save nothing. An image that
already exists is not replaced without `-C`, and its entry's `Problems` says so. The cache files
themselves are never replaced, even with `-C`.

## Output fields

| Field | Meaning |
|---|---|
| `SourceFile` | The cache file, or `thumbcache_idx.db` for an index entry without a cache entry, relative to the input directory (its name with `-f`). |
| `User` | The user whose profile folder the file is in, from its path. |
| `Cache` | The cache the entry is in, from its file header: `16` to `2560`, `sr`, `wide`, `exif`, `wide_alternate` or `custom_stream` (`type 14` for a type the version doesn't name). Empty for an index entry. |
| `EntryIndex` | The entry's number in the file, counted from 0 in file order, as in its image's name. |
| `CacheID` | The cache ID, 16 hexadecimal digits. See [Link a thumbnail to its file](#link-a-thumbnail-to-its-file). |
| `Identifier` | The entry's identifier string. See the cautions above. |
| `ImageType` | `BMP`, `JPEG` or `PNG`, from the data's signature, or `unknown`. Empty when the entry has no data. |
| `Width`, `Height` | The image's size in pixels, from its header. |
| `DataSize` | The size of the image data in bytes, as the entry's header says. 0 for an entry without a thumbnail. |
| `SHA256` | The SHA-256 of the image data. |
| `ImageFile` | With `--extract`: the saved image. |
| `FileModified` | Windows Vista: the last modification time of the file the thumbnail was made from, from the index (UTC). |
| `InIndex` | `true` when the index points to this entry, `false` when it doesn't, and empty when no index of the same version was read beside the cache file. |
| `IndexCaches` | The caches the index names for the cache ID, joined with `; `. |
| `IndexFlags` | The flags of the cache ID's index entry, in hexadecimal as written. |
| `HeaderChecksum`, `DataChecksum` | `valid` or `invalid`: whether the entry's CRC-64 checksums match. `DataChecksum` is empty when the data could not be read. |
| `Extension` | Windows Vista: the file extension the entry keeps. |
| `StoredWidth`, `StoredHeight` | Windows 8 and later: the thumbnail's size in the entry's header. |
| `FormatVersion`, `WrittenBy` | The format version and the Windows versions that write it: `Windows Vista`, `Windows 7`, `Windows 8`, `Windows 8.1` or `Windows 10 or 11`. |
| `Offset` | Where the entry starts in the cache file, or the index entry in the index. |
| `Carved` | `true` for an entry found in free space or after damage. |
| `Problems` | Damage: an entry cut short, an identifier or image that runs past its entry, sizes the entry can't have, an image that could not be saved, an index entry pointing to an offset where the cache file has no entry with its cache ID. Do not suppress. |

JSON and JSONL have the same fields, with numbers and booleans typed, `null` for values an entry
doesn't have, and `IndexCaches` and `Problems` as lists. Damage outside any one entry, such as
data after the last entry or an index whose header counts more entries than it holds, is reported
in the run's messages.

## Link a thumbnail to its file

The Windows Search index keeps `System_ThumbnailCacheId` among each item's properties: in
`OtherProperties` of the CSV output, and in `Properties` in JSON and JSONL. The two parsers show it
differently:

| Index | Command | `System_ThumbnailCacheId` | To compare with `CacheID` |
|---|---|---|---|
| `Windows.db` (Windows 11 22H2 and later) | `parse-sqlite windows-search` | A decimal number | Write it in hexadecimal, 16 digits |
| `Windows.edb` of Windows 7 | `parse-ese windows-search` | 16 hexadecimal digits | The same |
| `Windows.edb` of Windows 8 to 11 | `parse-ese windows-search` | 16 hexadecimal digits | Reverse the order of the bytes: `495D0568539468BA` is `BA68945368055D49` |

The ESE index stores the ID as 8 bytes without a type, and Juntei shows them in the order they are
stored. This script prints the path of every indexed item that has a thumbnail, with the cache
holding it. It tries both byte orders for `Windows.edb`; a false match between two random 64-bit
IDs is very unlikely.

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] != "System_ThumbnailCacheId":
            continue
        value = prop["Value"]
        if isinstance(value, int):  # Windows.db: a number
            ids = [f"{value:016X}"]
        else:  # Windows.edb: the 8 stored bytes in hexadecimal
            ids = [value.upper(), bytes.fromhex(value)[::-1].hex().upper()]
        for cache_id in ids:
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

A thumbnail whose cache ID isn't in the index can still be matched with an older copy of the index
from a volume shadow copy, by its `Identifier` or by eye.

## Timeline behavior

`auto-parse` saves the entries as `FileExistence/Thumbcache.csv` (or `.json`/`.jsonl`) and adds
them to the combined `-j` timeline. It doesn't save the images: run `parse-file thumbcache
--extract` on the collected folders for those. From disk images, the cache files and indexes are
copied. With `-Z`, Windows Vista's `FileModified` times are shown at its offset.

`super-timeline` makes one event of each Windows Vista `FileModified` time, `Thumbnail source file
last modified (Windows Vista thumbnail index)`, with the cache ID, cache and image details. Every
cache that holds the thumbnail gives a row and so an event with the same time. Caches of Windows 7
and later have no times, so `super-timeline` makes no events from them.

## Investigation strategy

1. Save the images with `--extract` and look through them: pictures, documents, folder previews
   and video frames can show content that has since been deleted.
2. Link the cache IDs to paths with the Windows Search index, as above. Look at the `Identifier`
   of the entries that don't link: drives, volumes, removable media and network paths point to
   files outside the computer's own disks.
3. Compare `SHA256` values between users, between computers and with images found elsewhere: an
   identical thumbnail in two profiles suggests that both users saw the same picture.
4. Use the cache files' `$MFT` times and USN Journal records, and their copies in volume shadow
   copies, to narrow down when the thumbnails were written.

## Tested versions

The tests use the DFIR Artifact Museum's public Windows 11 caches and Windows Search database of
the same computer (7 links by cache ID), caches Windows 11 version 26H2 (build 26300) wrote on a
lab VM for images made for the tests, whose cache IDs Windows reported through its thumbnail API
and the Windows Search property, and synthetic caches of every format version with damaged files.
fox-it's dissect.thumbcache test caches of Windows Vista, 7, 8.1, 10 and 11, the Greendale
specimens' Windows 7 caches and the museum's Windows 10 caches were also read and compared, but are
not part of the tests. No caches Windows 8 wrote (version 30) were available: that version follows
the published layout. See [Validation](../resources/validation.md#thumbnail-caches).

## Further Details

- [Windows Search Index](windows-search.md): the paths of the files the thumbnails belong to
- [Recycle Bin](recycle-bin.md), [$MFT](mft.md) and [USN Journal](usn-journal.md): whether those
  files are still there
- [libwtcdb: Windows Explorer thumbnail cache database format](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor artifact exchange: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
