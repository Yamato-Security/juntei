# 「開く」および「名前を付けて保存」ダイアログ (OpenSaveMRU) { #open-and-save-as-dialogs-opensavemru }

## ダイアログの履歴とは { #what-the-dialog-history-is }

プログラムが一般的な「開く」ダイアログまたは「名前を付けて保存」ダイアログを表示すると、Windows はユーザーの `NTUSER.DAT` に次のように記録します。

- **開かれた、または保存されたファイル:** `OpenSavePidlMRU` には拡張子ごとのサブキー (`docx`、`ps1`、…) と、すべての拡張子を対象とする `*` があり、それぞれが最近使用した順のリストです。
- **ダイアログを使用したプログラムと、ダイアログが表示していたフォルダー:** `LastVisitedPidlMRU` (古いダイアログを使用するプログラムの場合は `LastVisitedPidlMRULegacy`)。
- **ダイアログを表示したプログラム:** `CIDSizeMRU` (プログラムごとのダイアログのサイズ)、および `FirstFolder` (プログラムのパスとフォルダー)。

ファイルとフォルダーはシェル項目リストとして記録され、ショートカットのターゲットと同じ構造です。各項目はパスの一部 (この PC、ドライブ、フォルダー、ファイル) で、ファイルやフォルダーの項目には、その項目自身の日時と NTFS ファイル参照が含まれることがあります。

<span class="evidence-strength">この証拠から判断できること:</span> このユーザーのセッションで、あるプログラムが「開く」または「名前を付けて保存」ダイアログを使って、このファイルを開いたか保存した、あるいはこのフォルダーでダイアログを使用しました。日時がわかるのは各リストの最新のエントリだけで、その日時はキーの最終書き込み時刻です。

## 場所 { #location }

```text
C:\Users\<user>\NTUSER.DAT
Software\Microsoft\Windows\CurrentVersion\Explorer\ComDlg32\
  OpenSavePidlMRU\<extension>   shell item lists, MRUListEx order (Vista and later)
  OpenSavePidlMRU\*             every extension
  LastVisitedPidlMRU            program name, then a shell item list
  LastVisitedPidlMRULegacy      the same
  CIDSizeMRU                    program name
  FirstFolder                   program path, then a folder path
```

プロファイルごとに `NTUSER.DAT` とそのトランザクション ログを収集します。

## 分析時の注意点 { #analyst-cautions }

- **日時はリストごとに 1 つです。** キーの最終書き込み時刻は、エントリの 1 つがリストの先頭に移動したときに変わるため、日時がわかるのは位置 0 のエントリだけです (`IsMostRecent`、`LastUsedUTC`)。他のエントリはリストの上から新しい順に並んでいますが、日時はありません。
- **同じファイルが 2 つのリストにあります。** ファイルはその拡張子のリストと `*` の両方にあります。2 回使用したと数えないでください。`*` からは、拡張子をまたいだ順序がわかります。
- **開いたか保存したか。** リストからはどちらなのかわかりません。ファイルの `$MFT` と USN ジャーナルのレコード、LNK ファイル、ジャンプ リストと関連付けてください。
- **項目の日時は、ダイアログではなくファイルの日時です。** `ItemModifiedUTC`、`ItemCreatedUTC`、`ItemAccessedUTC` は、項目が書き込まれた時点でのファイルの日時で、精度は 2 秒 (FAT) です。既知のフォルダー (`CLSID_ThisPCDocumentsRegFolder`、`Downloads` など) の項目には、日時がないことがよくあります。これらの FAT タイムスタンプにはタイムゾーンのオフセットがありません。列名の `UTC` は表示上の慣例であり、元の時計が UTC だったことを示す証拠ではありません。レジストリの FILETIME と比較する前に、元のシステムのタイムゾーンや他のタイムスタンプと突き合わせてください。Microsoft の[ファイル時刻に関するガイダンス](https://learn.microsoft.com/en-us/windows/win32/sysinfo/file-times)を参照してください。
- **パスはシェル パスです。** パスはデスクトップを起点としており、その下は `This PC\C:\Users\…`、既知のフォルダー、ライブラリ (`UsersLibraries\Documents\…`)、またはネットワークの場所になります。フォルダーまたはファイルから始まるパスは、デスクトップ上にあります。空のパスはデスクトップそのものです。
- **デコードされない項目。** シェル項目パーサーが知らないタイプの項目は、そのクラス (`[class 0x00]`) で表示され、タイプは `unknown` になり、リストのバイト列は `DataRaw` に入ります。
- **プログラムは名前で記録されます。** `LastVisitedPidlMRU` と `CIDSizeMRU` には、パスではなくファイル名 (`WINWORD.EXE`) が記録されます。`FirstFolder` にはパスが記録されます。
- **リストは短く、消去されることもあります。** 各リストに残るエントリの数には限りがあり、クリーンアップ ツールはこれらのキーを削除します。削除された値には `parse-registry read --recover-deleted` を使用します。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry open-save-mru <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find NTUSER.DAT hives
  -f, --file <FILE>      Parse one NTUSER.DAT
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs
      --code-page <CP>   Code page of shell item names that aren't Unicode (default 1252)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry open-save-mru -d evidence/ -o opensavemru.csv
juntei parse-registry open-save-mru -f NTUSER.DAT -t jsonl \
  | jq 'select(.List == "OpenSavePidlMRU" and .Extension != "*")'
```

概要には、リストごとのエントリ、ダイアログを使用したプログラム、および各ハイブの最新のファイル (`*` の最初のエントリ) が表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `User`, `UserSID`, `SourcePath` | ホスト、プロファイル所有者 (パスまたはシェル フォルダーから)、システムの `ProfileList` からの SID、およびハイブ。 |
| `List` | `OpenSavePidlMRU`、`LastVisitedPidlMRU`、`LastVisitedPidlMRULegacy`、`CIDSizeMRU`、または `FirstFolder`。 |
| `Extension` | 拡張子のサブキー (`docx`、`*`)。他のリストの場合は空です。 |
| `MRU-Position`, `IsMostRecent` | キーのリスト内の位置 (0 が最新)。リストにその値が載っていない場合は空です。 |
| `ValueName` | 値の番号 (`MRUListEx`)。 |
| `Program` | ダイアログを表示したプログラム。 |
| `Path` | ファイルまたはフォルダー: 結合されたシェル項目の名前、またはテキストとして保存されたパス。 |
| `ItemType` | 最後のシェル項目のタイプ: `file`、`directory`、`root_folder`、`volume`、`network_location`、`property_view`、`unknown`、… |
| `ItemModifiedUTC`, `ItemCreatedUTC`, `ItemAccessedUTC` | シェル項目に記録された、ファイルまたはフォルダーの日時。 |
| `MFT-Entry`, `MFT-Sequence` | シェル項目に記録された NTFS ファイル参照。 |
| `LastUsedUTC` | キーの最終書き込み時刻 (最新のエントリのみ)。 |
| `KeyPath`, `KeyLastWrittenUTC` | キーとその最終書き込み時刻。すべての行の日時ではなく、最新のエントリの日時です。 |
| `DataRaw` | デコードできない場合は値のバイト列 (16 進数)、項目のタイプが不明な場合はシェル項目リスト。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ回復コンテキスト。 |
| `Problems` | リストに載っているがキーにない値、リストに載っていない値、誤った型、途中で切れた名前やリスト。 |

## 調査戦略 { #investigation-strategy }

1. ユーザーごとに `*` を順番に読み、最新のファイルについては `LastUsedUTC` を確認します。
2. ユーザーが書き込み可能な場所、リムーバブル デバイス、ネットワーク上の場所にあるスクリプト、アーカイブ、実行可能ファイル、ドキュメントと、認証情報やエクスポートを思わせる名前のファイルを探します。
3. `LastVisitedPidlMRU` でプログラムをそのプログラムが最後に使用したフォルダーに結び付け、`CIDSizeMRU` と `FirstFolder` でダイアログを一度でも使用したプログラムを確認します。
4. パスと `MFT-Entry` を、`$MFT`、USN ジャーナル、LNK ファイル、ジャンプ リスト、ShellBags および RecentDocs と関連付けます。

## さらに詳しい情報 { #further-details }

- [libyal winreg-kb: 最近使用した (MRU) キー](https://github.com/libyal/winreg-kb/blob/main/docs/sources/explorer-keys/Most-recently-used.md)
- [libyal libfwsi: Windows シェル項目形式](https://github.com/libyal/libfwsi/blob/main/documentation/Windows%20Shell%20Item%20format.asciidoc)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
- [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser)
