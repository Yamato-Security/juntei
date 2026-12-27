# AD CS 인증 기관 데이터베이스 { #ad-cs-certification-authority-database }

## 데이터베이스에 기록되는 내용 { #what-the-database-records }

Active Directory 인증서 서비스(AD CS) 인증 기관(CA)은 받은 모든 인증서 요청을 CA 이름을 딴 ESE 데이터베이스에 보관합니다. 누가 어떤 인증서를 요청했고 그 요청이 어떻게 처리되었는지는 다음 네 테이블에서 알 수 있습니다.

- `Requests`: 요청마다 한 행이 있습니다. 인증서의 대상 계정(`$RequesterName`), 요청을 제출한 계정(`$CallerName`), CA가 요청을 받은 시간과 처리한 시간, 처리 결과(발급, 보류, 거부, 실패, 해지), 상태 코드와 메시지, 해지 시간과 사유가 들어 있습니다.
- `Certificates`: 발급된 인증서와 CA가 따로 보관하는 그 필드의 사본(일련 번호, 유효 기간, 주체, 템플릿, 키 길이, SHA-1 해시)입니다.
- `RequestAttributes`: 요청과 함께 전달된 이름-값 쌍입니다. 템플릿, 요청한 컴퓨터, `SAN` 특성 등이 있습니다.
- `CertificateExtensions`: 인증서의 확장(발급되지 않은 요청이면 요청의 확장)과 각 확장을 누가 추가했는지(요청, 정책 모듈, 관리자)입니다.

Juntei는 나머지 세 테이블을 결합하여 요청마다 하나의 레코드를 기록합니다. 발급된 인증서를 디코딩하여 일련 번호, 유효 기간, 주체와 발급자, 주체 대체 이름(UPN, DNS 이름, 전자 메일 주소, URL 등), 확장 키 사용과 애플리케이션 정책, 템플릿, SID 확장(`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2)을 꺼냅니다. 요청이나 그 인증서가 요청자가 아닌 다른 ID를 지정하면 이를 메모로 남기고, 인증서로 클라이언트 인증을 할 수 있는지도 함께 표시합니다. ESC1 조사에서는 사용자가 도메인 관리자 이름으로 인증서를 발급받은 흔적을 찾습니다. 도메인 컨트롤러의 인증서 매핑 설정을 검토하고 실제 인증 기록과 대조하세요.

<span class="evidence-strength">가장 타당한 결론:</span> CA는 기록된 시간에 요청한 계정으로부터 요청을 받았고, 기록된 대로 발급, 거부 또는 실패로 처리했습니다. 발급된 인증서는 기록된 ID를 지정하며 기록된 용도로 사용할 수 있습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` 아래의 레지스트리 값 `DBDirectory`와 `DBLogDirectory`로 데이터베이스와 로그를 다른 폴더로 옮길 수 있습니다. 인증서 서비스는 실행되는 동안 데이터베이스를 계속 열어 둡니다. 포렌식 수집 도구를 사용하거나 볼륨 섀도 복사본에서 `CertLog` 폴더 전체를 수집하십시오. 또는 `certutil -backupDB`로 만든 백업을 사용하십시오. 이 백업에는 데이터베이스와 로그가 들어 있습니다.

!!! warning "더티 데이터베이스"
    실행 중인 CA에서 복사한 데이터베이스는 보통 더티 상태이며, 최신 요청과 변경 사항이 아직 트랜잭션 로그에만 있을 수 있습니다. Juntei는 데이터베이스 옆에 있는 로그를 어떤 파일도 변경하지 않고 메모리에서 재생하며, 재생했다는 사실을 표시합니다. `--no-log-replay`를 지정하면 데이터베이스를 수집된 그대로 읽습니다. [ESE 로그 재생](../commands/ese-recover.md)을 참조하십시오.

`-d`는 `CertLog` 아래의 `.edb` 파일을 확인하고 다른 위치의 CA 데이터베이스는 `Requests` 테이블로 식별합니다. 이전한 CA는 수집한 `SYSTEM` 하이브를 포함한 호스트 전체를 지정하세요. `auto-parse`는 동일한 호스트에서 수집한 드라이브의 `DBDirectory`, `DBLogDirectory`, `DBSystemDirectory`를 이용해 데이터베이스, 로그, 검사점을 찾습니다. 드라이브 하나만 지정하면 그 범위만 검색합니다. 이미지에 등록되지 않은 백업은 ESE 파일 앞부분 4 MiB를 검사합니다. 누락된 데이터베이스는 `-f`로 지정하세요.

## 분석 시 주의 사항 { #analyst-cautions }

- **메모는 단서일 뿐 결론이 아닙니다.** 웹 서버 인증서는 호스트 이름을 지정하고, 등록 에이전트는 다른 사용자를 위해 인증서를 요청하며, 이름이 바뀐 계정도 기존 인증서를 그대로 가지고 있습니다. 판단하기 전에 템플릿, 호출자, 요청 특성을 확인하십시오.
- **요청자와 호출자.** `Requester`는 인증서의 대상 계정이고, `Caller`는 요청을 제출한 계정입니다. 등록 에이전트가 다른 사용자를 대신하여 등록하면 둘이 달라집니다(ESC3는 이를 악용합니다).
- CA의 `UPN` 열(`$UPN`)과 인증서의 SAN을 비교합니다. 등록 전에 바꾼 이름을 CA가 기록할 수 있습니다. 클라이언트 인증서의 두 값이 일치해도 같은 계정으로 이전에 발급된 요청과 다르면 검토 메모가 표시됩니다. 요청자의 계정 이름과 다르면서 도메인 부분이 없거나 컴퓨터 계정, 기본 제공 Administrator 또는 이 CA에 인증서를 요청한 다른 계정을 가리키는 경우에도 메모가 표시됩니다. 전자 메일 형식의 UPN처럼 계정 이름과 다르기만 한 경우에는 메모가 표시되지 않습니다. 도메인 컨트롤러의 이벤트 [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136)에서 `userPrincipalName` 변경을 확인하세요. 데이터베이스만으로 ESC9 또는 ESC10을 확정할 수 없습니다.
- **SID는 데이터베이스 안에서만 비교합니다.** SID는 같은 데이터베이스에 있는 해당 계정 자신의 인증서를 통해서만 계정과 연결됩니다. 그런 인증서가 없으면 도메인의 기본 제공 Administrator 계정(RID 500)만 인식합니다.
- **거부되거나 실패한 요청은 무엇을 요청했는지 보여 줍니다.** 그 이름과 용도는 인증서가 아니라 `CertificateExtensions`의 행에서 가져옵니다(`ExtensionSource`가 `CertificateExtensions`입니다).
- **CA의 시계.** `SubmittedTime`, `ResolvedTime`, `RevokedTime`은 CA 기준의 UTC 시간입니다. `NotBefore`는 시계 차이를 고려하여 보통 제출 10분 전으로 설정됩니다. `RevocationEffectiveTime`은 인증서를 해지한 관리자가 정하는 값이며 과거 시점으로 설정할 수도 있습니다.
- 게시 기록만으로 도메인 컨트롤러가 목록을 확인했거나 로그온에 성공했다고 판단할 수 없습니다.
- **번호가 빠졌다고 삭제의 증거는 아닙니다.** 관리자는 행을 삭제할 수 있지만(`certutil -deleterow`), CA가 다시 시작된 뒤 ESE가 `RequestID`를 건너뛰기도 합니다. Windows 자체의 ESE로 작성한 Juntei의 합성 테스트 데이터베이스에도 이런 빈 번호가 있습니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
      --crl-output <FILE>   Also save certificate revocation lists in this format
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv --crl-output crls.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

기본 파일 형식은 CSV입니다. `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 그 밖의 경우 `-o`가 없으면 요약만 표시합니다. 요약에는 처리 결과별 요청 수, 디코딩된 인증서 수, ID 메모가 있는 요청 수, 인증서로 다른 ID의 클라이언트 인증을 할 수 있는 요청 수가 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

요청은 데이터베이스 경로와 `RequestID` 순으로 정렬합니다. 요청이 없는 인증서도 보존합니다. 누락과 디코딩 오류는 `Problems`와 로그에서 확인하세요.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `SubmittedTime` | CA가 요청을 받은 시간(`SubmittedWhen`, UTC)입니다. |
| `ResolvedTime` | CA가 요청을 발급, 거부 또는 실패로 처리한 시간(`ResolvedWhen`, UTC)입니다. 보류 대기열에서 발급된 요청이면 발급된 시간입니다. |
| `RevokedTime` | 해지가 기록된 시간(`RevokedWhen`, UTC)입니다. |
| `RevocationEffectiveTime` | 해지가 적용되기 시작하는 시간(`RevokedEffectiveWhen`, UTC)으로, 관리자가 설정한 값입니다. |
| `RequestID` | 데이터베이스 안에서 요청의 번호입니다. |
| `Disposition`, `DispositionValue` | 요청이 어떻게 처리되었는지와 저장된 숫자입니다([처리 결과](#dispositions) 참조). |
| `Requester` | 요청의 대상 계정입니다(`DOMAIN\user`, 컴퓨터 계정은 `$`로 끝남). |
| `Caller` | 요청을 제출한 계정입니다. |
| `RequestMachine` | `rmd` 특성에 있는 요청 컴퓨터의 DNS 이름 또는 `ccm`에 있는 그 이름입니다. |
| `Template` | 템플릿 이름입니다. `CertificateTemplate` 특성, 인증서의 템플릿 이름 확장, 또는 이름이 들어 있는 경우 CA의 `$CertificateTemplate`에서 가져옵니다. |
| `TemplateOID` | 버전 2 이상 템플릿의 개체 식별자입니다. |
| `SubjectDN` | CA가 기록한 인증서의 주체 또는 인증서에 들어 있는 주체입니다. |
| `RequestSubjectDN` | 요청이 요구한 주체입니다. |
| `UPN` | CA의 `$UPN`입니다(위의 주의 사항 참조). |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | 해당 종류의 주체 대체 이름입니다. |
| `SanSID` | 강력한 매핑 형식 `tag:microsoft.com,2022-09-14:sid:<SID>`의 SAN URL에 들어 있는 SID입니다. |
| `SanOther` | 그 밖의 주체 대체 이름입니다. `GUID={…}`(컴퓨터의 디렉터리 개체 GUID), `IP=`, `DirName=`, `RID=`, 그리고 그 밖의 이름에 대한 `<OID>=#<hex>`입니다. |
| `ExtensionSID` | SID 확장에 있는 SID로, Windows가 강력한 인증서 매핑에 사용합니다. |
| `ExtensionSource` | 이름, 용도, SID를 읽은 위치입니다. `Certificate`, 또는 인증서가 없는 요청이면 `CertificateExtensions`입니다. |
| `RequestedSAN` | 요청자가 보낸 그대로의 `SAN` 요청 특성(`upn=…&dns=…`)입니다. CA는 `EDITF_ATTRIBUTESUBJECTALTNAME2`가 설정된 경우에만 이 값을 사용합니다(ESC6). |
| `EnhancedKeyUsage`, `ApplicationPolicies` | 두 확장에 들어 있는 용도의 이름입니다(이름이 없는 개체 식별자는 그대로 유지). |
| `ClientAuthentication` | 인증서로 클라이언트를 인증할 수 있게 하는 용도입니다. `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication`, `Any Purpose` 중 하나이거나, 두 확장이 모두 없는 인증서이면 `No EKU (any purpose)`입니다. 디코딩된 인증서가 없으면 비어 있습니다. |
| `IdentityNotes` | 요청이나 그 인증서가 다른 ID를 지정한 경우의 메모입니다([ID 메모](#identity-notes) 참조). |
| `SerialNumber` | 인증서의 일련 번호(소문자 16진수)입니다. |
| `NotBefore`, `NotAfter` | 인증서의 유효 기간(UTC, 초 단위)입니다. |
| `CertificateHash` | 인증서의 SHA-1 해시(지문)입니다. |
| `KeyAlgorithm`, `KeyLength` | 공개 키의 알고리즘과 비트 단위 길이입니다. |
| `IssuerDN` | 인증서의 발급자입니다. |
| `RequestType`, `RequestTypeValue` | 요청 형식과 전달 방식(`PKCS10, Full Response`), 그리고 저장된 숫자입니다. |
| `RequestFlags`, `RequestFlagsValue` | 요청 플래그의 이름(`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` 등)과 저장된 숫자입니다. |
| `StatusCode`, `Status` | HRESULT로 나타낸 결과와 그 이름(`CERTSRV_E_TEMPLATE_DENIED`)입니다. |
| `DispositionMessage` | CA의 메시지입니다. 사유가 붙은 `Denied by Policy Module`이나 `Resubmitted by DOMAIN\admin` 등이 있습니다. |
| `RevocationReason`, `RevocationReasonValue` | 인증서가 해지된 사유(`Key compromise`, `Superseded`, `Certificate hold` 등)와 저장된 숫자입니다. 인증서가 해지되지 않았으면 비어 있습니다. |
| `RequestAttributes` | 모든 요청 특성을 `name=value` 형식으로 나타냅니다. |
| `Extensions` | 해당 요청에 대한 `CertificateExtensions`의 모든 행입니다. 개체 식별자, 이름, 추가한 쪽, 중요(critical) 여부와 사용 안 함 여부를 나타냅니다. |
| `SourceFile` | 데이터베이스로, 입력 디렉터리 기준의 상대 경로입니다. |
| `Problems` | 읽을 수 없었던 내용과, 인증서와 일치하지 않는 CA의 열입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 같은 순서로 들어 있습니다. 숫자는 숫자로 유지되고, 목록은 배열이며, 빈 값은 `null`입니다. CSV에서는 목록 항목을 `|`로 구분합니다.

## 처리 결과 { #dispositions }

| 값 | `Disposition` | 의미 |
|---:|---|---|
| 8 | `Active` | 처리 중 |
| 9 | `Pending` | 인증서 관리자가 발급하거나 거부하기를 기다리는 중 |
| 12 | `Foreign certificate` | 다른 CA에서 가져온 인증서 |
| 15 | `CA certificate` | CA 자신의 인증서 |
| 16 | `CA certificate chain` | CA 체인에 속한 인증서 |
| 17 | `KRA certificate` | 키 복구 에이전트 인증서 |
| 20 | `Issued` | 발급됨 |
| 21 | `Revoked` | 발급된 뒤 해지됨 |
| 30 | `Failed` | CA가 처리할 수 없었음(예: 요청에 템플릿이 지정되지 않음) |
| 31 | `Denied` | 정책 모듈 또는 인증서 관리자가 거부함 |

## ID 메모 { #identity-notes }

각 메모는 발견한 내용을 다음 순서로 알려 줍니다.

| 메모 | 조건 |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | 이 아래에 있는 여섯 메모(RID 500 메모까지) 중 하나가 있고 인증서로 클라이언트 인증을 할 수 있는 경우입니다(해당 용도가 나열됨). |
| `SAN UPN … does not match the requester …` | UPN의 사용자 부분이 요청한 계정의 이름이 아니고, UPN이 CA의 `$UPN`도 아닌 경우입니다. |
| `SAN DNS name … does not match the requesting computer …` | 컴퓨터가 자신의 것이 아닌 호스트 이름으로 인증서를 요청한 경우입니다(자신의 이름의 상위 도메인은 메모하지 않음). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | 사용자가 호스트를 지정한 클라이언트 인증 인증서를 요청한 경우입니다. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | SID 확장 또는 SAN URL의 SID가 다른 계정의 것임이, 데이터베이스에 있는 그 계정 자신의 인증서로 확인되는 경우입니다. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | 요청자 자신의 인증서에 다른 SID가 들어 있는 경우입니다. |
| `SID … is a domain's built-in Administrator account (RID 500)` | SID가 `-500`으로 끝나고, 요청자가 `Administrator`라는 이름의 계정이 아니며, 데이터베이스의 어떤 인증서로도 그 SID가 누구의 것인지 알 수 없는 경우입니다. |
| `SAN URL SID … differs from the SID extension …` | 인증서가 서로 다른 SID 두 개를 지정한 경우입니다. |
| `The SAN request attribute asked for … (…)` | `SAN` 특성이 요청자의 것이 아닌 UPN, DNS 이름 또는 SID URL을 요구한 경우이며, 발급된 인증서에 그 값이 들어 있는지도 표시합니다. |
| `Submitted by … on behalf of …` | 호출자가 요청자가 아닌 경우입니다. |
| `SAN UPN … matches the CA record …` | SAN과 CA가 기록한 UPN은 일치하지만 같은 계정의 이전 요청과 다르거나 계정 이름과 의심스러운 방식으로 다릅니다(위의 주의 사항 참조). 등록 전 UPN 변경을 확인하세요. |

## 인증서 해지 목록(CRL) { #crls }

`-o`와 함께 `--crl-output`을 지정하면 `CRLs` 테이블이 같은 형식의 별도 파일에 저장됩니다. 빈 목록을 포함해 목록당 한 행입니다. `auto-parse`는 `Accounts/CertLog-CRLs.csv` 또는 해당 JSON 파일에 저장합니다. `super-timeline`은 최초 게시와 시간이 다른 마지막 시도만 표시하며 예정 시각은 제외합니다.

| 필드 | 해석 |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | 발급자와 CA 키, 행, 파티션, 목록 번호, 종류 및 최소 기본 번호. |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | 유효 기간, 적용 시각과 전파 완료 예상 시각. |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | 최초 게시, 마지막 시도, 다음 게시 예정 시각. |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | 시도 횟수, 플래그와 원시 값, 상태 및 세부 정보. 상태가 0이면 CA가 성공을 보고했습니다. |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | 기록된 항목 수, 일련번호와 그중 목록에서 제거된 번호. |
| `SHA256`, `SourceFile`, `Problems` | 인코딩된 목록의 해시, 원본 데이터베이스 및 읽기 오류. |

기본 CRL과 해당 델타 CRL에서 일련번호를 확인하세요. 목록 제거(사유 8)는 보류 해제일 수 있습니다. CRL마다 처음 65,536개까지 표시하고 생략을 알립니다. 서명을 검증하지 않습니다. 긴 값은 행당 16 MiB까지 읽습니다. 큰 목록에 일련번호가 없으면 읽기 오류도 확인하세요.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `Accounts/CertLog.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. `-Z`는 `NotBefore`와 `NotAfter`를 포함한 모든 시간 필드를 변환합니다. `super-timeline`은 요청마다 최대 세 개의 이벤트를 만들며, 요청자를 사용자로, 첫 번째 SAN UPN(없으면 첫 번째 SAN DNS 이름, 그것도 없으면 주체)을 경로로 넣습니다.

| 필드 | 이벤트 |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed`, 또는 그 밖의 처리 결과이면 `AD CS certificate request resolved` |
| `RevokedTime` | `AD CS certificate revoked` |

유효 기간, 해지 적용 시간, ID 메모는 세부 정보에 남습니다.

## 조사 전략 { #investigation-strategy }

1. 요약에서 다른 ID의 클라이언트 인증 인증서 수를 먼저 확인하고, 해당 레코드의 `IdentityNotes`, `Template`, `RequestAttributes`를 읽습니다.
2. 의심스러운 인증서가 있으면 도메인 컨트롤러의 Security 로그에서 그 인증서를 사용한 Kerberos 인증(인증서 필드가 있는 이벤트 4768)과 Schannel 로그온을 검색하고, 다른 증거에서도 일련 번호와 지문을 찾습니다.
3. `SAN` 특성이나 등록자가 제공한 주체와 함께 사용된 템플릿과 그 템플릿을 요청한 계정을 확인하고, Active Directory에 있는 템플릿 설정과 비교합니다.
4. 등록 에이전트 활동을 찾으려면 `Caller`와 `Requester`를 비교하고, 인증서 관리자가 다시 제출한 요청을 찾으려면 `DispositionMessage`를 확인합니다.
5. 의심스러운 인증서가 해지되었는지(`RevokedTime`), 그리고 그 뒤에 해당 인증서를 나열한 CRL이 게시되었는지 확인합니다.

## 테스트한 버전 { #tested-versions }

테스트에는 fox-it/dissect.database의 테스트에 포함된 Windows Server 2019 CA의 공개 데이터베이스(ESC1 요청 세 개 포함)와, Windows 11 자체의 ESE로 같은 레이아웃에 따라 작성한 뒤 트랜잭션 로그와 함께 더티 상태로 둔 합성 데이터베이스를 사용합니다. 모든 요청의 모든 필드를 dissect.database와 Python의 `cryptography` 패키지로 읽은 결과와 비교했습니다. [파서 검증](../resources/validation.md#ad-cs-certification-authority-database)을 참조하십시오.

## 추가 정보 { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754, Windows 도메인 컨트롤러의 인증서 기반 인증 변경 사항](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [사용자 액세스 로깅 (UAL)](ual.md): CA 역할의 클라이언트(일별)
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
