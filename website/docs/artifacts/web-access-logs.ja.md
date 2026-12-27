# Web アクセスログ { #web-access-logs }

## ログに記録される情報 { #what-the-logs-record }

Apache httpd、Nginx、Apache Tomcat は、リクエストごとに 1 行をアクセスログに書き込みます。Windows では、XAMPP や WampServer と一緒にインストールされるほか、Apache Lounge や nginx.org のビルドからインストールされたり、Tomcat を同梱する Java アプリケーションの一部としてインストールされたりします。ほとんどの環境では既定の形式がそのまま使われており、いずれも Common Log Format の変種です。

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (Apache と Tomcat の `common`): クライアントのアドレス、ident (ほぼ常に `-`)、HTTP 認証のユーザー、サーバーの UTC オフセット付きの時刻、リクエスト行、ステータス、応答本文のサイズです。
- **Combined** (3 つのサーバーすべての `combined`): Common と同じ内容に続いて、引用符で囲んだ `Referer` ヘッダーと `User-Agent` ヘッダーが入ります。
- **仮想ホスト**: Apache の `vhost_common` と Debian の `vhost_combined` は、行の先頭にサイト名または `name:port` を付けます。
- **追加フィールド**: カスタム形式がこれらのフィールドの後に追加するものすべてです。たとえば、処理時間、mod_logio のバイト数、Nginx の Windows 版 `nginx.conf` の `main` 形式が追加する転送元のアドレス (`"$http_x_forwarded_for"`) があります。

<span class="evidence-strength">この証拠から判断できること:</span> 記録されたアドレスのクライアントが、記録された時刻に、記録されたリクエスト行をサーバーに送信し、サーバーが記録されたステータスとサイズで応答したと判断できます。リクエストの本文や、アプリケーションがそのリクエストをどう処理したかは、ログからはわかりません。

## 保存場所と収集 { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

管理者はログを別のドライブに移したり、サイトにちなんだ名前を付けたりすることが多いため、Juntei はアクセスログを内容で識別します。ディレクトリ入力と `auto-parse` は、名前がログらしいすべてのファイルの先頭 16 KiB を読み取ります。対象は、`.log` ファイルとそのローテーションされたコピー (`access.log.1`、`access.log.2.gz`)、または名前に `access` を含み、拡張子がないか、`.txt` 拡張子か、ローテーション番号や日付が付いたファイル (`access_log`、`ssl_access_log-20261226`、`localhost_access_log.2026-12-26.txt`) です。先頭 16 行のうち少なくとも 1 行がアクセスログの行で、かつ半数以上がアクセスログの行である場合にだけファイルを読み取るため、エラー ログ、IIS ログ、その他の `.log` ファイルは対象になりません。gzip 圧縮されたコピーも同じ方法で読み取ります。それ以外の名前のログには `-f` を使用してください。

サーバーは、ファイル名 (`nginx_access.log`、`tomcat_access.log`、Tomcat の `<prefix>_access_log.<date>.txt`) か、ファイルの上にある 4 階層のフォルダーのうち、サーバーを示す最も近いフォルダー (`xampp\apache`、`Apache24`、`nginx-1.30.6`、`Tomcat 10.1`、`apache-tomcat-10.1.63`、`wamp64`、`/var/log/nginx`、`/var/log/httpd`) から判断します。それ以外の名前で別のフォルダーにあるログも読み取りますが、`Server` は空になります。

ローテーションされたコピーや圧縮されたコピーも含め、`logs` フォルダー全体を収集してください。ディスク イメージから解析する場合は、サーバーのフォルダーにある名前に `access` を含むファイルと、上記のいずれかの名前を持ち、先頭がアクセスログになっているその他のファイルがコピーされます。

日付付きのローテーションログ (`access.log-20261226.gz` など) も対象です。先頭のリクエストが読み取り範囲を超える場合、Juntei は先頭部分を確認し、解析時にレコード全体を検証します。

## 分析時の注意点 { #analyst-cautions }

- **クライアントのアドレスは接続元のアドレスです。** リバース プロキシやロード バランサーの背後では、転送元のアドレスを記録するようにサーバーを設定していない限り (mod_remoteip、Nginx の realip モジュール、Tomcat の `RemoteIpValve`)、プロキシのアドレスになります。転送元のアドレスは、どのクライアントでも送信できるヘッダーから取られます。
- **時刻はリクエストの時刻であり、書き込み時刻ではありません。** Apache と Tomcat はリクエストが届いた時刻を、Nginx はリクエストが終わった時刻を記録します。各行はリクエストが終わったときに書き込まれるため、時間のかかったリクエストの行が、後から届いたリクエストの行より後ろに、より早い時刻で現れることがあります。一連の流れを組み立てるときは、行の順ではなく `Timestamp` で並べ替えてください。
- **ユーザー名はクライアントが送信したものです。** `User` は HTTP 認証のユーザーです。ステータスが `401` の場合は、クライアントが試した名前であり、確認済みのアカウントではありません。
- **ログにはリクエストの本文がありません。** Web シェルへの POST でわかるのは、パスとクエリだけです。ファイルそのものと、サーバーのアカウントによるプロセス作成を調べてください。
- **ステータスとサイズは応答を表します。** `404` や `400` は、攻撃がページに届かなかったことを示すだけで、何も起きなかったことを示すわけではありません。`BytesSent` は、`common` と `combined` では本文のサイズ (本文がなければ `-`) で、形式が `%O` を記録する場合はヘッダーを含むサイズです。
- **エスケープはデコードされます。** サーバーは、引用符、バックスラッシュ、印字可能な ASCII ではないバイトをエスケープして書き込みます。Apache は `\"`、`\\`、`\xhh`、Nginx は `\xHH` (引用符は `\x22`)、Tomcat は `\"`、`\\`、`\uXXXX` です。Juntei はこれらをデコードします。エスケープされたバイトのうち UTF-8 を構成するものは文字になり、制御文字と UTF-8 ではないバイトは `\xhh` として書き込まれます。そのため、値の中の `\x41` は、クライアントが送信したテキストの場合も、デコードされたバイトの場合もあります。`Raw` には記録されたとおりの行が残ります。
- **バイナリのリクエスト行は HTTP ではありません。** `\x16\x03\x01...` のようなリクエスト行は、暗号化されていない HTTP ポートに送られた TLS ハンドシェイクで、スキャナーか設定を誤ったクライアントによるものです。
- **サーバー名はファイル名とフォルダー名から判断します。** サーバー名によって、どのサーバー固有の Sigma ルールが適用されるかが決まります。名前を変更されたログや移動されたログでは、`Server` を確認してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei は、出力ディレクトリに `WebAccessLogs-Requests` を書き込み、`--sigma` または `--sigma-rules` を指定した場合は `WebAccessLogs-SigmaAlerts` も書き込みます。既定の形式は CSV で、`-t` で JSON または JSONL を選べます。既存のテーブルを置き換えるには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。概要には、サーバーごとのログの数、リクエストの数、アクセスログの行ではない行の数と、スキャンした場合はルールとその一致の数が表示されます。

ログの 1 行が 1 つのレコードになり、ファイルはパス順に、行はファイル内の順に出力されます。サイトとクライアントの両方がホスト名の場合など、1 行だけでは行の先頭が仮想ホストかどうか判断できないときは、ファイルの先頭 64 行で判断します。アクセスログの行ではない行もレコードとして残ります。時刻は空になり、`Raw` に行が、`Problems` にその理由が入ります。サーバーがエスケープしなかった引用符を含むリクエストや、閉じ引用符のないユーザーエージェントなど、問題がありながら読み取れた行は、読み取れた内容を残し、何が問題だったかを示します。1 MiB を超える行は、読み取らずに報告します。破損した gzip ファイルでは破損箇所より前の行が残り、実行はエラーで終了します。

## Sigma ルール { #sigma-rules }

`--sigma` は、同梱の [Web サーバー ルール](https://github.com/Yamato-Security/iis-sigma-rules)のうち IIS 専用ではないもので、各リクエストをスキャンします。対象は、`service` のないルールと、service が `apache`、`nginx`、`tomcat` のいずれかで、そのサーバーのログに対するルールです。同梱ルールのうち 21 個 (検知ルール 20 個と相関ルール 1 個) が適用されます。内訳は、SigmaHQ の汎用 Web サーバー ルール (SQL インジェクション、クロスサイトスクリプティング、テンプレート インジェクション、パストラバーサル、Java と JNDI のペイロード、Web シェルと ReGeorg の文字列、Windows のパス、ソース コードと 8.3 形式の短いファイル名の探索、偵察ツールのユーザーエージェント、F5 iControl のエンドポイント) と、コミュニティの NemesIIS と IIS2Bleed のパスのルールです。Yamato Security の IIS パストラバーサル、強制ブラウジング、パスワード推測のルールなど、IIS サービス用のルールは除外されます。3 つのルールはアクセスログにない `sc-win32-status` を参照するため、ここでは一致することがなく、そのうちの 1 つをもとにした IIS2Bleed の相関ルールも検知しません。

各リクエストは、ルールが使う IIS W3C のフィールド名で照合されます。`c-ip`、`cs-username`、`cs-method`、`cs-uri-stem`、`cs-uri-query`、`cs-version`、`sc-status`、`sc-bytes` です。仮想ホストのある行では `s-sitename` と `s-port` が、combined 形式の行では `cs(Referer)` と `cs(User-Agent)` が加わります。記録された `-` は null 値として扱い、形式にないフィールドは存在しないものとして扱います。`parse-file iis` のデコード済み URI のビューも追加されるため、同じリクエストであれば、どちらのログでもルールは同じ値を参照します。`--sigma-rules` では独自のルールと相関ルールを追加できます。別のサーバー用のルールは適用されず、IIS 専用のルールはエラーになります。相関ルールは、コンピューター、サーバー、仮想ホスト、ポートごとに、仮想ホストがない場合はログのフォルダーごとにリクエストをまとめます。

`--rule-notices` は、`parse-file iis` と同様に、同梱ルールのクレジットとライセンス文を表示します。

`auto-parse` では 2 つのパーサーがカスタムルールのパスを共有します。カスタムルールがもう一方のサーバー種別だけを対象とする場合も、このパーサーは同梱のルールを適用します。

## 出力フィールド { #output-fields }

`WebAccessLogs-Requests`:

| フィールド | 解釈 |
|---|---|
| `Comp` | `--computer` で指定したコンピューター名 (`auto-parse` が設定します)。 |
| `Timestamp` | 記録された時刻を UTC に変換したもの (RFC 3339)。アクセスログの行ではない行の場合は空です。 |
| `TimeZoneOffset` | 記録されたとおりのサーバーの UTC オフセット (`+09:00` など)。 |
| `SourceFile`、`SourceLine` | ログ (入力ディレクトリからの相対パス) と、その中の行番号 (展開後)。 |
| `Server` | ファイル名またはフォルダー名から判断した `Apache`、`Nginx`、`Tomcat`。名前からわからない場合は空です。 |
| `Site` | 仮想ホスト (ポートを除く)。 |
| `ClientIP` | 記録されたとおりのクライアントのアドレスまたはホスト名。 |
| `Method`、`URIStem`、`URIQuery` | リクエスト行のメソッド、パス、クエリ (最初の `?` より後)。URL エンコードは記録されたとおりです。リクエスト行を分割できなかった場合は空です。 |
| `Status` | HTTP ステータス。 |
| `ServerPort` | 行の先頭の `name:port` にあるポート。 |
| `BytesSent` | 記録されたサイズ。`-` の場合は空です。 |
| `User`、`Ident` | HTTP 認証のユーザーと ident フィールド。 |
| `UserAgent`、`Referer` | combined 形式の行のヘッダー。 |
| `HTTPVersion` | `HTTP/1.1` などのプロトコル。HTTP/0.9 のリクエストでは空です。 |
| `RequestLine` | デコードしたリクエスト行全体。 |
| `LogFormat` | `common`、`combined`、`vhost_common`、`vhost_combined` のいずれか。 |
| `ExtraFields` | common または combined のフィールドの後にあるフィールド。デコードし、引用符を除いたものです。 |
| `Problems` | 行がアクセスログの行ではない理由、または読み取った行の問題点。省略しないでください。 |
| `Raw` | 記録されたとおりの行。 |

`WebAccessLogs-SigmaAlerts` には、ルールの一致ごとに 1 つのレコードが記録されます。リクエストの `Comp`、`Timestamp`、`TimeZoneOffset`、`SourceFile`、`SourceLine`、`Server`、`Site`、`ClientIP`、`Method`、`URIStem`、`URIQuery`、`Status` に続いて、`RuleTitle`、`RuleID`、`Level`、`RuleAuthor`、`RuleSource` が入ります。

JSON と JSONL は同じフィールドを保持します。`SourceLine` は数値、`ExtraFields` と `Problems` はリストで、空の値は `null` です。これらのフィールドにはどんなテキストでも入りうるため、CSV では `Problems` を `; ` で連結し、`ExtraFields` を JSON のリストとして書き込みます。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、テーブルを `NetworkActivity/WebAccessLogs-Requests.csv` と `NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。その `--sigma` と `--sigma-rules` オプションは、IIS ログに加えてこれらのログもスキャンします。`super-timeline` は、Sigma の一致をそれぞれリクエストの時刻で追加し、ルール名をタイムスタンプの種類とします。アクセスの多いサーバーでは数百万件のリクエストが記録されるため、リクエストそのものは `--include-web-requests` を指定した場合にだけ、`Apache HTTP request`、`Nginx HTTP request`、`Tomcat HTTP request` として追加されます。

## 調査戦略 { #investigation-strategy }

1. `--sigma` を指定して実行し、アラートから調査を始めます。アラートを `ClientIP` とルールでまとめ、最初のアラートの前後にそれらのアドレスから送られたすべてのリクエストを確認します。
2. アップロード用フォルダー内のスクリプト ファイルや見慣れないページへの成功したリクエスト (`200`) と、1 つのパスにクエリを毎回変えて繰り返し送られたリクエストを探します。どちらも Web シェルが使われている兆候です。
3. `Problems` と、HTTP ではないリクエスト行で絞り込みます。スキャナーやエクスプロイトは、サーバーが読み取れない行を送ることがよくあります。
4. 時刻を、Web ルートでのファイルの作成 (`$MFT` と USN ジャーナル) や、サーバーのアカウントが開始したプロセスと比較します。

## テストしたバージョン { #tested-versions }

テストには、Apache httpd 2.4.71、Nginx 1.30.6、Apache Tomcat 10.1.63 がこのテストのためにすべての既定の形式、Apache の `vhost_common`、Debian の `vhost_combined`、追加フィールドのある形式で書き込んだログ、plaso の公開 Apache テスト ログ、DFIR Artifact Museum の公開 Nginx ログ、そして合成ログを使用しています。合成ログは、まれな変種、破損した行、ローテーションされたコピーと圧縮されたコピー、アクセスログではないファイルを網羅しています。Python で別途作成した読み取り処理と plaso の期待値は Juntei と一致し、同じリクエストを IIS W3C ログとして書き出すと、`parse-file iis --sigma` で同じアラートが得られます。[パーサーの検証](../resources/validation.md) を参照してください。

## さらに詳しい情報 { #further-details }

- [IIS W3C ログと HTTPERR ログ](../commands/execution.md#parse-file-iis): IIS 向けの同じリクエストの列とルール
- [統合タイムライン](../commands/super-timeline.md): `--include-web-requests` によるリクエストの追加
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) と
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
