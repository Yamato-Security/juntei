# 아티팩트 가이드 { #artifact-guide }

[**72개 범주에 속하는 아티팩트 295종**](../overview/supported-evidence.md#individual-artifacts)

Windows는 파일 시스템, 레지스트리, 호환성 데이터베이스, 사용자 인터페이스 기록, 리소스 사용량 기록 및
보안 제품에 서로 겹치는 흔적을 보존합니다. Juntei는 이러한 출처를 파싱하지만, 각 출처가 무엇을
의미하는지는 여전히 조사자가 해석해야 합니다.

## 질문별 아티팩트 선택 { #choose-an-artifact-by-question }

| 조사 질문 | 시작점 | 교차 검증 |
|---|---|---|
| 어떤 정책이 이 컴퓨터에 시작 스크립트를 배포했는가? | [레지스트리의 그룹 정책 상태](group-policy.md#registry) | [그룹 정책 파일](group-policy.md#files), [Prefetch](prefetch.md) |
| 어떤 PowerShell 명령줄이 저장되었는가? | [PowerShell 기록](powershell-history.md) | PowerShell 이벤트 로그, 프로세스 원격 분석, Prefetch |
| PowerShell 세션에서 무엇이 실행되었고 무엇이 표시되었는가? | [PowerShell 트랜스크립트](powershell-transcripts.md) | [PowerShell 기록](powershell-history.md), PowerShell 이벤트 로그, 프로세스 원격 분석 |
| Git Bash, WSL 배포판 또는 Python 및 Node.js 프롬프트에서 무엇을 입력했는가? | [Unix 셸 및 REPL 기록](shell-history.md) | [PowerShell 기록](powershell-history.md), 프로세스 생성 이벤트, [Prefetch](prefetch.md), `$MFT` 및 USN 저널 |
| 이 실행 파일이 실행되었는가? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), 이벤트 로그 |
| Windows 11에서 사용자가 프로그램을 마지막으로 실행한 것은 언제이며, 그 프로그램은 충돌했는가? | [프로그램 호환성 관리자 로그](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| 각 계정으로 어떤 .NET Framework 프로그램이 실행되었고, 그 프로그램은 어떤 라이브러리를 로드했는가? | [.NET CLR 사용 로그](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), 프로세스 생성 이벤트, `$MFT` 및 USN 저널 |
| 이 파일이 존재한 적이 있는가? | [Amcache](amcache.md), [$MFT](mft.md) | [USN 저널](usn-journal.md), [$I30](i30.md), [Windows Search 색인](windows-search.md), ShimCache |
| 이 컴퓨터에 어떤 파일, 이메일, 페이지가 있었고 문서에는 무슨 내용이 적혀 있었는가? | [Windows Search 색인](windows-search.md) | [$MFT](mft.md), [USN 저널](usn-journal.md), [Outlook](outlook.md), [웹 브라우저](browser.md) |
| 사용자가 살펴본 사진, 동영상, 문서는 삭제된 뒤라도 어떤 모습이었는가? | [썸네일 캐시](thumbcache.md) | [Windows Search 색인](windows-search.md), [휴지통](recycle-bin.md), [$MFT](mft.md), [USN 저널](usn-journal.md) |
| 파일이 언제 생성, 이름 변경 또는 삭제되었는가? | [USN 저널](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), Defender 격리 데이터 |
| 사용자가 무엇을 언제 휴지통으로 삭제했는가? | [휴지통](recycle-bin.md) | [USN 저널](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| 메타데이터가 변경되기 전에 어떤 이름 또는 타임스탬프가 존재했는가? | [$LogFile](logfile.md) | [$MFT](mft.md), [USN 저널](usn-journal.md), [$I30](i30.md) |
| 파일의 소유자는 누구이며, 누가 변경할 수 있는가? | [$Secure:$SDS](secure-sds.md) 및 [$MFT](mft.md) | [SAM](sam.md), Security 이벤트 로그 |
| 바로 가기 또는 Prefetch 파일의 대상은 어느 볼륨에 있었는가? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [USB 장치](usb.md) |
| 사용자가 무엇을 열었는가? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Windows 타임라인](activities-cache.md), SRUM, Prefetch |
| 메모장에 입력하고 저장하지 않은 텍스트는 무엇이며, 메모장에서 어떤 파일이 열려 있었는가? | [메모장 탭](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` 및 USN 저널 |
| 사용자가 어떤 프로그램과 파일을 열었고, 프로그램을 얼마나 오래 사용했는가? | [Windows 타임라인](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| 어떤 프로그램이 카메라, 마이크 또는 위치를 언제 사용했는가? | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), 프로세스 생성 이벤트 |
| Windows 진단 데이터는 사용된 앱, 장치, 페이지에 대해 무엇을 기록했는가? | [진단 데이터](event-transcript.md) | [웹 브라우저](browser.md), [Windows 타임라인](activities-cache.md), [SRUM](srum.md), 이벤트 로그 |
| 프로그램이 대량의 데이터를 전송했는가? | [SRUM](srum.md) | 방화벽, 프록시, DNS, 패킷 또는 EDR 텔레메트리 |
| 사용자가 어떤 웹사이트를 방문했고, 무엇을 다운로드했는가? | [웹 브라우저](browser.md), [Internet Explorer와 레거시 Edge](webcache.md) | 프록시 및 DNS 로그, `$MFT` 및 USN 저널, Defender, SRUM |
| 방화벽이 어떤 주소에서 어떤 포트로 가는 연결을 허용하거나 차단했는가? | [Windows 방화벽 로그](firewall.md) | Security 5156 및 5157 이벤트, [SRUM](srum.md), [네트워크](networks.md), 프록시 및 DNS 로그, 원격 컴퓨터의 로그 |
| `certutil`이나 Windows가 URL로 무엇을 다운로드했고, 그 파일이 아직 캐시에 남아 있는가? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), 프로세스 생성 이벤트, 프록시 및 DNS 로그, `$MFT` 및 USN 저널 |
| 프로그램이 BITS로 무엇을 다운로드 또는 업로드하도록 대기열에 넣었고, 작업이 끝나면 무엇이 실행되는가? | [BITS 작업](bits.md) | BITS-Client 이벤트 로그, 프로세스 생성 이벤트, [Prefetch](prefetch.md), `$MFT` 및 USN 저널, 프록시 로그 |
| 사용자가 누구와 이메일을 주고받았고, 무엇이 첨부되었는가? | [Outlook](outlook.md) | 메일 서버 및 게이트웨이 로그, `$MFT` 및 USN 저널, Defender, LNK 및 Jump Lists |
| 어떤 앱이 알림을 표시했고, 메시지, 경고, 미리 알림에는 무슨 내용이 있었는가? | [Windows 알림](notifications.md) | 앱 자체의 데이터, [SRUM](srum.md), [Outlook](outlook.md), [웹 브라우저](browser.md) |
| 어떤 웹 요청이 IIS에 도달했고, 어떤 요청이 HTTP.sys에서 거부되었는가? | [IIS W3C 및 HTTPERR 로그](../commands/execution.md#parse-file-iis) | 웹 애플리케이션 로그 및 프로세스 생성 이벤트 |
| 어떤 요청이 Apache, Nginx 또는 Tomcat 서버에 도달했고, 그중 공격으로 보이는 요청이 있었는가? | [웹 액세스 로그](web-access-logs.md) | 웹 애플리케이션 로그, 웹 루트의 파일(`$MFT` 및 USN 저널), 프로세스 생성 이벤트 |
| 어떤 클라이언트와 계정이 어느 날에 이 서버를 사용했는가? | [사용자 액세스 로깅 (UAL)](ual.md) | Security 이벤트 로그, SMB 및 RDP 로그, 방화벽 로그 |
| 누가 AnyDesk, TeamViewer, Splashtop, RustDesk, Atera 또는 ScreenConnect로 어디에서 연결했으며, 무엇을 전송하거나 실행했습니까? | [원격 액세스 도구 로그](remote-access-logs.md) | 서비스 생성 및 로그온 이벤트, [Prefetch](prefetch.md), [Amcache](amcache.md), 방화벽 및 프록시 로그 |
| 사용자가 원격 데스크톱으로 접속한 컴퓨터에서 무엇을 보았는가? | [RDP 비트맵 캐시](rdp-cache.md) | [원격 액세스 (사용자 측)](remote-access.md), [Jump Lists](jump-lists.md), 원격 컴퓨터의 로그온 이벤트 및 [UAL](ual.md) |
| 어떤 도메인 계정이 생성, 삭제되거나 권한 있는 그룹에 추가되었으며, 어떤 계정이 위임할 수 있는가? | [Active Directory 계정](ntds.md) | 도메인 컨트롤러의 Security 이벤트 로그(4720, 4726, 4728, 4732, 4756), [Active Directory의 그룹 정책](group-policy-ad.md) |
| GPO가 작업, 스크립트 또는 관리자를 여러 컴퓨터에 배포했으며, 그 대상은 어느 컴퓨터입니까? | [Active Directory의 그룹 정책](group-policy-ad.md) | 컴퓨터의 그룹 정책 이벤트 로그, [작업 스케줄러 캐시](taskcache.md), [서비스](services.md), [SAM](sam.md) |
| 지속성이 구성되었는가? | [서비스](services.md), [TaskCache](taskcache.md), [레지스트리](registry.md) | 이벤트 로그, Prefetch, `$MFT` |
| 어떤 예약된 작업이 등록되어 있으며, 각각 무엇을 어떤 계정으로 언제 실행합니까? `.job` 작업은 마지막으로 언제 실행되었습니까? | [예약된 작업 파일](scheduled-tasks.md) | [TaskCache](taskcache.md), 작업 스케줄러 및 Security 이벤트 로그, [Prefetch](prefetch.md) |
| 어떤 이벤트가 저장된 명령이나 스크립트를 트리거하며, 이때 무엇이 실행되도록 설정되어 있는가? | [WMI 리포지토리](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Defender가 무엇을 탐지했고, 그에 대해 어떤 조치를 했는가? | [Defender 탐지 기록](defender-history.md) | [Defender 격리 데이터](defender-quarantine.md), 이벤트 로그 |
| Defender가 어떤 프로그램을 검사했으며, 어떤 명령줄과 파일을 보고했는가? | [Defender 보호 로그](defender-logs.md) | [Defender 탐지 기록](defender-history.md), [Prefetch](prefetch.md), 이벤트 로그 |
| Defender가 무엇을 제거했는가? | [Defender 격리 데이터](defender-quarantine.md) | 이벤트 로그, `$MFT`, USN 저널 |
| 로컬 계정이 추가되거나 변경되었는가? | [SAM](sam.md) | Security 이벤트 로그 및 레지스트리 트랜잭션 기록 |
| 사용자는 어떤 서버와 사이트의 자격 증명을 저장했으며, 컴퓨터는 어떤 Wi-Fi 네트워크를 알고 있었는가? | [DPAPI 자격 증명 및 키](dpapi.md) | 로그온 이벤트(4624, 그리고 명시적 자격 증명을 사용한 4648), [원격 액세스 (사용자 측)](remote-access.md), [네트워크](networks.md), [LSA 비밀 정보](lsa-secrets.md) |
| 누가 CA에서 인증서를 받았으며, 어떤 ID의 인증서인가? 그 인증서로 다른 사람으로 로그온할 수 있는가? | [AD CS 인증 기관 데이터베이스](certlog.md) | 도메인 컨트롤러의 Security 이벤트 로그(인증서 필드가 있는 이벤트 4768), CA 감사 이벤트, [UAL](ual.md) |

## 필드보다 경고를 먼저 읽기 { #read-warnings-before-fields }

모든 아티팩트 페이지는 같은 순서를 따릅니다.

1. **그것이 무엇인지**, 그리고 어떤 질문에 답할 수 있는지.
2. **어디에서 찾을 수 있는지**, 그리고 수집이 그것에 어떤 영향을 주는지.
3. **그것이 증명하는 것과 증명하지 않는 것.**
4. Juntei로 **파싱하는 방법.**
5. **모든 출력 필드를 읽는 방법.**
6. 독립적인 증거와 **상관 분석하는 방법.**
7. 저수준 연구를 위한 **추가 정보.**

!!! danger "특이한 레코드를 악의적 행위의 증거로 단정하지 마십시오"
    Juntei는 분석가가 해석할 증거를 파싱합니다. Persistence Hunter 검사는 계속 사용할 수 있지만, 시작 항목 설정도 정상적인 관리 작업일 수 있습니다. 악의적이라고 판단하기 전에 관찰 내용을 컨텍스트 및 독립적인 증거와 연계하십시오.
