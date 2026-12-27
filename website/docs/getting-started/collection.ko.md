# 증거 수집 { #collecting-evidence }

Juntei는 Windows에서 이미 수집한 파일을 파싱합니다. 신뢰할 수 있는 수집 도구를 사용하고 가능한 한 원본 메타데이터를 보존하십시오.

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## 일반적인 위치 { #common-locations }

| 아티팩트 | 일반적인 위치 |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | NTFS 볼륨 메타데이터 파일 `C:\$MFT` |
| `$LogFile` | NTFS 볼륨 메타데이터 파일 `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| USN 저널 | NTFS 메타데이터 스트림 `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| 사용자 액세스 로깅(Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer와 레거시 Edge(WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| Windows Search 색인 | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb`(Windows 7부터 11 21H2까지, 22H2부터는 `Windows.db`와 `Windows-gather.db`) |
| Windows 타임라인 | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db`와 그 `-wal` 및 `-shm` 파일 |
| Windows 알림 | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db`와 그 `-wal` 및 `-shm` 파일 |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`, `%USERPROFILE%\Documents\Outlook Files\*.pst`(Outlook 2010 이전에는 `%LOCALAPPDATA%\Microsoft\Outlook\*.pst`), `%APPDATA%\Microsoft\Templates\*.oft`, 그리고 저장된 위치에 있는 `.msg` 파일 |
| 웹 브라우저 | `%LOCALAPPDATA%\Google\Chrome\User Data\`, `%LOCALAPPDATA%\Microsoft\Edge\User Data\`, `%APPDATA%\Mozilla\Firefox\Profiles\` 및 기타 브라우저의 프로필 폴더 |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` 및 기타 사용자/시스템 위치 |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` 및 `CustomDestinations` |
| RDP 비트맵 캐시 | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| 휴지통 | 모든 볼륨의 `$Recycle.Bin\<SID>\$I*` 및 `$R*` |
| ShimCache | `SYSTEM` 하이브: `...\Session Manager\AppCompatCache\AppCompatCache` |
| Defender 격리 | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| Active Directory 데이터베이스(도메인 컨트롤러) | `C:\Windows\NTDS\ntds.dit`와 `edb*.log` 및 `edb.chk` |
| SYSVOL(도메인 컨트롤러) | `C:\Windows\SYSVOL\domain\Policies\`(마이그레이션된 도메인에서는 `SYSVOL_DFSR`) |
| 그룹 정책 캐시와 로컬 정책 | `C:\Windows\System32\GroupPolicy\` |
| 머신 레지스트리 | `C:\Windows\System32\config\SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` |
| 사용자 레지스트리 | `%USERPROFILE%\NTUSER.DAT`, `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## 함께 수집해야 하는 파일 { #files-that-must-travel-together }

아래 ESE 데이터베이스에 대해 Juntei는 기본적으로 메모리에서 트랜잭션 로그 재생을 시도합니다. 각 데이터베이스와 함께 해당 로그 전체와 체크포인트를 수집하세요. 로그를 재생할 수 없으면 Juntei는 그 이유를 표시하고 원본 데이터베이스를 그대로 읽습니다. 최신 변경 사항이 포함되었다고 판단하기 전에 재생 상태를 확인하세요.

- 레지스트리 하이브는 인접한 `.LOG`, `.LOG1`, `.LOG2` 파일과 함께 수집하십시오. 하이브가 더티 상태이면
  Juntei는 레지스트리 명령어와 ShimCache에 대해 로그를 재생할 수 있습니다.
- SRUM의 `SRUDB.dat`는 옆에 있는 `SRU*.log` 트랜잭션 로그 및 `SRU.chk`와 함께 수집하십시오. 데이터베이스가
  더티 상태이면 Juntei는 로그를 메모리에서 재생합니다. 로그가 없으면 로그에만 존재하는 레코드는 사용할 수 없습니다.
- 가능하면 `$MFT`를 `$Extend/$J`와 함께 수집하십시오. USN 레코드는 전체 경로가 아니라 상위 파일 참조를
  저장하므로, MFT가 있으면 경로 해석이 향상됩니다.
- `$LogFile`은 같은 볼륨의 `$MFT`와 최대한 가까운 시점에 수집하십시오. `$LogFile`은 빠르게 순환하므로, 나중에
  수집하면 이전의 재실행/실행 취소(redo/undo) 레코드를 완전히 잃을 수 있습니다.
- 계정 및 Wi-Fi 프로필 이름을 해석하려면 SRUM을 일치하는 `SOFTWARE` 하이브와 함께 수집하십시오.
- 사용자 액세스 로깅의 `Sum` 디렉터리 전체를 수집하십시오. `SystemIdentity.mdb`가 역할의 이름과 연도별
  `{GUID}.mdb` 데이터베이스를 알려 줍니다. SRUM과 마찬가지로 Juntei는 더티 데이터베이스 옆에 있는 `Svc*.log` 트랜잭션 로그와 `Svc.chk`를 재생합니다.
- 브라우저 데이터베이스는 옆에 있는 `-wal` 파일(`places.sqlite-wal`,
  `cookies.sqlite-wal`)과 함께 수집하십시오. 최신 변경 사항과, 삭제된 항목을 복구하는 데 쓰이는 이전 페이지
  버전은 브라우저가 체크포인트를 수행할 때까지만 그곳에 있습니다.
- `ActivitiesCache.db`는 옆에 있는 `ActivitiesCache.db-wal` 파일과 함께 수집하십시오. 서비스는 최신 활동을
  `-wal` 파일에 보관하며, Windows 11에서는 데이터베이스 파일이 빈 페이지이고 모든 테이블이 그 파일에 있을 수 있습니다.
- `wpndatabase.db`는 옆에 있는 `wpndatabase.db-wal` 파일과 함께 수집하십시오. 최신 알림과, 삭제된 알림을 복구하는
  근거가 되는 이전 버전의 페이지는 SQLite가 로그를 데이터베이스에 복사할 때까지 `-wal` 파일에 남아 있습니다. 이 복사는
  기본적으로 로그가 약 1,000페이지가 되면 일어납니다.
- `WebCache` 폴더 전체를 수집하십시오. Windows는 사용자가 로그온해 있는 동안 `WebCacheV01.dat`를 열어 두며,
  최신 변경 사항은 `V01*.log` 트랜잭션 로그에만 있으며, Juntei는 이 로그를 메모리에서 재생합니다.
- Windows Search의 `Applications\Windows` 폴더 전체를 이미지나 볼륨 섀도 복사본에서 수집하거나, `WSearch` 서비스를
  중지한 뒤 수집하십시오. 서비스가 실행되는 동안 `Windows.edb`는 열려 있으며, 최신 변경 사항은
  `MSS*.log` 트랜잭션 로그에만 있으며, Juntei는 이 로그를 메모리에서 재생합니다. Windows 11 22H2 이후에서는 `Windows.db`와 `Windows-gather.db`의 최신 변경
  사항이 각각의 `-wal` 파일에 있으며, Juntei는 이 파일을 읽습니다. 이 파일들도 수집하십시오.
- Outlook의 OST 및 PST 파일은 Outlook을 종료한 상태에서 수집하거나, 디스크 이미지 또는 볼륨 섀도 복사본에서
  수집하십시오. Outlook은 실행 중에 이 파일들을 열어 둡니다. 기본 폴더 밖에 있는 PST도 찾아보십시오. 사용자는
  보관 파일을 다른 폴더, 드라이브, 파일 공유로 옮깁니다.
- Entries, ResourceData, Resources를 대응시킬 수 있도록 Defender `Quarantine` 트리 전체를 수집하십시오.
- 도메인 컨트롤러의 NTDS 폴더 전체(`ntds.dit`, 모든 `edb*.log` 및 `edb.chk`)를 같은 시점에 수집하고,
  같은 도메인 컨트롤러에서 SYSVOL도 함께 수집하십시오. 데이터베이스의 최신 변경 사항은 로그에만 있을 수
  있으며, Juntei는 이 로그를 메모리에서 재생합니다.
  [더티 데이터베이스](../commands/gpo-analysis.md#a-dirty-database)를 참조하십시오.

## 라이브 시스템에 관한 주의 사항 { #live-system-cautions }

열려 있는 파일은 복사 중에 변경될 수 있습니다. 레지스트리 하이브와 ESE 데이터베이스는 내부적으로 더티 상태일
수 있습니다. ShimCache는 종료 시까지 메모리 내 최신 항목을 기록하지 않을 수 있습니다. 일반 파일 복사보다는
볼륨 스냅샷이나 원시 접근을 사용하는 포렌식 수집 도구가 바람직합니다.

## 안전 { #safety }

증거에는 악성코드, 익스플로잇 샘플, 악성 LNK 파일, 스프레드시트 수식 텍스트가 포함될 수 있습니다. 격리된
시스템에서 분석하고, 복구된 스트림을 실행하지 말며, 위험한 콘텐츠를 다룰 의도가 있을 때만 `--extract`를
사용하십시오. 손대지 않은 원본은 별도로 보존하십시오.
