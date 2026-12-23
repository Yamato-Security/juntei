# CryptnetUrlCache

## What the cache records

CryptoAPI keeps a disk cache of what it downloads by URL: certificate revocation lists (CRLs),
OCSP responses, issuer certificates and Windows Update's certificate trust lists. Each account
has its own cache. `certutil -urlcache` uses the same cache, so a file an attacker downloaded with
`certutil -urlcache -f <URL> <file>` stays there under the URL it came from, as well as at the
path it was saved to.

Each entry is two files with the same name:

- **`MetaData\<name>`**: a 116-byte header, then the URL and the server's ETag in UTF-16LE. The
  header holds the last sync time, the content size and three structures Microsoft documents in
  `wincrypt.h`: `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (the object type, a pre-fetch status and a
  CRL's or OCSP response's this-update and next-update times),
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (when the entry may be removed) and
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (the HTTP Last-Modified time, max-age and ETag).
- **`Content\<name>`**: the downloaded bytes, unchanged.

The name is the upper-case MD5 of the URL in UTF-16LE. An OCSP response's name has a second hash in
front: `<hash>_<MD5 of the URL>`.

<span class="evidence-strength">Best conclusion:</span> a process running as the cache's account
downloaded the URL, or checked that its cached copy was current, at the last sync time. The
Content file is what the server returned. The cache does not record which program made the
request.

## Location and collection

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

The `Packages` path is an app container's cache, for a Microsoft Store app or a built-in app. Collect both subfolders of every cache. The MetaData files alone give the URLs
and times but not the downloaded content. Directory input and `auto-parse` find every
`CryptnetUrlCache` folder, and a folder copied under another name is read when it has `MetaData`
or `Content` subfolders. Kumade collects every profile's `AppData\LocalLow` cache by default,
including SYSTEM's and the service accounts'.

## Analyst cautions

- **Most entries are Windows' own certificate checks.** CRLs, OCSP responses, issuer certificates
  and the trust list CABs from `ctldl.windowsupdate.com` appear on every computer. Look first at
  downloads whose content is not certificate data. The summary lists them: everything except
  ASN.1 (DER), PEM and empty content, and CABs of the trust list object types.
- **Only the last sync is kept.** Downloading the same URL again replaces the entry, so the last
  sync time is the latest download or revalidation, not the first. A different query string is a
  different URL and a different entry.
- **The account is the cache's, not a user's action.** `certutil` run by a user writes to that
  user's cache. Run as SYSTEM, for example from a service or a scheduled task, it writes to
  `systemprofile`. Services that run as LocalService or NetworkService write to theirs. Juntei
  puts the account in `Profile` and an app container's package in `Package`.
- **Entries can be deleted.** `certutil -urlcache <URL> delete` removes an entry, and
  `certutil -urlcache * delete` removes all of them. Windows writes the Content file of every
  entry, even an empty one, so a MetaData file without its Content file means the content was
  removed later (by hand, or by antivirus that quarantined it). Juntei keeps such entries and says
  so in `Problems`. A Content file without its MetaData file is reported too, with its hashes.
- **The server's times describe the server's file.** `LastModified`, the ETag, `ThisUpdate`,
  `NextUpdate` and `PublishTime` come from the server or the downloaded object. They can link the
  same payload hosted elsewhere, but they are not activity on the computer.
- **Times are UTC.** All times are FILETIMEs in UTC.
- **A name that is not the MD5 of its URL** means the files were renamed or put there by
  something other than CryptoAPI. `NameMatchesURL` is `false` and `Problems` says so.

## Parse with Juntei

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the caches and entries counted by
account, the object types and content kinds, downloads that are not certificate data and entries
whose Content file is missing. Add `-C` to overwrite an existing output. The output is never
written over one of the input files, even with `-C`.

Juntei writes one record per entry, cache by cache in path order and then by file name. With `-f`, the Content file is read
from the `Content` folder beside the MetaData folder. Damage does not stop the run: a MetaData file
too short for its header, a URL or ETag that runs past the end of the file, or a header with
another layout keeps whatever could be read, and `Problems` says what was wrong.

## Output fields

| Field | Interpretation |
|---|---|
| `LastSyncTime` | When Windows last downloaded the URL or checked its cached copy (UTC, RFC 3339). Empty for a Content file without its MetaData file. |
| `URL` | The URL as requested, with its query string. |
| `Host` | The URL's host name or address. |
| `Profile` | The cache's account: the folder under `Users` or `ServiceProfiles`, `SYSTEM` or `SYSTEM (SysWOW64)`. Empty when the path does not show one. |
| `Package` | The app container's package, for a cache under `Packages\<package>\AC`. |
| `ObjectType` | `None` (a plain download, as from `certutil -urlcache`), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` or `PinRulesCab` (Windows Update's trust lists), or `Unknown (n)`. |
| `ContentKind` | What the Content file's first bytes show: `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (one DER structure the size of the file), `Text`, `Data` or `Empty`. Empty when there is no Content file. |
| `ContentSize` | The content size the MetaData file gives, or the Content file's size when there is no MetaData file. |
| `MD5`, `SHA1`, `SHA256` | Hashes of the Content file. |
| `ETag` | The server's ETag as sent, with its quotes. |
| `LastModified` | The server's `Last-Modified` header (UTC). |
| `MaxAge` | The server's `Cache-Control: max-age`, in seconds. |
| `ResponseType` | `HTTP`, or `None` when no HTTP response details were kept. |
| `ResponseFlags` | `Validated` when the cached copy was checked against the server, and any other flag in hex. |
| `ThisUpdate`, `NextUpdate` | A CRL's, OCSP response's or trust list's this-update and next-update times (UTC). |
| `PublishTime` | A trust list's publish time (UTC). |
| `PreFetchStatus` | Windows' background refresh of a CRL, OCSP response or trust list: `Pending`, `OCSP offline` (error 4304), `Unchanged` (error 4350), `Invalid content` (error 13) or `Error n`. Empty for a plain download. |
| `ExpireTime` | When Windows may remove the entry (UTC). |
| `FlushExemptSeconds` | `Default` (the `CryptnetDefaultFlushExemptSeconds` registry value, 28 days unless changed), `Disabled` (never removed) or a number of seconds. |
| `ProxyID` | Part of the MD5 hash Windows computes from the response's `Via`, ETag and `Last-Modified` headers, in hex. Empty when zero. |
| `NameMatchesURL` | Whether the file's name (after any `<hash>_`) is the MD5 of the URL. |
| `SourceFile` | The MetaData file, relative to the input directory. |
| `ContentFile` | The Content file, relative to the input directory. |
| `Problems` | A missing or damaged file, a size or name that does not match, or text that is not valid UTF-16. Do not suppress. |

JSON and JSONL keep the same fields: `ContentSize` and `MaxAge` are numbers, `NameMatchesURL` is a
Boolean, `Problems` is a list and empty values are `null`.

## Timeline behavior

`auto-parse` saves the records as `NetworkActivity/CryptnetUrlCache.csv` (or `.json`/`.jsonl`)
and adds them to the combined `-j` timeline. `super-timeline` makes one event per entry at its
`LastSyncTime`, `CryptnetUrlCache download or revalidation`, with the URL as the path and the
cache's account as the user. The server's times stay in the details.

## Investigation strategy

1. Read the summary's list of downloads that are not certificate data: executables, scripts,
   archives and documents fetched by URL.
2. Look for plain downloads (`ObjectType` `None`) from IP addresses or unfamiliar hosts, and for
   entries in SYSTEM's and the service accounts' caches.
3. Search the hashes in threat intelligence and on disk: the saved copy may have been renamed or
   deleted while the cache still holds it.
4. Compare the last sync times with process creation events (Security 4688 or Sysmon 1) for
   `certutil.exe` and with Prefetch, and check the entries whose Content file is missing.

## Tested versions

No public collection has CryptnetUrlCache files, so the tests use synthetic caches written in the
layout Windows uses: user, app container, SYSTEM and NetworkService caches, `certutil`-style
downloads, CRLs, OCSP responses, trust list CABs, an entry without its Content file, a Content file
without its MetaData file and damaged MetaData files. AbdulRhman Alfaifi's CryptnetURLCacheParser
reads the same URLs, times, sizes, ETags and MD5s from them. The layout was also checked against
real caches that are not public.

## Further Details

- [Networks](networks.md): network profiles and interfaces
- [Prefetch](prefetch.md): when `certutil.exe` ran
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
