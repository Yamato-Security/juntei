# LNK のショートカット { #lnk-shortcuts }

Juntei はアーティファクトのレコード、メタデータ、解析時の診断情報を保持します。パーサー固有の検知ルールは Juntei Pro で評価します。Persistence Hunter の既存チェックとポリシー プロファイルは引き続き利用できます。

## LNK ファイルとは { #what-lnk-files-are }

Windows のシェル リンク (`.lnk`) ファイルには、ターゲット (リンク先) とその起動引数、作業ディレクトリ、アイコン、ウィンドウの状態、ターゲットのメタデータ、ボリュームとネットワークの情報、シェル名前空間の項目、そして必要に応じて分散リンク トラッキングの識別子が記録されます。Windows とアプリケーションは、[最近使った項目]、デスクトップ、スタート メニューなどの場所にこれらを作成します。攻撃者が悪意のあるショートカットを直接送り付けることもあります。

Recent フォルダーの LNK は、リムーバブル ドライブやネットワーク共有上のものも含め、もう存在しないターゲットをユーザーが操作したことの裏付けになります。一方、任意の場所にある LNK は、一度もクリックされないまま存在していることもあります。

<span class="evidence-strength">この証拠から判断できること:</span> 記録されたリンク先の情報を含むショートカットが作成、または更新されました。保存場所や周辺のアーティファクトを考慮して、実際の使用を裏付けるか判断してください。

## 保存場所と収集 { #locations-and-collection }

```text
%APPDATA%\Microsoft\Windows\Recent\*.lnk
%USERPROFILE%\Desktop\*.lnk
%APPDATA%\Microsoft\Windows\Start Menu\Programs\...
%PROGRAMDATA%\Microsoft\Windows\Start Menu\Programs\...
```

`Recent` だけでなく、ユーザー プロファイル全体と、収集したアーカイブやメールの内容も検索してください。保存場所によって解釈が変わるため、ショートカット ファイル自体の日時とパスを保持してください。

## 分析時の注意点 { #analyst-cautions }

- ターゲットの日時、サイズ、MFT 参照、ボリュームのデータは、LNK に保存されたスナップショットです。ショートカット ファイル自体のメタデータではなく、古くなっている可能性があります。
- `MachineID`、MAC、トラッカーの作成日時は分散リンク トラッキングの情報で、一般にはリンクを作成または更新したコンピューターを表します。LNK が見つかったコンピューターとは限りません。
- MAC アドレスのように見える UUID のノード部分は、仮想化、ランダム化、またはネットワーク以外の識別子から作られている場合があります。
- `Args` によって、無害な実行ファイル (`powershell.exe`、`rundll32.exe`、`mshta.exe`) が危険なものになることがあります。
- ANSI 文字列を読むには、元のシステムのコード ページが必要です。日本語のリンクの多くには `--code-page 932` を使用してください。
- ショートカットは細工したりコピーしたりできます。Prefetch、ジャンプ リスト、RecentDocs、イベント ログなどの裏付けなしに、そのフィールドを実行の証拠とみなさないでください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find *.lnk
  -f, --file <FILE>      Parse one shortcut
      --code-page <CP>   ANSI code page (default 1252; Japanese commonly 932)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -d evidence/ --code-page 932 -o lnk-ja.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

## CSV 出力フィールド { #csv-output-fields }

| フィールド グループ | フィールドと解釈 |
|---|---|
| ソース | `SourceFile`、`SourceCreated`、`SourceModified`、`SourceAccessed`: ショートカットのパスと、ホストのファイル システム上の日時。ターゲットの日時とは別のものです。 |
| ターゲットの日時 | `TargetCreated`、`TargetModified`、`TargetAccessed`: LNK に記録されたスナップショット。過去の状態を知る手がかりになりますが、現在のターゲットのメタデータではありません。 |
| ターゲットの基本情報 | `FileSize`、`RelativePath`、`WorkingDirectory`、`FileAttributes`、`HeaderFlags`: 記録されたターゲットと起動の情報。引数によって意味が変わることがあります。 |
| ボリューム | `DriveType`、`VolumeSerialNumber`、`VolumeLabel`: 固定、リムーバブル、ネットワークのどれかを識別し、ほかのショートカットとの関連付けに使います。 |
| パス | `LocalPath`、`NetworkPath`、`CommonPath`、`TargetID-AbsolutePath`: 互いに補い合うパスの表現。食い違いやシェル名前空間のパスを確認してください。 |
| 起動動作 | `Args`、`ShowWindow`、`HotKey`、`ShimLayer`、`DarwinID`: シェルがターゲットをどのように起動または構成するか。`Args` が特に重要です。 |
| NTFS ID | `TargetMFT-EntryNumber`、`TargetMFT-SequenceNumber`: リンク作成時のターゲットの参照。両方を `$MFT` と照合してください。 |
| 追跡 | `MachineID`、`MachineMAC-Address`、`TrackerCreatedOn`、`VolumeDroid`、`FileDroid`、`VolumeDroidBirth`、`FileDroidBirth`: 分散リンク トラッキング。関連付けに使い、これだけで帰属を判断しないでください。 |
| 追加ブロック | `ExtraBlocksPresent`: 存在するオプションの構造の一覧。ほかのどのフィールドに裏付けとなる構造があるかがわかります。 |
| 表示 | `Name`、`IconLocation`、`IconIndex`、`IconEnvironment`、`EnvironmentVariables`: 表示名と、環境変数を展開したターゲットのデータ。攻撃者は、誤解を招く名前やアイコンを使うことがあります。 |
| シェル フォルダー | `KnownFolder`、`SpecialFolder`: デコードした Windows シェル フォルダーの識別子。 |
| ネットワーク | `NetworkDevice`、`NetworkProvider`: ネットワーク共有またはデバイスと、プロバイダーの情報。 |
| エンコーディング | `ConsoleCodePage`: 記録されている場合はコンソールのコード ページ。パーサーの `--code-page` とは別のものです。 |
| 末尾のデータ | `AppendedBytes`: 論理的な終端より後のバイト列。予期しないデータは、データの隠し込み (スマグリング) や不正な形式のファイルを示している可能性があります。 |
| 検証 | `Problems`: 破損、切り詰め、ブロックの不整合、デコードの制限。レビューの対象に含めてください。 |

JSON/JSONL には、さらに、すべてのターゲット ID 項目 (種類、名前、GUID、FAT の日時、MFT 参照)、すべての追加データ ブロック、プロパティ ストアのプロパティ、コンソールの設定、構造どうしの生の関係が保持されます。疑わしいショートカットでは、フラットな CSV の行だけに頼らず、こちらを使用してください。ネストされた `TargetItems` の日時は、オフセットが保存されていない FAT のシェル項目の時刻から取得されます。従来どおり `Z` を付けて表示されますが、UTC である証明にはなりません。`auto-parse --timezone` はこれらの値を変換せずに保持します。LNK ヘッダーのターゲットの FILETIME とトラッカーの日時は、変換できる絶対タイムスタンプのままです。

## 調査戦略 { #investigation-strategy }

1. ターゲットのフィールドを解釈する前に、ショートカット自体の場所と日時を確認します。
2. ターゲットのパス、`Args`、`WorkingDirectory`、環境変数のブロックから、実際に起動される内容を再構成します。
3. ターゲットの MFT 参照、ボリューム シリアル番号、ネットワーク パス、Droid、MachineID、MAC を手がかりに、ほかの証拠を横断して検索します。
4. 実行については Prefetch とイベント ログを、ユーザーの操作についてはジャンプ リストと RecentDocs を確認します。
5. 悪意のある添付ファイルの場合は、末尾に付加されたデータを保持し、LNK 自体のハッシュを取って分析します。

## さらに詳しい情報 { #further-details }

- [Microsoft Open Specifications: MS-SHLLINK](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-shllink/)
- [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser)
- [Sootmark shell](https://github.com/Sootmark/shell)
- [LnkParse3](https://github.com/Matmaus/LnkParse3)

`TargetItemTypes`: CSV (`|`): `RootFolder|FileEntry|CdBurn`; JSON/JSONL: `["RootFolder", "FileEntry", "CdBurn"]`.
