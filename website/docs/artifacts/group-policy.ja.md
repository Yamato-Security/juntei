# グループポリシー { #group-policy }

**この端末にスタートアップスクリプトを配布した可能性があるポリシーはどれですか。**

端末のキャッシュが不完全でもリンクの記録が残ることがあります。スクリプトの登録だけでは実行を証明できません。

## 収集場所 { #sources }

ポリシーと適用範囲を特定できるようにディレクトリ構造を維持します。ハイブに隣接するトランザクションログも保存すると自動で再生されます。ドメインコントローラーでは SYSVOL 内のテンプレートも確認します。

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## 両方の証拠を解析する { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — ローカルポリシー、キャッシュ、レジストリ設定、セキュリティテンプレート、基本設定、スクリプトの登録内容
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — コンピューターとユーザーのポリシーリンク、一覧、履歴、ドメインコントローラー、処理時刻

## 結果の読み方 { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

ポリシーの GUID とドメインを照合し、コンピューターとユーザーを区別します。基本設定の項目と拡張機能にはそれぞれ別の識別子があります。空欄は該当する情報が記録されていないことを示します。

### グループポリシーのファイル { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. コマンドと引数をセットで確認します。順序欄はスクリプト番号、ポリシーの項目番号、または INI の行番号です。Juntei はコマンドを実行しません。
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. 設定の内容と操作を確認します。値を削除するポリシーもあります。対象を判断する前に、元の項目に含まれるターゲット指定の条件も確認します。
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. テンプレートのバージョン番号の上位 16 ビットはユーザー側、下位 16 ビットはコンピューター側の変更回数を示します。
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### レジストリに残るグループポリシーの状態 { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. リンクは適用候補を示します。一覧、処理履歴、無効化フラグ、アクセス権、WMI フィルターの結果を個別に確認します。ドメインコントローラーは名前が記録されている場合にのみ特定できます。
- `Version` → `ContainerVersion`, `FileSystemVersion`. レジストリの一覧には同じ適用範囲に対するディレクトリ側とファイルシステム側のバージョンが記録されます。差があれば原因を調べます。

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

タイムラインでは基本設定の編集時刻（UTC）、キーの最終書き込み時刻、処理の開始・終了時刻を区別します。時差が不明な更新日時の文字列と時刻がないスクリプト登録はタイムラインに含めません。

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

証拠のパス、トランザクションログの再生状況、解析上の問題を確認します。詳細欄には追加の設定が残ります。基本設定 XML 内のパスワード属性はマスクしますが、引数やレジストリ値に機密情報が含まれる場合があります。

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

レジストリに痕跡がありファイルが見つからない場合は、収集漏れやキャッシュ更新の可能性があります。実行を報告する前に、対象端末のプロセス作成イベントで裏付けます。

UTF-8 と UTF-16 に対応します。32 MiB を超えるファイルはエラーとして報告し、DTD を含む XML は拒否します。レジストリ解析の対象は現存するキーです。削除された項目の調査には汎用のハイブ読み取りコマンドを使います。

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## 詳細情報 { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
