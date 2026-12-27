# SRUM { #srum }

## SRUM とは { #what-srum-is }

System Resource Usage Monitor (SRUM) は、アプリケーションとサービスのリソース使用量を ESE データベースに保存します。Windows のバージョンによって、ネットワークのバイト数、インターフェイス/プロファイルの識別子、接続、CPU 時間、フォアグラウンド/バックグラウンドのアクティビティ、ディスクのアクティビティ、エネルギー使用量、プッシュ通知、アプリケーションのタイムライン データが記録されます。エントリは、`SruDbIdMapTable` を介してアプリケーション ID とユーザーの SID に関連付けられます。

SRUM は、実行可能ファイルが削除されている場合に特に役立ちます。アプリケーション ID、ユーザー、リソース使用量の行は、ファイルが消えた後も残ることがあるためです。ネットワークの合計値はデータ持ち出しの仮説を裏付けることがありますが、SRUM はパケット キャプチャではなく、通常はすべての通信先や転送されたファイルを特定できるわけではありません。

<span class="evidence-strength">この証拠から判断できること:</span> Windows が、テーブルの計測期間におけるリソース使用を、このアプリケーションまたはアカウントに関連付けて記録しました。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\System32\sru\SRUDB.dat
C:\Windows\System32\config\SOFTWARE   (context for account and Wi-Fi names)
```

SRUM は Windows 8 以降に存在します。`SRUDB.dat` は、できればスナップショットから、またはフォレンジック用の収集ツールを使って、整合性を保った状態でコピーしてください。`SOFTWARE` と、`sru` フォルダー内の ESE のトランザクション/ログ ファイルも収集します。

対応する SOFTWARE ハイブは ESE データベースとは別のものです。ハイブがダーティ状態の場合、Juntei は隣接する `SOFTWARE.LOG`、`.LOG1`、`.LOG2` のレジストリ トランザクション ログをメモリ上で自動再生するため、これらも収集してください。復元の詳細と警告は報告されます。ログが欠落していると、アカウント名や Wi-Fi 名が不完全になったり、古いままになったりする可能性があります。

!!! warning "ダーティなデータベース"
    稼働中のシステムからコピーした `SRUDB.dat` は、通常ダーティな状態です。最新の変更は `SRU*.log` にしか存在しません。Juntei は、これらのログと `SRU.chk` がデータベースの隣にある場合、どのファイルも変更せずにメモリ上で再生し、その旨を表示します。`--no-log-replay` を指定すると、データベースを収集されたままの状態で読み取ります。ログが欠落している場合や再生が拒否された場合、データベースは収集されたままの状態で読み取られ、その理由が報告されます。この場合、ログにしか存在しない変更は含まれません。そのようなデータベースを、断りなく完全な記録であるかのように説明しないでください。詳しくは [ESE ログの再生](../commands/ese-recover.md) を参照してください。

## 分析時の注意点 { #analyst-cautions }

- 多くの行は定期的な集計 (一般に 1 時間ごとの区切り付近) を表しており、操作の正確な時刻ではありません。
- バイトの合計値だけでは、内容、意図、プロトコル、宛先はわかりません。
- アプリケーションの識別情報は、パス、サービス、パッケージ アプリ、オブジェクトのいずれかの場合があります。`AppType` を確認してください。
- ユーザー名と Wi-Fi 名は、対応する `SOFTWARE` ハイブから補完した情報です。名前がなくても、元の ID がないとは限りません。
- `null`、ゼロ、列が存在しない、未対応の型、破損した値は、それぞれ異なる状態です。
- プロバイダーのスキーマは Windows のバージョンによって異なります。不明なテーブルと元の列名は保持してください。
- Windows のバックグラウンド サービスが、正当な動作として大きなリソース使用量を記録することがあります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-ese srum <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SRUDB.dat
  -f, --file <FILE>      Parse one SRUDB.dat
  -r, --software <FILE>  Matching SOFTWARE hive for names

Output:
  -o, --output <PATH>        Directory of CSV tables, or JSON/JSONL file
  -t, --output-type <TYPE>   csv, json, or jsonl
      --include-value-state  Add per-value read state and raw bytes to JSON/JSONL
```

```bash
juntei parse-ese srum -f SRUDB.dat -r SOFTWARE -o srum-csv
juntei parse-ese srum -f SRUDB.dat -t jsonl \
  | jq 'select(.Provider == "NetworkUsages" and (.BytesSent // 0) > 100000000)'
juntei parse-ese srum -f SRUDB.dat -t jsonl --include-value-state \
  | jq '{Provider, Timestamp, ValueState, Raw}'
```

## 出力テーブル { #output-tables }

CSV では、`SruDbIdMapTable` 用の `SRUM-IdentityMap.csv` と、プロバイダーごとに 1 つのテーブルが作成されます。既知の出力名は次のとおりです。

| プロバイダー/テーブル | 調査での用途 |
|---|---|
| `NetworkUsages` | アプリケーション、ユーザー、インターフェイス、プロファイルごとの送受信バイト数。 |
| `NetworkConnections` | 接続数や接続時間などのアクティビティと、接続の開始時刻。 |
| `AppResourceUseInfo` | フォアグラウンド/バックグラウンドの CPU、ディスク、ネットワークなど、アプリケーションのリソース使用状況。 |
| `AppTimelineProvider` | 終了時刻と使用状態のフィールドを含む、アプリケーションのタイムライン アクティビティ。 |
| `EnergyUsage` | 短期と長期のエネルギー/プロバイダーの測定値。`IsLt` で区別します。 |
| `PushNotifications` | プッシュ通知のアクティビティ。 |
| `VfuProvider` | `vfuprov` プロバイダー。詳細な用途が十分に文書化されていないため、フィールドは慎重に解釈してください。 |
| `EnergyEstimation`, `TaggedEnergy` | Windows のバージョン固有のエネルギーおよび使用量のプロバイダー。 |
| `ProcessorTime`, `SizeInBytes`, `TotalUsed`, `NetworkBytes` | Windows Server のプロバイダー テーブル。 |
| 不明なテーブル名 | Juntei は不明なプロバイダーを GUID/テーブル名のまま保持し、カタログのすべての列を出力します。 |

SRUM はカタログに基づいて構成され、Windows がプロバイダーの列を追加することもあるため、プロバイダー固有のフィールドの固定された一覧はあえて用意していません。Juntei は **データベースに存在するすべての列を、Juntei の PascalCase のフィールド名で** 出力します。以下に示すフィールドは、安定して共通に出力されるフィールドです。

## 分類された自動解析出力 { #categorized-auto-parse-output }

`auto-parse` は、各 SRUM テーブルを調査カテゴリのフォルダーに直接配置します。CSV、JSON、JSONL のいずれでも同じ `SRUM-` というファイル名のプレフィックスを使い、全体をまとめる `SRUM/` フォルダーはありません。

| カテゴリ | CSV ファイル |
|---|---|
| `NetworkActivity` | `SRUM-NetworkConnections.csv`, `SRUM-NetworkUsages.csv`, `SRUM-NetworkBytes.csv`, `SRUM-PushNotifications.csv` |
| `ProcessExecution` | `SRUM-AppResourceUseInfo.csv`, `SRUM-AppTimelineProvider.csv`, `SRUM-ProcessorTime.csv` |
| `SystemInformation` | `SRUM-EnergyUsage.csv`、`SRUM-EnergyEstimation.csv`、`SRUM-TaggedEnergy.csv`、`SRUM-SizeInBytes.csv`、`SRUM-TotalUsed.csv`、`SRUM-IdentityMap.csv`、`SRUM-VfuProvider.csv`、および不明なプロバイダーのテーブル |

キャプチャに存在するテーブルだけがエクスポートされます。ネットワークのカウンターと通知のレコードは、調査での主な用途に従って配置されています。すべての行がリモート接続を表すという意味ではありません。ID マップは複数のカテゴリで使われます。VFU と不明なプロバイダーは、存在するだけでは実行を示さないため、`SystemInformation` に置かれます。

`SystemInformation/SRUM-logs.txt` には、パーサーの診断と、元の出力名から最終的な出力名への対応が記録されます。どちらのマニフェストにも、実際のテーブルのパスが `OutputFiles` に記載されます。SRUM タスクの `Output` はコンピューターのフォルダーで、`Category` は共有のログ/メタデータの場所を示します。

データベースが複数ある場合、ファイル名の拡張子の前に `-Source1`、`-Source2` などが付きます。ログには元のキャプチャの別名が保持され、JSON/JSONL の行には出所を示す `SourceFile`、`Table`、`Provider`、`Comp`、`Artifact` が残ります。1 つのテーブルが複数のカテゴリにコピーされることはありません。結合された `-j` SIEM タイムラインには、保持されているすべての SRUM レコードが 1 回ずつ含まれます。

単独で実行する `parse-ese srum` は、指定された出力先を使います。CSV のテーブル ファイルにも `SRUM-` プレフィックスが付きます。JSON/JSONL の出力ファイル名は、アナリストが指定したものがそのまま使われます。

## 共通の出力フィールド { #common-output-fields }

| フィールド | 解釈 |
|---|---|
| `SourceFile` | 入力データベース。JSON/JSONL に含まれ、複数のホストを扱う場合に役立ちます。 |
| `Table` | 元の ESE テーブル名/GUID。バージョン間や不明なプロバイダーを比較するときのために保持してください。 |
| `Provider` | わかりやすいプロバイダー名/出力名。不明な場合は元のテーブル名。 |
| `ID` | 行の `AutoIncId`。データベースの行識別子であり、プロセス ID ではありません。 |
| `Timestamp` | SRUM が数値を記録/集計した時刻 (ミリ秒単位に丸め)。通常、イベントの正確な時刻ではありません。 |
| `EXE-Info` | `AppID` から解決したアプリケーション/サービス/パッケージの識別情報。プログラムを調べる際の主なピボット。 |
| `EXE-InfoDescription` | SRUM の複合アプリケーション名から抽出した説明。参考情報です。 |
| `EXE-Timestamp` | 複合アプリケーション ID に時刻が含まれている場合のその時刻。行の使用時刻ではありません。 |
| `AppType` | `NormalApp`、`Service`、`ModernApp`、`Object` のいずれか。`EXE-Info` の解釈の仕方が変わります。 |
| `SID` | `UserID` から解決したアカウントの SID。ユーザー/サービスを特定する強力なピボット。 |
| `User` | `SOFTWARE` から補完したわかりやすいプロファイル名。`SID` が有効でも null の場合があります。 |
| `UserID`, `AppID` | `SruDbIdMapTable` を参照する生の数値。名前が未解決の場合や重複している場合に備えて保持してください。 |
| `IsLt` | 長期の EnergyUsage テーブルでは `true`、短期のテーブルでは `false`。 |
| `InterfaceLUID` | プロバイダーの行にある生のネットワーク インターフェイス LUID。 |
| `InterfaceType` | デコードされたインターフェイスの種類 (例: `IF_TYPE_IEEE80211`)。種類を示す値であり、特定のアダプターを一意に識別する値ではありません。 |
| `L2ProfileID` | ネットワーク プロファイルを参照する数値。 |
| `ProfileName` | `SOFTWARE` から補完した Wi-Fi/プロファイル名。機密情報の可能性があり、現在接続していることの証明にはなりません。 |
| `ConnectStartTime`, `EventTimestamp`, `EndTime`, `StartTime` | 既知のプロバイダーの FILETIME 列を UTC にデコードしたもの。正確な意味はプロバイダーによって異なり、共通の実行時刻ではありません。 |
| プロバイダー固有の列 | `BytesSent`、`BytesReceived` (データベースの列名は `BytesRecvd`)、CPU/ディスクのカウンター、継続時間、回数、フラグ、推定値など、エクスポートされたプロバイダーの列。単位はプロバイダーに従って解釈し、同じスキーマの行どうしで比較してください。 |

## 診断フィールド (`--include-value-state`) { #diagnostic-fields-include-value-state }

| フィールド | 解釈 |
|---|---|
| `ValueState` | データベースのフィールドごとに `parsed`、`null`、`absent`、`unsupported`、`damaged` のいずれかを示すマップ。証拠がないのか、パーサーが失敗したのかを区別できます。 |
| `Raw` | バイトを持つ値の元のバイト (16 進数)。検証や将来のデコードに使います。 |

`SRUM-IdentityMap.csv` (`SruDbIdMapTable` から作成) には `IdIndex`、`IdType`、`IdBlob` が含まれます。それぞれ、プロバイダーの行が参照する生のインデックス、識別情報のカテゴリ、デコードされたプログラム/SID/オブジェクトのテキストです。

## 調査戦略 { #investigation-strategy }

1. `EXE-Info`、`AppType`、`AppID` でプログラムを特定します。`ID` を PID と混同しないでください。
2. ネットワークの行を、プログラム、ユーザー、プロファイル、インターフェイス、時間間隔ごとにグループ化します。
3. 送受信バイト数を、通常時のベースラインや他のホストと比較します。
4. 疑わしい時間帯を、Prefetch、イベント ログ、DNS/プロキシ/ファイアウォールのデータ、ファイル アクセスと照合します。
5. ログが欠落していたか再生できなかったダーティなデータベースは、収集上の制約として報告します。

## さらに詳しい情報 { #further-details }

- [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)
- [dissect.esedb](https://github.com/fox-it/dissect.esedb)
- [libyal libesedb](https://github.com/libyal/libesedb)
- [Microsoft: Extensible Storage Engine](https://learn.microsoft.com/en-us/windows/win32/extensible-storage-engine/extensible-storage-engine)
