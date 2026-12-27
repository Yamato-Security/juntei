# SAM ローカル アカウント { #sam-local-accounts }

## SAM の内容 { #what-the-sam-contains }

セキュリティ アカウント マネージャー (`SAM`) ハイブには、ローカル アカウントのレコードが保存されています。Juntei は、アカウント名、RID、プロファイルやコメントのフィールド、アカウント制御フラグ、最終ログオンとパスワード変更のタイムスタンプ、カウンター、パスワードのヒント、Microsoft アカウントとのリンク、プロファイル パス、および Windows がサインイン画面でアカウントを非表示にしているかどうかをデコードします。

新しく作成されたローカル管理者、有効になっている休眠アカウント、パスワードの変更、非表示のアカウント、横展開の足場として用意されたアカウントを見つけるのに役立ちます。

<span class="evidence-strength">この証拠から判断できること:</span> ローカル SAM に、その状態のアカウントが記録されていました。これは完全な認証履歴ではなく、ドメインアカウントを記録するものでもありません。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\System32\config\SAM
C:\Windows\System32\config\SAM.LOG1
C:\Windows\System32\config\SAM.LOG2
```

十分な権限、または raw アクセスでハイブとログを収集してください。収集データに対応する `SYSTEM` ハイブがあれば、そこからホストの情報を補えます。

## 分析時の注意点 { #analyst-cautions }

- このコマンドは、Active Directory のドメイン ユーザーではなく、**ローカル** アカウントを解析します。
- Juntei は意図的にパスワード ハッシュを抽出しません。
- RID 500 は、名前が変更されていても組み込みの Administrator アカウントです。名前だけでは判断できません。
- `LastLogon` とカウンターはレジストリの状態であり、セッションごとの完全な監査証跡ではありません。
- `HiddenFromLogonUI` は、アカウントをサインイン画面に表示しないようにするもので、アカウントを無効にするものではありません。
- 組み込みの `DefaultAccount` と `WDAGUtilityAccount` は、正当な理由で非表示になっていることがあります。
- `F` 値が破損または欠落しているためにアカウント フラグが null になっている場合、そのアカウントを有効と解釈しないでください。
- `NamesKeyLastWrittenUTC` は、アカウント名が登録されたおおよその時期を示しますが、作成日時であるとは限りません。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry sam <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SAM hives
  -f, --file <FILE>      Parse one SAM hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Filtering:
      --rid <RID>  Parse one decimal RID (example: 500)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry sam -f SAM -o accounts.csv
juntei parse-registry sam -f SAM --rid 500 -t jsonl | jq .
juntei parse-registry sam -d evidence/ -t jsonl \
  | jq 'select(.HiddenFromLogonUi == true or (.AccountFlags | index("disabled") | not))'
```

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath` | ホストの情報と、読み取った SAM ハイブの正確なパス。 |
| `RID` | 相対識別子。アカウントを特定する有力な手がかりです。500 は組み込みの Administrator です。 |
| `User` | 現在のローカル アカウント名。名前は変更できるため、RID で関連付けてください。 |
| `FullName`, `Comment`, `UserComment` | 説明のテキスト。攻撃者が自由に設定できる値で、なりすましの確認に役立ちます。 |
| `AccountFlags` | 無効、ロックアウト、パスワード不要、通常のアカウント、パスワード無期限などの、デコードされた状態。 |
| `AccountFlagsValue` | 元の数値のフラグ。検証や、デコードに対応していないビットの確認に使います。 |
| `CountryCode`, `CodePage` | アカウントのロケールとコード ページのメタデータ。通常は参考情報であり、帰属の判断材料にはなりません。 |
| `LastLogonUTC`, `LastLogonWholeSecondsUTC` | 同じ最終ログオンの状態を、完全な精度と、互換性のための秒単位で示したもの。完全な履歴ではありません。 |
| `PasswordLastSetUTC` | 記録されたパスワード変更日時。予想外に新しい値や古い値は調査してください。 |
| `AccountExpirationUTC` | 有効期限が設定されている場合のその日時。null は、無期限または未設定を意味する場合があります。 |
| `LastFailedLogonUTC` | SAM の状態として記録された、最後のローカル ログオン失敗の日時。Security イベントで裏付けてください。 |
| `FailedLogonCount`, `LogonCount` | Windows 固有の方法で更新される累積や状態のカウンター。正確なイベント数ではなく、参考情報として使用してください。 |
| `PasswordHint` | ユーザーが入力した、機密性の高いヒント。パスワードの傾向がわかる場合があるため、適切に取り扱ってください。 |
| `InternetUserName` | リンクされた Microsoft アカウントの ID (ある場合)。 |
| `HiddenFromLogonUI` | サインイン画面で非表示になっているかどうか (JSON では `HiddenFromLogonUi`)。大きな RID や予想外の独自アカウントは確認してください。無効であることを意味するものではありません。 |
| `HomeDirectory`, `HomeDrive`, `ProfilePath`, `LogonScript` | ローカル アカウントの環境とログオンの設定。普通でないスクリプトや UNC パスは、永続化を示している可能性があります。 |
| `KeyLastWrittenUTC` | RID のアカウント キーの変更日時。キー単位の日時であり、特定のフィールドの変更日時ではありません。 |
| `NamesKeyLastWrittenUTC` | ユーザー名の対応付けキーの変更日時。アカウントのライフサイクルのおおよその目安として役立ちます。 |
| `LastLogonFiletime`, `PasswordLastSetFiletime`, `AccountExpirationFiletime`, `LastFailedLogonFiletime` | 元の 64 ビット FILETIME の値。検証と、特別な意味を持つ値 (センチネル値) の処理のために保持されます。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリのトランザクション ログ再生の状況。 |
| `Problems` | F、V、Names の間の不一致、エントリの欠落、不正なオフセット、またはデコードを妨げる破損。 |

## 調査戦略 { #investigation-strategy }

1. RID、名前、フラグ、プロファイル パス、`NamesKeyLastWrittenUTC` を、そのホストの通常の状態 (ベースライン) と比較します。
2. RID が 1000 以上の有効なアカウント、パスワード不要のアカウント、パスワード無期限のアカウント、非表示のアカウント、最近変更されたアカウントを確認します。
3. Security ログの 4720/4722/4724/4732 イベント、ログオン イベント、プロファイルの作成、リモートからの活動と関連付けます。
4. 収集前にアカウントが削除されていた場合は、レジストリから復元できる過去の状態を調べます。
5. 正規のプロビジョニングで作られたアカウントや既定のアカウントと、攻撃者が対話的に作成したアカウントを区別します。

## 詳細情報 { #further-details }

- [Microsoft オープン仕様: SAM リモート プロトコル](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-samr/)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
- [dissect.target SAM プラグイン](https://docs.dissect.tools/en/latest/projects/dissect.target/plugins/os/windows/sam.html)
