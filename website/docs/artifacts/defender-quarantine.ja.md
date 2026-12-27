# Microsoft Defender 隔離 { #microsoft-defender-quarantine }

## 隔離の内容 { #what-the-quarantine-contains }

Microsoft Defender の隔離データには、検出に関するメタデータと、隔離したリソースの暗号化された内容が保存されます。Juntei は Entries、ResourceData、Resources の各レコードを関連付けて、脅威のラベル、隔離日時、元の論理パスと物理パス、ファイルのメタデータ、所有者、ダウンロード元を示す `Zone.Identifier`、ハッシュ、整合性の問題を報告します。

このアーティファクトは、検出や修復を最初に記録したイベント ログがなくなった後も残っていることがあります。また、疑わしいバイトをそのまま保存していることもあり、分離した環境でのリバース エンジニアリングに使えます。

<span class="evidence-strength">この証拠から判断できること:</span> Defender が、記録された時刻に、記載の脅威またはリソースの隔離レコードを作成しました。製品の検出名だけでマルウェアと断定することはできず、隔離されたことだけでは、それ以前に実行されたことも証明できません。

## 保存場所と収集 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Quarantine\
  Entries\{GUID}
  ResourceData\<prefix>\<SHA-1>
  Resources\<prefix>\<SHA-1>
```

`Quarantine` ディレクトリ全体を収集してください。対応するコンテンツ ファイルやレコード ファイルがないエントリもメタデータとしては役立ちますが、ファイルのバイトや計算したハッシュは得られません。

## 安全性とアナリストへの注意事項 { #safety-and-analyst-cautions }

- 抽出した内容は悪意のあるものである可能性が高いです。分離された分析システムを使用し、決して実行しないでください。
- `ThreatName` は、その時点での Defender のシグネチャまたは分類です。誤検知の可能性も、後で分類が変わる可能性もあります。
- 隔離日時は修復または隔離が行われた日時であり、ダウンロード、作成、実行の日時とは限りません。
- 隔離されたファイルは、実行前に検出された場合も、実行後に検出された場合もあります。
- 元のパスと Zone.Identifier は有用ですが、存在しないことも、攻撃者が操作していることもあります。
- 孤立したレコードは、保持期間による削除やクリーンアップ、不完全な収集、破損によって生じることがあります。
- Juntei はサイズ、CRC、ID、ハッシュを検証します。復元したバイトを信頼する前に `Problems` を確認してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find quarantine folders
  -f, --file <FILE>      Parse one Entries\{GUID} file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
      --extract <DIR>       Extract dangerous content with a .quarantined extension
  -C, --clobber             Overwrite confirmed output targets
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -t jsonl \
  | jq '{QuarantineTime, ThreatName, Path, SHA256: .Content.SHA256, Problems}'

# Only in an isolated malware-analysis environment
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract extracted/
```

たとえば、`tool.exe` は `tool.exe.quarantined` になります。補助ストリームは、`tool.exe.Zone.Identifier.quarantined` のように名前に種類が入ります。Juntei は実行権限も削除します。この拡張子と権限によって誤って実行する危険は減りますが、復元したバイトは引き続きマルウェアとして扱う必要があります。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Record` | `resource`、リソースのないエントリ、`orphan-content`、`orphan-record` のいずれか。孤立したレコードは、関連付けや収集が不完全であることを示します。 |
| `QuarantineTime` | Defender が隔離または修復した日時 (UTC)。実行日時ではありません。 |
| `ThreatName`, `ThreatID` | Defender の分類と数値 ID。ベンダーの判定、参考情報として扱ってください。 |
| `ResourceType` | ファイル、レジストリ キー、サービス、スタートアップ項目、スケジュールされたタスク、その他のリソースの種類。 |
| `Path`, `PhysicalPath` | 元の論理的な場所と物理的な場所。相関分析の主な起点です。綴りを変えずにそのまま保持してください。 |
| `FileSize` | リソースのメタデータに記録されたサイズ。`ContentSize` や MFT と比較してください。 |
| `CreationTime`, `LastAccessTime`, `LastWriteTime` | 隔離されたリソースについて記録されたメタデータ。隔離日時とは別のもので、タイムストンピングの影響を受けます。 |
| `Attr` | 記録されたファイル属性。隠しファイルやシステム ファイルかどうかは参考になります。 |
| `Owner` | 復元したセキュリティ記述子の SID。所有者が実行したユーザーとは限りません。 |
| `ZoneID`, `ReferrerURL`, `HostURL` | `Zone.Identifier` にあるダウンロード ゾーンと URL の値。存在すれば入手元を調べる強い手がかりになります。ADS は存在しないことも、削除されていることもあります。 |
| `ContentSize` | 実際に復元した主要コンテンツのサイズ。記録された `FileSize` と比較してください。 |
| `MD5`, `SHA1`, `SHA256` | 復元したバイトから計算した値。現在のコンテンツの識別には SHA-256 を使用します。他のツールとの互換性のため、すべて保持してください。 |
| `Streams` | 復元したストリームの種類、名前、サイズ。ADS、セキュリティ データ、レジストリ ハイブが含まれることがあります。 |
| `ResourceID` | リソースのメタデータとコンテンツのレコードを結び付ける識別子。 |
| `EntryID` | 隔離エントリの GUID。Defender の検出履歴やイベントの証拠とも結び付きます。 |
| `ScanID` | Defender のスキャン識別子。リソースや処理をまとめるのに使います。 |
| `QuarantineFolder` | 取得元のルート フォルダー。ホストを区別するのに使います。 |
| `EntryFile`, `ContentFile`, `ResourceRecordFile` | その行の作成に使われた取得元のファイル。検証に欠かせません。 |
| `ExtractedFile` | `--extract` が書き込んだ、隔離されていた主要ファイル。主要ファイルを抽出しなかった場合は空です。補助ストリームはその横に書き込まれます。`auto-parse -x` では、出力ディレクトリからのパス (`./HOST1/SecurityProducts/DefenderQuarantined/…`) になります。 |
| `Problems` | 整合性の不一致、コンテンツの欠落、ID の食い違い、破損、孤立の状況。無視しないでください。 |

JSON/JSONL では、CSV のように結合したテキストではなく、構造化されたリソース、ストリームの一覧、レコードのエントリ、すべての関連付けの詳細がそのまま保持されます。

## 抽出動作 { #extraction-behavior }

隔離エントリに元のファイル名が記録されている場合、Juntei はそのファイル名の最後に `.quarantined` 拡張子を付けて使用します。孤立したリソースやファイル以外のリソースにはコンテンツ識別子を使い、ファイル名が衝突する場合は識別子を追加します。Windows でファイル名に使えない文字は置き換えられます。セキュリティ ストリームと代替ストリームは主要ファイルの横に書き込まれます。各セキュリティ ストリームには、読みやすいテキスト レポートも作成されます。Juntei は実行権限を削除し、`-C` を指定しない限り、内容が異なる既存のファイルを上書きしません。これらの対策で事故は減りますが、バイトが安全になるわけではありません。

### 復元されたセキュリティ記述子の読み取り { #reading-the-recovered-security-descriptor }

`.security.quarantined` ファイルにはバイナリ形式の Windows セキュリティ メタデータが入っているため、テキスト エディターでは読めません。これは実行可能ファイルのもう 1 つのコピーではなく、別のバックアップ ストリームです。Juntei は、`parse-file defender-quarantine --extract` または `auto-parse -x` で抽出するときに、これを自動的にデコードします。

```text
tool.exe.quarantined              Original file content; treat as malware
tool.exe.security.quarantined     Original binary security descriptor, preserved unchanged
tool.exe.security_descriptor.txt  Readable ownership and permission report
```

テキスト ファイルの名前は、衝突時の識別子も含めて、実際のバイナリ ファイルの名前に合わせて付けられます。生成されるテキストは通常の UTF-8 で、他の抽出ファイルと同じ上書き防止が適用されます。バイナリ ファイルの名前、バイト数、SHA-256 も記載されるため、レポートと元のファイルを照合できます。

| レポートのフィールド | 解釈のしかた |
|---|---|
| 所有者とプライマリ グループ | 記述子に記録された SID。既知の SID には `BUILTIN\Administrators` や `NT AUTHORITY\SYSTEM` などの名前が付きます。その他の SID は解決されないままです。見覚えのある RID だけでは、ローカル アカウントやドメイン アカウントを特定できません。所有者は、誰がファイルを作成または実行したかを証明するものではありません。 |
| 制御フラグ | 元の数値フラグとその名前。ACL の有無、継承、保護を含みます。 |
| DACL | 順序どおりに並んだアクセス制御エントリ (ACE): 許可または拒否の種類、アカウント SID、アクセス マスク、権限、継承フラグ。これらは記録されたエントリであり、ユーザーのトークンに対する実効アクセス権を計算したものではありません。 |
| SACL | 記録された監査エントリまたは必須整合性ラベルのエントリ。監査の成功／失敗フラグは設定を示すもので、アクセスの履歴ではありません。SACL がないことは、すべての監査が無効だったことを意味しません。 |
| オブジェクトの GUID | オブジェクト固有の ACE に付く任意の GUID。オブジェクト固有の権限は、ファイルの権限と誤って表示せず、数値のまま保持されます。 |
| SDDL | 所有者、グループ、対応している ACL エントリを、セキュリティ記述子定義言語 (Security Descriptor Definition Language) で表したもの。制御フラグは別に確認してください。いずれかの部分が破損しているか未対応の場合、Juntei は不完全な SDDL 文字列を出力しません。 |
| デコードの状態と問題 | `complete` または `incomplete` と、その理由。未対応の ACE は、レポートに生の 16 進数で残ります。抽出に成功した場合、元のバイナリは必ず保持されます。デコードの問題は、隔離レコードの `Problems` フィールドにも記録されます。 |

存在しない DACL、NULL DACL、空の DACL は区別して報告されます。存在しない DACL と NULL DACL は、任意アクセス制御による制限がないことを意味します。空の DACL には、アクセスを許可する ACE が 1 つもありません。ただし、Windows の他のアクセス チェックや特権も影響します。継承された ACE と継承専用の ACE には、明示的にフラグが付いたままになります。

たとえば、継承されたフル コントロールを Administrators に付与するエントリは次のように表示されます。

```text
Entry 1: ALLOW (type 0x00)
  Flags: 0x10 (INHERITED_ACE)
  Account: S-1-5-32-544 (BUILTIN\Administrators)
  Access mask: 0x001F01FF
  Rights: Full control (FILE_ALL_ACCESS)
```

デコーダーは、Windows API、Python、アカウントの照会を使わずに、Windows、macOS、Linux 上でオフラインで動作します。基本的な許可／拒否／監査／アラームの ACE、オブジェクト ACE、必須整合性ラベルをデコードします。条件付き ACE、コールバック ACE、リソース属性 ACE、その他の未対応の ACE は、未対応であることを明示したうえで生の形式のまま保持され、アクセス条件は評価されません。記述子が破損していても、他のストリームの抽出は止まりません。

## 調査戦略 { #investigation-strategy }

1. `ThreatName`、`Path`、`QuarantineTime`、`EntryID`、ハッシュから始めます。
2. `Problems` を確認し、記録されたサイズと復元したコンテンツを比較します。
3. SHA-256 で、他のホスト、EDR、サンドボックス、脅威インテリジェンスのデータを検索します。
4. 元のパスと日時を、`$MFT`、USN ジャーナル、Prefetch、Amcache、イベント ログと突き合わせます。
5. URL とゾーンのフィールドを使って初期アクセスを調査しますが、ブラウザー、プロキシ、DNS の証拠で裏付けを取ってください。

## さらに詳しい情報 { #further-details }

- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
- [Sootmark defender](https://github.com/Sootmark/defender)
- [dissect.target Defender プラグイン](https://docs.dissect.tools/en/latest/projects/dissect.target/plugins/os/windows/defender.html)
- [Microsoft: Microsoft Defender ウイルス対策の修復と隔離](https://learn.microsoft.com/en-us/defender-endpoint/restore-quarantined-files-microsoft-defender-antivirus)
- [defender-dump](https://github.com/knez/defender-dump)
- [Microsoft: セキュリティ記述子](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptors)
- [Microsoft: セキュリティ記述子の文字列形式](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptor-string-format)
- [Microsoft: ACE 文字列](https://learn.microsoft.com/en-us/windows/win32/secauthz/ace-strings)
