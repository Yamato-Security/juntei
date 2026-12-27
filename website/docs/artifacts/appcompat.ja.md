# アプリケーションの互換性 { #application-compatibility }

## Windows が保持するもの { #what-windows-keeps }

Windows のアプリケーション互換性機能は、ShimCache (`parse-registry shimcache`) と Amcache (`parse-registry amcache`) のほかに、次の情報を `Microsoft\Windows NT\CurrentVersion\AppCompatFlags` の下に保持しています。

| ソース | ハイブとキー | わかること |
|---|---|---|
| `layers` | `SOFTWARE` (および `Wow6432Node`) と `NTUSER.DAT` の `Layers` | 互換性レイヤーを使って実行するように設定されたプログラム: `RUNASADMIN` (常に管理者として実行)、`WIN7RTM`、`HIGHDPIAWARE` など |
| `pca_store` | `NTUSER.DAT` の `Compatibility Assistant\Store` (Windows 8 以降) | ユーザーが実行したことをプログラム互換性アシスタントが確認したプログラム |
| `pca_persisted` | `NTUSER.DAT` の `Compatibility Assistant\Persisted` (Windows 7) | Windows 7 での同じ情報 |
| `cit_module` | `SOFTWARE` の `CIT\Module\<module>` | 追跡対象のモジュールを読み込んだプログラムと、最後に読み込んだ日時 |
| `cit_system` | `SOFTWARE` の `CIT\System` (Windows 7 から初期の Windows 10 まで) | 圧縮された CIT データベース内のプログラムのパスとコマンド ライン |
| `installed_sdb` | `SOFTWARE` の `InstalledSDB\{GUID}` | `sdbinst` でインストールされたカスタム シム データベース: ファイル、説明、インストール日時 |
| `custom_sdb` | `SOFTWARE` の `Custom\<program>` | 各プログラムに適用されるカスタム シム データベースと、そのインストール日時 |

<span class="evidence-strength">この証拠から判断できること:</span> 互換性レイヤーとシム データベースは、プログラムの動作を変える設定です。プログラム互換性アシスタントと CIT のエントリは、このユーザーとして、またはこのシステムで、プログラムが実行された (またはモジュールを読み込んだ) ことを示します。

カスタム シム データベースは、永続化とインジェクションの手法です (MITRE ATT&CK T1546.011)。シムを使うと、プログラムが実行されるたびに、そのプログラムに DLL を読み込ませたり、別のプログラムを起動したりできます。

## 場所 { #location }

```text
C:\Windows\System32\config\SOFTWARE
  Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers                <program> = <layers>
  Microsoft\Windows NT\CurrentVersion\AppCompatFlags\CIT\Module\<module>   <program> = FILETIME
  Microsoft\Windows NT\CurrentVersion\AppCompatFlags\CIT\System            <id> = compressed database
  Microsoft\Windows NT\CurrentVersion\AppCompatFlags\InstalledSDB\{GUID}   DatabasePath, …
  Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Custom\<program.exe>  {GUID}.sdb = FILETIME
C:\Users\<user>\NTUSER.DAT
  Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers
  Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Compatibility Assistant\Store
  Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Compatibility Assistant\Persisted
```

`SOFTWARE`、すべての `NTUSER.DAT` とそれらのトランザクション ログ、そしてシム データベースのパスが指す `.sdb` ファイル (通常は `C:\Windows\AppPatch\Custom\` にあります) を収集してください。

## 分析時の注意点 { #analyst-cautions }

- **CIT の展開には上限があります。** 展開後のサイズが 64 MiB を超えると宣言している値は、診断メッセージを付けて生のバイト列のまま保持します。不正な圧縮データやサイズの不一致は報告します。


- **プログラム互換性アシスタントのエントリには実行日時がありません。** `Store` のデータ (`SACP`、`DataRaw` に保持) には時刻が 1 つありますが、Windows 8.1、10、11 ではハイブ内のどのプログラムでも同じ値で、ほかのシステムでも同じです。プログラムが実行された日時ではありません。最新の変更の日時がわかるのは、`Store` キーの最終書き込み日時だけです。
- **リムーバブル メディア上のプログラム** は `SIGN.MEDIA=<id> <path>` という名前になります。`Path` はメディア上のパスで、`Details` にメディア ID が入ります。
- **CIT データベース** は LZNT1 で圧縮されており、構造は公開されていません。Juntei は、各データベースで見つかったプログラムのパスとコマンド ラインを、データベースごとに 1 回ずつ、回数や日時なしで一覧にします。コマンド ラインは独立したレコードで、どのプログラムのものかは結び付けられていません。Windows 10 以降では、ここに残る情報はわずかです。
- **シム データベース。** `custom_sdb` と `installed_sdb` のレコードはすべて確認してください。正規のソフトウェアがシム データベースをインストールすることはまれです。シムが何をするかは、`.sdb` ファイル自体からわかります。
- ユーザーが設定した **Layers** はそのユーザーにだけ適用され、`SOFTWARE` の設定は全員に適用されます。`RUNASADMIN` を設定すると、プログラムは毎回昇格を要求します。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry app-compat <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SOFTWARE and NTUSER.DAT hives
  -f, --file <FILE>      Parse one SOFTWARE or NTUSER.DAT hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry app-compat -d evidence/ -o appcompat.csv
juntei parse-registry app-compat -d evidence/ -t jsonl \
  | jq 'select(.Source == "installed_sdb" or .Source == "custom_sdb")'
```

概要には、カスタム シム データベース、レイヤーが設定されたプログラム、各 CIT モジュールが最後に使われた日時が表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath`, `HiveType` | ホスト、ハイブ ファイル、`SOFTWARE` または `NTUSER.DAT`。 |
| `User`, `UserSID` | ユーザー ハイブのプロファイル フォルダー名と、システムの `ProfileList` から得た SID。 |
| `Source`, `Scope` | `layers`、`pca_store`、`pca_persisted`、`cit_module`、`cit_system`、`installed_sdb`、`custom_sdb`。`machine` または `user`。 |
| `Path` | プログラム (値の名前)、CIT データベース内のパスまたはコマンド ライン、またはシム データベースの適用先のプログラム。 |
| `Layers` | 書かれているとおりの互換性レイヤー (`~ RUNASADMIN`)。 |
| `LastSeenUTC` | プログラムが最後に CIT モジュールを読み込んだ日時。 |
| `SdbGUID`, `SdbPath`, `SdbInstalledUTC` | シム データベースの GUID、ファイル、インストール日時。 |
| `Details` | CIT モジュールの名前、CIT データベースの値の名前、プログラムのリムーバブル メディア ID (`SignMedia`)、シム データベースの `DatabaseDescription` と `DatabaseType`。 |
| `KeyPath`, `KeyLastWrittenUTC`, `ValueName`, `WOW64` | レコードの取得元、そのキーが最後に変更された日時、`Wow6432Node` の下にあるかどうか。 |
| `DataRaw` | `Store` 値の `SACP` データ、または想定どおりでないデータ (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ復元のコンテキスト。 |
| `Problems` | デコードまたは読み取りができなかったデータ。 |

## 調査戦略 { #investigation-strategy }

1. すべてのカスタム シム データベースについて、`.sdb` ファイル、インストール日時、適用先のプログラムを確認します。Prefetch、Amcache、プロセス作成イベントにある `sdbinst.exe` と突き合わせます。
2. プログラム互換性アシスタントのエントリの中から、ユーザーが書き込めるフォルダーにあるプログラムや、リムーバブル メディアから実行されたプログラムを探します。
3. 見慣れないプログラムに設定された `RUNASADMIN` などのレイヤーを確認します。
4. 実行日時については、ShimCache、Amcache、BAM、Prefetch、UserAssist と突き合わせます。

## さらに詳しい情報 { #further-details }

- [Microsoft: アプリケーション互換性データベース](https://learn.microsoft.com/en-us/windows/win32/devnotes/application-compatibility-database)
- [MITRE ATT&CK T1546.011: Application Shimming](https://attack.mitre.org/techniques/T1546/011/)
- [Microsoft: MS-XCA (LZNT1)](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-xca/)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
