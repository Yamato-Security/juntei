# 웹 액세스 로그 { #web-access-logs }

## 로그에 기록되는 내용 { #what-the-logs-record }

Apache httpd, Nginx, Apache Tomcat은 요청마다 한 행을 액세스 로그에 기록합니다. Windows에서는 XAMPP나 WampServer와 함께 설치되거나, Apache Lounge와 nginx.org의 빌드로 설치되거나, Tomcat을 포함한 Java 애플리케이션의 일부로 설치됩니다. 대부분의 설치 환경은 기본 형식을 그대로 사용하며, 이 형식들은 모두 Common Log Format의 변형입니다.

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common**(Apache와 Tomcat의 `common`): 클라이언트 주소, ident(거의 항상 `-`), HTTP 인증 사용자, 서버의 UTC 오프셋이 붙은 시간, 요청 행, 상태, 응답 본문의 크기입니다.
- **Combined**(세 서버 모두의 `combined`): Common과 같은 내용 뒤에 따옴표로 묶인 `Referer` 헤더와 `User-Agent` 헤더가 이어집니다.
- **가상 호스트**: Apache의 `vhost_common`과 Debian의 `vhost_combined`는 행 앞에 사이트 이름 또는 `name:port`를 붙입니다.
- **추가 필드**: 사용자 지정 형식이 이 필드들 뒤에 추가하는 모든 것입니다. 예를 들어 처리 시간, mod_logio의 바이트 수, Nginx의 Windows용 `nginx.conf`에 있는 `main` 형식이 추가하는 전달된 주소(`"$http_x_forwarded_for"`)가 있습니다.

<span class="evidence-strength">가장 타당한 결론:</span> 기록된 주소의 클라이언트가 기록된 시간에 기록된 요청 행을 서버로 보냈고, 서버는 기록된 상태와 크기로 응답했습니다. 요청 본문이나 애플리케이션이 그 요청을 어떻게 처리했는지는 로그에 나타나지 않습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

관리자는 로그를 다른 드라이브로 옮기거나 사이트 이름을 따서 이름을 붙이는 경우가 많으므로, Juntei는 액세스 로그를 내용으로 인식합니다. 디렉터리 입력과 `auto-parse`는 이름이 로그처럼 보이는 모든 파일의 처음 16KiB를 읽습니다. 대상은 `.log` 파일과 그 순환된 사본(`access.log.1`, `access.log.2.gz`), 또는 이름에 `access`가 들어 있고 확장자가 없거나 `.txt` 확장자이거나 순환 번호나 날짜가 붙은 파일(`access_log`, `ssl_access_log-20261226`, `localhost_access_log.2026-12-26.txt`)입니다. 처음 16행 중 적어도 한 행이 액세스 로그 행이고 절반 이상이 액세스 로그 행일 때만 파일을 읽으므로, 오류 로그, IIS 로그, 그 밖의 `.log` 파일은 건드리지 않습니다. gzip으로 압축된 사본도 같은 방식으로 읽습니다. 그 밖의 이름을 가진 로그에는 `-f`를 사용하십시오.

서버는 파일 이름(`nginx_access.log`, `tomcat_access.log`, Tomcat의 `<prefix>_access_log.<date>.txt`)이나, 파일 위의 네 단계 폴더 중 서버를 나타내는 가장 가까운 폴더(`xampp\apache`, `Apache24`, `nginx-1.30.6`, `Tomcat 10.1`, `apache-tomcat-10.1.63`, `wamp64`, `/var/log/nginx`, `/var/log/httpd`)에서 판단합니다. 다른 이름으로 다른 폴더에 있는 로그도 읽지만, `Server`는 비어 있습니다.

순환된 사본과 압축된 사본을 포함하여 `logs` 폴더 전체를 수집하십시오. 디스크 이미지를 처리할 때는 서버 폴더에서 이름에 `access`가 들어간 파일을 복사하고, 위에 나온 이름 중 하나를 가지며 시작 부분이 액세스 로그인 그 밖의 파일도 복사합니다.

Juntei는 `access.log-20261226.gz` 같은 날짜별 순환 로그도 확인합니다. 첫 요청이 표본 범위를 넘으면 앞부분을 확인한 뒤 파싱할 때 전체 레코드를 검증합니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **클라이언트 주소는 연결의 주소입니다.** 리버스 프록시나 로드 밸런서 뒤에서는, 서버가 전달된 주소를 기록하도록 설정되어 있지 않은 한(mod_remoteip, Nginx의 realip 모듈, Tomcat의 `RemoteIpValve`) 프록시의 주소가 됩니다. 전달된 주소는 어떤 클라이언트든 보낼 수 있는 헤더에서 가져온 값입니다.
- **시간은 쓰기 시간이 아니라 요청 시간입니다.** Apache와 Tomcat은 요청이 도착한 시간을, Nginx는 요청이 끝난 시간을 기록합니다. 각 행은 요청이 끝날 때 기록되므로, 오래 걸린 요청의 행이 더 이른 시간을 가진 채 나중에 온 요청들의 행 뒤에 나타날 수 있습니다. 순서를 재구성할 때는 행 순서가 아니라 `Timestamp`로 정렬하십시오.
- **사용자 이름은 클라이언트가 보낸 값입니다.** `User`는 HTTP 인증 사용자입니다. 상태가 `401`이면 클라이언트가 시도한 이름일 뿐, 확인된 계정이 아닙니다.
- **로그에는 요청 본문이 없습니다.** 웹 셸에 대한 POST에서는 경로와 쿼리만 보입니다. 파일 자체와 서버 계정에 의한 프로세스 생성을 찾아보십시오.
- **상태와 크기는 응답을 나타냅니다.** `404`나 `400`은 공격이 페이지에 도달하지 못했다는 뜻이지, 아무 일도 일어나지 않았다는 뜻이 아닙니다. `BytesSent`는 `common`과 `combined`에서는 본문 크기(본문이 없으면 `-`)이고, 형식이 `%O`를 기록하면 헤더를 포함한 크기입니다.
- **이스케이프는 디코딩됩니다.** 서버는 따옴표, 백슬래시, 출력 가능한 ASCII가 아닌 바이트를 이스케이프하여 기록합니다. Apache는 `\"`, `\\`, `\xhh`, Nginx는 `\xHH`(따옴표는 `\x22`), Tomcat은 `\"`, `\\`, `\uXXXX`를 씁니다. Juntei는 이를 디코딩합니다. 이스케이프된 바이트 중 UTF-8을 이루는 것은 문자가 되고, 제어 문자와 UTF-8이 아닌 바이트는 `\xhh`로 기록됩니다. 따라서 값 안의 `\x41`은 클라이언트가 보낸 텍스트일 수도 있고 디코딩된 바이트일 수도 있습니다. `Raw`에는 기록된 그대로의 행이 남습니다.
- **바이너리 요청 행은 HTTP가 아닙니다.** `\x16\x03\x01...` 같은 요청 행은 암호화되지 않은 HTTP 포트로 보낸 TLS 핸드셰이크로, 스캐너나 잘못 설정된 클라이언트에서 온 것입니다.
- **서버 이름은 파일 이름과 폴더 이름에서 나옵니다.** 서버 이름에 따라 어떤 서버별 Sigma 규칙이 적용될지 결정됩니다. 이름이 바뀌었거나 옮겨진 로그는 `Server`를 확인하십시오.

## Juntei로 파싱하기 { #parse-with-juntei }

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

Juntei는 출력 디렉터리에 `WebAccessLogs-Requests`를 기록하고, `--sigma` 또는 `--sigma-rules`를 지정하면 `WebAccessLogs-SigmaAlerts`도 기록합니다. 기본 형식은 CSV이며 `-t`로 JSON 또는 JSONL을 선택할 수 있습니다. 기존 테이블을 바꾸려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다. 요약에는 서버별 로그 수, 요청 수, 액세스 로그 행이 아닌 행의 수, 그리고 검사한 경우 규칙과 일치 수가 표시됩니다.

각 행은 레코드 하나가 되며, 파일은 경로 순서로, 행은 파일 안의 순서대로 기록됩니다. 사이트와 클라이언트가 모두 호스트 이름인 경우처럼 한 행만으로는 행이 가상 호스트로 시작하는지 알 수 없을 때는 파일의 처음 64행으로 판단합니다. 액세스 로그 행이 아닌 행도 레코드로 남습니다. 시간은 비어 있고, `Raw`에 행이, `Problems`에 그 이유가 들어갑니다. 서버가 이스케이프하지 않은 따옴표가 들어 있는 요청이나 닫는 따옴표가 없는 사용자 에이전트처럼 문제가 있지만 읽을 수 있는 행은 읽은 내용을 유지하고 무엇이 잘못되었는지 표시합니다. 1MiB보다 긴 행은 읽지 않고 보고합니다. 손상된 gzip 파일은 손상 지점 앞의 행을 유지하며, 실행은 오류로 끝납니다.

## Sigma 규칙 { #sigma-rules }

`--sigma`는 내장 [웹 서버 규칙](https://github.com/Yamato-Security/iis-sigma-rules) 중 IIS 전용이 아닌 규칙으로 각 요청을 검사합니다. 대상은 `service`가 없는 규칙과, service가 `apache`, `nginx`, `tomcat` 중 하나이고 그 서버의 로그에 해당하는 규칙입니다. 내장 규칙 중 21개(탐지 규칙 20개와 상관 규칙 1개)가 적용됩니다. SigmaHQ의 일반 웹 서버 규칙(SQL 삽입, 크로스 사이트 스크립팅, 템플릿 삽입, 경로 탐색 공격, Java 및 JNDI 페이로드, 웹 셸 및 ReGeorg 문자열, Windows 경로, 소스 코드 및 8.3 짧은 이름 탐색, 정찰 도구의 사용자 에이전트, F5 iControl 엔드포인트)과 커뮤니티의 NemesIIS 및 IIS2Bleed 경로 규칙입니다. Yamato Security의 IIS 경로 탐색, 강제 브라우징, 암호 추측 규칙처럼 IIS 서비스용 규칙은 제외됩니다. 세 규칙은 액세스 로그에 없는 `sc-win32-status`를 읽으므로 여기서는 일치하지 않으며, 그중 하나를 바탕으로 한 IIS2Bleed 상관 규칙도 경보를 생성하지 않습니다.

각 요청은 규칙이 사용하는 IIS W3C 필드 이름으로 대조됩니다. `c-ip`, `cs-username`, `cs-method`, `cs-uri-stem`, `cs-uri-query`, `cs-version`, `sc-status`, `sc-bytes`입니다. 가상 호스트가 있는 행은 `s-sitename`과 `s-port`를, combined 행은 `cs(Referer)`와 `cs(User-Agent)`를 더합니다. 기록된 `-`는 null 값이고, 형식에 없는 필드는 존재하지 않는 것으로 취급합니다. `parse-file iis`의 디코딩된 URI 보기도 추가되므로, 같은 요청이라면 어느 로그에서든 규칙은 같은 값을 봅니다. `--sigma-rules`로 직접 만든 규칙과 상관 규칙을 추가할 수 있습니다. 다른 서버용 규칙은 적용되지 않으며, IIS 전용 규칙은 오류가 됩니다. 상관 규칙은 컴퓨터, 서버, 가상 호스트, 포트별로 요청을 묶고, 가상 호스트가 없으면 로그 폴더별로 묶습니다.

`--rule-notices`는 `parse-file iis`와 마찬가지로 내장 규칙의 출처와 라이선스 문구를 출력합니다.

`auto-parse`에서는 두 파서가 사용자 지정 규칙 경로를 공유합니다. 사용자 지정 규칙이 다른 서버 유형에만 적용되어도 이 파서는 내장 규칙을 실행합니다.

## 출력 필드 { #output-fields }

`WebAccessLogs-Requests`:

| 필드 | 해석 |
|---|---|
| `Comp` | `--computer`로 지정한 컴퓨터 이름입니다(`auto-parse`가 설정). |
| `Timestamp` | 기록된 시간을 UTC로 변환한 값(RFC 3339)입니다. 액세스 로그 행이 아닌 행이면 비어 있습니다. |
| `TimeZoneOffset` | 기록된 그대로의 서버 UTC 오프셋입니다(예: `+09:00`). |
| `SourceFile`, `SourceLine` | 입력 디렉터리 기준의 상대 경로로 나타낸 로그와, 그 안의 행 번호(압축 해제 후)입니다. |
| `Server` | 파일 또는 폴더 이름으로 판단한 `Apache`, `Nginx` 또는 `Tomcat`입니다. 이름으로 알 수 없으면 비어 있습니다. |
| `Site` | 포트를 제외한 가상 호스트입니다. |
| `ClientIP` | 기록된 그대로의 클라이언트 주소 또는 호스트 이름입니다. |
| `Method`, `URIStem`, `URIQuery` | 요청 행의 메서드, 경로, 쿼리(첫 번째 `?` 뒤)이며, URL 인코딩은 기록된 그대로입니다. 요청 행을 나눌 수 없으면 비어 있습니다. |
| `Status` | HTTP 상태입니다. |
| `ServerPort` | 행 앞의 `name:port`에 있는 포트입니다. |
| `BytesSent` | 기록된 크기입니다. `-`이면 비어 있습니다. |
| `User`, `Ident` | HTTP 인증 사용자와 ident 필드입니다. |
| `UserAgent`, `Referer` | combined 행의 헤더입니다. |
| `HTTPVersion` | `HTTP/1.1` 같은 프로토콜입니다. HTTP/0.9 요청이면 비어 있습니다. |
| `RequestLine` | 디코딩한 요청 행 전체입니다. |
| `LogFormat` | `common`, `combined`, `vhost_common` 또는 `vhost_combined`입니다. |
| `ExtraFields` | common 또는 combined 필드 뒤에 있는 필드로, 디코딩하고 따옴표를 뺀 값입니다. |
| `Problems` | 행이 액세스 로그 행이 아닌 이유, 또는 읽은 행에서 잘못된 점입니다. 숨기지 마십시오. |
| `Raw` | 기록된 그대로의 행입니다. |

`WebAccessLogs-SigmaAlerts`에는 규칙 일치마다 레코드가 하나씩 있습니다. 요청의 `Comp`, `Timestamp`, `TimeZoneOffset`, `SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`, `URIQuery`, `Status` 뒤에 `RuleTitle`, `RuleID`, `Level`, `RuleAuthor`, `RuleSource`가 이어집니다.

JSON과 JSONL에는 같은 필드가 있습니다. `SourceLine`은 숫자, `ExtraFields`와 `Problems`는 목록이며, 빈 값은 `null`입니다. 이 필드에는 어떤 텍스트든 들어갈 수 있으므로, CSV에서는 `Problems`를 `; `로 연결하고 `ExtraFields`를 JSON 목록으로 기록합니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 테이블을 `NetworkActivity/WebAccessLogs-Requests.csv`와 `NetworkActivity/WebAccessLogs-SigmaAlerts.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. 그 `--sigma`와 `--sigma-rules` 옵션은 IIS 로그와 함께 이 로그들도 검사합니다. `super-timeline`은 각 Sigma 일치를 그 요청 시간에 추가하며, 규칙 제목이 타임스탬프 유형이 됩니다. 요청이 많은 서버는 수백만 건의 요청을 기록하므로, 요청 자체는 `--include-web-requests`를 지정한 경우에만 `Apache HTTP request`, `Nginx HTTP request` 또는 `Tomcat HTTP request`로 추가됩니다.

## 조사 전략 { #investigation-strategy }

1. `--sigma`로 실행하고 경보부터 살펴보십시오. 경보를 `ClientIP`와 규칙별로 묶은 다음, 첫 경보 전후에 그 주소들에서 온 모든 요청을 읽으십시오.
2. 업로드 폴더의 스크립트 파일이나 낯선 페이지에 대한 성공한 요청(`200`)과, 매번 다른 쿼리로 한 경로에 반복해서 보낸 요청을 찾으십시오. 웹 셸이 사용되고 있다는 징후입니다.
3. `Problems`와 HTTP가 아닌 요청 행으로 필터링하십시오. 스캐너와 익스플로잇은 서버가 읽을 수 없는 행을 자주 보냅니다.
4. 시간을 웹 루트의 파일 생성(`$MFT` 및 USN 저널)과 서버 계정이 시작한 프로세스와 비교하십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 Apache httpd 2.4.71, Nginx 1.30.6, Apache Tomcat 10.1.63이 이 테스트를 위해 모든 기본 형식, Apache의 `vhost_common`, Debian의 `vhost_combined`, 추가 필드가 있는 형식으로 기록한 로그, plaso의 공개 Apache 테스트 로그, DFIR Artifact Museum의 공개 Nginx 로그, 그리고 드문 변형, 손상된 행, 순환되었거나 압축된 사본, 액세스 로그가 아닌 파일을 담은 합성 로그를 사용합니다. Python으로 따로 작성한 독립적인 판독기와 plaso의 예상 값은 Juntei와 일치하며, 같은 요청을 IIS W3C 로그로 기록하면 `parse-file iis --sigma`에서 같은 경보가 생성됩니다. [파서 검증](../resources/validation.md)을 참조하십시오.

## 추가 정보 { #further-details }

- [IIS W3C 및 HTTPERR 로그](../commands/execution.md#parse-file-iis): IIS를 위한 같은 요청 열과 규칙
- [슈퍼 타임라인](../commands/super-timeline.md): `--include-web-requests`로 요청 추가하기
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) 및
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
