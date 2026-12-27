# セキュリティ記述子 (`$Secure:$SDS`) { #security-descriptors-securesds }

## `$SDS` とは { #what-sds-is }

NTFS 上のすべてのファイルとディレクトリには、**セキュリティ記述子** があります。セキュリティ記述子は、所有者、プライマリ グループ、**DACL** (誰が何をしてよいか)、**SACL** (どのアクセスを監査するかと、整合性ラベル) で構成されます。NTFS は、内容の異なる記述子をそれぞれ 1 回だけ `$Secure` ファイル (MFT エントリ 9) の `$SDS` ストリームに保存し、**セキュリティ ID** を割り当てます。ファイルの `$STANDARD_INFORMATION` に記録されるのは、このセキュリティ ID だけです ([`parse-ntfs mft`](mft.md) の `SID` 列)。`$SDS` を使うと、これを所有者と ACL に変換できます。

`$SDS` は 256 KiB のブロックで構成され、各ブロックの後にはそのコピー (ミラー) が続きます。各エントリには、記述子のハッシュとセキュリティ ID があります。NTFS はハッシュを使って既存の記述子を探し (`$SDH`)、セキュリティ ID は `$SII` でインデックス化されます。

<span class="evidence-strength">この証拠から判断できること:</span> `SID` でこの記述子を参照するファイルには、その `$MFT` レコードの最終書き込み時点で、この所有者と ACL が設定されていました。通常、所有者はファイルを作成したアカウントですが、管理者、インストーラー、所有権を取得するプログラムによって変更される場合があります。

## 保存場所と収集 { #location-and-collection }

```text
C:\$Secure:$SDS   (MFT entry 9, the $SDS data stream)
```

raw 読み取りに対応したフォレンジック ツールで収集してください。`:` はファイル名に使えないため、収集データでは通常 `$Secure_$SDS` という名前になります。同じボリュームの `$MFT` も一緒に収集してください。

## 分析時の注意点 { #analyst-cautions }

- 所有者は SID です。名前が表示されるのは、既知の SID (`NT AUTHORITY\SYSTEM`、`BUILTIN\Administrators`、`NT SERVICE\TrustedInstaller` など) と、コンピューターまたはドメインの組み込みアカウント (`-500` `Administrator` など) だけです。そのほかの SID は、ホストの `SAM` ([SAM アカウント](sam.md))、そのプロファイル リスト ([システム情報](system-info.md))、またはドメインで解決してください。
- 記述子は、所有者と ACL が同じすべてのファイルで共有され、通常はそれらのファイルが削除された後も `$SDS` に残ります。`$MFT` に対応するファイルがない記述子があっても、それだけでは削除されたファイルの証拠になりません。
- ACE はアクセスの履歴ではありません。DACL が示すのはファイルにアクセス*できる*ユーザーで、実際にアクセスしたユーザーはイベント ログやほかのアーティファクトからわかります。SACL の監査エントリは設定を示すもので、実際に記録された内容ではありません。
- ACE は ACL 内の順に一覧表示します。Juntei は実効アクセス権を計算しません。実効アクセス権には、拒否エントリ、継承、グループ メンバーシップ、特権、所有者の暗黙の権限がすべて関係します。
- `DACL` と `SACL` は、各 ACE を `icacls` と同じ形式で書きます。`SDDL` は、サポートされているアクセス許可を、マスクを 16 進数、アカウントを SID にして表します。バイナリの記述子をバイト単位でそのまま写したものではありません。表現できない条件テキストがある場合は空になり、診断情報が記録されます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-ntfs secure-sds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find $SDS streams (with $SDS in their name, or starting with an $SDS entry)
  -f, --file <FILE>      Parse one $Secure:$SDS stream (often exported as $Secure_$SDS)

Output:
  -o, --output <FILE>       Save every security descriptor
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-ntfs secure-sds -f '$Secure_$SDS'
juntei parse-ntfs secure-sds -d evidence/ -o sds.csv
juntei parse-ntfs secure-sds -f '$Secure_$SDS' -t jsonl
```

概要には、記述子の数、所有者とそれぞれが所有する記述子の数、NULL DACL (制限がまったくない) の記述子、および破損が表示されます。

## CSV 出力フィールド { #csv-output-fields }

| フィールド | 解釈 |
|---|---|
| `SourcePath` | 入力ファイル。 |
| `SecurityID` | セキュリティ ID: 同じボリュームの [`parse-ntfs mft`](mft.md) の `SID` と結合します。 |
| `Hash` | 記述子とともに記録されたハッシュ。 |
| `EntryOffset` | ストリーム内でのエントリの位置。 |
| `FromMirror` | ミラー ブロックから読み取ったコピーの場合は `True`。エントリと内容が異なるコピー (そのエントリの後に表示) か、破損したエントリのコピーです。 |
| `Size` | エントリのサイズ (20 バイトのヘッダーを含む)。 |
| `Owner`, `OwnerName` | 所有者の SID と、既知の SID の場合はその名前。 |
| `Group`, `GroupName` | プライマリ グループの SID と、既知の SID の場合はその名前。Windows はアクセス チェックにこれを使いません。 |
| `Control` | 記述子の制御フラグ: `SE_DACL_PRESENT`、`SE_DACL_PROTECTED` (継承をブロック)、`SE_DACL_AUTO_INHERITED` などを `|` でつないだもの。 |
| `DACL-ACE-Count`, `DACL` | DACL のエントリ (`; ` で区切ります)。DACL がない場合は空です。記述子がすべてのユーザーにすべてを許可する場合は `NULL DACL: no restriction` です。 |
| `SACL-ACE-Count`, `SACL` | SACL のエントリ: 監査エントリ、必須整合性ラベル、プロセス信頼ラベル、リソース属性。 |
| `SDDL` | SDDL で表した記述子全体。デコードできない部分がある場合だけ空になります。 |
| `Problems` | 記述子と一致しないハッシュ、デコードできない部分、種類が不明な ACE。 |

`DACL` と `SACL` の各エントリは、`icacls` と同じ形式で書きます。アカウント、許可エントリ以外の場合はその種類、継承フラグ、権限の順です。

| 部分 | 意味 |
|---|---|
| アカウント | 既知の名前、または SID。 |
| `(DENY)`, `(AUDIT)`, `(ACCESS_ALLOWED_CALLBACK)`, … | 許可エントリ以外の場合の ACE の種類。必須ラベルには種類が表示されません。 |
| `(I)` | 親ディレクトリから継承されたもの。 |
| `(OI)`, `(CI)`, `(IO)`, `(NP)` | ファイルに継承される (オブジェクト継承)、ディレクトリに継承される (コンテナー継承)、それらにだけ継承され、このオブジェクト自体には適用されない (継承のみ)、1 階層下にだけ継承される (伝達なし)。 |
| `(SA)`, `(FA)` | アクセスの成功または失敗の監査エントリ。 |
| `(F)`, `(M)`, `(RX)`, `(R)`, `(W)` | フル コントロール、変更、読み取りと実行、読み取り、書き込み。 |
| `(RD,WD,AD,…)` | それ以外の場合の個別の権限: データの読み取り、データの書き込み、データの追加、拡張属性の読み取りと書き込み (`REA`、`WEA`)、実行 (`X`)、子の削除 (`DC`)、属性の読み取りと書き込み (`RA`、`WA`)、削除 (`DE`)、読み取り制御 (`RC`)、DAC の書き込み (`WDAC`)、所有者の書き込み (`WO`)、同期 (`S`)、汎用権限の `GA`、`GR`、`GW`、`GE`。`N` はアクセスなしです。 |
| `(NW)`, `(NR)`, `(NX)` | 必須ラベルのポリシー: 整合性レベルの低いプロセスからの書き込み禁止、読み取り禁止、実行禁止 (no write up、no read up、no execute up)。 |
| `if (…)` | コールバック ACE の条件 (`(WIN://SYSAPPID Contains "…")` など): エントリは、条件が true になるプロセスにだけ適用されます。Windows は、アプリ コンテナー パッケージにアクセスを許可するためにこれを使います。 |

プロセス信頼ラベルとリソース属性ではマスクを 16 進数で示し、リソース属性ではそのクレーム (`("IMAGELOAD",TU,0x0,1)`) も示します。

JSON/JSONL のフィールドと名前は同じで、数値は数値型、空の値は `null`、`Problems` はリストになります。

## 調査戦略 { #investigation-strategy }

1. 同じボリュームの `$MFT` を解析し、その `SID` をこの出力と結合します。これで、各ファイルの所有者と ACL がわかります。
2. ユーザー アカウント (`S-1-5-21-…`) である所有者を確認します。疑わしいアカウントがどのファイルを所有しているか、またどのアカウントがシステム ディレクトリ内のファイルを所有しているかを調べます。
3. プログラムが実行される、またはプログラムが読み込まれるディレクトリで、制限の緩い ACL を探します。`Everyone`、`Authenticated Users`、`Users` に `(F)`、`(M)`、`(W)` が付いているものや、NULL DACL です。
4. 1 つのファイルだけ、または通常とは異なるファイルの組み合わせで使われている記述子から、通常のインストール以外で作成または変更されたファイルがわかることがあります。
5. 所有権とアクセス許可の変更は、Security イベント ログのエントリ (4670、SACL がある場合は 4663) と [USN ジャーナル](usn-journal.md) の `SECURITY_CHANGE` レコードで裏付けます。

## さらに詳しい情報 { #further-details }

- [Microsoft: セキュリティ記述子](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptors)
- [Microsoft Open Specifications: MS-DTYP](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-dtyp/) (セキュリティ記述子、ACE、条件式)
- [Microsoft: セキュリティ記述子文字列形式 (SDDL)](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptor-string-format)
- [Microsoft: icacls](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/icacls)
- [libfsntfs: NTFS 形式のドキュメント](https://github.com/libyal/libfsntfs/blob/main/documentation/New%20Technologies%20File%20System%20(NTFS).asciidoc) (`$Secure`)
- [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (その `secure` クレート)

構造化出力を標準出力に書き込む場合 (`-o` なしの `-t`)、ストリーム レベルの復旧に関する警告は標準エラー出力に送られます。そのため、パイプには読み取り可能な CSV/JSON/JSONL がそのまま流れ、破損した領域や復旧した領域が隠されることもありません。
