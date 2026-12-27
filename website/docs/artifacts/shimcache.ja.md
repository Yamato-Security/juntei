# ShimCache (AppCompatCache) { #shimcache-appcompatcache }

Juntei はアーティファクトのレコード、メタデータ、解析時の診断情報を保持します。パーサー固有の検知ルールは Juntei Pro で評価します。Persistence Hunter の既存チェックとポリシープロファイルは引き続き利用できます。

## ShimCache とは { #what-shimcache-is }

Windows のアプリケーション互換性サブシステムは、互換性/シムの動作を評価する際に、実行可能ファイルのパスとメタデータをキャッシュします。キャッシュは、ファイルの名前が変更されたり、削除されたり、リムーバブル ボリュームごと取り外されたりしても残ります。レイアウトと使用可能なフィールドは、Windows のバージョンによって異なります。

ShimCache は、過去に存在したパスを見つけるのに役立ち、形式に信頼できる実行フラグがある場合は、実行の追加の裏付けにもなります。キャッシュされている日時は通常、Windows がファイルを認識または実行した日時ではなく、**ファイルの最終更新日時**です。

<span class="evidence-strength">この証拠から判断できること:</span> Windows が互換性処理のために、このパスを認識しました。エントリ単独では、存在または認識の証拠にとどまります。`Executed` は、対応する形式の場合にのみ使用してください。

## 保存場所と収集 { #location-and-collection }

データは `SYSTEM` レジストリ ハイブにあり、通常は次の場所にあります。

```text
ControlSet00N\Control\Session Manager\AppCompatCache\AppCompatCache
```

`SYSTEM`、`SYSTEM.LOG1`、`SYSTEM.LOG2` を収集してください。Juntei はすべてのコントロール セットを読み取り、可能な場合は `Select\Current` を特定します。

!!! warning "稼働中のシステムの最新のエントリはハイブにない場合があります"
    Windows は ShimCache の更新をメモリに保持し、シャットダウンや再起動の際にフラッシュすることがあります。稼働中のシステムからコピーしたハイブには、最新の記録が含まれていない可能性があります。キャッシュのレジストリの最終書き込み時刻は、キャッシュがいつ保存されたかを知る手がかりになりますが、エントリごとの実行日時ではありません。

## 分析時の注意点 { #analyst-cautions }

- キャッシュエントリが存在するだけでは、**実行を証明できません**。
- `Executed` は `Yes`、`No`、`NA` のいずれかで、その意味は形式やバージョンによって異なります。
- `LastModifiedTimeUTC` は参照先のファイルの日時であり、認識や実行の日時ではありません。
- 順序は役に立ちますが、どの場合にも当てはまる正確なタイムラインではありません。コントロール セットやスラックをまたいで重複が発生します。
- `FromSlack` のエントリはアクティブなキャッシュの外から復元されたものなので、より慎重に扱う必要があります。
- 使用できるログがないダーティな `SYSTEM` では、現在のレコードが欠けることがあります。リカバリの概要を確認してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry shimcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SYSTEM hives
  -f, --file <FILE>      Parse SYSTEM or a raw AppCompatCache value
      --no-logs          Do not replay SYSTEM.LOG1/SYSTEM.LOG2

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry shimcache -f SYSTEM -o shimcache.csv
juntei parse-registry shimcache -d evidence/ -t jsonl \
  | jq 'select(.Executed == true)'
```

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `ControlSet` | キャッシュがあるコントロール セットの番号。どれかを選ぶ前に `IsCurrent` を確認してください。 |
| `CacheEntryPosition` | デコードしたキャッシュ内の位置/順序。日時ではありませんが、相対的な順序を知るのに役立ちます。 |
| `Path` | キャッシュされた実行可能ファイル/パッケージのパス。ハンティングの主な手がかりです。 |
| `LastModifiedTimeUTC` | エントリに保存されたファイルの更新日時 (実行や認識の日時ではありません)。 |
| `Executed` | 対応する形式のフラグに基づく `Yes`、`No`、`NA`。Windows のバージョンを考慮したうえで使用してください。 |
| `Duplicate` | 同じエントリが、先に処理したコントロール セットまたはスラックですでに見つかっています。二重カウントの防止に役立ちます。 |
| `SourceFile` | 入力したハイブ/生の値。複数のホストを扱う場合に不可欠です。 |
| `FromSlack` | アクティブなリストではなく、キャッシュ値のスラックから復元されたエントリ。信頼性が低く、古い可能性があります。 |
| `CacheFormat` | デコードした Windows/キャッシュのレイアウト。どのフィールドが使えるか、またその意味はこれによって決まります。 |
| `CacheLastWrittenUTC` | レジストリ キー/キャッシュの保存日時。全エントリに共通の情報であり、各エントリの実行日時ではありません。 |
| `InsertFlags`, `ShimFlags` | 生の互換性フラグ。`Executed` は、サポートされている場合の Juntei の解釈結果です。 |
| `DataSize` | このエントリのデータのサイズ。構造の検証に役立ちます。 |
| `Machine` | 新しい形式で記録されるアーキテクチャ (`x64`、`x86`、`ARM64`)。 |
| `PackageName`, `PackageVersion`, `PackagePublisherID` | 対応するエントリにある、パッケージ化されたアプリケーションの識別情報。発行元 ID は参考情報であり、署名の証明ではありません。 |
| `RegistryPath`, `RegistryValueName` | 読み取り元のハイブのキー/値。検証のために保持してください。 |
| `CacheValueSize` | 個々のエントリの `DataSize` ではなく、レジストリ値全体のサイズ。 |
| `IsCurrent` | このエントリのコントロール セットが `SYSTEM\Select\Current` に等しいかどうか。確実にわからない場合は空です。 |
| `SelectCurrent`, `SelectDefault`, `SelectLastKnownGood`, `SelectFailed` | 参考情報とリカバリの分析のための、`SYSTEM\Select` のコントロール セット番号 (生の値)。 |

JSON/JSONL には、さらにエントリのデータ、タグ、パッケージ化されたアプリのサブレコード、キャッシュの問題、リカバリの詳細も保存されます。

## 調査戦略 { #investigation-strategy }

1. 現在のコントロール セットを優先しますが、他のコントロール セットとスラックも過去の証拠として残しておきます。
2. パスを検索します。`LastModifiedTimeUTC` を実行日時として使用しないでください。
3. `Executed == Yes` の場合は、Prefetch、SRUM、イベント ログ、またはその他の実行時の痕跡で裏付けます。
4. パスを `$MFT`/USN と照合して、作成、削除、メタデータの履歴を特定します。
5. トランザクション ログが再生されたかどうかと、稼働中のキャッシュがフラッシュされていない可能性があるかどうかを報告します。

## さらに詳しい情報 { #further-details }

- [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser)
- [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic)
- [Mandiant: フォレンジック調査におけるアプリケーション互換性キャッシュの活用](https://www.mandiant.com/resources/blog/leveraging-application-compatibility-cache-forensic-investigations)
- [Maxim Suhanov の Windows レジストリ形式仕様](https://github.com/msuhanov/regf)
