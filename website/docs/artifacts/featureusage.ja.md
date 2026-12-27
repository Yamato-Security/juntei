# FeatureUsage、RecentApps、タスクバーのピン留め { #featureusage-recentapps-and-taskbar-pins }

## これらの記録とは { #what-they-are }

Explorer は、ユーザーがアプリケーションをどのように使ったかを示す記録を、ユーザーの `NTUSER.DAT` にいくつか保持しています。

- **FeatureUsage** (Windows 10 以降): アプリケーションごと、使い方の種類ごとのカウンター。
  - `AppSwitched`: ユーザーがアプリケーションのウィンドウに切り替えた回数 (タスクバーのクリック、Alt+Tab)。
  - `AppLaunch`: タスクバー (ピン留めされた項目) から起動された回数。
  - `ShowJumpView`: ジャンプ リストが開かれた回数 (タスクバー上での右クリック)。
  - `AppBadgeUpdated`: タスクバーのバッジ (未読数) が変化した回数。
  - `TrayButtonClicked`: タスクバーの各ボタン (`StartButton`、`SearchButton`、`TaskViewButton`、`ClockButton` など) がクリックされた回数。

  アプリケーションは、アプリケーション ユーザー モデル ID (`Microsoft.Windows.Explorer`、`Microsoft.WindowsCalculator_8wekyb3d8bbwe!App`)、パス (先頭部分が既知のフォルダーの GUID の場合があり、`{1AC14E77-…}\cmd.exe` は `%windir%\system32\cmd.exe` を表します)、または Explorer がアプリケーションと対応付けられなかったウィンドウのプロセス ID (`*PID00001d74`) で示されます。
- **RecentApps** (Windows 10 の 1709 まで): ユーザーが最近実行したアプリケーションと、その起動回数および最終実行時刻。各アプリケーションの下には、そのアプリケーションで開いたファイル (`RecentItems`) が記録されます。
- **タスクバーのピン留め** (`Taskband`): タスクバーにピン留めされたプログラム。シェル項目 (`Favorites`) と、ピン留めされた各ショートカットのリンク (`FavoritesResolve`) として記録されます。Windows 10 以降では、Windows がピン留めしたのか (`SystemPinned`)、ユーザーがピン留めしたのか (`UserPinned`) がピン留めごとにわかります。
- **ProgramsCache** (`StartPage`、`StartPage2`; Windows Vista および 7): スタート メニューにキャッシュされたプログラム (`ProgramsCache`)。Windows 7 では、スタート メニューとタスクバーにピン留めされたプログラム (`ProgramsCacheSMP`、`ProgramsCacheTBP`) も記録されます。

<span class="evidence-strength">この証拠から判断できること:</span> このユーザーがこのアプリケーションをこの方法でこの回数使用したこと (FeatureUsage)、この時刻に実行したこと (RecentApps)、またはピン留めしたことを示します。カウンター自体には時刻がありません。日時の判断に使えるのは、キーの最終書き込み時刻と RecentApps の時刻だけです。

## 場所 { #location }

```text
C:\Users\<user>\NTUSER.DAT
Software\Microsoft\Windows\CurrentVersion\Explorer\FeatureUsage\<kind>     value: application, data: count
Software\Microsoft\Windows\CurrentVersion\Search\RecentApps\{GUID}         AppId, AppPath, LaunchCount, LastAccessedTime
Software\Microsoft\Windows\CurrentVersion\Search\RecentApps\{GUID}\RecentItems\{GUID}   DisplayName, Path, LastAccessedTime
Software\Microsoft\Windows\CurrentVersion\Explorer\Taskband                Favorites, FavoritesResolve
Software\Microsoft\Windows\CurrentVersion\Explorer\StartPage2              ProgramsCache, ProgramsCacheSMP, ProgramsCacheTBP
Software\Microsoft\Windows\CurrentVersion\Explorer\StartPage               ProgramsCache (Windows Vista)
```

`FeatureUsage` の `KeyCreationTime` はカウントが始まった時刻で、概要に表示されます。すべてのプロファイルの `NTUSER.DAT` をトランザクション ログとともに収集してください。ホスト名とユーザーの SID を得るために、システムの `SYSTEM` ハイブと `SOFTWARE` ハイブも収集します。

## 分析時の注意点 { #analyst-cautions }

- **カウントに時刻はありません。** FeatureUsage のカウントは、いつ使われたかではなく、何回使われたかを示します。種類ごとのキーの最終書き込み時刻 (`KeyLastWrittenUTC`) は、そのキーにあるいずれかのカウントが最後に変化した時刻です。
- **すべての実行が記録されるわけではありません。** `AppSwitched` は起動回数ではなく、ウィンドウの切り替え回数です。ウィンドウを持たないアプリや、ユーザーが切り替えなかったアプリは数えられません。`AppLaunch` は、タスクバーからの起動だけを数えます。
- **パッケージ アプリとパス。** アプリケーション名は、Windows がウィンドウをグループ化した単位で付けられます。パッケージ アプリの ID、プログラムが自身に設定した ID (`Chrome`、`VMware.Workstation.vmui`)、またはパスのいずれかです。`AppPath` には、既知のフォルダーの GUID をそのフォルダーの既定のパスに置き換えたパスが入ります。
- **既定のピン留め。** 新しいプロファイルには既定のピン留め (エクスプローラー、Edge、ストア) が作成されます。Windows 10 以降では、これらは `SystemPinned` になります。`UserPinned` のピン留めはユーザーが選んだものです。
- **2 つのリストに記録されるピン留め。** `Favorites` と `FavoritesResolve` は同じピン留めを同じ順序 (`Index`) で記述しますが、別々のレコードとして出力されます。
- **ProgramsCache パス** は相対パスです。フォルダー (`Programs\Accessories`) の後にそのフォルダー内のショートカット (`Notepad.lnk`) が続きます。
- **破損した値。** `REG_DWORD` ではないカウント、`REG_QWORD` ではない時刻、解釈できないピン留め、リンクとして解釈できないリンクは、バイト列 (`DataRaw`) をそのまま保持し、`Problems` に報告されます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry feature-usage <INPUT> [OPTIONS]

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
juntei parse-registry feature-usage -d evidence/ -o featureusage.csv
juntei parse-registry feature-usage -f NTUSER.DAT -t jsonl \
  | jq 'select(.Source == "AppSwitched") | [.Count, .AppPath // .App]'
```

概要には、ソース別のレコード、各ハイブの FeatureUsage がカウントを開始した時刻、切り替え回数が最も多いアプリケーション、最近のアプリと項目 (新しい順)、タスクバーのピン留めが一覧表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `User`, `UserSID`, `SourcePath` | ホスト、プロファイル フォルダーの名前、システムの `ProfileList` からのユーザーの SID、およびハイブ。 |
| `Source` | `AppSwitched`、`AppLaunch`、`ShowJumpView`、`AppBadgeUpdated`、`TrayButtonClicked` (FeatureUsage)、`RecentApps`、`RecentItems`、`Taskband`、`ProgramsCache` のいずれか。 |
| `App` | FeatureUsage の値の名前、最近のアプリの `AppId`、またはピン留めのアプリケーション ユーザー モデル ID。 |
| `AppPath` | `App` をパスで表したもの (既知のフォルダーの GUID は既定のパスに置き換え)。ID の場合は空です。 |
| `Count` | FeatureUsage のカウント、または最近のアプリの `LaunchCount`。 |
| `LastAccessedUTC` | 最近のアプリまたは項目の `LastAccessedTime`。 |
| `ItemPath` | 最近の項目の `Path` (または最近のアプリの `AppPath`)、ピン留めまたはキャッシュされたプログラムのシェル項目のパス (`User Pinned\TaskBar\File Explorer.lnk`、`Applications\<app ID>`)、`FavoritesResolve` のリンクのパス。 |
| `DisplayName` | 最近の項目の `DisplayName`。 |
| `PinType` | `Favorites` のピン留めの場合、`SystemPinned` または `UserPinned`。 |
| `Index` | ピン留めまたはキャッシュされたプログラムの、リスト内の位置。 |
| `ValueName`, `KeyPath`, `KeyLastWrittenUTC` | 値とその取得元のキー、およびキーの最終書き込み時刻。 |
| `DataRaw` | デコードできないバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリの復元に関する情報。 |
| `Problems` | 型が正しくない値、解釈できないピン留めやリスト、リンクとして解釈できないリンク。 |

## 調査戦略 { #investigation-strategy }

1. ユーザーが最もよく使ったアプリケーションを知るために `AppSwitched` を `Count` で並べ替え、管理、リモート アクセス、アーカイブ、転送のツールや、ユーザーが書き込み可能な場所 (`\Users\`、`Downloads`、`Temp`) にあるパスを探します。
2. ピン留めを確認します。`UserPinned` のツールや、ショートカットが通常とは異なる場所にあるピン留めに注目します。
3. RecentApps の時刻を UserAssist、Prefetch、BAM、Jump Lists と組み合わせて、使用日時を特定します。
4. `KeyCreationTime` をプロファイルの作成日時と比較します。カウントはその時点から始まります。
5. 削除されたカウンターとピンには `parse-registry read --recover-deleted` を使用します。

## さらに詳しい情報 { #further-details }

- [Microsoft: アプリケーション ユーザー モデル ID](https://learn.microsoft.com/en-us/windows/win32/shell/appids)
- [Microsoft: KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [libyal winreg-kb: プログラム キャッシュ](https://winreg-kb.readthedocs.io/en/latest/sources/explorer-keys/Program-cache.html)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
