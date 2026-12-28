# 감사의 말 { #acknowledgements }

Juntei는 DFIR 및 오픈 소스 커뮤니티가 공개한 파서, 형식 연구, 참조 출력, 사양, 테스트 증거 덕분에
존재합니다. 아래 프로젝트들은 구현, 검증, 필드 명명 또는 분석가가 기대하는 출력에 참고가 되었습니다.
목록에 포함되어 있다고 해서 해당 코드가 Juntei에 포함되어 있다는 의미는 아닙니다. 라이선스는 각 프로젝트를
확인하십시오.

## Yamato Security가 유지 관리하는 파서 기반 { #parser-foundations-maintained-by-yamato-security }

| Juntei 영역 | 유지 관리 파서 | 업스트림/기반 |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` 크레이트) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN 저널 | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`usn` 크레이트) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`logfile` 크레이트) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| 디렉터리 인덱스 (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` 크레이트, `i30` 모듈) | 아래에 기재된 인덱스 슬랙 연구 |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`boot` 및 `secure` 크레이트) | Microsoft의 MS-DTYP 및 아래에 기재된 NTFS 연구 |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) 및 [ese](https://github.com/Sootmark/ese) |
| 웹 브라우저 / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) 및 [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Sootmark shell의 복합 파일 및 Jump List 관련 작업 |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| VHDX 디스크 이미지 (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) 및 [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic)를 [fuser](https://github.com/cberner/fuser)로 제공 | Microsoft의 MS-VHDX |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| 레지스트리 | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | 아래에 기재된 레지스트리 형식 및 복구 연구 |

## 참조 도구와 독립 검증 { #reference-tools-and-independent-validation }

- [WMI 리포지토리](artifacts/wmi-repository.md) — 오프라인 디코더 구현과 테스트에 형식 설명 및 독립적인 비교 결과를 참고했습니다. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- Hexastrike의 [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper)는 네이티브 Rust
  `persistence-hunter` 명령어의 지속성 검사 카탈로그, 기본 허용 목록, LOLBAS 스냅샷 및 참조 동작을
  제공했습니다. 해당 MIT 라이선스와 저작권 고지는 `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`에
  보존되어 있습니다. 원본인 [PersistenceSniper](https://github.com/last-byte/PersistenceSniper)가 이 Python
  프로젝트에 영감을 주었습니다. 전체 계보는 [지속성 관련 감사의 말](persistence-hunter/acknowledgements.md)을
  참조하십시오.

- Vincent Thiberville의 [**Boreal**](https://github.com/vthib/boreal)은 `yara-scan` 명령에 컴파일된 YARA 호환 Rust 엔진입니다(MIT 또는 Apache-2.0, 고지는 `THIRD_PARTY_NOTICES/crates.txt`에 있습니다).
- YARAHQ에서 Florian Roth가 관리하는 [**YARA Forge**](https://github.com/YARAHQ/yara-forge)는 `yara-scan`이 요청 시 내려받는 Core, Extended, Full 규칙 패키지를 큐레이션합니다. 규칙은 각 작성자의 저작물로서 각자의 라이선스를 따르며, Juntei는 내려받은 소스를 각 결과와 함께 저장합니다.
- Florian Roth와 Thomas Patzke가 만들고 SigmaHQ 커뮤니티가 관리하는 [**Sigma**](https://github.com/SigmaHQ/sigma)는 `parse-file iis --sigma`와 `auto-parse --sigma`가 사용하는 규칙 형식입니다. 내장된 [IIS 규칙](https://github.com/Yamato-Security/iis-sigma-rules)은 Kumade와 공유하며, SigmaHQ 웹 서버 규칙과 BLuef0x27, OffSeq, Lars Ostmann, Axon Consulting Services의 작업을 바탕으로 조정한 규칙을 포함합니다. 각 규칙의 출처는 [IIS 규칙 출처](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md)에 나와 있습니다. 규칙 평가는 Johannes Pohl의 [**sigma-rust**](https://github.com/jopohl/sigma-rust)를 Yamato Security가 [포크](https://github.com/Yamato-Security/sigma-rust)한 버전이 담당하며, 상관 규칙도 지원합니다.
- Omer Ben-Amram의 [**evtx**](https://github.com/omerbenamram/evtx)는 `persistence-hunter` 변경 시각의 근거가 되는 이벤트 로그와 `carve-evtx`가 복구한 청크 안의 레코드를 읽습니다.

- Maxim Suhanov의 **regf specification**과 **yarp**는 레지스트리 구조, 트랜잭션 로그 재생 및 삭제된 레코드
  복구에 참고가 되었습니다. 그의 **dfir_ntfs**는 INDX 레코드와 인덱스 슬랙 카빙의 참조 구현이었습니다.
- Harel Segev의 **INDXRipper**는 인덱스 슬랙에서 파일 이름을 카빙하기 위한 또 다른 참조 구현입니다.
- **dfir_ntfs**, Joakim Schicht의 **LogFileParser**, Stroz Friedberg의 **ntfs-linker**는 `$LogFile` 검증과
  해석에 참고가 되었습니다. Velocidex의 **go-ntfs**는 공개 NTFS 테스트 증거를 제공했습니다.
- Joachim Metz / libyal 프로젝트인 **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb**, **libpff**는
  상세한 형식 연구와 독립적인 파싱 참조 구현을 제공합니다.
- Fox-IT의 **dissect.esedb**, **dissect.ntfs**, **dissect.target**은 검증 과정에서 사용된 SRUM, UAL,
  `$Secure:$SDS`, SAM 및 Defender에 대한 독립적인 해석을 제공했습니다.
- Stroz Friedberg의 **SIDR**과 libyal의 `esedbexport`는 Windows Search 색인의 독립적인 판독 결과가 되었으며, 그 테이블에
  대해서는 libyal의 **esedb-kb** 노트를, 레코드 형식에 대해서는 Microsoft가 공개한 **Extensible Storage Engine** 소스를
  참고했습니다. Python의 **sqlite3** 모듈과 Fox-IT의 **dissect.target** `search` 플러그인은 그 SQLite 형식의
  독립적인 판독 결과가 되었습니다.
- **The Sleuth Kit**의 `fsstat`는 `mkntfs`로 만든 볼륨의 NTFS 부트 섹터에 대한 참조 구현이었습니다.
- Eric Zimmerman의 일부 도구는 비교에 사용된 필드 이름과 조사관의 기대 사항을 확립했습니다.
- **regipy**, **python-registry**, **Notatin**, **artemis**는 레지스트리 구현, 테스트 또는 샘플 해석을
  제공했습니다.
- **LnkParse3**, AbdulRhmanAlfaifi의 **lnk_parser** 및 **jumplist_parser**, 그리고 JLECmd는 LNK/Jump List에
  대한 독립적인 동작과 공개 테스트 케이스를 제공했습니다.
- Security Ronin의 **prefetch-forensic**과 **forensicnomicon** 프로젝트는 Juntei의 고가치
  Prefetch/Amcache/ShimCache 관찰 항목에 참고가 되었습니다.
- **defender-dump**와 dissect.target은 Defender 격리 구조와 안전한 추출 동작을 이해하기 위한 별도의 구현을
  제공합니다.
- Orange Cyberdefense의 **wddh-parser**는 Defender 탐지 기록 형식을 정리해 주었으며, 그 샘플에는 WMI가
  해당 샘플에 대해 보고한 값이 함께 제공됩니다. Plaso의 `windefender_history` 파서와 Velociraptor의
  `Windows.Applications.DefenderHistory` 아티팩트는 독립적인 참고 자료가 되었습니다.
- Intrinsec의 **mplog_parser**는 **CrowdStrike**와 **artefacts.help**의 엔트리 설명과 함께 Defender 보호 로그의
  참고 자료가 되었습니다. DFIR Artifact Museum은 공개 로그를 제공했습니다.
- **Plaso**, **Chainsaw**, **Velociraptor**는 여러 아티팩트에 걸쳐 파서 비교, 테스트 증거 또는 수집 중심의
  참조 동작을 제공했습니다.
- Obsidian Forensics의 **Hindsight**와 Velocidex의 **SQLiteHunter** 정의는 브라우저 방문 기록, 다운로드, 쿠키 및
  양식 기록에 대한 참고 자료가 되었습니다.
- **Plaso**의 `windows_timeline` 파서, Velocidex의 **SQLiteHunter** ActivitiesCache 정의, **dissect.target**의
  activitiescache 플러그인은 Windows 타임라인 데이터베이스의 참고 자료가 되었으며, Plaso와 dissect.database는
  독립적인 판독 결과를 제공했습니다. DFIR Artifact Museum은 공개 테스트 데이터베이스를 제공했습니다.
- **dissect.target**의 `cam` 플러그인과 그 테스트 데이터베이스는 Capability Access Manager 데이터베이스의 참고 자료가
  되었습니다.
- **Plaso**의 EventTranscript 파서와 그 테스트 데이터베이스는 진단 데이터(`EventTranscript.db`)의 참고 자료가
  되었습니다. Plaso의 테스트 데이터베이스는 Juntei의 테스트에 포함되어 있습니다.
- **Plaso**의 `windows_push_notification` 파서와 Velocidex **SQLiteHunter**의 알림 서비스 정의, 그리고 Zane Gittins가
  **Velociraptor**용으로 작성한 `Windows.Forensics.NotificationsDatabase` 아티팩트는 토스트, 타일, 배지 스키마에 관한
  Microsoft 문서와 함께 Windows 알림 데이터베이스의 참고 자료가 되었습니다. Plaso의 테스트 데이터베이스는 Juntei의
  테스트에 포함되어 있습니다.
- Fox-IT의 **dissect.database**는 `ntds.dit`에 있는 Active Directory 계정의 독립적인 판독 결과를 제공했으며, Fortra의
  **impacket** ESE 리더는 `link_table`의 두 번째 판독 결과를 제공했습니다. dissect.database의 테스트는 GOAD 랩의
  도메인 컨트롤러와 AD LDS 데이터베이스를 제공했습니다.
- Fortra의 **impacket**(`dpapi` 모듈과 `secretsdump`)은 DPAPI 마스터 키, CREDHIST, 자격 증명, 볼트, Wi-Fi 키, `DPAPI_SYSTEM`의 독립적인 판독 결과를 제공했고, DPAPI와 자격 증명 관리자 구조체에 관한 Microsoft 문서는 형식의 참고 자료가 되었습니다. Chromium의 앱 바인딩 암호화에 관해 공개된 연구는 그 키 플래그의 참고 자료가 되었습니다.
- Fox-IT **dissect.database**의 `certlog` 도구와 그 테스트에 포함된 William Billaud의 공개 CA 데이터베이스,
  Microsoft의 [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/), **Velociraptor**와
  **artemis**의 CA 데이터베이스 리더는 AD CS 인증 기관 데이터베이스의 참고 자료가 되었으며, dissect.database와
  Python의 **cryptography** 패키지는 독립적인 판독 결과를 제공했습니다. SpecterOps의 *Certified Pre-Owned*
  연구는 ID 메모가 찾아내는 인증서 템플릿 악용을 설명했습니다.
- **bohops**의 .NET CLR 사용 로그 변조 기법 연구는 런타임이 사용 로그를 기록하는 조건과
  `NGenAssemblyUsageLog` 설정의 참고 자료가 되었습니다.
- AbdulRhman Alfaifi의 **CryptnetURLCacheParser**와 `wincrypt.h`의 URL 캐시 구조체에 관한 Microsoft 문서는
  CryptnetUrlCache의 참고 자료가 되었습니다.
- AboutDFIR에 실린 Andrew Rathbun의 분석 글과 그의 **PCAParser**, **Sygnia**의 연구, **Plaso**의 PCA 파서는
  프로그램 호환성 관리자 로그의 참고 자료가 되었습니다. DFIR Artifact Museum은 공개 파일을 제공했습니다.
- **Plaso**의 PowerShell 트랜스크립트 파서와 그 영어 및 독일어 테스트 트랜스크립트는, 트랜스크립트를 기록하는
  PowerShell 소스 코드와 함께 PowerShell 트랜스크립트의 참고 자료가 되었습니다.
- **Plaso**의 bash, zsh, fish 기록 파서와 그 테스트 파일은, 기록을 쓰고 읽는 bash, zsh, fish, ksh93,
  CPython, libedit, Node.js의 소스 코드와 함께 셸 기록의 참고 자료가 되었습니다.
- **Plaso**의 Windows 방화벽 파서와 그 테스트 로그는, 로그 필드에 관한 Microsoft의 문서와 함께 Windows 방화벽
  로그의 참고 자료가 되었습니다. plaso의 테스트 로그는 Juntei의 테스트에 포함되어 있습니다.
- ogmini의 **Notepad-State-Library**(MIT)와 블로그 글은 AbdulRhman Alfaifi의 글 *Exploring Windows Artifacts: Notepad Files*, 그의 **notepad_parser**(MIT 또는 Apache-2.0), **Velociraptor**의 `Windows.Forensics.NotepadParser` 아티팩트와 함께 Windows 11 메모장의 탭 및 창 파일의 참고 자료가 되었습니다. Notepad-State-Library와 notepad_parser의 공개 테스트 파일은 Juntei의 테스트에 포함되어 있으며, notepad_parser는 독립적인 판독 결과가 되었습니다.
- Microsoft의 작업 스케줄러 스키마는 예약된 작업 파일의 참고 자료가 되었으며, DFIR Artifact Museum은
  Windows 10과 Windows Server 2022의 공개 작업 파일을 제공했습니다. Microsoft의
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  .JOB 파일 형식은 작업 스케줄러 1.0 `.job` 파일의 참고 자료가 되었고, **Plaso**의 `winjob` 파서가 두 번째
  참고 자료가 되었습니다. Plaso의 `wintask.job` 테스트 파일은 Juntei의 테스트에 포함되어 있습니다.
- **Apache httpd**, **Nginx**, **Apache Tomcat**의 문서와 소스 코드는 웹 서버 액세스 로그의 참고 자료가
  되었으며, **Plaso**의 Apache 액세스 로그 파서는 독립적인 판독 결과를 제공했습니다. Plaso의
  `apache_access.log` 테스트 파일과 DFIR Artifact Museum의 Nginx 로그는 Juntei의 테스트에 포함되어 있습니다.
- Abel Cheung의 **rifiuti2**는 휴지통 `$I` 파일의 참고 자료가 되었으며, libyal의 **dtformats**
  문서가 그 형식을 설명합니다.
- Alexis Brignoni의 **DLEAPP**는 예상 결과가 포함된 AnyDesk 실습 로그와 인코딩 및 시계의 측정 결과를
  제공했습니다. **Plaso**의 TeamViewer 파서와 테스트 파일, DFIR Artifact Museum에 있는 실습 로그 발췌본을
  포함한 Synacktiv의 글 *Legitimate RATs*, Fox-IT의 **dissect.target** 원격 액세스 플러그인은 AnyDesk,
  TeamViewer, Splashtop, RustDesk 로그의 참고 자료가 되었습니다. 랜섬웨어 공격에 악용된 정상 도구에 관한
  JPCERT/CC와 Trend Micro의 JSAC 2023 분석은 일본어 환경의 컴퓨터에 남은 Atera 명령 로그를 보여 주었습니다.
- Mandiant의 **BitsParser**(Apache-2.0)와 ANSSI의 **bits_parser**(MIT)는 BITS 대기열의 작업 레코드와 파일 레코드의
  참고 자료가 되었습니다. BitsParser는 `qmgr.db`의 독립적인 판독 결과도 되었으며, Fox-IT의 **dissect.esedb**는
  비교를 위해 작성한 두 번째 디코딩에서 행을 읽었습니다.
- ANSSI의 **bmc-tools**와 이 형식에 관한 CERT-FR 공지, BSI의 **RdpCacheStitcher**, **Velociraptor**의
  RDPCache 아티팩트, **dissect.target**의 RDP 캐시 플러그인은 RDP 비트맵 캐시의 참고 자료가 되었으며,
  **FreeRDP**의 영구 비트맵 캐시와 인터리브 RLE 디코더도 참고했습니다.
- Joachim Metz의 **libwtcdb**에 있는 Windows 탐색기 썸네일 캐시 형식 문서, Eric Kutcher의 **Thumbcache Viewer**,
  Fox-IT의 **dissect.thumbcache**는 썸네일 캐시의 참고 자료가 되었으며, dissect.thumbcache는 독립적인 판독 결과도
  제공했습니다. Yogesh Khatri가 자신의 **Velociraptor** ThumbCache 아티팩트로 공개한 연구는 컴퓨터 자체의 디스크
  밖에 있는 파일의 식별자를 설명했습니다. DFIR Artifact Museum은 공개된 Windows 10 및 11 캐시를, dfirlabs의
  Greendale 표본(specimens)은 Windows 7 캐시와 그 Windows Search 색인을 제공했습니다.

## 사양과 연구 { #specifications-and-research }

Shell Links, Compound Binary Files, NTFS/SAM 프로토콜, 레지스트리/서비스/작업 구조, 원격 데스크톱
프로토콜에 대한 Open Specifications와 API 문서를 공개한 Microsoft에 감사드립니다. 또한 이러한 아티팩트를 실무자가 이해할 수 있도록
해 준 AppCompatCache, Amcache, SRUM, Prefetch, 레지스트리 및 NTFS 포렌식 연구의 저자들에게도 감사드립니다.

그룹 정책 분석은 Microsoft의
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) 및
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) 사양을 따릅니다.

## 테스트 증거 { #test-evidence }

Andrew Rathbun의 [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum), NIST CFReDS,
Plaso, rifiuti2, Regipy, Artemis, Orange Cyberdefense의 wddh-parser, 파서 테스트 저장소 및 기타 적절한 라이선스를 갖춘 컬렉션의 공개 증거 덕분에 실제
Windows 데이터를 대상으로 한 회귀 테스트가 가능합니다. Juntei는 포함된 테스트 파일 옆에 출처/라이선스 고지를
함께 보관합니다. 도메인 컨트롤러 데이터베이스는 James Smith의
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/)에서 가져온
것으로, DFIR Artifact Museum이 그의 허가를 받아 재배포합니다.

## 기여자 { #contributors }

경계 사례를 제공해 주신 모든 Juntei 및 Yamato Security 파서 기여자, 리뷰어, 이슈 보고자, 사용자 여러분께
감사드립니다. 현재 기여자 목록은 GitHub의 [Juntei 기여자 페이지](https://github.com/Yamato-Security/juntei/graphs/contributors)에
있습니다.

## 라이선스 { #license }

Juntei는 [Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5)로 배포되며, 저작권은 Shirofune Security Co., Ltd.에 있습니다. 버전 1.0.0 이전에는 소스 코드가
AGPLv3로 공개되었습니다. Juntei를 빌드하는 데 사용된 크레이트와 기타 서드 파티 코드 및 데이터의 라이선스는
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES)에 있습니다.
