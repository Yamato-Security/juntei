# Amcache { #amcache }

Juntei はアーティファクトのレコード、メタデータ、解析時の診断情報を保持します。パーサー固有の検知ルールは Juntei Pro で評価します。Persistence Hunter の既存チェックとポリシープロファイルは引き続き利用できます。

## Amcache とは { #what-amcache-is }

Amcache は、レジストリ ハイブに保存されている Windows アプリケーション互換性インベントリです。最新のシステムでは、実行可能ファイルは `InventoryApplicationFile` に記録され、プラグ アンド プレイ デバイスは `InventoryDevicePnp` に記録されます。古い Windows バージョンは従来の `Root\File` レイアウトを使用します。

Amcache は、元のファイルが消失した後もフル パス、SHA-1、ファイル サイズ、PE メタデータ、バージョン情報、発行元のテキスト、リンクの日付、およびレジストリのタイムスタンプを保存できるため、実行可能ファイルの調査にとって貴重です。デバイス レコードからは、接続されたハードウェア、ドライバー、インストール日、識別子を特定できます。

<span class="evidence-strength">この証拠から判断できること:</span> Windows が、記録されたファイルまたはデバイスをインベントリに登録しました。実行可能ファイルのレコードは、**存在の証拠であり、実行の証明ではありません**。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\AppCompat\Programs\Amcache.hve
```

対象の Windows 環境から、ハイブと隣接する `Amcache.hve.LOG`、`.LOG1`、`.LOG2` を収集してください。ハイブがダーティ状態の場合、`parse-registry amcache` は利用可能なトランザクションログをメモリ上で自動再生してから解析し、証拠ファイルは変更しません。復元の詳細はパーサーログまたはターミナル出力に記録されます。レコードを標準出力にストリーミングする場合、診断情報は標準エラー出力に送られます。ログが欠落または使用不能の場合、レコードが不完全になったり、整合性の取れていないハイブを解析できなかったりする可能性があります。

## 分析時の注意点 { #analyst-cautions }

- Amcache の実行可能ファイルのエントリは、ユーザーがファイルを起動したことを証明するものではありません。
- `Publisher` は、Windows によって記録された PE/バージョン リソースのメタデータです。収集時にファイルに有効な Authenticode 署名があったことを証明するものではありません。
- ハッシュが記録されていない場合があります。また、従来のスキーマと最新のスキーマでは、得られる値が同じではありません。
- `LinkDate` は PE ヘッダーから取得され、偽造、コピー、または再現可能なビルドによって生成される可能性があります。
- キーの最終書き込み時刻は、レジストリ レコードの更新を表し、必ずしもダウンロード、作成、最初の実行、または最後の実行を表すものではありません。
- パスが、リムーバブル ボリュームや現在は存在しないボリュームを指している場合があります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry amcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Amcache hives
  -f, --file <FILE>      Parse one Amcache.hve

Records:
      --files    Include every inventoried executable
      --devices  Include every inventoried PnP device
  -a, --all      Include both (default for saved structured output)

Output:
  -o, --output <PATH>       Save text/JSON/JSONL or a directory of CSV tables
  -t, --output-type <TYPE>  csv, json, jsonl, or text
```

```bash
# Inspect the inventory summary
juntei parse-registry amcache -f Amcache.hve

# Save all record types as CSV tables
juntei parse-registry amcache -f Amcache.hve -a -o amcache-output

# Hunt for one SHA-1 in JSONL
juntei parse-registry amcache -f Amcache.hve -t jsonl \
  | jq 'select(.RecordType == "file" and .SHA1 == "0123456789abcdef0123456789abcdef01234567")'
```

`auto-parse`: `FileExistence/Registry-Amcache-Summary.csv`, `FileExistence/Registry-Amcache-Files.csv`, `FileExistence/Registry-Amcache-Devices.csv`; `Registry-Amcache-logs.txt`.

JSONL `RecordType`: `summary`, `file`, `device`.

`-Source1`, `-Source2`, …; `manifest.json` → `OutputFiles`.

## ファイル出力フィールド { #file-output-fields }

| フィールド | 分析での使い方 |
|---|---|
| `KeyName`, `SourceKeyPath` | 正確なソース レジストリ レコードとスキーマ ブランチを特定します。再現性のために保存します。 |
| `KeyLastWrittenUTC`, `KeyLastWrittenFiletime` | レジストリ レコードの更新時刻 (読みやすい形式と生の値)。実行時刻として扱わないでください。 |
| `SourceVolumeKeyLastWrittenUTC`, `SourceVolumeKeyLastWrittenFiletime` | 従来のスキーマにおける親ボリューム キーの時刻。参考情報であり、ファイル操作の時刻ではありません。 |
| `FileID` | Amcache が記録したファイル識別子。値はそのまま保持します。常に SHA-1 であるとは考えないでください。 |
| `SHA1`, `SHA256` | Defender、脅威インテリジェンス、EDR、ファイル リポジトリを調べる際の強力なピボット。Null は記録されていないことを意味します。 |
| `Name`, `OriginalFileName`, `Description` | 記録された PE/バージョン リソースの名前。実際のパスと比較してマスカレード (偽装) を検出します。メタデータは攻撃者が自由に設定できます。 |
| `FullPath` | 場所を軸に調べる際に最も役立つフィールド。大文字と小文字の正規化は慎重に行い、元の証拠の文字列は保持します。 |
| `LongPathHash` | Windows のパス関連の識別子。レコードの照合に役立ちますが、内容のハッシュではありません。 |
| `ProgramID` | 利用可能な場合は、ファイルをアプリケーション インベントリ レコードにリンクします。 |
| `Publisher` | 記録された発行元の文字列です。署名の検証結果ではなく、メタデータとして扱ってください。 |
| `Version`, `BinFileVersion`, `ProductName`, `ProductVersion`, `BinProductVersion` | バージョン リソースの情報。値の食い違いや不自然な値は、マスカレードを分析する手がかりになります。 |
| `BinaryType` | 記録されたアーキテクチャ/種類の情報。ファイルを復元できた場合は PE の分析結果と比較します。 |
| `LinkDate` | 記録された PE のコンパイル/リンク タイムスタンプ。鵜呑みにせず、裏付けを取ったうえで使います。 |
| `Size` | 記録されたサイズ。`$MFT`、Defender のコンテンツ、または復元されたファイルと比較します。 |
| `Language` | PE の言語識別子。状況を補う弱い手がかりであり、攻撃者の特定 (アトリビューション) の根拠にはなりません。 |
| `IsPE-File`, `IsOS-Component` | Windows が記録した分類フラグ。値が false でも、無害であることの証明にはなりません。 |
| `USN` | Amcache が記録した NTFS の更新シーケンス番号 (USN)。残っている USN レコードへのピボットに役立ちます。 |
| `APPX-PackageFullName`, `APPX-PackageRelativeID` | パッケージ化されたアプリケーション/コンポーネントをファイルに関連付けます。 |
| `RegistryValues` | 元のレジストリ値すべて (型、デコード済みの値、生の 16 進数を含む)。型付きフィールドがない場合や、将来のフィールド/従来のフィールドを確認する場合に使います。 |

## デバイス出力フィールド { #device-output-fields }

| フィールドグループ | フィールドと解釈 |
|---|---|
| ソース | `KeyName`、`SourceKeyPath`、`KeyLastWrittenUTC`、`KeyLastWrittenFiletime`: デバイス レコードの特定とレジストリの更新時刻。 |
| 識別情報 | `Description`、`BusDescription`、`Manufacturer`、`Model`: 人が読むためのデバイスの説明。ベンダーの文字列は汎用的な場合があります。 |
| ハードウェア識別子 | `HWID`、`CompID`、`Class`、`ClassGUID`、`ContainerID`、`DeviceInterfaceClasses`: デバイスの種類と個体を特定するうえで最も強力なピボット。 |
| 状態 | `DeviceState`、`ProblemCode`、`ParentID`、`MatchingID`、`Enumerator`: Windows によるデバイス列挙と、デバイス間の関係の情報。 |
| ドライバー | `DriverID`、`DriverName`、`DriverPackageStrongName`、`DriverVerDate`、`DriverVerVersion`、`Provider`、`Service`、`INF`: ドライバー パッケージとサービスの関連付け。インストール済みのファイルやサービスと突き合わせます。 |
| インストール | `InstallDate`、`FirstInstallDate`、`InstallState`、`ExtendedInfs`: 記録されたインストールの経過。日付がなくても、デバイスが一度も接続されなかった証拠にはなりません。 |
| フィルターとスタック | `LowerClassFilters`、`UpperClassFilters`、`LowerFilters`、`UpperFilters`、`StackID`、`LocationPaths`: ドライバー スタックの詳細な情報。想定外のフィルター ドライバーは確認が必要です。 |
| 生データの保持 | `RegistryValues`: 検証や、サポート対象外のフィールドの確認に使う、型付き/生の元の値すべて。 |

CSV の配列および生の値の列では、`JSON` 接尾辞が使用されます (たとえば、`HWID-JSON` および `RegistryValuesJSON`)。これらのセルには JSON が入ります。JSON/JSONL ではネイティブの配列のまま出力されます。

## 調査戦略 { #investigation-strategy }

1. `FullPath`、`SHA1`、`Name`、および `USN` を軸にします。
2. 実行の裏付けとして、一致する Prefetch を探します。
3. `$MFT` と USN ジャーナルを使用して、ファイルの作成、名前変更、削除、サイズを特定します。
4. 発行元/バージョンのメタデータを、別途復元した PE やその署名検証の結果と比較します。
5. Defender の隔離データとイベント ログで、検知や削除の記録を確認します。

## さらに詳しい情報 { #further-details }

- [Juntei の ys-amcache-parser 出力スキーマ](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
- [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser)
- [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic)
- [Regipy Amcache プラグイン](https://github.com/mkorman90/regipy)
