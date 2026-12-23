# CryptnetUrlCache { #cryptneturlcache }

## 캐시에 기록되는 내용 { #what-the-cache-records }

CryptoAPI는 URL로 다운로드한 항목을 디스크에 캐시합니다. 인증서 해지 목록(CRL), OCSP 응답, 발급자 인증서,
Windows Update의 인증서 신뢰 목록이 여기에 해당하며, 캐시는 계정마다 따로 있습니다. `certutil -urlcache`도
같은 캐시를 사용합니다. 따라서 공격자가 `certutil -urlcache -f <URL> <file>`로 다운로드한 파일은 저장된 경로뿐
아니라 이 캐시에도 출처 URL과 함께 남습니다.

각 엔트리는 이름이 같은 파일 두 개로 이루어집니다.

- **`MetaData\<name>`**: 116바이트 헤더 뒤에 URL과 서버의 ETag가 UTF-16LE로 이어집니다. 헤더에는 마지막 동기화
  시간, 콘텐츠 크기, 그리고 Microsoft가 `wincrypt.h`에 문서화한 구조체 세 개가 들어 있습니다.
  `CRYPTNET_URL_CACHE_PRE_FETCH_INFO`(개체 유형, 사전 가져오기(pre-fetch) 상태, CRL 또는 OCSP 응답의
  this-update 및 next-update 시간), `CRYPTNET_URL_CACHE_FLUSH_INFO`(엔트리를 제거할 수 있는 시점),
  `CRYPTNET_URL_CACHE_RESPONSE_INFO`(HTTP Last-Modified 시간, max-age, ETag)입니다.
- **`Content\<name>`**: 다운로드한 바이트가 변경 없이 그대로 들어 있습니다.

파일 이름은 UTF-16LE로 인코딩한 URL의 MD5를 대문자로 나타낸 것입니다. OCSP 응답의 파일 이름에는 앞에 해시가
하나 더 붙어 `<hash>_<MD5 of the URL>` 형식이 됩니다.

<span class="evidence-strength">가장 타당한 결론:</span> 해당 캐시의 계정으로 실행된 프로세스가 마지막 동기화
시간에 그 URL을 다운로드했거나, 캐시된 사본이 최신인지 확인했습니다. Content 파일은 서버가 반환한 내용입니다.
캐시에는 어떤 프로그램이 요청했는지 기록되지 않습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

`Packages` 경로는 Microsoft Store 앱이나 기본 제공 앱이 사용하는 앱 컨테이너의 캐시입니다. 모든 캐시에서 두
하위 폴더를 모두 수집하십시오. MetaData 파일만 있으면 URL과 시간은 알 수 있지만 다운로드한 콘텐츠는 알 수
없습니다. 디렉터리 입력과 `auto-parse`는 모든 `CryptnetUrlCache` 폴더를 찾으며, 다른 이름으로 복사된 폴더도
`MetaData` 또는 `Content` 하위 폴더가 있으면 읽습니다. Kumade는 SYSTEM과 서비스 계정을 포함한 모든 프로필의
`AppData\LocalLow` 캐시를 기본으로 수집합니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **대부분의 엔트리는 Windows 자체의 인증서 확인입니다.** CRL, OCSP 응답, 발급자 인증서, 그리고
  `ctldl.windowsupdate.com`에서 받은 신뢰 목록 CAB은 어느 컴퓨터에나 있습니다. 콘텐츠가 인증서 데이터가 아닌
  다운로드부터 살펴보십시오. 요약에 이러한 다운로드가 나열됩니다. ASN.1(DER), PEM, 빈 콘텐츠, 그리고 신뢰 목록
  개체 유형의 CAB을 제외한 모든 항목이 해당합니다.
- **마지막 동기화만 보관됩니다.** 같은 URL을 다시 다운로드하면 엔트리가 교체되므로, 마지막 동기화 시간은 첫
  다운로드가 아니라 가장 최근의 다운로드 또는 재검증 시간입니다. 쿼리 문자열이 다르면 다른 URL이므로 엔트리도
  따로 생깁니다.
- **계정은 캐시의 계정일 뿐, 사용자의 행위를 나타내지 않습니다.** 사용자가 실행한 `certutil`은 그 사용자의
  캐시에 기록합니다. 서비스나 예약된 작업 등에서 SYSTEM으로 실행되면 `systemprofile`에 기록합니다.
  LocalService 또는 NetworkService로 실행되는 서비스는 각자의 캐시에 기록합니다. Juntei는 계정을 `Profile`에,
  앱 컨테이너의 패키지를 `Package`에 기록합니다.
- **엔트리는 삭제될 수 있습니다.** `certutil -urlcache <URL> delete`는 엔트리 하나를,
  `certutil -urlcache * delete`는 모든 엔트리를 제거합니다. Windows는 콘텐츠가 비어 있더라도 모든 엔트리의
  Content 파일을 기록합니다. 따라서 Content 파일이 없는 MetaData 파일은 나중에 콘텐츠가 제거되었다는
  뜻입니다(수동으로 삭제했거나 바이러스 백신이 격리한 경우). Juntei는 이러한 엔트리를 유지하고 `Problems`에 그
  사실을 표시합니다. MetaData 파일이 없는 Content 파일도 해시와 함께 보고합니다.
- **서버의 시간은 서버에 있는 파일에 관한 것입니다.** `LastModified`, ETag, `ThisUpdate`, `NextUpdate`,
  `PublishTime`은 서버나 다운로드한 개체에서 나온 값입니다. 다른 곳에 호스팅된 같은 페이로드를 연결하는 단서는
  될 수 있지만, 컴퓨터에서 일어난 활동은 아닙니다.
- **시간은 UTC입니다.** 모든 시간은 UTC 기준의 FILETIME입니다.
- **파일 이름이 URL의 MD5가 아니면** 파일 이름이 바뀌었거나 CryptoAPI가 아닌 다른 무언가가 파일을 넣었다는
  뜻입니다. 이 경우 `NameMatchesURL`은 `false`이며 `Problems`에 그 사실이 표시됩니다.

## Juntei로 파싱하기 { #parse-with-juntei }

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

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를
stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 계정별로 집계한 캐시와 엔트리 수, 개체
유형과 콘텐츠 종류, 인증서 데이터가 아닌 다운로드, 그리고 Content 파일이 없는 엔트리가 표시됩니다. 기존 출력을
덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 엔트리마다 레코드를 하나씩, 캐시별로 경로 순서에 따라 기록하고 캐시 안에서는 파일 이름 순서로
기록합니다. `-f`를 사용하면 Content 파일을 MetaData 폴더 옆의 `Content` 폴더에서 읽습니다. 손상이 있어도
실행은 중단되지 않습니다. 헤더보다 짧은 MetaData 파일, 파일 끝을 넘어가는 URL이나 ETag, 레이아웃이 다른 헤더는
읽을 수 있는 부분을 유지하며, `Problems`에 무엇이 잘못되었는지 표시됩니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `LastSyncTime` | Windows가 마지막으로 URL을 다운로드했거나 캐시된 사본을 확인한 시간(UTC, RFC 3339)입니다. MetaData 파일이 없는 Content 파일이면 비어 있습니다. |
| `URL` | 쿼리 문자열을 포함하여 요청된 그대로의 URL입니다. |
| `Host` | URL의 호스트 이름 또는 주소입니다. |
| `Profile` | 캐시의 계정으로, `Users` 또는 `ServiceProfiles` 아래의 폴더 이름, `SYSTEM` 또는 `SYSTEM (SysWOW64)`입니다. 경로에서 계정을 알 수 없으면 비어 있습니다. |
| `Package` | `Packages\<package>\AC` 아래에 있는 캐시의 경우 앱 컨테이너의 패키지입니다. |
| `ObjectType` | `None`(`certutil -urlcache`로 받은 것 같은 일반 다운로드), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` 또는 `PinRulesCab`(Windows Update의 신뢰 목록), 또는 `Unknown (n)`입니다. |
| `ContentKind` | Content 파일의 첫 바이트로 판별한 종류로, `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1`(파일 크기와 같은 DER 구조 하나), `Text`, `Data` 또는 `Empty`입니다. Content 파일이 없으면 비어 있습니다. |
| `ContentSize` | MetaData 파일에 기록된 콘텐츠 크기이며, MetaData 파일이 없으면 Content 파일의 크기입니다. |
| `MD5`, `SHA1`, `SHA256` | Content 파일의 해시입니다. |
| `ETag` | 서버가 보낸 그대로의 ETag로, 따옴표를 포함합니다. |
| `LastModified` | 서버의 `Last-Modified` 헤더(UTC)입니다. |
| `MaxAge` | 서버의 `Cache-Control: max-age`(초 단위)입니다. |
| `ResponseType` | `HTTP`이며, HTTP 응답 정보가 보관되지 않았으면 `None`입니다. |
| `ResponseFlags` | 캐시된 사본을 서버와 대조해 확인했으면 `Validated`이며, 그 밖의 플래그는 16진수로 표시합니다. |
| `ThisUpdate`, `NextUpdate` | CRL, OCSP 응답 또는 신뢰 목록의 this-update 및 next-update 시간(UTC)입니다. |
| `PublishTime` | 신뢰 목록의 게시 시간(UTC)입니다. |
| `PreFetchStatus` | Windows가 백그라운드에서 CRL, OCSP 응답 또는 신뢰 목록을 갱신한 상태로, `Pending`, `OCSP offline`(오류 4304), `Unchanged`(오류 4350), `Invalid content`(오류 13) 또는 `Error n`입니다. 일반 다운로드이면 비어 있습니다. |
| `ExpireTime` | Windows가 엔트리를 제거할 수 있는 시간(UTC)입니다. |
| `FlushExemptSeconds` | `Default`(`CryptnetDefaultFlushExemptSeconds` 레지스트리 값으로, 변경하지 않았다면 28일), `Disabled`(제거되지 않음) 또는 초 단위의 숫자입니다. |
| `ProxyID` | Windows가 응답의 `Via`, ETag, `Last-Modified` 헤더로 계산한 MD5 해시의 일부를 16진수로 나타낸 것입니다. 0이면 비어 있습니다. |
| `NameMatchesURL` | 파일 이름(앞에 `<hash>_`가 있으면 그 뒷부분)이 URL의 MD5와 일치하는지 여부입니다. |
| `SourceFile` | MetaData 파일로, 입력 디렉터리 기준의 상대 경로입니다. |
| `ContentFile` | Content 파일로, 입력 디렉터리 기준의 상대 경로입니다. |
| `Problems` | 없거나 손상된 파일, 일치하지 않는 크기나 이름, 또는 유효한 UTF-16이 아닌 텍스트입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 있습니다. `ContentSize`와 `MaxAge`는 숫자, `NameMatchesURL`은 부울,
`Problems`는 목록이며, 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `NetworkActivity/CryptnetUrlCache.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된
`-j` 타임라인에 추가합니다. `super-timeline`은 엔트리마다 `LastSyncTime`으로
`CryptnetUrlCache download or revalidation` 이벤트를 하나씩 만들며, URL을 경로로, 캐시의 계정을 사용자로
사용합니다. 서버의 시간은 세부 정보에 남습니다.

## 조사 전략 { #investigation-strategy }

1. 요약에 나열된 인증서 데이터가 아닌 다운로드를 읽으십시오. URL로 가져온 실행 파일, 스크립트, 압축 파일,
   문서가 여기에 해당합니다.
2. IP 주소나 낯선 호스트에서 받은 일반 다운로드(`ObjectType` `None`)와 SYSTEM 및 서비스 계정 캐시의 엔트리를
   찾으십시오.
3. 위협 인텔리전스와 디스크에서 해시를 검색하십시오. 저장된 사본은 이름이 바뀌었거나 삭제되었더라도 캐시에는
   여전히 남아 있을 수 있습니다.
4. 마지막 동기화 시간을 `certutil.exe`의 프로세스 생성 이벤트(Security 4688 또는 Sysmon 1) 및 Prefetch와
   비교하고, Content 파일이 없는 엔트리를 확인하십시오.

## 테스트한 버전 { #tested-versions }

CryptnetUrlCache 파일이 들어 있는 공개 컬렉션이 없으므로, 테스트에는 Windows가 사용하는 레이아웃으로 작성한
합성 캐시를 사용합니다. 사용자, 앱 컨테이너, SYSTEM, NetworkService 캐시, `certutil` 방식의 다운로드, CRL,
OCSP 응답, 신뢰 목록 CAB, Content 파일이 없는 엔트리, MetaData 파일이 없는 Content 파일, 손상된 MetaData
파일이 포함됩니다. AbdulRhman Alfaifi의 CryptnetURLCacheParser도 이 캐시에서 같은 URL, 시간, 크기, ETag,
MD5를 읽습니다. 레이아웃은 공개되지 않은 실제 캐시와도 대조했습니다.

## 추가 정보 { #further-details }

- [네트워크](networks.md): 네트워크 프로필과 인터페이스
- [Prefetch](prefetch.md): `certutil.exe`가 실행된 시간
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
