# ブート構成データ (BCD) { #boot-configuration-data-bcd }

## BCD ストアとは { #what-the-bcd-store-is }

Windows Vista 以降は、ブート構成をレジストリ ハイブである BCD ストアに保存します。BIOS システムでは `\Boot\BCD`、UEFI システムでは EFI システム パーティション上の `\EFI\Microsoft\Boot\BCD` です。`bcdedit` と Windows インストーラーがこのストアを編集し、ブート マネージャーが起動のたびに読み取ります。

ストアには、それぞれ GUID を名前とするオブジェクトが格納されています。

- **Windows ブート マネージャー** (`{bootmgr}`)。既定のエントリ、表示順序、メニューのタイムアウトを保持します。UEFI システムには、ファームウェアのブート順序を保持する **ファームウェア ブート マネージャー** (`{fwbootmgr}`) もあります。
- Windows のインストールごとに 1 つずつある **Windows ブート ローダー** (回復環境を含む)、**再開アプリケーション** (休止状態からの再開)、**メモリ テスター**。
- 他のオブジェクトが設定を継承する **継承設定** オブジェクト (`{globalsettings}`、`{bootloadersettings}`、…)。
- **デバイス** オブジェクト (回復環境の RAM ディスク オプション)。

各オブジェクトは要素を持ちます。要素には、説明、デバイスとパス、および `recoveryenabled`、`bootstatuspolicy`、`testsigning`、`nointegritychecks`、`safeboot` などの設定があります。

これらの要素を変更する攻撃には 2 種類あります。

- **ランサムウェア** は、システムを修復できないように回復機能を無効にします (`bcdedit /set {default} recoveryenabled No` と `bcdedit /set {default} bootstatuspolicy ignoreallfailures`)。一部のファミリは `safeboot` を設定し、セキュリティ製品が動作しないセーフ モードで Windows を再起動させます。
- **ルートキットや署名されていないドライバー** は、起動時のチェックを弱めるために `testsigning on` や `nointegritychecks on` を使用することがあります。これらの設定だけでは、ルートキットが実行されたことの証明にはなりません。

<span class="evidence-strength">この証拠から判断できること:</span> 収集時点で、このブートエントリにはこの設定がありました。設定を最後に書き込んだ時刻は、対応する要素のキーの最終書き込み時刻です。

## 場所 { #location }

```text
\Boot\BCD                              BIOS systems (the system partition)
\EFI\Microsoft\Boot\BCD                UEFI systems (the EFI system partition)
C:\Windows\System32\config\BCD-Template   the template new stores are made from
Objects\{GUID}\Description             Type
Objects\{GUID}\Elements\<type>         Element
```

要素の種類は 8 桁の 16 進数で、クラス (`1` すべてのアプリケーション、`2` 特定の種類のアプリケーション、`3` デバイス)、形式 (`1` デバイス、`2` 文字列、`3` オブジェクト、`4` オブジェクト リスト、`5` 整数、`6` ブール値、`7` 整数リスト)、番号で構成されます。このコマンドは、Microsoft のドキュメントと同じ名前で要素を表示します (`BcdLibraryBoolean_AutoRecoveryEnabled`)。

収集ツールはストアをコピーしないことがよくあります。EFI システム パーティションはマウントされておらず、`\Boot` は隠しフォルダーだからです。明示的に収集するか、パーティションをマウントしてください。`-d` は `BCD-Template` も読み取ります (どちらであるかは `HiveType` でわかります)。テンプレートは Windows がストアを作成する際の元になるものであり、起動に使われるストアではありません。

## 分析時の注意点 { #analyst-cautions }

- **設定は継承されます。** ブート ローダーは、`BcdLibraryObjectList_InheritedObjects` に含まれるオブジェクト (通常は `{globalsettings}` を継承する `{bootloadersettings}`) から設定を継承します。`RecoveryEnabled`、`TestSigning`、`NoIntegrityChecks`、`SafeBoot`、`BootStatusPolicy` は、格納された値を解決したもの (自身の値、なければ継承した値) で、`Inherited` はどの値が別のオブジェクトから来たかを示します。継承は最大 8 階層までたどり、循環参照があっても無限にはたどりません。ストアが一部しかない場合、参照先のオブジェクトが存在しないことがあります。フィールドが空でも、Windows で実際に有効な既定値はわかりません。また、ファームウェアやセキュア ブートによって、保存されたオプションが有効にならない場合もあります。
- **未設定と無効は異なります。** `RecoveryEnabled` が空なら、その要素は存在せず、Windows の既定値が適用されます。
- **時刻は要素ごとです。** 各要素のキー時刻 (`Elements` の `key_last_written`) は、その要素が最後に書き込まれた時刻です。Windows は更新やアップグレードの際に一部の要素を書き換えるため、他の要素の時刻と比較してください。
- **デバイスのデコードは部分的です。** GPT パーティションはパーティションとディスクの GUID で、RAM ディスクはそのオプション オブジェクトで示されます。その他のデバイスはバイト列のみを保持します (`data_raw`)。
- **文書化されていない要素** (`0x15000065`、`0x4…` クラス) には名前がなく、バイト列をそのまま保持します。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry bcd <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find BCD hives and BCD-Template
  -f, --file <FILE>      Parse one BCD hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry bcd -f BCD -o bcd.csv
juntei parse-registry bcd -d evidence/ -t jsonl \
  | jq 'select(.TestSigning == true or .NoIntegrityChecks == true or .RecoveryEnabled == false)'
```

概要には、各ストアの既定のエントリと、テスト署名、整合性チェック、回復、ブート ステータス ポリシー (`Ignore…` のいずれか)、セーフ モードのすべての設定が、設定された時刻または継承元のオブジェクトとともに一覧表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath`, `HiveType` | ホスト、ハイブ、および `BCD` または `BCD-Template`。 |
| `ObjectGUID`, `ObjectType`, `ObjectTypeName` | オブジェクトの GUID、種類 (`0x10200003`)、および何のオブジェクトか (`Windows boot loader`、`inherited settings for Windows boot loader` など)。 |
| `Description`, `Path`, `Device` | 説明、アプリケーションのパス、およびそのデバイス (GPT パーティションとディスク、または RAM ディスクのオプション オブジェクト)。 |
| `IsDefault`, `DisplayOrder` | Windows ブート マネージャーがデフォルトでブートするかどうか、およびブート メニュー内の位置。 |
| `RecoveryEnabled`, `TestSigning`, `NoIntegrityChecks` | ストアから解決された `recoveryenabled`、`testsigning`、`nointegritychecks`。 |
| `SafeBoot`, `BootStatusPolicy` | `safeboot` (`Minimal`、`Network`、`DsRepair`) と `bootstatuspolicy` (`IgnoreAllFailures`、…)。数値も併記します。 |
| `Inherited` | これらのうちどの値が別のオブジェクトから継承されたものか、またその継承元のオブジェクト。 |
| `Elements` | すべての要素: 種類、名前、値、バイト列 (デバイス、文書化されていない種類、デコードできないデータの場合)、キー時刻。 |
| `KeyLastWrittenUTC` | オブジェクトのキーの最終書き込み時刻。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリの復元に関する情報。 |
| `Problems` | 型のないオブジェクト、データが形式に適合しない要素。 |

## 調査戦略 { #investigation-strategy }

1. 既定のエントリとすべてのブート ローダーについて、`TestSigning`、`NoIntegrityChecks`、`RecoveryEnabled = false`、`Ignore…` の `BootStatusPolicy`、`SafeBoot` を確認します。
2. 要素の時刻から変更の日時を特定し、Prefetch、Amcache、プロセス作成イベント (4688、Sysmon 1)、System イベント ログに残る `bcdedit.exe` の痕跡と照合します。
3. 本来あるはずのないブート エントリやデバイス (別のローダー パス、RAM ディスク) と、既定のエントリや表示順序の変更を探します。
4. ストアを `BCD-Template` および同じビルドの別のシステムと比較します。

## さらに詳しい情報 { #further-details }

- [Microsoft: BCD ブート オプションのリファレンス](https://learn.microsoft.com/en-us/windows-hardware/drivers/devtest/bcd-boot-options-reference)
- [Microsoft: BcdLibraryElementTypes](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/bcd/bcdlibraryelementtypes)
- [Microsoft: BcdOSLoaderElementTypes](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/bcd/bcdosloaderelementtypes)
- [Microsoft: BcdObject (オブジェクト タイプ)](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/bcd/bcdobject)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
