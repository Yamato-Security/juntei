# Prefetch { #prefetch }

Juntei はアーティファクトのレコード、メタデータ、解析時の診断情報を保持します。パーサー固有の検知ルールは Juntei Pro で評価します。Persistence Hunter の既存チェックとポリシープロファイルは引き続き利用できます。

## Prefetch とは { #what-prefetch-is }

Windows Prefetch ファイルには、アプリケーションの起動を最適化するために使用される情報が記録されます。プログラム固有の `.pf` ファイルには通常、実行可能ファイルの名前とハッシュ、実行回数、直近の実行時刻、ボリューム情報、ディレクトリ、および起動時に参照されるファイルが保存されます。

サポートされている Windows バージョンの場合、有効なアプリケーション Prefetch レコードは、通常、実行可能ファイルが実行されたことの強力な証拠となります。これは、イベント ログ以外の実行アーティファクトの中で最も有用なものの 1 つです。

<span class="evidence-strength">この証拠から判断できること:</span> OS の挙動とパーサーの妥当性を考慮したうえで、指定の実行可能ファイルが、記録された直近の実行時刻に起動したと判断できます。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\Prefetch\*.pf
```

Juntei は形式バージョン 23 ～ 31 (Windows Vista ～ Windows 11) に対応しており、Windows 8 以降の圧縮されたファイルも解析できます。実行可能ファイル名のハッシュや隣接するレコードを比較できるように、フォルダー全体を収集してください。

## 分析時の注意点 { #analyst-cautions }

- 古いバージョンの Windows は過去の実行時刻を 1 つだけ保存し、新しいバージョンは最大 8 つまで保存します。`RunCount` は、残っているタイムスタンプの数より大きくなることがあります。
- Prefetch は、無効化、削除、除外されている場合や、一部のシステムや役割では利用できない場合があります。Prefetch がないことは、プログラムが実行されなかった証拠にはなりません。
- ロードされたファイルのリストには、起動時の依存関係とアクセスが記述されています。これらは、リストされたすべてのファイルが悪意のあるもの、意図的に開かれたもの、または完全に読み取られたものであることを証明するものではありません。
- Prefetch ヘッダー内の実行可能ファイル名には長さの制限があります。Juntei は SCCA パスハッシュを使って、同じ名前のロードされたパスを区別します。複数の候補を区別できない場合はヘッダーの名前を保持して PathAmbiguous を設定し、ロードされたファイルの一覧は引き続き確認できます。ハッシュが一致しない候補が 1 つだけの場合は、そのパスを使い、PathValidated を false にします。ホスティング プロセスはコマンドラインのデータをハッシュに含めることがあるため、検証されていないパスが誤りとは限りません。
- 元の `.pf` ファイルのファイル システム上のタイムスタンプは、ファイル内に記録された実行時刻とは別のものです。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find *.pf files
  -f, --file <FILE>      Parse one Prefetch file

Records:
  -T, --timeline  Write one row per retained execution time, sorted by time

Output:
  -o, --output <FILE>       Save every record
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-file prefetch -d Prefetch/ -o prefetch.csv
juntei parse-file prefetch -d Prefetch/ -T -o prefetch-timeline.csv
juntei parse-file prefetch -d Prefetch/ -t jsonl \
  | jq 'select(.ExecutableName? | test("powershell|rundll32"; "i"))'
```

## 標準の CSV フィールド { #standard-csv-fields }

| フィールド | 解釈 |
|---|---|
| `SourceFile` | 入力の `.pf`。ホストや、同じ実行可能ファイル名の重複を区別するために保持します。 |
| `ExecutableName` | ヘッダーの実行可能ファイル名。ほとんどのハンティングでは大文字と小文字を区別せずに扱えますが、元の表記は保持します。 |
| `ExecutablePath` | 可能な場合に Juntei が解決した、ロードされたパス。`Files` や他のアーティファクトと照合して確認してください。 |
| `PathValidated` | 選択したパスが SCCA パスハッシュと一致します。パスの帰属を確認する値であり、ファイルの内容や安全性を証明するものではありません。 |
| `PathAmbiguous` | ロードされた候補が複数あり、パスを確定できません。`ExecutablePath` にはヘッダーの名前を保持します。`Files` と他のアーティファクトで確認してください。 |
| `PrefetchHash` | Windows が `.pf` のファイル名に使うハッシュ。ファイル内容の暗号学的ハッシュではありません。 |
| `FormatVersion` | Prefetch の構造のバージョン。利用できるフィールドとタイムスタンプの数が決まります。 |
| `RunCount` | Windows が記録した累積カウンター。頻度の把握には役立ちますが、正確な履歴ではありません。 |
| `LastRun` | 保持されている最新の実行時刻。 |
| `PreviousRun1` … `PreviousRun7` | 保持されている以前の実行時刻 (新しい順)。形式や履歴に存在しない場合は空です。 |
| `VolumeCount` | 記録されたソース ボリュームの数。 |
| `VolumeDevicePaths` | 起動時に使用されたボリュームの NT デバイス パス。シリアル番号と照合します。 |
| `VolumeSerialNumbers` | ボリュームの識別子。リムーバブル ドライブや再フォーマットされたドライブの証拠を結び付けるのに役立ちます。 |
| `VolumeCreated` | 記録されたボリュームの作成時刻。実行可能ファイルの作成時刻ではありません。 |
| `DirectoryCount` | 記録されたディレクトリ文字列の数。 |
| `FileCount` | 記録された、ロードされたファイルの参照の数。 |
| `Files` | ロード/参照されたファイル (NTFS 参照がある場合はそれも含む)。DLL やパスのピボットとして非常に有用ですが、ファイルを意図的に使ったことの証明にはなりません。 |
| `Dir` | 起動に関連するディレクトリ文字列。ロードされた個々のファイルのパスが不完全な場合に役立ちます。 |

## タイムライン CSV フィールド (`-T`) { #timeline-csv-fields-t }

| フィールド | 解釈 |
|---|---|
| `RunTime` | 保持されている Prefetch の実行時刻 1 つ。 |
| `ExecutableName`, `ExecutablePath` | プログラムの識別情報/パス。 |
| `PathValidated` | 選択したパスが SCCA パスハッシュと一致します。パスの帰属を確認する値であり、ファイルの内容や安全性を証明するものではありません。 |
| `PathAmbiguous` | ロードされた候補が複数あり、パスを確定できません。`ExecutablePath` にはヘッダーの名前を保持します。`Files` と他のアーティファクトで確認してください。 |
| `PrefetchHash` | 実行可能ファイル名が同じバリアント/パスを区別します。 |
| `RunCount` | Prefetch ファイルのカウンター。タイムラインの各行に同じ値が出力されます。 |
| `SourceFile` | 検証用の元の `.pf`。 |

JSON/JSONL では、ボリューム、ディレクトリ、ロードされたファイル、NTFS ファイル参照を、コンマ区切りの CSV セルではなく構造化された配列として保持します。

## 調査戦略 { #investigation-strategy }

1. `-T` を使用して、保持されている実行時刻をタイムラインに追加します。
2. 実行可能ファイル名と Prefetch ハッシュの組み合わせでグループ化します。同じ名前でもパスやハッシュが異なる場合があります。
3. `ExecutablePath`、ステージングに使われるパス、システム バイナリの場所、ロードされた DLL を確認します。
4. ターゲットの MFT 参照とファイル パスを `$MFT`/USN レコードと照合します。
5. 実行時刻を、イベント ログ、SRUM、ネットワーク テレメトリ、サービス、タスク、ユーザー アーティファクトと照合します。

## さらに詳しい情報 { #further-details }

- [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser)
- [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch)
- [libyal libscca](https://github.com/libyal/libscca)
- [Security Ronin prefetch-forensic](https://github.com/SecurityRonin/prefetch-forensic)
