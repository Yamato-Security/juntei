# UserAssist { #userassist }

## UserAssist とは { #what-userassist-is }

Windows エクスプローラーは、ユーザーがエクスプローラー シェル (スタート メニュー、タスクバー、デスクトップ、フォルダー内でのダブルクリック) から起動したプログラムとショートカットを数え、その回数をユーザーの `NTUSER.DAT` に保存します。各項目には次の情報があります。

- 実行回数
- Windows 7 以降では、フォーカスを得た回数と、フォーカスがあった時間 (ミリ秒単位)
- 最後に実行された日時

値の名前は ROT13 でエンコードされています。プログラムの名前は、通常は既知のフォルダーの GUID で始まります (`{1AC14E77-…}` は `System32`)。

UserAssist からは、特定のユーザーが対話的に起動したものがわかります。ほかの実行の証拠の多くは、実行をユーザーに結び付けません。

<span class="evidence-strength">この証拠から判断できること:</span> ユーザーがエクスプローラーを通じて、このプログラムまたはショートカットをこの回数起動し、最後に起動したのがこの時刻です。コマンドライン、サービス、スケジュールされたタスク、別のプログラムなど、ほかの方法による起動は数えられません。

## 場所 { #location }

```text
C:\Users\<user>\NTUSER.DAT
Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist\{GUID}\Count
```

| GUID | 保持する項目 |
|---|---|
| `{CEBFF5CD-ACE2-4F4F-9178-9926F41749EA}` | プログラム (`executable`)、Windows 7 以降 |
| `{F4E57C4B-2036-45F0-A9AB-443BCFE33D9F}` | ショートカット (`shortcut`)、Windows 7 以降 |
| `{75048700-EF1F-11D0-9888-006097DEACF9}` | プログラムとショートカット (`active_desktop`)、Windows Vista |
| `{5E6AB780-7743-11CF-A12B-00AA004AE837}` | インターネット ツールバー (`internet_toolbar`)、Windows Vista |

ほかの GUID は `other` として報告します。すべてのプロファイルの `NTUSER.DAT` をトランザクション ログとともに収集し、ユーザーの SID を得るためにシステムの `SOFTWARE` ハイブも収集してください。

## 分析時の注意点 { #analyst-cautions }

- **新しいプロファイルには初期項目が入っています。** Windows 7 以降では、新しいプロファイルに既定の項目 (「はじめに」、「電卓」、「ペイント」、「付箋」など) があらかじめ登録されています。これらの実行回数は 14 から 1 ずつ小さくなる値になっていて、最終実行日時はすべて同じで、プロファイルが作成されたころの日時です。これらはユーザーの操作ではありません。
- **バージョン 3 (Windows Vista) の回数は 5 から始まります。** 保存されている回数は 5 から始まるため、Juntei は 5 を引きます。保存されている回数が 5 未満の場合は `Problems` に報告します。
- **パスには既知のフォルダーの既定のパスが使われます** (`%windir%\system32`、`%ProgramFiles%`、`%APPDATA%\…`)。フォルダーが別の場所にリダイレクトされていても、既定のパスが表示されます。アプリ ID (`Microsoft.Windows.Explorer`、`Microsoft.WindowsNotepad_8wekyb3d8bbwe!App`) とコントロール パネルの項目 (`::{…}`) にはパスがありません。
- **記録は無効にできます。** `Explorer\Advanced` の `Start_TrackProgs` = 0、`Policies\Explorer` の `NoInstrumentation` = 1、または `UserAssist\Settings` の `NoLog` = 1 で無効になります。概要には、記録が無効になっているハイブが表示されます。使われているプロファイルで UserAssist が空だったり存在しなかったりする場合は、アンチフォレンジックの可能性があります。
- **`NoEncrypt` = 1** の場合、Windows は名前を ROT13 なしで書き込みます。このような名前は正しくデコードされないため、そのハイブのすべての項目の `Problems` にその旨を示します (レコードを標準出力に出力する場合は標準エラー出力にも示します)。
- **最終実行日時と回数は項目ごとに保持されます。** 一方、キーの最終書き込み日時 (`KeyLastWrittenUTC`) は、いずれかの項目が最後に更新された日時にすぎません。
- **フォーカスを得ただけの項目では、実行回数が 0 になる**ことがあります。フォーカスの回数と時間は、バージョン 5 (Windows 7 以降) にしかありません。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry user-assist <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find NTUSER.DAT hives
  -f, --file <FILE>      Parse one NTUSER.DAT
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry user-assist -d evidence/ -o userassist.csv
juntei parse-registry user-assist -f NTUSER.DAT -t jsonl \
  | jq 'select(.Path? // "" | test("\\\\(Users|ProgramData|Temp)\\\\"; "i"))'
```

概要には、最後に実行された項目 (新しい順) とそのユーザー、そして UserAssist が無効になっているハイブが表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `User`, `UserSID`, `SourcePath` | ホスト、プロファイル フォルダーの名前、システムの `ProfileList` から得たユーザーの SID (システムの `SOFTWARE` ハイブがある場合)、ハイブ。 |
| `GUID`, `Kind` | `{GUID}` キーと、そのキーが保持する項目の種類 (`executable`、`shortcut`、`active_desktop`、`internet_toolbar`、`other`)。 |
| `NameRot13`, `Name` | 保存されているとおりの値の名前と、デコードした名前。 |
| `Path` | デコードした名前をパスにしたもの。既知のフォルダーの GUID は既定のパスに置き換えます。アプリ ID とシェル項目では空です。 |
| `RunCount` | エクスプローラーから起動された回数 (バージョン 3 では、保存されている回数から 5 を引いた値)。 |
| `FocusCount`, `FocusTimeMs` | フォーカスを得た回数と、フォーカスがあった時間 (ミリ秒単位、バージョン 5)。 |
| `LastRunUTC` | 最後に起動された日時。Windows が 0 を保存した場合や、保存された日時が 9999 年より後の場合は空です (その場合は `Problems` にその値を示し、`DataRaw` にバイト列を残します)。 |
| `Format`, `SessionID` | データのレイアウト (5: 72 バイト、3: 16 バイト) と、最後に書き込まれたときのセッション番号。 |
| `KeyLastWrittenUTC` | `Count` キーの最終書き込み日時 (いずれかの項目が最後に更新された日時)。 |
| `DataRaw` | デコードできない場合の、値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ復元のコンテキスト。 |
| `Problems` | サイズが不明なデータ、キーの `Version` と合わないサイズ、5 未満のバージョン 3 の回数、9999 年より後の最終実行日時、`NoEncrypt`。 |

## 調査戦略 { #investigation-strategy }

1. `LastRunUTC` で並べ替え、初期項目を除外します。初期項目はすべて同じ日時で、プロファイルが作成されたころの日時です。
2. ユーザーが書き込める場所 (`%USERPROFILE%`、`Downloads`、`Temp`、`ProgramData`)、リムーバブル ドライブ、ネットワーク パスにあるプログラムと、管理ツールやリモート アクセス ツールを探します。
3. Prefetch (実行と実行日時)、Amcache と ShimCache (存在)、Jump Lists と LNK ファイル (そのプログラムで開かれたもの)、プログラム ファイルについては `$MFT` と突き合わせます。
4. 記録が無効になっているハイブと、UserAssist が空のプロファイルについて、消去されていないかを確認します。
5. 削除された UserAssist の値は、`parse-registry read --recover-deleted` を使って探します。

## さらに詳しい情報 { #further-details }

- [Microsoft: KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [libyal winreg-kb: User Assist keys](https://github.com/libyal/winreg-kb/blob/main/documentation/User%20Assist%20keys.asciidoc)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
