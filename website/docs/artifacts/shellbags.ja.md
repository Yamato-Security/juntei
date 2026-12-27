# ShellBags { #shellbags }

## ShellBags とは { #what-shellbags-are }

エクスプローラーは、ユーザーが開いた各フォルダーの表示方法 (表示形式、アイコンのサイズ、並べ替えの順序、ウィンドウの位置) を記憶します。そのフォルダーの設定を後で見つけられるように、フォルダーを識別する情報をシェル項目のツリーとしてユーザーのレジストリに保存します。シェル項目はリンクのターゲット ID リストに含まれるものと同じで、ドライブから始まり、開いたフォルダーまでの各フォルダーが続きます。このツリーが ShellBags です。

対象は、エクスプローラーや、ファイルを開くダイアログと保存するダイアログで開かれたフォルダーです。リムーバブル ドライブ、ネットワーク共有、ポータブル デバイス (スマートフォン、カメラ)、ZIP アーカイブ、FTP サーバー上のフォルダーや、コントロール パネルのページも含まれます。ShellBags は、フォルダー、ドライブ、ネットワーク共有がなくなった後も残ります。

<span class="evidence-strength">この証拠から判断できること:</span> このユーザーのエクスプローラーが、このフォルダー (またはその下のフォルダー) を表示しました。ShellBags は、フォルダー内で何が行われたかを示すものではなく、すべての訪問の日時がわかるわけでもありません。下記の日時の説明を参照してください。

## 場所 { #location }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\UsrClass.dat
Local Settings\Software\Microsoft\Windows\Shell\BagMRU               (Windows Vista and later)
Wow6432Node\Local Settings\Software\Microsoft\Windows\Shell\BagMRU   (32-bit Explorer)

C:\Users\<user>\NTUSER.DAT
Software\Microsoft\Windows\Shell\BagMRU         (desktop and network items)
```

`BagMRU` キーには、それぞれが 1 つのシェル項目である番号付きの値と、それらの順序 (最近開かれたものが先頭) を示す `MRUListEx` 値があります。各値には、その下の項目を保持する同じ名前のサブキーがあるため、パスは `BagMRU` からある値までの項目をつなげたものになります。サブキーの `NodeSlot` は、フォルダーの表示設定がある `Bags\<N>` キーの番号です。

すべてのプロファイルの `UsrClass.dat` と `NTUSER.DAT` を、トランザクション ログ (`.LOG1`、`.LOG2`) とともに収集してください。`NTUSER.DAT` のユーザーの SID がわかるように、システムの `SOFTWARE` ハイブも収集してください。

## それぞれの日時からわかること { #which-times-say-what }

- **シェル項目の日時** (`ItemModifiedUTC`、`ItemCreatedUTC`、`ItemAccessedUTC`) は、エクスプローラーが項目を書き込んだ時点での、フォルダー自体のファイル システムの日時 (FAT の精度: 2 秒) です。訪問の日時ではなくフォルダーの日時であり、その後の訪問では更新されません。FAT の時刻には UTC オフセットが保存されていません。従来からの `UTC` という見出しや表示される `Z` 接尾辞は表示上の慣例であり、元のタイム ゾーンを示す証拠ではありません。`auto-parse --timezone` はこれらのフィールドをそのまま保持します。元のシステムの状況に照らして解釈してください。
- **キーの最終書き込み日時** は、その `MRUListEx` が書き換えられたとき、つまりそのキーの項目の 1 つが開かれて先頭に移動したときに変わります。そのため、項目の値があるキーの日時 (`ParentKeyLastWrittenUTC`) が項目を最後に開いた日時になるのは、**その項目がそのキーの中で最も新しい項目である場合だけです** (`IsMostRecentInParent` が true、`MRU-Position` が 0)。ほかの項目では、兄弟の項目が開かれた、より後の日時になります。
- 項目自体のキーの日時 (`KeyLastWrittenUTC`) は、同じように、最も新しい子の項目が開かれた日時を示します。

## 分析時の注意点 { #analyst-cautions }

- **ShellBags がないことは、ほとんど何も証明しません。** エクスプローラーは、フォルダーの表示設定が保存されるときに ShellBags を書き込みます。短時間しか表示されなかったフォルダーや、別の方法 (コマンド ライン、スクリプト、プログラム) で開かれたフォルダーには、ShellBags がないことがあります。ユーザーがキーを削除することもあります。
- **NTFS 参照** (`MFT-Entry`、`MFT-Sequence`) **は、項目が書き込まれた時点のフォルダーのものです。** `$MFT` で調べて、同じフォルダーがまだ存在するか、別のファイルがそのエントリを再利用しているかを確認してください。
- **リムーバブル ドライブ** は、ドライブ文字で表されます。そのドライブ文字は当時ドライブに割り当てられていたものです。USB とマウントされたデバイスの履歴と照合して、デバイスを特定してください。
- **名前は項目から取得されます。** 後で名前が変更されたフォルダーは、ここでは古い名前のままです。ルート フォルダーと既知のフォルダーには、フォレンジック ツールで一般的に使われる名前 (`This PC`、`Quick Access`、`Downloads`) が付き、`GUID` がその識別子を示します。
- **検索結果、ライブラリ、およびコントロール パネル ページ** はビューであり、ディスク上のフォルダーではありません (`property_view`、`control_panel_item`、`control_panel_category`)。
- **どのパーサーも解釈できない項目** は、そのバイトを `DataRaw` に保持し、`ItemType` を `unknown`、クラス バイトを `ItemClass` に記録します。破損した項目や普通でない項目は `Problems` で報告され、そのバイトも保持されます。
- **ダーティ ハイブ** では、ログがないと最新の項目が欠けていることがあります。Juntei は、`--no-logs` を指定しない限り、ハイブの隣にあるログを再生します。`TransactionLogStatus` は、レコードがログから得られたものかどうかを示します。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry shell-bags <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find UsrClass.dat and NTUSER.DAT hives
  -f, --file <FILE>      Parse one UsrClass.dat or NTUSER.DAT
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI names in shell items (default: 1252)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry shell-bags -d evidence/ -o shellbags.csv
juntei parse-registry shell-bags -f UsrClass.dat -t jsonl \
  | jq 'select(.ItemType == "volume" and .GUID == "{F5FB2C77-0E2F-4A16-A381-3E560C68BC83}")'
```

シェル項目は、`parse-file lnk` のシェル項目パーサーである ys-lnk-parser でデコードされます。概要には、最後に開かれたフォルダーが新しい順にユーザーとともに一覧表示されます。日時は親キーの最終書き込み日時に基づきます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `User`, `UserSID`, `SourcePath`, `HiveType` | ホスト、プロファイル フォルダーの名前、ユーザーの SID (`UsrClass.dat` ではルート キーの名前から、`NTUSER.DAT` ではシステムの `ProfileList` から取得)、ハイブとその種類。 |
| `BagKey` | ハイブのルートから見た項目のキー (`…\BagMRU\4\3\0`)。項目の値は、その 1 つ上のキーにあります。 |
| `MRU-Position`, `IsMostRecentInParent` | 親キーの `MRUListEx` での順位 (0: 最も最近開かれたもの)。リストに含まれていない場合は空です。 |
| `NodeSlot` | `Bags\<N>` キーの番号 (フォルダーの表示設定)。 |
| `Path` | ツリーの最上位からその項目までの項目を `\` でつないだもの。`[unknown]` は、値がない項目を表します。 |
| `ItemType`, `ItemClass` | 項目の種類 (`root_folder`、`volume`、`directory`、`file`、`network_location`、`uri`、`ftp_folder`、`compressed_folder`、`portable_device`、`portable_device_folder`、`users_files_folder`、`property_view`、`control_panel_item`、`control_panel_category`、`cd_burn`、`unknown`) と、そのクラス バイト。 |
| `ItemName`, `GUID` | 名前 (フォルダーの長い名前) と、ルート フォルダー、コントロール パネル項目、またはデリゲート フォルダーのクラス識別子。 |
| `ItemModifiedUTC`, `ItemCreatedUTC`, `ItemAccessedUTC` | **シェル項目から:** 項目が書き込まれたときのフォルダーの時刻 (FAT、2 秒の精度)。 |
| `MFT-Entry`, `MFT-Sequence` | **シェル項目から:** フォルダーの NTFS ファイル参照。 |
| `ExtensionBlocks` | 項目にある拡張ブロックの数。 |
| `KeyLastWrittenUTC` | **レジストリから:** 項目自体のキーの最終書き込み日時。最も新しい子の項目が開かれた日時です。 |
| `ParentKeyLastWrittenUTC` | **レジストリから:** 項目の値があるキーの最終書き込み日時。`IsMostRecentInParent` が true の場合は、項目が最後に開かれた日時です。 |
| `DataRaw` | 完全には解釈できない項目や問題のある項目の、値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | トランザクション ログによるレジストリ復旧の状況。 |
| `Problems` | キーの `MRUListEx` に記載されているのにキーに存在しない値、リストに記載されていない値、対応する値のないサブキー、バイナリではない値、型が正しくない `NodeSlot`、破損したシェル項目リスト。 |

## 調査戦略 { #investigation-strategy }

1. リムーバブル ドライブ (Removable Drives の `GUID` を持つ `volume`)、ネットワークの場所、FTP フォルダー、ポータブル デバイスと、それらの下のフォルダーを一覧にします。
2. 注目すべきフォルダーを探します。攻撃者がファイルを置くのによく使う、ユーザーが書き込める場所 (`Temp`、`ProgramData`、`Public`)、ツールやアーカイブのフォルダー、ほかのユーザーのプロファイル、もう存在しないフォルダー (`$MFT` で NTFS 参照を確認します) などです。
3. 訪問の日時は、`IsMostRecentInParent` が true の項目の `ParentKeyLastWrittenUTC` だけで判断します。残りの項目は、ファイルを開いた日時がわかる LNK ファイル、ジャンプ リスト、RecentDocs と関連付けます。
4. 削除された `BagMRU` キーと値には `parse-registry read --recover-deleted` を使用します。

## 詳細情報 { #further-details }

- [libyal libfwsi: Windows シェル項目形式](https://github.com/libyal/libfwsi/blob/main/documentation/Windows%20Shell%20Item%20format.asciidoc)
- [libyal winreg-kb: 最近使用された項目 (BagMRU)](https://winreg-kb.readthedocs.io/en/latest/sources/explorer-keys/Most-recently-used.html)

`ProfileList` から SID を調べるには、構文上有効な SID が 1 つだけ見つかる必要があります。プロファイル フォルダーとの対応が曖昧な場合や、`S-1-...bak` のようなバックアップ キーの場合、`UserSID` は不明のままになります。
