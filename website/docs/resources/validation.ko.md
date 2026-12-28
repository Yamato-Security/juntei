# 파서 검증 { #parser-validation }

Juntei가 유지 관리하는 파서 크레이트는 공개 증거와 독립적인 구현을 대상으로 테스트됩니다. 이러한 비교는 회귀와
해석 차이를 발견하는 데 도움이 되지만, 어떤 파서도 무오류로 만들지는 않습니다. 원본 증거를 보존하고, 각
레코드의 문제 또는 손상 필드를 검토하며, 중대한 발견 사항은 다른 아티팩트나 구현으로 검증하십시오.

아래 내용은 이전에 Juntei의 메인 README에 있던 검증 정보를 보존한 것입니다. 최신 테스트 픽스처와 구현 세부
사항은 링크된 파서 저장소를 참조하십시오.

## Amcache { #amcache }

Juntei는 Security Ronin의 [amcache-forensic](https://github.com/SecurityRonin/amcache-forensic)을 Apache-2.0
라이선스로 포크한 [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser)를 사용합니다. 그
[출력 문서](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)는 모든 실행 파일, 장치,
발견 사항, 요약 필드를 정의합니다.

## BITS 작업 { #bits-jobs }

`parse-ese bits`는 [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)의 ESE 리더로 `qmgr.db`를
읽고, 작업 레코드와 파일 레코드는 직접 디코딩합니다. Microsoft는 이 레코드를 문서화하지 않았습니다. 공개된 대기열이
없었으므로, 테스트에는 실습용 컴퓨터에서 테스트 목적으로 만든 작업 16개가 들어 있는 실제 Windows 11(빌드 26300)
대기열을 민감한 정보를 제거한 뒤 사용합니다. 이 작업들에 대해, 복사한 대기열을 BITS가 불러온 직후 Windows가 보고한
내용(`Get-BitsTransfer -AllUsers` 및 `bitsadmin /info /verbose`)과 568개의 값이 일치했습니다. 대상은 이름, 설명,
유형, 상태, 우선순위, 소유자와 그 무결성 수준, 알림 명령줄과 플래그, 작업의 세 가지 시간, 프록시, ACL 플래그, 오류,
재시도 설정, 전송 정책, HTTP 메서드, 회신 파일, 그리고 각 파일의 URL, 로컬 경로, 크기, 전송된 바이트 수입니다.
Fox-IT의 `dissect.esedb`로 행을 읽는 독립적인 Python 디코딩에서도 카빙한 레코드를 포함해 같은 58개 레코드가 나왔고,
2,552개의 값이 모두 일치했습니다. Mandiant의 [BitsParser](https://github.com/fireeye/BitsParser)는 그 레이아웃이
다루는 범위에서 같은 이름, 설명, 상태, 우선순위, 소유자, 알림 명령, 생성 시간, 경로, URL, 크기를 읽었습니다. 다만
업로드 작업과 업로드 파일은 읽지 않으며, 오류가 있는 작업의 시간도 읽지 않습니다. 또한 BitsParser의
`ModifiedTime`은 작업에 저장된 다른 시간이며, Windows가 보고하는 수정 시간이 아닙니다.

Windows 자체의 ESE로 만든 더티 대기열(커밋된 변경, 삭제, 열린 상태의 트랜잭션 포함)은 Windows의 `esentutl /r`이
복구하는 것과 같은 방식으로 로그를 재생해 읽으며, 같은 작업 15개와 파일 18개가 나옵니다. 로그에서 민감한 정보를
제거할 수 없어 공개하지 않은 실제 더티 사본에서도 Windows가 복구한 결과와 같은 행이 나왔습니다. ANSSI의
[bits_parser](https://github.com/ANSSI-FR/bits_parser)는 Windows Vista부터 8.1까지의 `qmgr0.dat` 및
`qmgr1.dat` 대기열을 읽지만, Juntei는 아직 이를 읽지 않습니다. 같은 수준으로 리더를 검증할 수 있는 공개 샘플이
없었기 때문입니다.

## AD CS 인증 기관 데이터베이스 { #ad-cs-certification-authority-database }

`parse-ese certlog`는 [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)의 ESE 리더로 CA
데이터베이스를 읽고, 인증서는 DER 인코딩을 읽는 자체 리더로 디코딩합니다. 이 결과를 독립적인 판독 결과와
비교했습니다. 독립 판독에서는 행을 `dissect.database`의 ESE 리더로, 인증서와 Microsoft 확장을 Python의
`cryptography` 패키지와 `pyasn1`로 읽었으며, 이름, 코드, ID 메모는 문서화된 규칙에 따라 도출했습니다.
dissect.database 테스트에 포함된 Windows Server 2019 CA의 공개 데이터베이스에서는 요청 11개의 필드 528개가 모두
일치했습니다. Windows 11 자체의 ESE로 같은 레이아웃에 따라 작성한 합성 데이터베이스는 트랜잭션 로그와 함께
더티 상태로 두었습니다. Juntei가 메모리에서 재생한 결과는 `esentutl /r`로 복구한 사본과 같은 레코드 16개였고,
필드 768개가 모두 그 사본의 독립적인 판독 결과와 일치했습니다(dissect.database가 Windows 11 ESE의 LZ4 압축을
읽을 수 있도록 `dissect.util`의 디코더를 사용했습니다). CA가 저장한 일련 번호, 해시, 유효 기간은 두
데이터베이스 모두에서 인증서와 일치했습니다.

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache`는 Microsoft가 `wincrypt.h`에 문서화한 구조체에 따라 파일을 직접 읽습니다. 이
파일이 들어 있는 공개 컬렉션이 없으므로 테스트에는 합성 캐시를 사용합니다. AbdulRhman Alfaifi의
[CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)는 읽을 수 있는 모든
엔트리에서 같은 URL, 마지막 동기화 시간, Last-Modified 시간, 콘텐츠 크기, ETag, Content MD5를 읽습니다.
레이아웃은 공개되지 않은 실제 캐시와도 대조했습니다.

## DPAPI { #dpapi }

`parse-dpapi`는 파일을 직접 읽고 암호 연산도 직접 수행합니다. 해시와 암호화에는 RustCrypto의 크레이트를, 도메인 백업 키의 RSA 단계에는 `num-bigint`를 사용합니다(`rsa` 크레이트는 해결되지 않은 타이밍 권고 RUSTSEC-2023-0071 때문에 사용하지 않았습니다). 모든 비밀 정보를 Fortra의 impacket 0.13.1과 비교했습니다. 마스터 키, CREDHIST, 자격 증명, 볼트, Wi-Fi 키는 impacket의 `dpapi` 모듈과, `SYSTEM`과 `SECURITY` 하이브에서 얻는 `DPAPI_SYSTEM`은 `secretsdump`와 비교했으며, 앱 바인딩 브라우저 키의 단계(AES-GCM과 ChaCha20-Poly1305)는 pycryptodome으로 따로 처리했습니다. 비교할 때 impacket을 실행했을 뿐이며, 그 코드는 Juntei에 전혀 포함되어 있지 않습니다.

| 테스트 파일 | 키 자료 | 비교한 비밀 정보 | 차이 |
|---|---|---:|---:|
| 합성 수집 데이터(`synthetic/C`) | 로컬 암호, NT 해시 두 개, 하이브에서 얻은 `DPAPI_SYSTEM` | 29개와 `DPAPI_SYSTEM` 값 두 개 | 0 |
| 합성 도메인 계정(`synthetic/C/Users`) | 도메인 백업 키(`.pvk`) | 3 | 0 |
| 암호를 변경한 뒤의 Windows 11 26H2 계정(`lab/after`) | 새 암호와 CREDHIST 체인 | 15 | 0 |
| 변경 전의 같은 계정(`lab/before`) | 이전 암호 | 1 | 0 |

합성 데이터의 비밀 정보는 평문으로 저장된 Wi-Fi 키 하나를 제외한 수집 데이터의 모든 비밀 정보입니다. 여기에는 Windows Vista 방식의 HMAC-SHA-1 및 3DES 마스터 키, CREDHIST를 통해서만 열리는 키, 도메인 계정의 두 가지 NT 해시 형식, 그리고 현재와 이전 `DPAPI_SYSTEM`으로 보호된 컴퓨터 키와 SYSTEM 사용자 키가 포함됩니다. 랩 컴퓨터에서는 그 컴퓨터 자체의 `SYSTEM`과 `SECURITY` 하이브 및 컴퓨터 키로 실행하여 다음 항목도 열었습니다. Windows가 그 계정을 위해 저장한 예약된 작업 자격 증명, 컴퓨터 키로 보호된 Wi-Fi 키, 그리고 테스트용으로 만든 내용(플래그 1, 2, 3과 일반 키)을 Windows가 SYSTEM으로 한 번, 해당 계정으로 한 번, 두 겹의 DPAPI 계층으로 감싸 기록한 앱 바인딩 브라우저 키입니다. impacket도 같은 비밀 정보 24개를 얻었습니다. 이 파일에는 컴퓨터의 키가 들어 있으므로 공개하지 않습니다. Juntei의 테스트는 `--reveal`을 지정하지 않으면 어떤 비밀 정보도 CSV, JSON, JSONL 출력, 요약, 로그 또는 슈퍼 타임라인에 나타나지 않는지, 그리고 손상되거나 중간에 잘린 파일을 실행을 멈추지 않고 보고하는지도 확인합니다. 자세한 내용과 체크섬은 `test_files/dpapi/README.md`에 있습니다.

## 마스터 파일 테이블 { #master-file-table }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)의 mft 크레이트는 Omer Ben-Amram의
[mft](https://github.com/omerbenamram/mft) 크레이트를 유지 관리하는 포크입니다. 크레이트의 샘플, NIST 해킹
사례, DFIR Artifact Museum의 파일 6개, 총 8개의 `$MFT` 파일에 걸쳐 1,048,733개의 CSV 행과 열이 참조 파서와
순서대로 일치했습니다. 비교는 기본 출력, `--all-times`, `--short-names`, `--cutoff`를 대상으로 했으며,
타임스탬프 표시 방식은 의도적인 차이였습니다.

## NTFS 트랜잭션 로그 ($LogFile) { #ntfs-transaction-log-logfile }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)의 logfile 크레이트는
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog)를 기반으로 유지 관리됩니다. 그 검증은 DFIR Artifact
Museum의 완전한 로그 6개, 공개된 버전 1.1 및 2.0 픽스처, 디코딩된 재실행/실행 취소(redo/undo) 메타데이터,
그리고 독립적으로 파싱한 NTFS 데이터와 비교한 저널 쓰기를 다룹니다. 상세한 커버리지와 알려진 차이는 파서
저장소를 참조하십시오.

Juntei는 공개 go-ntfs 테스트 볼륨(2,129개 레코드)에서 모든 CSV 필드를 JSON 및 JSONL과 비교하고, 분리된
재실행/실행 취소 데이터와 원시 페이로드 길이를 검증하며, 손상된 로그를 테스트하고, 증거 덮어쓰기를 거부하며,
현재 MFT 경로가 재사용된 레코드 번호를 따라가지 않도록 하는 CLI 테스트를 추가합니다. 회귀 테스트 케이스는
영향을 받은 MFT 레코드와 그 쓰기에 사용된 열린 속성을 구별하고, 평면 디렉터리 항목/데이터 속성 메타데이터를
확인하며, 볼륨 간 MFT 짝짓기를 방지합니다. 다중 볼륨 `auto-parse` 테스트는 별도의 CSV 파일과 출처 정보를 갖춘
단일 JSONL 파일을 다룹니다.

이 명령어는 비공개로 수집된 Windows 로그 6개에서도 확인되었습니다. 내보낸 CSV 레코드 708,465개 모두가 JSONL과
필드 단위로 일치했으며, 호스트별 `auto-parse` 내보내기도 같은 레코드 수를 유지했습니다. 원본 증거는 저장소와
함께 배포되지 않습니다. 이러한 확인은 출력의 일관성을 검증하는 것이며, 기록된 모든 트랜잭션이 완료된 사용자
동작을 나타낸다는 것을 검증하지는 않습니다.

## PowerShell 트랜스크립트 { #powershell-transcripts }

`parse-file powershell-transcript`는 파일을 직접 읽습니다. plaso의 영어 및 독일어 Windows PowerShell 5.1
트랜스크립트에서는 plaso의 테스트가 기대하는 헤더 값, 명령, 출력이 나옵니다. PowerShell 7.6.6이 기록한
트랜스크립트(호출 헤더가 있는 대화형 세션, `-Command` 실행, 최소 헤더와 추가된 세션, 강제 종료된 세션, 정책
트랜스크립션)는 세션별로 올바르게 읽힙니다.

## Unix 셸 및 REPL 기록 { #unix-shell-and-repl-histories }

`parse-file shell-history`는 파일을 쓰고 읽는 각 프로그램(bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit,
Node.js 22 및 24)의 코드를 따라 파일을 직접 읽습니다. plaso의 bash, zsh, fish 샘플에서는 plaso의 테스트가
기대하는 항목과 시간이 나옵니다. 테스트용 기록은 bash, zsh, fish, ksh93, Python, libedit, Node.js가 기록했으며,
각 프로그램이 자신의 파일을 다시 읽은 결과는 명령과 시간 모두 Juntei와 같았습니다. 다시 읽는 데에는
`history -r`(bash, `HISTTIMEFORMAT` 설정), `fc -R`(zsh), `history`(fish), `hist -l`(ksh93),
`read_history_file`(Python의 새 REPL), `read_history()`(libedit), `setupHistory()`(Node.js 24)를 사용했습니다.
모든 테스트 파일을 Python으로 따로 읽은 결과도 CSV와 JSON 모두 같은 행이 나옵니다.

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser)는 ForensicRS의
[frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch)를 유지 관리하는 포크입니다. 디코딩된 출력은
libyal의 독립적인 Prefetch 구현인 [libscca](https://github.com/libyal/libscca)와 비교되었습니다.

## 프로그램 호환성 관리자 로그 { #program-compatibility-assistant-logs }

`parse-file pca`는 파일을 직접 읽습니다. DFIRArtifactMuseum의 Windows 11 22H2 파일에서 Andrew Rathbun의
[PCAParser](https://github.com/AndrewRathbun/PCAParser) 결과 231개 행이 모든 필드에서 일치하며, plaso의 테스트
파일에서는 plaso의 PCA 파서가 기대하는 값이 나옵니다.

## .NET CLR 사용 로그 { #net-clr-usage-logs }

`parse-file clr-usage-logs`는 로그를 직접 읽습니다. 비교를 위해 Python으로 따로 작성했으며 Juntei와 코드를 공유하지 않는 독립적인 판독기(값은 Python의 `csv` 모듈로, 런타임의 세 가지 줄 형식은 정규식으로 읽음)는, 테스트 세트의 로그 31개 모두의 모든 열에서 CSV, JSON, JSONL 출력 모두 같은 값을 얻으며, 문제를 보고하는 로그도 Juntei가 문제를 보고하는 로그와 정확히 같습니다. 테스트 로그는 실습용 VM의 Windows 11 버전 26H2(ARM64)에서 `clr.dll` 4.8.10011.0이 기록한 로그 19개와 합성 로그 12개입니다. 앞의 로그는 테스트 프로그램과 Windows PowerShell을 사용자, SYSTEM, LocalService, NetworkService로, x64, x86, ARM64 런타임에서 실행해 얻었습니다. 합성 로그는 빈 파일, NUL로 채운 파일, 잘린 파일, 패딩이 있는 파일, UTF-16과 바이트 순서 표시가 있는 UTF-8, LF 줄 바꿈, UTF-8이 아닌 바이트, 60,000자짜리 줄, 형식이 잘못된 줄, 섞인 아키텍처, 패키지 앱의 폴더입니다. VM 실행으로 런타임이 로그를 기록하는 조건도 확인했습니다. 정상 종료 시에만, 24시간에 최대 한 번, 파일을 통째로 교체하며, 32 KiB를 넘지 않고, 해당 빌드에서는 `AllowPotentiallyInsecureAutoNgenBehaviors`가 설정된 경우에만 기록합니다.

## USN 저널 { #usn-journal }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)의 usn 크레이트는
[Sootmark usn](https://github.com/Sootmark/usn)을 유지 관리하는 포크입니다. 실제 저널 6개에서, Juntei가 시간을
고려하여 재구성한 상위 경로는 독립 파서가 경로를 해석한 모든 경우에 그 결과와 일치했습니다. Juntei는 또한 비교
대상이 해석하지 못한 4,321개의 레코드를 해석했습니다. 카버는 880 MB의 `$MFT` 데이터를 대상으로 테스트하는 동안
잘못된 레코드를 하나도 생성하지 않았습니다.

## 디렉터리 인덱스 ($I30) { #directory-indexes-i30 }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) mft 크레이트의 `i30` 모듈은 INDX 레코드와 그
슬랙을 읽습니다. ntfs-3g로 만든 볼륨의 `$I30` 스트림 2개(Juntei의 `test_files/i30/`)와 Windows가 기록한 공개
`$I30` 샘플 3개에서, 사용 중인 항목과 슬랙의 항목은 Maxim Suhanov의
[dfir_ntfs](https://github.com/msuhanov/dfir_ntfs)가 보고한 항목과 같은 이름 및 시간으로 일치했습니다.
dfir_ntfs가 32비트를 넘는 상위 참조(상위 참조 위에 덮어쓰인 바이트)를 보고하는 경우, Juntei는 상위 참조를
비워 둡니다.

## 부트 섹터 ($Boot) { #boot-sector-boot }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)의 boot 크레이트는 Yamato Security가 자체
개발한 것입니다. DFIR Artifact Museum의 공개 `$Boot` 파일 5개(Windows 10, 11 및 Server 2012 R2)에서 모든 필드가
참조 파서와 일치했습니다. 512, 1,024, 4,096바이트 섹터와 4 KiB에서 64 KiB 클러스터로 `mkntfs`를 사용해 만든
볼륨에서, 크기, `$MFT` 및 `$MFTMirr` 클러스터, 일련 번호가 The Sleuth Kit의 `fsstat`와 일치했습니다. Museum의
Windows 11 `$Boot`는 같은 호스트의 LNK 파일이 기록한 볼륨 일련 번호를 가지고 있으며, 5개 파일은 같은 부트 코드를
가지고 있습니다.

## 보안 설명자 ($Secure:$SDS) { #security-descriptors-securesds }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)의 secure 크레이트는 Yamato Security가 자체
개발한 것입니다. Museum의 `$SDS` 스트림 5개(보안 설명자 7,808개, ACE 60,781개)에 걸쳐 보안 ID, 해시, 오프셋,
소유자, 그룹, 제어 플래그, ACE 수가 참조 파서와 일치했으며, 모든 ACE의 유형, 플래그, 마스크, SID, 개체 유형이
`dissect.ntfs`와 일치했습니다. 기록된 모든 해시는 해당 보안 설명자의 해시이고, 모든 미러 사본은 해당 항목과
일치하며, 3,384개의 콜백 ACE 조건을 포함하여 모든 보안 설명자에 SDDL이 있습니다.

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)는 Sootmark의
[ese](https://github.com/Sootmark/ese)와 [srum](https://github.com/Sootmark/srum) 크레이트를 기반으로 합니다.
실제 데이터베이스 11개에 걸쳐, 출력된 45,255개 항목의 모든 열이 `dissect.esedb`가 제공하는 값을 독립적으로
디코딩한 결과와 일치했습니다.

## 사용자 액세스 로깅 { #user-access-logging }

`parse-ese ual`은 같은 ESE 리더로 UAL 데이터베이스를 읽습니다. 실제 데이터베이스 16개(308개 행, 그중 클라이언트
행 145개)에 걸쳐 모든 값이 `dissect.esedb`가 제공하는 값을 독립적으로 디코딩한 결과와 일치했습니다. 모든
클라이언트 행에서 요청 수가 있는 날짜는 `InsertDate`의 UTC 날짜에서 시작하여 `LastAccess`의 UTC 날짜에서
끝났으며, 그 합계는 `TotalAccesses`와 일치했습니다.

## Active Directory 계정 { #active-directory-accounts }

`parse-ese ntds`는 `gpo-analysis`와 같은 ESE 리더와 같은 트랜잭션 로그 재생으로 `ntds.dit`를 읽습니다. 모든 보안 주체의 내보낸 모든 열(`SourceFile`과 `Problems` 제외)을 독립적인 판독 결과와 비교했습니다. 개체와 그 특성은 Fox-IT의 dissect.database 1.1로, `link_table`의 행은 dissect의 ESE 리더로 읽었으며, impacket의 ESE 리더(0.13.1)도 이 행들을 한 행씩 똑같이 읽었습니다. 비교 스크립트는 그룹 구성원 자격 메타데이터, 삭제의 복제 메타데이터, LargeInteger 시간, 계정 및 그룹 플래그를 Microsoft 사양에 따라 직접 디코딩했습니다.

| 데이터베이스 | 보안 주체 | 비교한 값 | 차이 |
|---|---:|---:|---:|
| DFIR Artifact Museum 도메인 컨트롤러, 있는 그대로(`--no-log-replay`) | 97 | 4,365 | 0 |
| 같은 데이터베이스, 로그 재생 후(`ese-recover`가 기록한 사본을 dissect로 읽음) | 97 | 4,365 | 0 |
| GOAD 도메인 컨트롤러(dissect.database의 테스트) | 183 | 8,235 | 0 |
| dissect.database의 `fve` 샘플 | 93 | 4,185 | 0 |
| dissect.database의 `large` 샘플 | 41,346 | 1,860,570 | 0 |

두 ESE 리더는 `link_table`의 모든 행(84개, 137개, 90개, 29,063개)에서 일치했습니다. GOAD 데이터베이스에는 제거된 그룹 구성원 자격이 있으며, 그 값의 메타데이터에 기록된 제거 시점은 `link_deltime`과 같은 초입니다. 제한된 위임이나 리소스 기반 제한된 위임, 그룹 관리 서비스 계정, 만료 날짜가 있는 계정, 비활성화된 구성원 자격을 담은 샘플은 없으므로, 이러한 경우는 합성 값을 사용한 단위 테스트로 다룹니다. 테스트에서는 비밀 특성의 값(암호 해시, 추가 자격 증명, 트러스트 및 LSA 비밀 값, PEK)이 어떤 출력 형식에도 나타나지 않는지도 확인합니다. AD LDS 데이터베이스는 읽지 않고 보고만 하며, 중간에 잘렸거나 손상된 사본에서는 읽을 수 있는 부분을 유지합니다. 자세한 내용과 체크섬은 `test_files/ntds/README.md`에 있습니다.

## 웹 브라우저 { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)는 Sootmark의 browser, sqlite, plist
크레이트를 유지 관리하는 포크로, 같은 데이터베이스를 대상으로 다른 Rust 라이브러리 및 Plaso, Velociraptor
(SQLiteHunter), Hindsight와 비교한 끝에 선택되었습니다. `parse-sqlite browser`는 공개된 데이터베이스
38개, 즉 Plaso의 테스트 파일(Chrome 8~68, Firefox 2~118), Chromium 150과 Firefox 140으로 만든 프로필,
ys-browser-parser의 양식 기록 테스트 데이터베이스를 대상으로, 각 데이터베이스의 사본을 `-wal` 파일과 함께
`sqlite3` 라이브러리로 읽은 결과와 비교되었습니다. 방문 293건, 다운로드 21건, 쿠키 692개, 양식 항목 41개가
모두 일치했습니다. 삭제된 항목은 실제로 항목이 삭제된 곳에서만 복구되었습니다. Firefox 140 방문 기록에서
삭제된 페이지 2개와 방문 2건이 그 시각, URL, 제목과 함께 복구되었고, 테스트 데이터베이스의 삭제된 양식 항목도
복구되었습니다.

## Windows 타임라인 { #windows-timeline }

`parse-sqlite activities-cache`는 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)의 SQLite 리더로
`ActivitiesCache.db`를 읽고 `-wal` 파일을 적용합니다. DFIR Artifact Museum의 공개 데이터베이스 3개(Windows 10의
것 2개와, 모든 테이블이 `-wal` 파일에 있는 Windows 11의 것 1개)와 합성 데이터베이스를 대상으로 다음과
비교했습니다.

- 각 데이터베이스의 사본을 `-wal` 파일과 함께 읽은 Python `sqlite3` 라이브러리의 결과(필드는 별도로 디코딩):
  활동 84개의 값 2,637개가 모두 일치했고, 합성 레코드의 값 285개도 모두 일치했습니다.
- `dissect.database` 자체의 SQLite 및 WAL 리더: 비교한 값 1,255개가 모두 일치했습니다.
- Plaso의 `windows_timeline` 파서: 사용 중인 애플리케이션을 나타내는 이벤트 33개는 시작 시간, 애플리케이션,
  지속 시간이 같았고, 그 밖의 이벤트 44개는 시작 시간, 표시 이름, 설명이 같았습니다(설정 활동을 제외한
  사본에서 읽었습니다. 설정 활동의 base64 페이로드 때문에 Plaso의 쿼리가 중단되기 때문입니다).

박물관 데이터베이스의 `-wal` 파일에 커밋된 모든 상태(커밋 57회와 146회)도 `sqlite3`로 읽었습니다. 그 안에서
삭제된 활동은 없었으며, Juntei도 아무것도 복구하지 않습니다. 로그가 보관하는 이전 행 버전은 테이블에 아직
있는 활동의 이전 상태입니다. 합성 데이터베이스에서는 삭제된 활동과 업로드된 작업이 Juntei가 복구하는 두
행입니다.

## Capability Access Manager { #capability-access-manager }

`parse-sqlite capability-access`는 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)의
SQLite 리더로 `CapabilityAccessManager.db`와 `CapabilityConsentStorage.db`를 읽고 `-wal` 파일을 적용합니다.
커밋이 허용되는 라이선스의 공개 데이터베이스를 찾지 못했기 때문에, 행의 의미는 Windows 11 랩 VM(빌드 26300)에서
확인했습니다. 스크립트가 시간을 기록하는 동안 PowerShell과 테스트 프로그램이 사용자 및 SYSTEM으로 위치를
사용했습니다. 각 사용은 끝날 때 행 하나가 기록되었고, 시작 및 종료 시간은 기록된 시간과 0.05초 이내로
일치했습니다. `FileID` 문자열은 `0000` 뒤에 프로그램 파일의 SHA-1이 이어진 형태였으며(`sha1sum`으로 확인), 설정 14개는
레지스트리 `ConsentStore` 키의 `Value`와 일치했습니다(1 `Allow`, 2 `Deny`, 3 `Prompt`).

- 각 데이터베이스의 사본을 `-wal` 파일과 함께 읽은 Python `sqlite3` 라이브러리의 결과(조회 값, 시간, SHA-1,
  설정 이름은 별도로 디코딩): 테스트 데이터베이스의 라이브 레코드 44개의 값 434개가 모두 일치했고, 테스트 중에
  만든 VM 자체 데이터베이스의 사본 4개(각각 최대 89개 레코드)의 값도 모두 일치했습니다.
- 각 `-wal` 파일에 커밋된 모든 상태를 `sqlite3`로 읽었습니다. Juntei가 `-wal` 프레임에서 복구하는 삭제된 행은
  이전 상태에는 있고 마지막 상태에는 없으며, 커밋되지 않은 행은 어느 상태에도 없습니다.
- dissect.target의 `cam` 플러그인 테스트와 그 테스트 데이터베이스(로컬에서만 사용했고 커밋하지 않음): 같은
  Edge의 마이크 사용, 녹음기 사용, ID 행이 나왔고, 라이브 행 3개의 값 38개가 모두 일치했습니다.

## 진단 데이터 { #diagnostic-data }

`parse-sqlite event-transcript`는 같은 SQLite 리더로 `EventTranscript.db`를 읽습니다. Plaso의 공개
데이터베이스(Windows 10, 이벤트 2,526개), Windows 11 랩 VM의 데이터베이스(이벤트 22개, `-wal` 파일 포함),
합성 데이터베이스를 대상으로 다음과 비교했습니다.

- Plaso의 테스트: 이벤트 2,526개, 그리고 첫 번째 이벤트의 이름, 해시, 시간, 키워드, 로깅 바이너리, 생산자,
  공급자 그룹, 페이로드 크기, iKey, 버전.
- 각 데이터베이스의 사본을 `-wal` 파일과 함께 읽은 Python `sqlite3` 라이브러리의 결과(시간, 조회 값, 태그,
  페이로드는 별도로 디코딩): 테스트 데이터베이스의 라이브 이벤트 2,543개의 값 50,860개가 모두 일치했고,
  VM 이벤트 22개의 값 440개도 모두 일치했습니다.
- 합성 데이터베이스의 `-wal` 파일에 커밋된 모든 상태를 `sqlite3`로 읽었습니다. Juntei가 `-wal` 프레임에서
  복구하는 삭제된 이벤트는 이전 상태에는 있고 마지막 상태에는 없으며, 커밋되지 않은 이벤트는 어느 상태에도
  없습니다.

Plaso의 데이터베이스에서는 모든 이벤트의 `timestamp`가 페이로드의 `time`과 같습니다. 랩 VM에서는 이벤트 시간이
시스템 시계보다 4일 10시간 늦었으며, 그 차이는 모든 이벤트에서 같았습니다. `AppInteractivitySummary`
페이로드의 `AggregationStartTime`은 시스템 시계를 나타냈습니다.

## Windows 알림 { #windows-notifications }

`parse-sqlite notifications`는 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)의 SQLite 리더로
`wpndatabase.db`를 읽고 `-wal` 파일을 적용합니다. Plaso의 공개 Windows 10 데이터베이스와 테스트용으로 만든
데이터베이스를 대상으로 비교했습니다. 테스트용 데이터베이스 중 2개는 실습용 VM에서 PowerShell로 세 가지 앱 ID를
사용해 띄운 가상의 토스트에 대해 Windows 11 빌드 26300이 저장한 내용을 재현한 것입니다(하나는 모든 변경 사항이
아직 `-wal` 파일에 있고, 다른 하나는 축약, 제거, 체크포인트를 거친 것입니다). 나머지는 모든 알림 유형, 특이한 값,
손상된 페이로드를 담은 합성 데이터베이스입니다.

- Juntei와 코드를 공유하지 않는 Python 스크립트가 각 데이터베이스의 사본을 Python `sqlite3` 라이브러리로 읽고,
  시간을 직접 변환하고, 페이로드를 ElementTree로 읽었습니다. 현재 레코드 122개의 값 1,566개가 하나를 제외하고
  모두 일치했습니다. 일치하지 않은 하나는 합성 페이로드의 문서 형식 선언이 정의하는 엔터티로, ElementTree는 이를
  확장하고 Juntei는 작성된 그대로 유지합니다. 다른 앱의 실제 알림이 들어 있는(공개하지 않음) 실습용 VM 자체
  데이터베이스의 사본 4개에서는 각각 레코드 263~274개와 최대 2,724개의 값이 일치했습니다.
- 각 `-wal` 파일의 커밋된 모든 상태를 `sqlite3`로 읽었습니다. Juntei가 문제없이 복구한 삭제 알림은 모두 이전
  상태에 있던 행이었고, ID, 유형, 순서, 태그, 도착 시간, 페이로드가 같았습니다(두 재현본에서 2개 중 2개와 34개 중
  33개, VM에서 가져온 사본에서 79개 중 77개). 나머지는 행의 형태에는 맞지만 유효한 시간이 없는 것으로, 그 사실이
  `Problems`에 표시됩니다.
- Plaso가 해당 데이터베이스에 대해 준비한 테스트 값(첫 번째 처리기와 토스트, 그리고 그 시간)이 같았습니다.
- 실습용 VM에서 각 토스트의 도착 시간은 스크립트가 토스트를 띄우기 직전과 직후에 기록한 시간 사이에 있었고, 만료
  시간은 스크립트가 설정한 시간(설정하지 않은 경우 3일 후)이었습니다. 부팅 시간은 WMI가 보고한 시간과 일치했고,
  처리기의 생성 시간은 해당 앱의 첫 번째 토스트와 일치했습니다.

## Internet Explorer와 레거시 Edge(WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache`는 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)로
`WebCacheV01.dat`를 읽습니다. Plaso의 공개 WebCache 데이터베이스 2개, 즉 Internet Explorer 11의 데이터베이스와
레거시 Edge의 방문 기록, 다운로드, 쿠키가 담긴 더티 상태의 Windows 10 데이터베이스를 대상으로
`dissect.database`의 ESE 리더와 비교되었습니다. 4,156개 행 모두가 값 단위로 일치했습니다. 컨테이너 44개,
방문 기록 항목 182개, 다운로드 6건, 쿠키 170개, 기타 항목 3,754개입니다. 비교 과정에서는 다운로드 레코드를
독자적으로 디코딩했습니다. 데이터베이스가 삭제됨으로 표시한 레코드는 양쪽 모두에서 제외했습니다.

## Windows Search 색인 { #windows-search-index }

`parse-ese windows-search`는 [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)의 ESE 리더로
`Windows.edb`를 읽습니다. 모두 더티 상태 그대로인 공개 색인 3개, 즉 Plaso의 Windows 7 색인(`SystemIndex_0A`)과
DFIR Artifact Museum의 Windows 10 및 Windows 11 색인(`SystemIndex_PropertyStore`, ESE 형식 개정 110 및 200)을
대상으로 libyal의 `esedbexport` 및 Stroz Friedberg의 SIDR과 비교되었습니다. 모든 경로, 소유자, 유형, 컴퓨터 이름,
크기, 시간이 일치했습니다. Windows 11 속성 저장소의 값 6,691개는 `esedbexport`와, Windows 10 속성 저장소의 값
6,332개는 SIDR과, 세 가지 인코딩으로 된 Windows 7 문자열은 `esedbexport`와 대조했습니다. Windows 10 색인의
일부는 브랜치 페이지가 가리키지 않는 리프 페이지에만 있습니다. 두 도구 모두 이 페이지를 읽으며, Juntei도
마찬가지입니다. 수집기 열 하나는 설계상 다릅니다. 항목이 크롤링되면 ESE가 `Priority`를 NULL로 표시하는데, 두
도구는 레코드에 남은 바이트에서 이 값을 출력합니다.

`parse-sqlite windows-search`는 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)의 SQLite
리더로 Windows 11 22H2 이후의 SQLite 색인을 읽습니다. DFIR Artifact Museum의 22H2 데이터베이스 쌍을 대상으로 Python의
`sqlite3` 모듈, 그리고 각 값을 메타데이터 행이 지정한 variant 타입에 따라 독립적으로 디코딩한 결과와 비교했습니다.
이 모듈로 `Windows-gather.db`를 열려면 수집기의 언어 데이터 정렬을 등록해야 합니다. 572개 항목이 모두 일치했으며,
20,646개 속성 값과 572개 수집기 행도 모두 일치했습니다. CSV 값으로는 13,536개, JSON 값으로는 25,954개입니다.
`Windows.db`만 읽는 Fox-IT의 dissect.target `search` 플러그인과는 경로, 크기, 유형, 요약, 시간 3,736개가
일치했습니다(부동 소수점 변환에서 손실되는 2마이크로초 이내). 이 플러그인 자체의 SQLite 리더는 내부 B-트리 셀에
저장된 값 227개를 건너뛰지만, SQLite와 Juntei는 이 값을 읽습니다. 최신 행이 미리 쓰기 로그에만 있는 합성
데이터베이스 쌍은 어떤 파일도 변경하지 않고 SQLite가 읽는 것과 동일하게 읽었습니다.

## Outlook { #outlook }

`parse-file outlook`은 [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser)로 PST, OST,
`.msg`, `.oft` 파일을 읽습니다. 이 파서의 PST 및 OST 리더는 Microsoft의
[outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs)를 포크한 것이고, `.msg` 리더는 Microsoft의 공개
사양을 바탕으로 작성되었습니다.

- **PST와 OST**: 공개된 PST 및 OST 파일 66개(Apache Tika, artemis, Aspose.Email 예제, DFIR Artifact Museum,
  Enron, GroupDocs 예제, java-libpst, libyal의 테스트 데이터, outlook-pst-rs, pst-extractor)를 대상으로 libpff와
  속성 단위로 비교했습니다. 모든 저장소, 폴더, 메시지, 받는 사람, 첨부 파일의 모든 속성과 모든 첨부 파일의
  데이터가 대상입니다. 324,175개의 값이 같았으며, 설명되지 않는 차이는 하나도 없었습니다. 나머지는
  ys-outlook-parser만 읽는 것(libpff가 읽지 못하는 메시지, 받는 사람, 첨부 파일과 libpff가 열지 못하는
  저장소의 값 15,846개, 숨겨진 항목의 값 8,223개), 행 정보상 존재하지 않는데도 libpff가 빈 값이나 0으로
  내놓는 받는 사람 셀(49,077개), MAPI와 같은 방식으로 계산한 폴더 엔트리 ID와 유형(2,004개), libpff가
  원시 데이터로 내놓는 개체와 포함된 메시지(480개)입니다. 그중 2개 파일은 어느 리더도 전혀 읽지 못합니다.
- **`.msg`와 `.oft`**: 메시지, 받는 사람, 첨부 파일 2,404개와 속성 41,002개가 담긴 공개 파일 214개를
  extract-msg와 비교했습니다. 110,114개의 값이 같았고, 다른 791개는 모두 설명됩니다. 601개는 extract-msg의
  시각 오류이고, 35개는 extract-msg가 잘못된 코드 페이지로 디코딩하는 ANSI 파일에서 비롯되며, 나머지는
  extract-msg가 빠뜨리거나 덧붙이는 것입니다.
- **손상된 입력**: 변형된 `.msg` 파일 260,000개 이상과 변형된 PST 160,000개, 그리고 특수 제작된 파일을
  충돌, 멈춤, 무제한 메모리 사용 없이 읽었습니다.

## LNK 바로 가기 { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser)는 Sootmark의
[shell](https://github.com/Sootmark/shell) 크레이트를 유지 관리하는 포크입니다. 공개된 바로 가기 1,118개를
대상으로 비교되었습니다. 참조 파서와 공유하는 30개의 CSV 열 중 16개의 개별 값이 달랐습니다. 손상되었거나,
잘렸거나, 자리 표시자이거나, MTP 또는 제어판 항목이 관련된 대상 경로 13개, 알 수 없거나 잘린 블록이 관련된 추가
데이터 블록 목록 2개, 그리고 참조 파서가 다른 바이트에서 읽은 MFT 참조 1개입니다. Juntei는 손상된 구조를 조용히
정규화하지 않고 보고합니다.

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser)는 Sootmark의 복합 파일 및 Jump
List 관련 작업을 사용하며, 포함된 링크는 `ys-lnk-parser`로 디코딩합니다. 공개 Jump Lists 77개에 걸쳐, 100 ns
단위의 타임스탬프를 포함한 13,057개의 공유 비교 셀 모두가 참조 파서와 일치했습니다. 참조 파서가 거부한 파일
6개(빈 사용자 지정 목록, 바닥글 누락, 또는 Jump List가 아닌 파일)는 Juntei가 디코딩하거나 명시적으로
보고했습니다.

## 메모장 탭 { #notepad-tabs }

`parse-file notepad-tabs`는 파일을 직접 읽습니다. 비교를 위해 ogmini와 AbdulRhman Alfaifi의 형식 설명을 바탕으로 작성했고 Juntei와 코드를 공유하지 않는 별도의 Python 판독기는, 실습 환경, ogmini, 합성 테스트 파일의 레코드 63개에 있는 필드 1,449개 모두와 실습 세션의 추가 스냅숏 4개에서 같은 값을 냅니다. 차이는 손상된 합성 파일에서만 나타나며, Juntei는 읽을 수 있는 부분을 유지하지만 더 엄격한 판독기는 그렇지 않습니다. 해당하는 것은 잘린 텍스트, 잘린 편집 청크의 읽을 수 있는 부분, 탭 파일이 없는 상태 파일의 레코드, 잘린 창 사본의 레코드, 그리고 탭 목록이 온전한 유일한 창 사본(CRC32 검사에는 실패함)에 따라 위치가 정해진 탭입니다. 9999년 이후의 파일 시간은 Juntei에서 비어 있으며, 문제로 보고됩니다.

소스에서 빌드한 Alfaifi의 [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0으로 탭 파일 125개를 읽었습니다. 세션의 여덟 시점에서 얻은 실습 파일, ogmini의 파일, 합성 파일, notepad_parser 자체 샘플이며, 그중 큰 샘플은 Juntei의 테스트에서 제외했습니다. 비교한 값 1,541개가 모두 Juntei와 일치합니다. 비교 항목은 탭 유형, 경로, 크기, 파일 시간(notepad_parser가 표시하는 대로 초 단위), SHA-256, 인코딩, 줄 끝 형식, 편집 청크를 적용한 텍스트, 청크 수, 그리고 상태 파일이 없는 탭의 선택 영역과 설정입니다.

실습 파일은 VM의 Windows 11에서 키 입력으로 조작한 메모장 11.2609가 기록한 것입니다. 각 파일 탭에 보관된 시간은, 메모장이 파일을 열기 전에 설정한 값이든 메모장 자체의 저장으로 남은 값이든, 파일의 마지막 쓰기 시간과 100나노초 단위까지 같습니다. 또한 모든 탭의 재생한 텍스트는 입력한 내용과 일치합니다.

## 휴지통 { #recycle-bin }

`parse-file recycle-bin`은 Juntei의 자체 파서입니다. [rifiuti2](https://github.com/abelcheung/rifiuti2)의 공개
샘플에서 rifiuti2가 읽는 모든 레코드는 삭제 시각(rifiuti2가 표시하는 대로 초 단위까지), 크기, 경로가 모두
같았습니다. 대상은 Windows Vista 및 Windows 10의 `$I` 파일이 들어 있는 폴더 3개에 있는 레코드 25개입니다.
Juntei는 rifiuti2가 거부하는 파일도 읽습니다. 두 가지 `$I` 버전이 섞인 폴더, 경로가 없는 `$I` 헤더, 잘린
레코드가 그것이며, 각각의 손상 내용을 보고합니다. Plaso 테스트 데이터의 `$I` 파일에서는 Plaso 테스트가
기대하는 시각, 크기, 경로를 얻습니다.

## RDP 비트맵 캐시 { #rdp-bitmap-cache }

`parse-file rdp-cache`는 Juntei의 자체 파서입니다. CODE BLUE 2026 CTF 수집 데이터의 호스트 6대 중 하나인
kofu에서는 `Cache????.bin` 파일 3개에 들어 있는 타일 1,911개가 모두
[bmc-tools](https://github.com/ANSSI-FR/bmc-tools)가 만드는 이미지와 픽셀 단위로 같습니다. ApoorvCTF 2025의
"Phantom Connection" 문제에서 공개된 `Cache0000.bin`의 타일 1,980개도 마찬가지이며, 그중 105개는
64 × 48픽셀입니다. bmc-tools는 모든 타일을 너비 64픽셀로 읽기 때문에 화면 오른쪽 가장자리의 더 좁은 타일이
비뚤어져 나옵니다. Juntei는 각 타일을 그 타일의 너비대로 읽습니다.

타일이 들어 있는 공개 `.bmc` 캐시는 찾지 못했습니다. 위 샘플들도 다른 Windows 10 이상 클라이언트와
마찬가지로 빈 `bcache24.bmc`만 가지고 있습니다. 따라서 `.bmc` 읽기는 형식에 맞춰 만든 파일로
테스트했습니다. 네 가지 색 깊이 모두의 비압축 타일, 작은 타일 뒤에 이전 타일의 끝부분이 이어지는 경우,
손상된 슬롯, 그리고 MS-RDPBCGR 3.1.9의 모든 오더(order)를 사용하는 무작위 RLE 압축 16비트 타일
3,000개이며, 이 타일들에서는 어떤 오더도 타일의 첫 행 끝을 넘어 이어지지 않습니다. Juntei와 bmc-tools는
3,000개 모두를 같은 픽셀로 디코딩합니다. 오더가 첫 행에서 시작해 그 행을 넘어 이어지면 둘의 결과가
달라집니다. Juntei는 사양과 FreeRDP 디코더를 따라 오더 전체에 첫 행의 규칙을 유지하지만, bmc-tools는 오더
중간에 규칙을 바꿉니다.

## 썸네일 캐시 { #thumbnail-caches }

`parse-file thumbcache`는 Juntei의 자체 파서입니다. 비교를 위해 Python으로 따로 작성했으며 Juntei와 코드를
공유하지 않는 독립적인 판독기는, 모든 형식 버전의 캐시에 있는 엔트리와 인덱스 엔트리 830개의 모든 필드(18,234개)에서
같은 값을 얻습니다. 대상 캐시는 DFIR Artifact Museum의 Windows 10 및 Windows 11 캐시,
[dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)의 Windows Vista, 7, 8.1, 10, 11 테스트 캐시,
dfirlabs의 [Greendale 표본](https://github.com/dfirlabs/greendale-specimens)에 있는 Windows 7 캐시, 실습용 VM에서
Windows 11 버전 26H2가 테스트용으로 만든 이미지의 썸네일을 만들기 전과 후에 기록한 캐시, 그리고 Windows Vista부터
11까지의 합성 캐시입니다. Windows가 기록한 캐시의 헤더 체크섬과 데이터 체크섬은 모두 일치하며, 이 캐시에서
카빙된 엔트리는 없었습니다. Juntei의 테스트에는 DFIR Artifact Museum의 Windows 11 캐시, 실습용 VM에서 얻은 테스트
이미지 3개의 엔트리, 그리고 손상된 파일을 포함한 합성 캐시가 들어 있습니다.

별도 프로그램으로 실행한 dissect.thumbcache는 같은 엔트리 820개를 같은 캐시 ID, 식별자, 확장명, 이미지
SHA-256으로 읽습니다. Windows 8 캐시(형식 버전 30)는 읽지 못합니다. 인덱스 엔트리도 같게 읽지만, Windows 8.1
인덱스에서는 모든 슬롯을 4바이트 늦게 읽습니다. 그 결과 이 인덱스에서 dissect.thumbcache가 출력하는 캐시 ID에는
플래그 바이트가 들어가며, dissect.thumbcache가 자체 Windows 8.1 테스트 인덱스에서 읽는 캐시 ID 51개 중 어느 것도 옆에 있는
캐시의 엔트리 ID가 아닙니다. Juntei는 슬롯을 120바이트 위치부터 읽습니다. 슬롯 수와 파일 크기로 계산하면 슬롯은
그 위치에 있으며, 그렇게 읽은 슬롯의 오프셋은 같은 캐시 ID를 가진 엔트리를 가리킵니다. Windows 8이 기록한 캐시는
구할 수 없었으며, 합성 캐시는 libwtcdb의 설명을 따릅니다.

캐시 ID는 Windows Search가 보관하는 ID와 같습니다. 실습용 VM에서 Windows가 썸네일 API(`IThumbnailCache`)로
반환한 썸네일 ID와 파일의 `System.ThumbnailCacheId`는 해당 엔트리의 `CacheID` 값과 같았으며, VM의 `Windows.db`에
있는 항목 13개가 그 VM의 캐시와 연결됩니다.
[썸네일을 파일과 연결하기](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file)에서 설명한 방법으로, DFIR
Artifact Museum의 Windows 11 색인과 Windows 10 색인은 각각 항목 7개와 8개를(Windows 10 색인은 정상 사본과 더티
사본 모두), Greendale의 Windows 7 색인은 항목 5개를 연결합니다.

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser)는 Security Ronin의
[shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic)을 유지 관리하는 포크로, 레지스트리
하이브 및 트랜잭션 로그 지원이 추가되었습니다. 공개 `SYSTEM` 하이브 20개(제어 집합 24개, 항목 7,290개)와 단독
AppCompatCache 값 17개에서, 모든 항목이 참조 파서가 출력한 경로, 시간, 실행 플래그, 플래그, 위치와
일치했습니다.

## Microsoft Defender 격리 { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)는 Sootmark의
[defender](https://github.com/Sootmark/defender) 크레이트를 유지 관리하는 포크입니다. 파서의 테스트 도구가
Defender 형식으로 기록한 격리 폴더는 독립적인 `dissect.target` 격리 리더에서도 일관되게 디코딩됩니다.

## Microsoft Defender 보호 로그 { #microsoft-defender-protection-logs }

`parse-file defender-logs`는 같은 파서의 `read_mplog`로 로그를 읽습니다. DFIRArtifactMuseum의 공개 보호 로그 3개에서
파서는 Intrinsec의 [mplog_parser](https://github.com/Intrinsec/mplog_parser)가 읽는 모든 행과 함께 그 도구가
놓치는 엔트리도 읽습니다. Juntei의 테스트는 로그 자체의 텍스트에서 종류별로 엔트리 수를 세고, 파서가 읽는 모든
값이 열이나 `Details`에 들어 있는지 확인합니다.

## 원격 액세스 도구 로그 { #remote-access-tool-logs }

`parse-file remote-access`는 도구의 텍스트 로그를 직접 읽습니다. DLEAPP 실습 데이터에 있는 Windows 11의
AnyDesk 9.8.3과 Ubuntu의 AnyDesk 8.1.0에서는 DLEAPP가 예상하는 모든 연결 행, 전송 행, 트레이스 이벤트가
같은 줄과 시간으로 나왔습니다. 다른 것은 명령줄 두 개뿐이며, 그 차이는 Juntei가 제거하는 끝의 공백입니다.
plaso 테스트 파일에 있는 TeamViewer 15.50.5에서는 연결 목록이 plaso와 같은 값을, 로그가 plaso와 같은
1,013개 항목을 냈습니다. 로그의 `Start:` 줄의 오프셋으로 변환하면 로그의 세션은 수신 연결의 시작 및
종료와 일치합니다. 테스트에서는 같은 요청에 대해 AnyDesk의 연결 목록을 트레이스와도 대조합니다.
공개해도 되는 실제 Atera나 ScreenConnect 파일은 찾지 못했습니다. 이들의 테스트에는 Synacktiv, JPCERT/CC,
Trend Micro가 공개한 줄(Atera)과 .NET 설정 형식(ScreenConnect)으로 작성한 파일을 사용합니다.

## 예약된 작업 파일 { #scheduled-task-files }

`parse-file scheduled-tasks`는 Microsoft의 작업 스케줄러 스키마에 따라 XML을 직접 읽습니다. 비교를 위해 Python의
ElementTree로 따로 작성한 독립적인 판독기는 DFIR Artifact Museum에 있는 Windows 10 및 Windows Server 2022
컴퓨터의 작업 파일 204개 모두에서 등록 정보, 설정, 트리거(모든 경계의 기준 포함), 주체, 동작의 값을 총 5,976개
필드에 걸쳐 Juntei와 똑같이 얻으며, CSV 출력에는 JSONL과 같은 값이 들어 있습니다. 합성 테스트 파일은 모든
트리거 및 동작 유형, 모든 설정, 두 바이트 순서의 UTF-16, UTF-8, 패딩, 알 수 없는 요소, 손상된 파일을 다룹니다.
ElementTree는 손상된 파일을 거부하므로, 테스트에서는 Juntei가 그 파일에서 무엇을 보존하는지 확인합니다.

작업 스케줄러 1.0 `.job` 파일은 Microsoft
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
섹션 2.4에 따라 읽으며, plaso의 `winjob` 파서를 두 번째 참고 자료로 삼습니다. 비교를 위해 사양만 보고 Python의
`struct` 모듈로 따로 작성한 독립적인 판독기는 고정 길이 섹션의 모든 필드, 마지막 실행 시간, 문자열, 사용자 데이터와
예약 데이터, 모든 트리거 값(각 트리거 유형의 일, 주, 월 포함), 작업 서명을 읽습니다. `SCHED_*` 이름은 Microsoft의
작업 스케줄러 오류 및 성공 상수 목록에서 가져오며, 이 목록에는 Juntei의 표와 같은 43개 이름이 있습니다. plaso의
Windows 7 테스트 파일 `wintask.job`과 `.job` 내용을 담은 합성 파일 17개에서는 필드 3,181개 모두에서 같은 값을
얻으며, CSV 출력에는 JSONL과 같은 값이 들어 있습니다(셀 792개). `wintask.job`에서는 plaso의 테스트가 예상하는
값도 나옵니다. 마지막 실행은 2013-08-24 12:42:00.112, 매일 트리거는 종료 날짜 없이 2013-07-12 15:42부터이며,
프로그램, 매개 변수, 작성자 `Brian`도 일치합니다. 합성 파일은 Windows Vista, 7, 8, 8.1, 10의 제품 버전,
모든 필드와 트리거 유형, 상태 코드, 작업 서명, 알 수 없는 버전과 값, 파일 밖을 가리키는 오프셋, 파일보다 긴 문자열,
파일에 들어갈 수 없을 만큼 큰 트리거 수, 트리거 300개, 중간에 잘린 파일을 다룹니다. 이 파일들의 바이트를 무작위로
바꾸거나 삽입하거나 잘라 낸 사본 3,000개에서는, 작업이 아직 남아 있는 사본 2,952개의 필드 280,413개 모두에서 두
판독 결과가 일치하며, Juntei는 모든 사본을 멈추지 않고 읽습니다. 사양이 트리거 배열의 크기라고 부르는 필드를
Juntei는 Windows가 기록하고 plaso가 읽는 방식대로 트리거 수로 읽습니다. 호환되는 라이선스로 공개된 다른 `.job`
파일은 찾지 못했습니다(DFIR Artifact Museum에는 작업 XML만 있습니다).

## Windows 방화벽 로그 { #windows-firewall-logs }

`parse-file firewall`은 각 로그의 `#Fields` 헤더에 따라 로그를 직접 읽습니다. 비교를 위해 Python으로 따로 작성했으며 Juntei와 코드를 공유하지 않는 독립적인 판독기는, 테스트 로그 16개에 있는 레코드 530개의 모든 필드(11,660개)에서 CSV, JSON, JSONL 출력 모두 같은 값을 얻으며, 각 레코드의 문제 수도 같습니다. 테스트 로그는 실습용 VM에서 Windows 11 버전 26H2가 기록한 로그 3개(`INFO-EVENTS-LOST` 줄이 하나 있는 현재 로그와, 서로 다른 순환에서 생긴 `pfirewall.log.old` 파일 2개로, 그중 하나에는 NUL 패딩이 있으며 주소는 모두 바꾸었습니다), 17개 필드 레이아웃으로 된 plaso의 공개 테스트 로그, 그리고 Windows Vista부터 Windows 10까지의 레이아웃, 다른 필드 순서와 시간 형식, 반복되거나 빠진 헤더, 손상된 줄을 담은 합성 로그입니다. plaso의 로그에서는 plaso의 테스트가 예상하는 엔트리 15개를 얻고, 그중 하나에 대해 테스트가 확인하는 값 10개도 모두 일치합니다. 시간, 두 주소와 포트, 크기, TCP 플래그, 시퀀스 번호, 확인 응답 번호, 창 크기입니다. Juntei의 테스트는 Windows 11 로그의 모든 레코드를 그 줄의 필드와도 비교합니다.

## 웹 서버 액세스 로그 { #web-server-access-logs }

`parse-file web-access-logs`는 Apache httpd의 mod_log_config, Nginx의 로그 모듈, Tomcat의 AccessLogValve에
문서화된 형식에 따라 로그를 직접 읽습니다. 테스트 로그는 plaso의 Apache 테스트 로그, DFIR Artifact Museum의
Nginx 로그, Apache httpd 2.4.71, Nginx 1.30.6, Apache Tomcat 10.1.63이 테스트를 위해 기록한 로그(common
및 combined 형식, Apache의 `vhost_common`, Debian의 `vhost_combined`, Nginx의 `main`, 추가 필드가 있는 형식으로 된
로그 10개),
그리고 합성 파일입니다. 서버가 기록한 로그에는 공격과 각 서버가 기록하는 이스케이프를 포함한 같은 요청 29개가 들어
있습니다. 합성 파일은 드문 변형, 손상된 행, 순환되었거나 gzip으로 압축된 사본, 액세스 로그가 아닌 파일을 다룹니다.

비교를 위해 Python으로 따로 작성한 독립적인 판독기는 문서화된 형식으로 만든 정규식으로 각 행을 대조하고, 각 서버의
소스 코드에서 가져온 이스케이프 규칙으로 디코딩합니다. 액세스 로그 23개(391행)에서 이 판독기는 액세스 로그 행이
아닌 같은 11개 행을 찾아내고, 나머지 380개 행 각각에서 같은 값 18개(총 6,840개)를 얻으며, CSV 출력에는 JSONL과
같은 값이 들어 있습니다(셀 9,384개). plaso의 Apache 테스트 로그에서는 plaso의 테스트가 예상하는 엔트리 14개와 그
값을 얻습니다. Juntei는 plaso가 경고와 함께 건너뛰는 8번째 행도 유지하며, plaso가 그대로 두는 `\"`를 디코딩합니다.

Sigma 검사의 경우, 각 파일의 요청을 같은 필드를 가진 IIS W3C 로그로 기록한 뒤 `parse-file iis --sigma`로
검사했습니다. 두 로그에 모두 적용되는 내장 탐지 규칙 20개는 같은 요청 362개에서 같은 경보 148개를 생성했습니다.
테스트 파일의 바이트를 무작위로 바꾸거나 삽입하거나 잘라 낸 사본 3,000개에서 Juntei는 모든 파일을 멈추지 않고
읽었습니다.

## 레지스트리 기반 아티팩트 { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)는 할당된 키, 값, 더티 하이브
트랜잭션 재생, 빈 셀 복구, 셀 슬랙, 하이브 빈(hive bin) 영역 밖의 데이터, 재생으로 제거되거나 대체된 레코드에 대해
[yarp](https://github.com/msuhanov/yarp)와 비교됩니다. 아티팩트별 비교는 다음과 같습니다.

- Windows 7 및 더티 상태의 Windows 11 `SYSTEM` 하이브에서 서비스, 값, 실패 시 동작
- 공개 `NTUSER.DAT` 하이브 9개에서 yarp 및 libfwsi로 디코딩한 RecentDocs
- Windows 7–11, Server 2012 R2, Server 2022를 포함하는 공개 `SOFTWARE` 하이브 7개에서 yarp로 독립적으로
  디코딩한 예약된 작업
- 공개 `SAM` 하이브 7개에서 `dissect.target`과 비교한 SAM 계정 구조

참조 도구, 형식 연구, 사양, 공개 증거 출처의 전체 목록은 [감사의 말](../acknowledgements.md)을 참조하십시오.

## WMI 리포지토리 { #wmi-repository }

Windows 7, Windows 10 22H2, Windows 11, Windows Server 2016 및 2019에서 수집한 데이터로 테스트했습니다.

공개 Windows 7 리포지토리 세 개의 인덱스에 있는 5,936개 인스턴스가 모두 수정된 python-cim 참조 결과와 일치했습니다. 네임스페이스, 클래스, 속성값 24,356개, 두 헤더 시각을 마이크로초 단위로 비교했습니다. 내장 객체는 오프셋으로 비교했습니다.

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
