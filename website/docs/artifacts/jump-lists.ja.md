# Jump Lists { #jump-lists }

Juntei はアーティファクトのレコード、メタデータ、解析時の診断情報を保持します。パーサー固有の検知ルールは Juntei Pro で評価します。Persistence Hunter の既存チェックとポリシープロファイルは引き続き利用できます。

## ジャンプ リストとは { #what-jump-lists-are }

ジャンプ リストは、タスク バーやスタート メニューのアプリケーションの項目から開くメニューの元になるデータです。自動ジャンプ リストは、アプリケーションで使用された項目の履歴で、Windows が管理します。カスタム ジャンプ リストは、アプリケーションが定義したカテゴリとタスクです。どちらにも、ターゲットのパス、日時、ボリュームやネットワークの情報、MFT 参照、起動時の引数を含む LNK 構造が埋め込まれていることがあります。

自動ジャンプ リストのレコードからは、アプリケーションで開かれたファイルやフォルダー、最後に使用された順序と日時、操作回数、ピン留めの状態がわかることがあります。カスタム リストには、「最近閉じた」ページやアプリケーションのタスクが含まれることがあり、その中に悪意のあるコマンド引数が含まれている場合もあります。

<span class="evidence-strength">この証拠から判断できること:</span> ジャンプ リストを所有するアプリケーションが、その項目やタスクをジャンプ リストに記録、または表示しました。挙動はアプリケーションによって異なるため、実際の実行やアクセスは別の証拠で裏付けてください。

## 保存場所と収集 { #locations-and-collection }

```text
%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations\*.automaticDestinations-ms
%APPDATA%\Microsoft\Windows\Recent\CustomDestinations\*.customDestinations-ms
```

ファイル名の先頭の 16 進数は AppID です。両方のディレクトリを収集し、ユーザー プロファイルのパスも保持してください。自動リストは、`DestList` ストリームと番号付きの LNK ストリームを含む OLE 複合ファイルのコンテナーです。カスタム リストは、カテゴリとリンクを並べた独自の形式を使用します。

## 分析時の注意点 { #analyst-cautions }

- AppID の説明は、既知の対応表から取得されます。AppID が不明というだけでは疑わしいとは言えません。
- `LastModified` などの最終使用日時のフィールドは、DestList のエントリの値です。埋め込まれた LNK に記録されたターゲットの日時とは別のものです。
- 操作回数は対応するバージョンにだけ存在し、開いた回数をすべて数えたものではありません。
- ピン留めされた項目は、最近使った項目として通常残る範囲を超えて保持されます。それ以外の項目は、クリーンアップやアプリケーションの設定によって削除されることがあります。
- リストには、古いストリームやどのエントリにも結び付いていないストリーム、または以前のより長いカスタム リストのバイトが含まれていることがあります。
- 埋め込まれた LNK の引数とパスは、攻撃者が操作できる値です。アプリケーションとの関連付けは状況を示す情報にすぎず、信頼できる根拠にはなりません。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find automatic/custom destination files
  -f, --file <FILE>      Parse one Jump List
      --code-page <CP>   ANSI code page for embedded links

Output:
  -o, --output <PATH>       Directory of CSV tables, or JSON/JSONL file
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-list-csv
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

`auto-parse` では、CSV テーブルは各コンピューターの直下の `FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` と `FileAndFolderOpening/JumpLists-CustomDestinations.csv` になります。共通のログは、同じカテゴリの `JumpLists-logs.txt` です。正確なパスはマニフェストの `OutputFiles` に記載されます。単独で CSV を出力した場合は、指定したディレクトリに従来どおり `AutomaticDestinations.csv` と `CustomDestinations.csv` が作成されます。自動解析での JSON と JSONL の出力は、1 つの `JumpLists.json` または `JumpLists.jsonl` ファイルになります。レコードの構造は変わりません。

## AutomaticDestinations CSV フィールド { #automaticdestinations-csv-fields }

| フィールド グループ | フィールドと解釈 |
|---|---|
| ソース | `SourceFile`、`SourceCreated`、`SourceModified`、`SourceAccessed`: ジャンプ リストのコンテナー ファイルと、そのファイル システムのタイムスタンプ。 |
| アプリケーション | `AppId`、`AppID-Description`: ファイル名の AppID と、既知のアプリケーションとの対応。不明なハッシュからアプリケーションを推測しないでください。 |
| コンテナー | `HasSps`、`DestListVersion`、`LastUsedEntryNumber`: DestList の構造とバージョン、ヘッダーの情報。 |
| 順序 | `MRU`、`EntryNumber`: 最近使った順の位置と、16 進数のエントリ (ストリーム) 識別子。 |
| 使用状況のメタデータ | `CreationTime`、`LastModified`、`InteractionCount`、`PinStatus`、`PinPosition`: DestList に記録された作成、使用、ピン留めの状態。バージョンに応じて解釈してください。 |
| ホスト/パス | `Hostname`、`MAC-Address`、`Path`、`DisplayPath`: ターゲットの場所と追跡情報。ホスト名や MAC アドレスだけで帰属を判断しないでください。 |
| 追跡 ID | `FileBirthDroid`、`FileDroid`、`VolumeBirthDroid`、`VolumeDroid`: 移動されたターゲットや、埋め込まれた LNK の追跡情報との関連付けに使います。 |
| 注記 | `Notes`: どのエントリにも結び付いていないストリーム、復元した残存データ、その他のパーサーからの補足情報。 |
| 埋め込み LNK | `TargetCreated`、`TargetModified`、`TargetAccessed`、`FileSize`、`RelativePath`、`WorkingDirectory`、`FileAttributes`、`HeaderFlags`、`DriveType`、`VolumeSerialNumber`、`VolumeLabel`、`LocalPath`、`CommonPath`、`TargetID-AbsolutePath`、`TargetMFT-EntryNumber`、`TargetMFT-SequenceNumber`、`MachineID`、`MachineMAC-Address`、`TrackerCreatedOn`、`ExtraBlocksPresent`、`Args`: [LNK のショートカット](lnk.md) の説明に従って解釈してください。 |
| 追加の LNK フィールド | `NetworkPath`、`Name`、`IconLocation`: 埋め込まれたショートカットのネットワークと表示に関するフィールド。 |
| 検証 | `Problems`: ストリームの欠落、切り詰め、件数の不一致、リンクの破損。 |

## CustomDestinations CSV フィールド { #customdestinations-csv-fields }

カスタム リストの出力は、`SourceFile`、`SourceCreated`、`SourceModified`、`SourceAccessed`、`AppId`、`AppID-Description`、`EntryName` (カテゴリ名または `Tasks`) で始まり、上記の埋め込み LNK のフィールドがすべて続き、最後に `Notes`、`NetworkPath`、`Name`、`IconLocation`、`Problems` が続きます。

JSON/JSONL では、さらに DestList のヘッダー、エントリごとのスコア、チェックサム、プロパティ ストア、`DestListPropertyStore`、複合ファイルのストリーム、カスタム カテゴリ、最後のカテゴリの後のバイト、すべての埋め込み LNK の入れ子になったフィールドも保持されます。

## 調査戦略 { #investigation-strategy }

1. ユーザーと元のプロファイルを特定し、AppID とアプリケーションの対応は慎重に判断します。
2. 自動リストのエントリを `LastModified` と `MRU` で並べ替え、ピン留めされた項目は分けて扱います。
3. パス、ネットワーク共有、リムーバブル ボリュームのシリアル番号、MFT 参照、引数を確認します。
4. `Notes` と、どのエントリにも結び付いていないリンクや残存したリンクを調べます。削除された項目や以前の項目が残っていることがあります。
5. RecentDocs、Recent フォルダーにある単独の LNK、Prefetch、SRUM、`$MFT`、イベント ログと突き合わせます。

## 詳細情報 { #further-details }

- [Microsoft: 複合バイナリ ファイル形式 (MS-CFB)](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/)
- [Microsoft: シェル リンク形式 (MS-SHLLINK)](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-shllink/)
- [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser)
- [テストで参照した JumpList パーサー プロジェクト](https://github.com/AbdulRhmanAlfaifi/jumplist_parser)

`TargetItemTypes`: CSV (`|`): `RootFolder|FileEntry|CdBurn`; JSON/JSONL: `["RootFolder", "FileEntry", "CdBurn"]`.
