# 지원하는 증거 유형 { #supported-evidence }

[**72개 범주에 속하는 아티팩트 295종**](#individual-artifacts)

| 증거 출처 | Juntei 명령어 | 가장 유용한 용도 | 중요한 제한 사항 |
|---|---|---|---|
| Amcache | `parse-registry amcache` | 파일 인벤토리, 경로, SHA-1, PE 메타데이터, 장치 | 존재는 실행이 아니며, 게시자는 서명 검증이 아님 |
| NTFS `$MFT` | `parse-ntfs mft` | 파일, 삭제된 레코드, 경로, 타임스탬프, ADS | 재사용된 레코드와 타임스톰핑으로 인해 오해할 수 있음 |
| NTFS `$LogFile` | `parse-ntfs logfile` | redo/undo 메타데이터, 이전 이름과 타임스탬프, USN 저널에 대한 쓰기 | 순환 구조로 보존 기간이 짧음, 메타데이터 시간은 트랜잭션 시간이 아님, 재생하지 않음 |
| Prefetch | `parse-file prefetch` | 프로그램 실행, 실행 횟수, 최근 실행 시간, 로드된 파일 | 제한된 실행 시간 기록만 보존됨 |
| 프로그램 호환성 관리자 로그(Windows 11) | `parse-file pca` | 각 프로그램의 마지막 실행, 종료 코드가 포함된 비정상 종료, 차단된 드라이버와 실패한 설치 프로그램, 그리고 이에 대한 Amcache 프로그램 ID | 일부 실행만 기록됨(명령줄이나 예약된 작업에서의 실행은 기록되지 않음), 실행 시간은 마지막 실행뿐임 |
| .NET CLR 사용 로그 | `parse-file clr-usage-logs` | 각 계정으로 실행된 .NET Framework 프로그램의 이름과 그 프로그램이 로드한 GAC 어셈블리 및 네이티브 이미지 | 파일에 시간이 없음(파일의 `$MFT` 시간을 확인), 정상 종료 시에만 하루 최대 한 번 기록되며, 테스트한 런타임 빌드에서는 레지스트리 값이 설정된 경우에만 기록됨 |
| USN 저널 `$J` | `parse-ntfs usn-journal` | 생성, 삭제, 이름 변경, 쓰기, 과거 경로 | 순환 저널이며, 파일 내용이 아니라 변경 사항을 기록함 |
| 디렉터리 인덱스 `$I30` | `parse-ntfs i30` | 디렉터리 내 파일, 인덱스 슬랙에 남아 있는 삭제되었거나 이름이 변경되었을 수 있는 파일의 이름, 시간, 크기 | 슬랙은 부분적이며 엔트리가 언제 제거되었는지 알려 주지 않음 |
| NTFS 부트 섹터 `$Boot` | `parse-ntfs boot` | LNK, Jump Lists, Prefetch가 기록하는 볼륨 일련 번호, 지오메트리와 `$MFT` 위치, 호스트 간 비교를 위한 부트 코드 해시 | 일련 번호는 변경되거나 중복될 수 있음, 부트 코드가 다른 것은 단서이지 부트킷의 증명이 아님 |
| NTFS 보안 설명자 `$Secure:$SDS` | `parse-ntfs secure-sds` | `$MFT`의 `SID`에 따른 파일의 소유자와 ACL, NULL DACL과 허용 범위가 넓은 ACL | 소유자는 변경될 수 있음, ACL은 누가 액세스할 수 있는지를 나타낼 뿐 누가 액세스했는지가 아님 |
| SRUM | `parse-ese srum` | 앱/사용자별 네트워크 및 리소스 사용량 | 보통 집계된 값이며, 패킷이나 목적지 수준의 증명이 아님 |
| 사용자 액세스 로깅 (UAL) | `parse-ese ual` | 어떤 클라이언트 주소와 계정이 Windows Server의 역할(파일 공유, Active Directory, DHCP, IIS)을 어느 날에 사용했는지 | 요청은 하나씩 기록되지 않고 날짜별로 집계됨, 주소가 NAT나 프록시일 수 있음, 더티 상태의 `Current.mdb`에는 최신 변경 사항이 빠져 있음 |
| Internet Explorer와 레거시 Edge(WebCache) | `parse-ese webcache` | 방문한 페이지와 파일 탐색기에서 연 로컬 파일, 다운로드한 파일과 그 출처, 쿠키, HTTP 헤더가 포함된 캐시된 파일 | 방문 기록 항목은 각 방문이 아니라 마지막 방문이 기록된 URL임, 삭제된 항목은 복구되지 않음, 더티 상태의 데이터베이스에는 최신 변경 사항이 빠져 있음 |
| [IIS W3C 및 HTTPERR 로그](../commands/execution.md#parse-file-iis) | `parse-file iis` | 웹 요청, 상태 코드, HTTP.sys 오류 및 선택적 Sigma 규칙 일치 결과 | HTTP.sys가 요청이 IIS에 도달하기 전에 거부할 수 있습니다. 규칙 일치만으로 공격 성공을 입증할 수 없습니다. |
| [Apache, Nginx 및 Tomcat 액세스 로그](../artifacts/web-access-logs.md) | `parse-file web-access-logs` | UTC 시간과 기록된 UTC 오프셋이 포함된 웹 요청, 상태 코드, 사용자, 사용자 에이전트 및 선택적 Sigma 규칙 일치 결과 | 요청 본문은 기록되지 않습니다. 클라이언트가 프록시일 수 있습니다. 규칙 일치만으로 공격 성공을 입증할 수 없습니다. |
| Windows Search 색인 | `parse-ese windows-search`(`Windows.edb`), `parse-sqlite windows-search`(`Windows.db`, Windows 11 22H2 이후) | 인덱서가 읽은 모든 파일, 폴더, 이메일, 웹 페이지와 그 경로, 크기, 소유자, 파일 시간, 색인된 시간, 제목, 작성자, 텍스트 발췌, 컴퓨터 이름. 마지막 크롤 이후 삭제된 항목 | 시간은 인덱서가 복사한 값임, 색인은 인덱서가 항목을 읽었음을 보여 줄 뿐 사용자가 열었음을 보여 주지 않음, 더티 상태의 `Windows.edb`에는 트랜잭션 로그에 있는 변경 사항이 빠져 있음, `-wal` 파일 없이 수집한 SQLite 데이터베이스에는 최신 변경 사항이 빠져 있음 |
| 썸네일 캐시 | `parse-file thumbcache` | 탐색기가 사용자의 사진, 동영상, 문서, 폴더로 만든 썸네일로, 원본 파일보다 오래 남을 수 있음. 각 이미지(`--extract`로 저장), 그 SHA-256, 그리고 Windows Search 색인이 파일의 경로와 연결하는 캐시 ID. 카빙한 엔트리 | Windows Vista의 원본 파일 수정 시간 외에는 시간이 없음, 대부분의 엔트리는 어느 파일의 것인지 나타내지 않음, 디스크 정리로 캐시가 지워질 수 있음 |
| 웹 브라우저(Chromium 및 Firefox 기반) | `parse-sqlite browser` | 방문한 페이지와 방문 경위, 다운로드한 파일과 그 출처, 쿠키, 웹 양식에 입력한 값. 삭제된 방문, 다운로드 및 양식 항목의 복구 | 방문은 리디렉션, 프레임 또는 다른 프로그램이 연 페이지일 수 있음, Chromium의 쿠키 값은 암호화되어 있음, 브라우저가 0으로 덮어쓰거나 체크포인트를 수행하면 삭제된 항목은 사라짐 |
| Windows 타임라인(`ActivitiesCache.db`) | `parse-sqlite activities-cache` | 계정별로 사용자가 연 애플리케이션과 파일, 애플리케이션을 사용한 시간, 복사와 붙여넣기, 동기화된 클립보드 텍스트. 업로드 대기 중인 작업과 삭제된 활동의 복구 | 활동이 계정의 다른 장치에서 동기화된 것일 수 있음, 활동을 보고하는 애플리케이션만 여는 파일의 이름을 남김, 레코드는 약 30일(복사와 붙여넣기는 7일) 후 만료됨 |
| [Capability Access Manager](../artifacts/capability-access.md)(`CapabilityAccessManager.db`, `CapabilityConsentStorage.db`) | `parse-sqlite capability-access` | 어떤 패키지 앱과 데스크톱 프로그램이 카메라, 마이크, 위치 및 기타 기능을 언제(시작과 종료) 어떤 사용자 SID로 사용했는지. 액세스가 꺼져 있을 때 요청한 앱. 개인 정보 설정. 삭제된 행의 복구 | 행은 사용이 끝날 때 기록되므로 진행 중인 사용은 없음. 최신 Windows 11만 해당(이전 버전은 마지막 사용을 레지스트리의 `ConsentStore` 키에 보관하며, 이 명령은 그 키를 읽지 않음) |
| [진단 데이터](../artifacts/event-transcript.md)(`EventTranscript.db`) | `parse-sqlite event-transcript` | Windows가 보낸 진단 데이터 이벤트: 앱 포커스와 입력 요약, 앱 실행, Edge 탐색, 소프트웨어 및 장치 이벤트와 그 태그 및 JSON 페이로드. 삭제된 이벤트의 복구 | 진단 데이터 뷰어가 켜져 있는 동안에만 존재함. 기본적으로 최대 30일 또는 1GB까지 보관함. 시간은 원격 분석 클라이언트의 시계이며 시스템 시계와 어긋날 수 있음 |
| Outlook(PST, OST, MSG, OFT) | `parse-file outlook` | 보낸 사람, 받는 사람, 시각, 첨부 파일이 포함된 이메일. 연락처, 일정 항목, 작업. 폴더, 숨겨진 설정 항목, 저장된 그대로의 모든 속성 | 보낸 사람의 주소는 위조될 수 있음, 더 이상 어느 폴더에도 없는 항목은 복구되지 않음, 오프라인 주소록, 자동 완성 및 기타 Outlook 파일은 아직 읽지 않음 |
| Windows 알림(`wpndatabase.db`) | `parse-sqlite notifications` | 각 사용자의 앱이 보낸 토스트, 타일, 배지, 원시 알림과 그 도착 및 만료 시간, 페이로드의 텍스트, 시작 인수, 이미지, 작업. 알림을 받도록 등록된 모든 앱과 그 설정. 푸시 채널. 삭제된 알림 복구 | 알림은 Windows가 받았다는 뜻일 뿐 사용자가 보았다는 뜻은 아님, Windows는 만료되지 않은 알림과 앱별 최신 알림만 보관함, 텍스트는 앱이 작성한 내용임, 초기 Windows 10의 `appdb.dat`는 읽지 않음 |
| LNK 바로 가기 | `parse-file lnk` | 열린 대상, 인수, 볼륨, 공유, 원본 머신 | 대상이 실행되지 않아도 바로 가기가 생성될 수 있음 |
| Jump Lists | `parse-file jump-lists` | 애플리케이션이 연 항목, 고정, 사용 내역 및 포함된 LNK 데이터 | 애플리케이션별로 동작과 보존 방식이 다름 |
| 메모장 탭 | `parse-file notepad-tabs` | Windows 11 메모장에 입력하고 저장하지 않은 텍스트, 편집을 재생한 파일의 저장되지 않은 변경 사항, 메모장에서 열려 있던 파일, 창의 탭 순서 | 마지막 세션만 남음. 입력 시간 없음. 최근 버전에서는 저장된 파일의 탭에 텍스트가 없음 |
| PowerShell PSReadLine 기록 | `parse-file powershell-history` | 저장된 명령줄, 사용자, 호스트 및 소스 줄 번호 | 명령별 타임스탬프 없음. 파일 수정 시각은 메타데이터일 뿐임 |
| PowerShell 트랜스크립트 | `parse-file powershell-transcript` | 명령과 그 출력. 각 세션의 사용자, 컴퓨터, 호스트 애플리케이션, 프로세스. 호출 헤더가 있으면 각 명령의 시작 시간 | 오프셋 없는 로컬 시간. 호출 헤더가 없으면 명령에 시간이 없음. `-Command`로 실행한 스크립트는 명령을 기록하지 않음 |
| Unix 셸 및 REPL 기록(Git Bash, WSL, Python, Node.js) | `parse-file shell-history` | bash, zsh, fish, ksh93와 Python 및 Node.js 프롬프트에서 입력한 명령. 사용자, WSL 배포판, 셸이 기록한 경우 시간 | 대부분의 항목에 시간이 없음(bash는 `HISTTIMEFORMAT`이 있을 때만 타임스탬프를 기록함). 대부분의 셸은 종료될 때 기록을 저장하며, 기록은 끄거나 편집할 수 있음. WSL 2 디스크는 읽지 않음 |
| RDP 비트맵 캐시(`Cache????.bin`, `bcache*.bmc`) | `parse-file rdp-cache` | 사용자가 원격 데스크톱 클라이언트로 본 원격 화면의 타일. 이미지와 캐시 파일별 콜라주로 저장됨 | 시간이나 컴퓨터 이름이 없음. 하나의 캐시에 여러 세션이 섞여 있음. 타일은 화면 전체가 아니라 화면의 조각임 |
| 휴지통(`$I` 파일) | `parse-file recycle-bin` | 사용자가 휴지통으로 삭제한 항목: 원래 경로, 크기, 삭제 시각, 사용자, 삭제된 콘텐츠가 아직 남아 있는지 여부 | Shift+Delete와 대부분의 프로그램은 휴지통을 거치지 않음, 휴지통을 비우면 `$I` 파일이 삭제됨 |
| 원격 액세스 도구 로그(AnyDesk, TeamViewer, Splashtop, RustDesk, Atera, ScreenConnect) | `parse-file remote-access` | 상대방의 ID, 이름, 주소가 포함된 연결, 각 연결의 승인 방식, 세션 시작과 종료, 파일 전송, AnyDesk 명령줄, Atera로 실행한 명령과 그 출력, ScreenConnect 릴레이 | 연결 레코드로는 상대편에 누가 있었는지, 무엇을 했는지 알 수 없습니다. 도구와 로그마다 시계가 다릅니다 |
| ShimCache | `parse-registry shimcache` | 과거 실행 파일 경로와 호환성 검사 | 종료될 때까지 캐시가 플러시되지 않을 수 있음, 엔트리만으로는 실행이 아님 |
| Defender 탐지 기록 | `parse-file defender-history` | 격리되지 않은 것을 포함한 모든 탐지: 위협, 상태, 사용자, 프로세스, 리소스, 해시 | 탐지는 제품의 판정이며, 위협이 실행되었거나 제거되었다는 증명이 아님 |
| Defender 보호 로그(`MPLog`, `MPDetection`) | `parse-file defender-logs` | Defender가 파일을 검사하게 만든 프로그램, 탐지와 치료, 보고된 명령줄, 해시가 포함된 클라우드 조회, 차단된 파일, 동작 모니터링, 제외, 서비스 시작과 버전 | 보존 기간이 일정하지 않습니다. 일부 블록은 오프셋 없는 로컬 시간을 기록합니다. 탐지는 제품의 판정입니다 |
| Defender 격리 데이터 | `parse-file defender-quarantine` | 탐지, 원래 경로, 해시, 다운로드 출처, 복구된 바이트 | 탐지 이름은 제품의 판정임, 추출은 위험함 |
| 레지스트리 하이브 | `parse-registry read` | 구성, 지속성, 삭제/재생된 값 | 키 시간은 값의 시간이 아님, 라이브 하이브에는 트랜잭션 로그가 필요함 |
| 서비스 | `parse-registry services` | 서비스/드라이버 지속성과 실패 시 동작 | 구성은 서비스가 시작되었음을 증명하지 않음 |
| RecentDocs | `parse-registry recent-docs` | 사용자별 최근에 연 파일과 폴더 | 각 목록에서 가장 최근 항목만 근거 있는 열기 시간을 얻음 |
| Microsoft Office | `parse-registry office` | 각 Office 애플리케이션이 연 문서와 폴더 및 그 시간, 사용자가 매크로를 활성화한 문서, 매크로 설정과 신뢰할 수 있는 위치 | 매크로 활성화는 매크로가 실행되었다는 증명이 아님, 신뢰 레코드의 경로는 Office가 기록한 그대로 저장됨 |
| 열기 및 다른 이름으로 저장 대화 상자 | `parse-registry open-save-mru` | 공용 대화 상자를 통해 열거나 저장한 파일(확장자별), 그리고 이를 사용한 프로그램과 폴더 | 각 목록의 가장 최근 엔트리만 날짜가 있음, 열기와 저장을 구분하지 않음 |
| TaskCache | `parse-registry taskcache` | 예약된 작업의 동작, 메타데이터, 숨겨진 작업 | 런타임 증명을 위해 작업 XML 및 이벤트 로그와 상관 분석 필요 |
| 예약된 작업 파일 | `parse-file scheduled-tasks` | 각 작업의 동작, 계정, 문장으로 나타낸 트리거와 그 시간대 기준, 설정, 등록 정보, 그리고 `.job` 파일의 마지막 실행 시간, 종료 코드, 상태 | 등록 날짜는 작업을 등록한 쪽이 기록한 값이므로 없거나 사실과 다를 수 있음, 트리거는 일정이지 실행이 아님, `.job` 파일에는 마지막 실행만 현지 시간으로 남고 계정은 없음 |
| [WMI 리포지토리](../artifacts/wmi-repository.md) | `parse-file wmi-repository` | 네임스페이스, 클래스, 인스턴스 및 이벤트 필터와 소비자 간 연결 | 인덱스에 구독이 남아 있어도 활성화되었거나 실행되었다고 단정할 수 없습니다. |
| 부팅 구성 (BCD) | `parse-registry bcd` | 부팅 항목, 복구 비활성화, 실패 무시, 테스트 서명, 무결성 검사 비활성화, 안전 모드와 각각이 설정된 시점 | 저장소가 수집되지 않는 경우가 많음(EFI 시스템 파티션, `\Boot`), 설정은 상속됨 |
| 레지스트리 자동 실행 | `parse-registry persistence` | Run 키, Winlogon, IFEO, AppInit/AppCert DLL, LSA 패키지, COM 하이재킹 및 기타 자동 실행 위치 | 구성이지 실행의 증명이 아님, 대부분의 엔트리는 Windows 기본값임 |
| 애플리케이션 호환성 | `parse-registry app-compat` | 호환성 레이어, 프로그램 호환성 관리자가 실행을 확인한 프로그램, CIT 프로그램 및 모듈 사용, 사용자 지정 shim 데이터베이스 | 프로그램 호환성 관리자 엔트리에는 실행 시간이 없음, CIT 데이터는 대부분 Windows 7 및 8의 것임 |
| FeatureUsage, RecentApps, 고정 항목 | `parse-registry feature-usage` | 사용자가 각 애플리케이션으로 전환, 실행 또는 클릭한 횟수, 최근 앱과 그 파일, 작업 표시줄 고정 항목과 시작 메뉴 프로그램 | 횟수에는 시간이 없음, 시작이 아니라 창 전환을 집계함 |
| ShellBags | `parse-registry shell-bags` | 사용자가 탐색기와 대화 상자에서 연 폴더(이동식, 네트워크, 휴대용 장치, ZIP 및 삭제된 폴더 포함)의 전체 경로 | 각 키에서 가장 최근 항목만 근거 있는 열기 시간을 얻음, 항목 시간은 방문 시간이 아니라 폴더의 시간임 |
| BAM 및 DAM | `parse-registry bam` | 각 사용자가 각 프로그램을 마지막으로 실행한 시간(이동식 및 네트워크 장치에서의 실행 포함) | 프로그램 및 사용자당 하나의 시간, 최근 활동만 기록, 드라이브 문자가 아니라 장치 경로 |
| USB 장치 | `parse-registry usb` | USB 저장 장치 및 기타 장치, 일련 번호, 설치/연결/제거 시간, 드라이브 문자, 볼륨 이름과 일련 번호, 장치를 마운트한 사용자 | 마지막 연결과 제거만 보존됨, 드라이브 문자는 재사용됨 |
| MuiCache | `parse-registry muicache` | 사용자의 셸 프로필과 연관된 캐시된 프로그램 경로, 설명 및 회사 | 프로그램별 시간이 없음, 프로필이 반드시 프로세스 계정인 것은 아니며 메타데이터는 위조될 수 있음 |
| UserAssist | `parse-registry user-assist` | 사용자가 탐색기에서 시작한 프로그램과 바로 가기, 실행 횟수, 포커스 시간 및 마지막 실행 | 탐색기에서의 시작만 집계됨, 새 프로필에는 기본 항목이 미리 채워짐 |
| BITS 작업(`qmgr.db`) | `parse-ese bits` | BITS로 대기열에 넣은 다운로드와 업로드: URL, 로컬 경로, 소유자, 상태, 오류, 프록시, 작업이 끝날 때 실행되는 알림 명령, 작업의 시간, 파일에서 카빙한 이전 버전 | 완료된 작업은 대기열에서 사라짐, 상태는 BITS가 마지막으로 저장한 시점 기준, Windows Vista부터 8.1까지의 `qmgr0.dat`와 `qmgr1.dat`는 읽지 않음 |
| CryptnetUrlCache | `parse-file cryptnet-url-cache` | CryptoAPI와 `certutil -urlcache`가 다운로드한 URL, 마지막 동기화 시간, HTTP 응답 정보, 콘텐츠의 해시 | URL마다 마지막 동기화만 보관됨, 대부분의 엔트리는 Windows 자체의 인증서 확인임 |
| Windows 방화벽 로그 | `parse-file firewall` | 방화벽이 허용한 연결과 드롭한 패킷과 그 프로토콜, 주소, 포트, 방향, 최근 Windows 11에서는 프로세스 ID | 기본적으로 꺼져 있고 설정된 항목만 기록됨, 오프셋 없는 로컬 시간, 순환된 파일은 하나만 보관됨 |
| 네트워크 | `parse-registry networks` | 연결한 네트워크와 최초/마지막 연결 시간, 게이트웨이 MAC, 인터페이스와 DHCP 임대, 공유, 포트 프록시, 경로 | 프로필 시간은 로컬 시간이며 현재 표준 시간대로 변환됨, "Network 2" 같은 이름은 반복됨 |
| 보안 설정 | `parse-registry security-settings` | Defender(및 그 제외 항목), UAC, WDigest/LSA 보호, RDP, 방화벽, SMBv1, PowerShell 로깅 및 AMSI, 이벤트 로그 및 증거 관련 설정(기본값을 약화시키는 경우 표시) | 약화된 설정은 침해의 증명이 아님, 존재하지 않는 값(Windows 기본값)은 보고되지 않음 |
| 애플리케이션 기록 | `parse-registry app-history` | 사용자가 실행한 Sysinternals 도구, 압축 및 폴더 기록(WinRAR, 7-Zip, WinZip), OneDrive 계정, Adobe 최근 파일, TeamViewer 및 CCleaner 값 | 대부분의 목록 엔트리에는 시간이 없음, 각 목록의 가장 최근 엔트리만 날짜가 있음 |
| MRU 목록 | `parse-registry mru` | 실행 대화 상자 명령, 탐색기에 입력한 경로, 탐색기 검색, Internet Explorer에 입력한 주소(시간 포함), 그림판 및 워드패드 파일 | 입력한 주소를 제외하면 각 목록의 가장 최근 엔트리만 날짜가 있음, 입력했다고 실행된 것은 아님 |
| 원격 액세스 (사용자 측) | `parse-registry remote-access` | 사용자가 원격 데스크톱, PuTTY, WinSCP로 접속한 컴퓨터, 수락한 SSH 호스트 키, 매핑된 드라이브와 공유 | 저장되거나 입력된 대상이 성공한 연결은 아님, 목록 키에는 모든 항목에 대해 하나의 시간만 있음 |
| 설치된 프로그램 | `parse-registry installed-programs` | 설치된 프로그램(머신 전체 및 사용자별), Windows Installer 제품, App Paths, WSL 배포판 및 패키지 앱 | 설치 날짜는 설치 프로그램이 기록한 값임, 깨끗하게 제거된 프로그램은 엔트리를 남기지 않음 |
| AD CS 인증 기관 데이터베이스 · [인증서 해지 목록](../artifacts/certlog.md#crls) | `parse-ese certlog` | CA가 받은 모든 인증서 요청: 누가 언제 요청했는지, 발급·거부·해지 여부, 인증서의 이름, 용도, SID, 요청자가 아닌 다른 ID가 인증서에 지정된 경우의 메모 | 메모는 단서일 뿐 결론이 아님, 이름은 데이터베이스 안에서만 비교함, 로그 없이 읽은 더티 데이터베이스에는 최신 요청이 빠짐 |
| SAM | `parse-registry sam` | 로컬 계정, 플래그, RID, 로그온/암호 메타데이터 | 로컬 계정만 해당, 마지막 로그온 값은 완전한 로그온 기록이 아님 |
| LSA 비밀 정보 | `parse-registry lsa-secrets` | LSA가 보유한 비밀 정보(자동 로그온, 서비스 계정, 컴퓨터 계정)와 설정 시점, 사용 중인 캐시된 도메인 로그온 | 이름과 시간만 제공하며 아무것도 복호화하지 않음, `DefaultPassword`는 자동 로그온을 설정하지 않아도 존재할 수 있음 |
| [DPAPI 자격 증명 및 키](../artifacts/dpapi.md)(마스터 키, `CREDHIST`, 자격 증명 관리자, 볼트, Wi-Fi 프로필, Chromium `Local State`) | `parse-dpapi` | 저장된 Windows 자격 증명과 그 대상, 사용자 이름, 마지막 쓰기 시간, 볼트 항목, Wi-Fi 네트워크, 암호 변경 및 우선 마스터 키의 만료 시점. 암호, NT 해시, 도메인 백업 키 또는 `DPAPI_SYSTEM`이 있으면 비밀 정보 자체(`--reveal`을 지정한 경우에만) | 저장된 자격 증명은 사용되었다는 증명이 아님, 사용자 자격 증명을 열려면 해당 계정의 키 자료가 필요함, 브라우저의 암호와 쿠키는 복호화하지 않음 |
| 감사 정책 | `parse-registry auditpol` | 시스템이 기록하도록 설정된 보안 이벤트, 그리고 그에 따라 어차피 기록되지 않았을 이벤트 | 하이브가 마지막으로 기록된 시점의 정책임, 변경 사항은 이벤트 4719로 기록됨 |
| [Active Directory 계정](../artifacts/ntds.md) (`ntds.dit`) | `parse-ese ntds` | 삭제된 것을 포함한 사용자, 컴퓨터, 그룹, 관리 서비스 계정, 트러스트 계정: 계정 플래그, SPN, 위임, 생성·암호·로그온·삭제 시간, 그룹 구성원 자격과 그 추가 및 제거 시간 | `lastLogon`과 `badPasswordTime`은 도메인 컨트롤러 한 대의 값임, `lastLogonTimestamp`는 최대 14일 늦음, 글로벌 카탈로그가 보관하는 다른 도메인의 사본에는 계정 특성이 많이 빠져 있음, 삭제 표시(tombstone)에는 특성이 거의 남지 않음 |
| [Active Directory 그룹 정책](../artifacts/group-policy-ad.md) (`ntds.dit`) | `gpo-analysis` | 도메인 컨트롤러의 GPO, 링크, 권한 및 적용 범위 | 링크만으로 컴퓨터가 정책을 적용했다고 볼 수 없습니다. 엔드포인트의 레지스트리와 캐시된 정책 파일을 대조하십시오. |
| 그룹 정책 파일 | `parse-file group-policy` | 로컬 정책, 캐시된 템플릿, 레지스트리 설정, 보안 템플릿, 기본 설정 및 스크립트 등록 정보 | 로컬 캐시가 불완전해도 Windows에 링크가 남을 수 있습니다. 스크립트 등록만으로는 실행을 입증할 수 없습니다. |
| 레지스트리의 그룹 정책 상태 | `parse-registry group-policy` | 컴퓨터 및 사용자별 정책 링크, 정책 목록, 처리 기록, 도메인 컨트롤러 및 처리 시각 | 레지스트리 흔적만 남은 경우 일부 파일을 수집하지 못했거나 캐시가 갱신되었을 수 있습니다. 실행 사실을 보고하기 전에 해당 호스트에서 프로세스 생성 이벤트를 확인합니다. |
| 시스템 정보 | `parse-registry system-info` | 컴퓨터 및 도메인 이름, Windows 버전과 설치 날짜, 표준 시간대, 마지막 종료, 마지막 사용자, 프로필, SID | 수집 시점의 구성임, `InstallDate`는 기능 업그레이드 시 바뀌며 Windows 11은 자신을 Windows 10으로 표시함 |

## 72개 범주에 속하는 아티팩트 295종 { #individual-artifacts }

서로 다른 파일 유형, 레지스트리 아티팩트, 데이터베이스 레코드 집합을 기준으로 집계합니다. BAM과 DAM은 각각 집계합니다. Windows Search의 ESE 버전과 SQLite 버전은 한 범주로 묶습니다. 복사본, 순환 로그, 복구용 파일, 디스크 이미지 및 탐지 규칙은 별도로 세지 않습니다.

<div class="artifact-inventory" markdown>

| 명령 | 개수 | 아티팩트 |
|---|---:|---|
--8<-- "artifact-inventory.md"

</div>

## 수집 유형 { #collection-types }

| 증거 출처 | Juntei 명령어 | 가장 유용한 용도 | 중요한 제한 사항 |
|---|---|---|---|
| VHDX 디스크 이미지 | `mount`, `auto-parse --vhdx` | NTFS → CSV / JSON / JSONL | `auto-parse`: Linux/macOS/Windows, 임시 파일 사용; `mount`: Linux/FUSE. 명명된 NTFS 스트림 중 `auto-parse`는 디렉터리 인덱스(`$I30`)만 추출하며 `Zone.Identifier` 같은 대체 데이터 스트림은 추출하지 않음 |
| E01 / Ex01 디스크 이미지 | `mount`, `auto-parse --e01` | NTFS → CSV / JSON / JSONL | `auto-parse`: Linux/macOS/Windows, 임시 파일 사용; `mount`: Linux/FUSE. 명명된 NTFS 스트림 중 `auto-parse`는 디렉터리 인덱스(`$I30`)만 추출하며 `Zone.Identifier` 같은 대체 데이터 스트림은 추출하지 않음 |

Juntei는 `-f`로 단일 아티팩트를 받거나 `-d`로 수집본을 재귀적으로 검색합니다. 디렉터리 모드는 각 호스트에
`C/Windows/System32/config/SYSTEM`이나 `C/Users/alice/NTUSER.DAT` 같은 경로가 들어 있는 일반적인 트리아지
구조를 위해 설계되었습니다.

복사된 레지스트리나 ESE 데이터베이스를 분석하기 전에 [증거 수집](../getting-started/collection.md)을
참조하십시오. Windows가 보았던 상태를 재구성하려면 관련 트랜잭션 로그가 필수적일 수 있습니다.
