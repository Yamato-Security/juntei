# CryptnetUrlCache { #cryptneturlcache }

## キャッシュに記録される情報 { #what-the-cache-records }

CryptoAPI は、URL を指定してダウンロードしたものをディスク上にキャッシュします。対象は、証明書失効リスト (CRL)、OCSP 応答、発行者の証明書、Windows Update の証明書信頼リストです。キャッシュはアカウントごとに分かれています。`certutil -urlcache` も同じキャッシュを使用するため、攻撃者が `certutil -urlcache -f <URL> <file>` でダウンロードしたファイルは、保存先のパスだけでなく、このキャッシュにも取得元の URL とともに残ります。

各エントリは、同じ名前の 2 つのファイルで構成されます。

- **`MetaData\<name>`**: 116 バイトのヘッダーの後に、UTF-16LE の URL とサーバーの ETag が続きます。ヘッダーには、最終同期時刻、コンテンツのサイズ、Microsoft が `wincrypt.h` で文書化している 3 つの構造体が含まれます。`CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (オブジェクトの種類、事前取得 (プリフェッチ) の状態、CRL または OCSP 応答の this-update と next-update の時刻)、`CRYPTNET_URL_CACHE_FLUSH_INFO` (エントリを削除できるようになる時期)、`CRYPTNET_URL_CACHE_RESPONSE_INFO` (HTTP の Last-Modified 時刻、max-age、ETag) です。
- **`Content\<name>`**: ダウンロードしたデータが、変更されずにそのまま保存されます。

名前は、UTF-16LE の URL の MD5 を大文字で表したものです。OCSP 応答の名前には、先頭にもう 1 つのハッシュが付きます (`<hash>_<MD5 of the URL>`)。

<span class="evidence-strength">この証拠から判断できること:</span> キャッシュのアカウントで実行されていたプロセスが、最終同期時刻にその URL をダウンロードした、またはキャッシュされたコピーが最新かどうかを確認したと判断できます。Content ファイルは、サーバーが返した内容です。どのプログラムが要求したかは、キャッシュには記録されません。

## 保存場所と収集 { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

`Packages` のパスは、Microsoft Store アプリまたは組み込みアプリのアプリ コンテナーのキャッシュです。すべてのキャッシュについて、両方のサブフォルダーを収集してください。MetaData ファイルだけでは、URL と時刻はわかりますが、ダウンロードされた内容はわかりません。ディレクトリ入力と `auto-parse` は、すべての `CryptnetUrlCache` フォルダーを見つけます。別の名前でコピーされたフォルダーも、`MetaData` または `Content` サブフォルダーがあれば読み取ります。Kumade は既定で、SYSTEM とサービス アカウントを含むすべてのプロファイルの `AppData\LocalLow` のキャッシュを収集します。

## 分析時の注意点 { #analyst-cautions }

- **ほとんどのエントリは Windows 自身の証明書確認です。** CRL、OCSP 応答、発行者の証明書、`ctldl.windowsupdate.com` から取得した信頼リストの CAB は、どのコンピューターにもあります。まずは、内容が証明書データではないダウンロードを確認してください。概要には、ASN.1 (DER)、PEM、空の内容と、信頼リストのオブジェクトの種類の CAB を除く、すべてのダウンロードが一覧表示されます。
- **最後の同期だけが保持されます。** 同じ URL を再びダウンロードするとエントリが置き換えられるため、最終同期時刻は最初ではなく、最新のダウンロードまたは再検証の時刻です。クエリ文字列が異なれば別の URL となり、別のエントリになります。
- **アカウントはキャッシュの持ち主であり、ユーザーの操作を示すものではありません。** ユーザーが実行した `certutil` は、そのユーザーのキャッシュに書き込みます。サービスやスケジュールされたタスクなどから SYSTEM として実行された場合は、`systemprofile` に書き込みます。LocalService または NetworkService として実行されるサービスは、それぞれのキャッシュに書き込みます。Juntei は、アカウントを `Profile` に、アプリ コンテナーのパッケージを `Package` に出力します。
- **エントリは削除できます。** `certutil -urlcache <URL> delete` は 1 つのエントリを、`certutil -urlcache * delete` はすべてのエントリを削除します。Windows は、空の場合も含めてすべてのエントリの Content ファイルを書き込みます。そのため、Content ファイルのない MetaData ファイルは、内容が後から (手作業で、またはそれを隔離したウイルス対策ソフトによって) 削除されたことを意味します。Juntei はこのようなエントリも残し、`Problems` にその旨を示します。MetaData ファイルのない Content ファイルも、そのハッシュとともに報告されます。
- **サーバーの時刻は、サーバー上のファイルについての時刻です。** `LastModified`、ETag、`ThisUpdate`、`NextUpdate`、`PublishTime` は、サーバーまたはダウンロードされたオブジェクトから得たものです。別の場所でホストされている同じペイロードを結び付ける手がかりにはなりますが、コンピューター上の活動を示すものではありません。
- **時刻は UTC です。** すべての時刻は UTC の FILETIME です。
- **名前が URL の MD5 と一致しない場合**、ファイルの名前が変更されたか、CryptoAPI 以外の何かによって置かれたことを意味します。`NameMatchesURL` は `false` になり、`Problems` にその旨が示されます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、アカウントごとのキャッシュとエントリの件数、オブジェクトの種類とコンテンツの種類、証明書データではないダウンロード、Content ファイルが欠けているエントリが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、エントリごとに 1 つのレコードを、キャッシュのパス順、続いてファイル名順に書き込みます。`-f` を指定した場合、Content ファイルは MetaData フォルダーの隣にある `Content` フォルダーから読み取ります。破損があっても処理は止まりません。ヘッダーに満たない短い MetaData ファイル、ファイルの末尾を越える URL や ETag、別のレイアウトのヘッダーは、読み取れた部分を残し、`Problems` に何が問題だったかを示します。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `LastSyncTime` | Windows が最後にその URL をダウンロードした、またはキャッシュされたコピーを確認した時刻 (UTC、RFC 3339)。MetaData ファイルのない Content ファイルの場合は空です。 |
| `URL` | 要求されたとおりの URL (クエリ文字列を含む)。 |
| `Host` | URL のホスト名またはアドレス。 |
| `Profile` | キャッシュのアカウント。`Users` または `ServiceProfiles` の下のフォルダー名、`SYSTEM`、または `SYSTEM (SysWOW64)` です。パスからわからない場合は空です。 |
| `Package` | `Packages\<package>\AC` の下にあるキャッシュの場合の、アプリ コンテナーのパッケージ。 |
| `ObjectType` | `None` (`certutil -urlcache` などによる通常のダウンロード)、`Blob`、`CRL`、`OCSP`、`AutoRootCab`、`DisallowedCertCab` または `PinRulesCab` (Windows Update の信頼リスト)、または `Unknown (n)`。 |
| `ContentKind` | Content ファイルの先頭バイトからわかる種類。`PE`、`ELF`、`CAB`、`ZIP`、`7z`、`RAR`、`GZIP`、`OLE`、`PDF`、`PEM`、`ASN.1` (ファイルと同じサイズの 1 つの DER 構造)、`Text`、`Data`、または `Empty` です。Content ファイルがない場合は空です。 |
| `ContentSize` | MetaData ファイルに記録されたコンテンツのサイズ。MetaData ファイルがない場合は Content ファイルのサイズ。 |
| `MD5`、`SHA1`、`SHA256` | Content ファイルのハッシュ。 |
| `ETag` | 送信されたとおりのサーバーの ETag (引用符を含む)。 |
| `LastModified` | サーバーの `Last-Modified` ヘッダー (UTC)。 |
| `MaxAge` | サーバーの `Cache-Control: max-age` (秒単位)。 |
| `ResponseType` | `HTTP`。HTTP 応答の詳細が保持されていない場合は `None`。 |
| `ResponseFlags` | キャッシュされたコピーをサーバーと照合して確認した場合は `Validated`。その他のフラグは 16 進数で示します。 |
| `ThisUpdate`、`NextUpdate` | CRL、OCSP 応答、または信頼リストの this-update と next-update の時刻 (UTC)。 |
| `PublishTime` | 信頼リストの発行時刻 (UTC)。 |
| `PreFetchStatus` | Windows による CRL、OCSP 応答、信頼リストのバックグラウンド更新の状態。`Pending`、`OCSP offline` (エラー 4304)、`Unchanged` (エラー 4350)、`Invalid content` (エラー 13)、または `Error n` です。通常のダウンロードの場合は空です。 |
| `ExpireTime` | Windows がエントリを削除できるようになる時刻 (UTC)。 |
| `FlushExemptSeconds` | `Default` (`CryptnetDefaultFlushExemptSeconds` レジストリ値。変更されていなければ 28 日)、`Disabled` (削除されない)、または秒数。 |
| `ProxyID` | 応答の `Via`、ETag、`Last-Modified` ヘッダーから Windows が計算する MD5 ハッシュの一部 (16 進数)。0 の場合は空です。 |
| `NameMatchesURL` | ファイル名 (`<hash>_` がある場合はその後ろの部分) が URL の MD5 と一致するかどうか。 |
| `SourceFile` | MetaData ファイル。入力ディレクトリからの相対パスです。 |
| `ContentFile` | Content ファイル。入力ディレクトリからの相対パスです。 |
| `Problems` | 欠けているファイルや破損したファイル、一致しないサイズや名前、または有効な UTF-16 ではないテキスト。省略しないでください。 |

JSON と JSONL は同じフィールドを保持します。`ContentSize` と `MaxAge` は数値、`NameMatchesURL` はブール値、`Problems` はリストで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `NetworkActivity/CryptnetUrlCache.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`super-timeline` は、各エントリの `LastSyncTime` に `CryptnetUrlCache download or revalidation` というイベントを 1 つ作ります。パスには URL が、ユーザーにはキャッシュのアカウントが入ります。サーバーの時刻は詳細に残ります。

## 調査戦略 { #investigation-strategy }

1. 概要にある、証明書データではないダウンロードの一覧を確認します。URL で取得された実行可能ファイル、スクリプト、アーカイブ、ドキュメントなどです。
2. IP アドレスや見慣れないホストからの通常のダウンロード (`ObjectType` が `None`) と、SYSTEM やサービス アカウントのキャッシュにあるエントリを探します。
3. ハッシュを脅威インテリジェンスとディスク上で検索します。保存されたコピーは名前を変更されたり削除されたりしていても、キャッシュにはまだ残っていることがあります。
4. 最終同期時刻を、`certutil.exe` のプロセス作成イベント (Security 4688 または Sysmon 1) や Prefetch と比較し、Content ファイルが欠けているエントリを確認します。

## テストしたバージョン { #tested-versions }

CryptnetUrlCache のファイルを含む公開コレクションはないため、テストには Windows と同じレイアウトで作成した合成キャッシュを使用しています。ユーザー、アプリ コンテナー、SYSTEM、NetworkService のキャッシュ、`certutil` 形式のダウンロード、CRL、OCSP 応答、信頼リストの CAB、Content ファイルのないエントリ、MetaData ファイルのない Content ファイル、破損した MetaData ファイルです。AbdulRhman Alfaifi の CryptnetURLCacheParser は、これらのキャッシュから同じ URL、時刻、サイズ、ETag、MD5 を読み取ります。レイアウトは、公開されていない実際のキャッシュでも確認しました。

## さらに詳しい情報 { #further-details }

- [ネットワーク](networks.md): ネットワーク プロファイルとインターフェイス
- [Prefetch](prefetch.md): `certutil.exe` が実行された時刻
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
