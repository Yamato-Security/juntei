# BAM および DAM { #bam-and-dam }

## BAM および DAM とは { #what-bam-and-dam-are }

バックグラウンド アクティビティ モデレーター (BAM) とデスクトップ アクティビティ モデレーター (DAM) は、アプリケーションがバックグラウンドで実行できる内容を管理する Windows サービス (Windows 10 1709 以降) です。ユーザーごとに、各プログラムが最後に実行された時刻が `SYSTEM` ハイブに保存されます。

- ユーザーごとに 1 つのキーがあり、キーの名前はユーザーの SID です。
- プログラムごとに 1 つの値があり、値の名前は、デバイス上のプログラムのパス (`\Device\HarddiskVolume3\Windows\System32\cmd.exe`)、またはパッケージ化されたアプリの ID (`Microsoft.WindowsCalculator_8wekyb3d8bbwe`) です。
- 値のデータの先頭 8 バイトが、最後に実行された時刻 (FILETIME) です。

BAM を使うと、ユーザー自身のハイブがなくても、プログラムをユーザーと日時に結び付けられます。また、リムーバブル デバイスやネットワーク デバイスから実行されたプログラムも記録されます。

<span class="evidence-strength">この証拠から判断できること:</span> このプログラムのプロセスが、このユーザーのセッションで実行され、最後に実行されたのがこの時刻です。BAM は実行回数を記録せず、プログラムの削除後もエントリが残る場合があります。

## 場所 { #location }

```text
C:\Windows\System32\config\SYSTEM
ControlSet00N\Services\bam\State\UserSettings\<SID>   Windows 10 1809 and later
ControlSet00N\Services\bam\UserSettings\<SID>         Windows 10 1709 to 1803
ControlSet00N\Services\dam\State\UserSettings\<SID>
ControlSet00N\Services\dam\UserSettings\<SID>
```

各ユーザーのキーには `Version` 値と `SequenceNumber` 値もありますが、プログラムではないため出力には含まれません。1709 または 1803 からアップグレードされたシステムには、両方のレイアウトが存在することがあります。

`SYSTEM` をそのトランザクション ログと一緒に収集し、同じシステムの `SAM` と `SOFTWARE` も収集してください。ユーザー名はこれらからわかります。

## 分析時の注意点 { #analyst-cautions }

- **プログラムとユーザーの組み合わせごとに時刻は 1 つです。** 最新の実行のみが保持されます。それ以前の実行は Prefetch、Amcache、イベント ログからわかります。
- **記録されるのは主に最近の活動です。** しばらく実行されていないプログラムのエントリは Windows の起動時に削除されると報告されているため、BAM に残るのは主に最近の活動です。BAM にないプログラムでも、ずっと前に実行されていた可能性があります。
- **ドライブ文字ではなくデバイス パスです。** `\Device\HarddiskVolume3` は Windows が 3 番目に番号を付けたボリュームであり、`C:` ではありません。`DevicePath` と `Path` には、デバイスとそのデバイス上のパスが分けて入ります。ドライブ文字を記載する前に、`MountedDevices`、`$MFT`、またはその他のアーティファクトでボリュームを照合してください。
- **すべてのプログラムが対象ではありません。** BAM と DAM は、ユーザーのセッション内のプログラムを追跡します。サービスはほとんど記録されません。`S-1-5-18` のエントリは通常、セットアップやサインイン画面 (`FirstLogonAnim.exe`) のプロセスで、`S-1-5-90-0-<n>` のエントリは Desktop Window Manager (`DWM-<n>`) のプロセスです。
- **コントロール セット。** デフォルトでは、Windows が最後に使用したコントロール セットを読み取ります。`--all-control-sets` を指定するとすべてのコントロール セットを読み取ります。古いコントロール セットには、現在のコントロール セットにはもうないエントリが残っていることがあります。
- **ユーザー名。** ローカル アカウントの名前は `SAM` (コンピューターの SID とアカウントの RID) から、ドメイン アカウントの名前は `ProfileList` にあるプロファイル フォルダーから取得します。どこから取得したかは `UserSource` (`sam`、`profile_list`、`well_known`) でわかります。これらがない場合は SID のみが出力されます。`SAM` にもう存在しない RID (削除されたアカウント) には名前が付きません。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry bam <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SYSTEM hives
  -f, --file <FILE>      Parse one SYSTEM hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Filtering:
      --all-control-sets  Every control set, not only the one in use

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry bam -d evidence/ -o bam.csv
juntei parse-registry bam -f SYSTEM -t jsonl \
  | jq 'select(.Path? // "" | test("\\\\(Users|ProgramData|Temp)\\\\"; "i"))'
```

概要には、各ユーザーの SID、名前、エントリ数と、最後に実行されたプログラム (新しい順) が表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath` | ホスト、および `SYSTEM` ハイブ。 |
| `ControlSet`, `IsCurrentControlSet` | エントリがあるコントロール セットと、それが Windows が最後に使用したコントロール セットかどうか。 |
| `Moderator` | `bam` または `dam`。 |
| `UserSID`, `User`, `UserSource` | キーの名前になっている SID、ユーザーの名前、およびその名前の取得元 (`sam`、`profile_list`、`well_known`)。 |
| `Program` | Windows が書き込んだ値の名前: デバイス パスまたはパッケージ化されたアプリの ID。 |
| `DevicePath`, `Path` | デバイス パスの場合、デバイス (`\Device\HarddiskVolume3`) とそのデバイス上のパス (`\Windows\System32\cmd.exe`)。パッケージ化されたアプリの場合は空です。 |
| `LastRunUTC` | プログラムが最後に実行された日時 (100 ns 単位)。 |
| `KeyPath`, `KeyLastWrittenUTC` | ユーザーのキーとその最終書き込み日時 (いずれかのエントリが最後に更新された日時)。 |
| `DataRaw` | 時刻を保持していない場合 (`REG_BINARY` ではない、または 8 バイト未満) の、値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ回復コンテキスト。 |
| `Problems` | 時刻を保持していないデータと、読み取れない値。 |

## 調査戦略 { #investigation-strategy }

1. `LastRunUTC` で並べ替え、ユーザーが書き込み可能な場所 (`\Users\`、`Downloads`、`Temp`、`ProgramData`) にあるプログラム、システム ボリューム以外のデバイス上のプログラム、および管理ツールとリモート アクセス ツールを調べます。
2. どのユーザーがそれらを実行したかを確認し、現在のプロファイルと一致しないアカウントにも注目します。
3. Prefetch (実行回数と以前の実行)、UserAssist (エクスプローラーの起動)、Amcache および ShimCache (存在)、`$MFT` (プログラムのファイル)、およびイベント ログと関連付けます。
4. `--all-control-sets` を使用し、削除された BAM 値には `parse-registry read --recover-deleted` を使用します。

## さらに詳しい情報 { #further-details }

- [libyal winreg-kb: バックグラウンド アクティビティ モデレーター (BAM)](https://github.com/libyal/winreg-kb/blob/main/docs/sources/system-keys/Background-activity-moderator.md)
- [Microsoft: セキュリティ識別子 (既知の SID)](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/understand-security-identifiers)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)

最終実行日時の FILETIME が範囲外の場合、`LastRunUTC` は空になり、元の値は `DataRaw` に保持され、`Problems` に説明が記録されます。最近の活動の概要では各ホストを識別し、ハイブやユーザーごとの観察結果を混同せずに区別します。
