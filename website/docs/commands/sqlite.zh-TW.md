# SQLite 命令 { #sqlite-commands }

`parse-sqlite` 處理 SQLite 資料庫。網頁瀏覽器會將其瀏覽歷程、下載、Cookie 與表單項目保存在 SQLite
資料庫中：Chromium 系列瀏覽器的 `History`、`Cookies` 與 `Web Data`，以及 Firefox 的 `places.sqlite`、
`cookies.sqlite` 與 `formhistory.sqlite`。Windows 11 22H2 及之後的版本也將 Windows Search 索引保存在
SQLite 資料庫中：`Windows.db` 與 `Windows-gather.db`。Windows 也將其時間軸（`ActivitiesCache.db`）與每位
使用者的通知（`wpndatabase.db`）保存在 SQLite 中。Juntei 不依賴 SQLite 即可讀取這些資料庫，會納入其
`-wal` 檔案中的最新變更，且絕不寫入這些資料庫。對於瀏覽器、時間軸與通知資料庫，它還會復原已刪除的項目。

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite <COMMAND> [OPTIONS]

Commands:
  activities-cache  Parse Windows Timeline databases (ActivitiesCache.db)
  browser           Parse browser history, downloads, cookies and form history
  help              Print this message or the help of the given subcommand(s)
  notifications     Parse Windows notification databases (wpndatabase.db)
  windows-search    Parse the Windows Search index of Windows 11 22H2 and later (Windows.db)

Options:
  -h, --help  Print help
```

## `parse-sqlite activities-cache` { #parse-sqlite-activities-cache }

Windows 時間軸（`ActivitiesCache.db`）：活動、等待上傳的作業，以及復原的已刪除資料列

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
  -C, --clobber             Overwrite the output file when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl | jq 'select(.ActivityTypeName == "Open")'
```

請參閱 [Windows 時間軸](../artifacts/activities-cache.md)。

## `parse-sqlite browser` { #parse-sqlite-browser }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite browser <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for browser databases (History, Cookies, Web Data, places.sqlite, cookies.sqlite, formhistory.sqlite, ...)
  -f, --file <FILE>      File path to one browser database (its -wal file next to it is read too)

Output:
  -o, --output <PATH>       Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-sqlite browser -d Users -o browser-csv
juntei parse-sqlite browser -f places.sqlite -t jsonl | jq 'select(.Status == "Deleted")'
```

請參閱 [網頁瀏覽器](../artifacts/browser.md)。

## `parse-sqlite notifications` { #parse-sqlite-notifications }

Windows 通知（`wpndatabase.db`）：快顯通知、動態磚、徽章與原始通知及其文字、已註冊接收通知的應用程式、推播通道，以及復原的已刪除通知

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
  -C, --clobber             Overwrite the output file when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body}'
```

單一檔案包含每一則通知、每一個已註冊接收通知的應用程式（包括沒有任何通知的應用程式）與每一個推播通道，並以
`RecordType` 資料行區分。請參閱 [Windows 通知](../artifacts/notifications.md)。

## `parse-sqlite windows-search` { #parse-sqlite-windows-search }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite windows-search <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Search indexes (Windows.db with Windows-gather.db in the same folder; Windows.edb is named for parse-ese windows-search)
  -f, --file <FILE>      File path to one Windows.db or Windows-gather.db (the other one and each one's -wal file next to it are read too)

Output:
  -o, --output <FILE>       Save every indexed item to this file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
  -C, --clobber             Overwrite the output file when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-sqlite windows-search -f Windows.db -o windows-search.csv
juntei parse-sqlite windows-search -d evidence/ -t jsonl \
  | jq 'select(.Store == "file") | {ItemPath, DateModified, GatherTime, FileOwner}'
```

其記錄的欄位與 [`parse-ese windows-search`](user-activity.md#parse-ese-windows-search) 的記錄相同，
後者讀取較早版本的 `Windows.edb`。請參閱 [Windows Search 索引](../artifacts/windows-search.md)。
