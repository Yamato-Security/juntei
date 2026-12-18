# 그룹 정책 분석 { #group-policy-analysis }

도메인을 장악한 공격자는 그룹 정책을 이용해 모든 컴퓨터에 한꺼번에 손을 뻗는 경우가 많습니다. GPO에 넣은
즉시 작업, 시작 스크립트 또는 새 로컬 관리자는 다음 정책 새로 고침 때 그 GPO가 적용되는 모든 컴퓨터에서
실행됩니다. `juntei gpo-analysis`는 도메인 컨트롤러의 `ntds.dit`에서 그룹 정책을 오프라인으로 재구성하며,
SYSVOL과 수집된 컴퓨터가 있으면 함께 사용하여 다음 질문에 답합니다.

- 어떤 GPO가 있고 어떤 GPO가 변경되었습니까? 각 설정은 언제, 어느 도메인 컨트롤러에서 변경되었습니까?
- GPO는 무엇을 합니까(예약된 작업, 스크립트, 로컬 그룹, 서비스, 레지스트리 값, 사용자 권한)?
- GPO는 어디에 연결되어 있으며, 누가 GPO를 편집할 수 있습니까?
- GPO는 누구에게 적용되며, 수집된 각 컴퓨터는 무엇을 적용했다고 기록하고 있습니까?
- 한 소스에는 있지만 다른 소스에는 없는 것은 무엇입니까(SYSVOL에만 있는 GPO, 존재하지 않는 GPO에 대한
  링크, 더티 데이터베이스의 트랜잭션 로그에만 있는 GPO)?

[그룹 정책 가이드](../artifacts/group-policy-ad.md)에서는 증거와 모든 테이블, 그리고 각 값을 어디까지 신뢰할
수 있는지를 설명합니다.

## 사용법 { #usage }

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## 예제 { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## 입력 { #inputs }

- `-f`는 `ntds.dit` 파일 하나를 읽고 해당 트랜잭션 로그와 체크포인트를 찾습니다.
- `-d`는 디렉터리 아래의 모든 `ntds.dit`(데이터베이스가 여러 개이면 데이터베이스마다 출력의 하위 폴더를
  하나씩 사용합니다), SYSVOL의 GPO 폴더(`Policies\{GUID}`, `SYSVOL_DFSR` 아래의 폴더 포함), 그리고
  수집된 모든 컴퓨터를 읽습니다. 이들은 `auto-parse`와 같은 방식으로 찾습니다.
- `--sysvol`은 SYSVOL이 다른 곳에 있을 때 그 위치를 지정합니다. `Policies` 폴더, `SYSVOL` 폴더 또는
  이를 포함하는 수집 데이터를 지정할 수 있습니다. DFS 복제의 비공개 폴더(`DfsrPrivate`)에 있는 사본도
  읽으며, 그 사실을 레이블로 표시합니다.
- `--hosts`는 컴퓨터 수집 데이터를 지정합니다. Juntei는 각 컴퓨터의 `SOFTWARE` 하이브, 그 사용자의
  `NTUSER.DAT`, 그룹 정책 캐시와 로컬 정책(`System32\GroupPolicy`)을 읽으며, 하이브의 트랜잭션 로그를
  재생합니다.

`ntds.dit`과 SYSVOL이 서로 다른 드라이브에 있어도 `auto-parse`는 `Netlogon\Parameters\SysVol`에 등록된 SYSVOL 경로를 사용합니다. 도메인 컨트롤러의 볼륨을 모두 포함하는 폴더를 선택하세요. `gpo-analysis -d`는 다른 사본도 `Files`와 `Settings`에 기록하고 비교에서 제외한 이유를 `Problems`에 표시합니다. 특정 쌍을 비교하려면 `-f`와 `--sysvol`을 함께 사용하세요.

정책 파일과 컴퓨터의 그룹 정책 상태는 `parse-file group-policy`와 `parse-registry group-policy`의
파서로 읽습니다. [그룹 정책 파일과 레지스트리의 그룹 정책 상태 가이드](../artifacts/group-policy.md)를
참조하십시오.

아무것도 복호화하지 않습니다. 암호 해시와 데이터베이스의 암호화 키는 절대 읽지 않으며, 그룹 정책 기본 설정의
`cpassword`는 값 없이 존재한다는 사실만 보고합니다. 입력은 읽기만 하며, 출력 디렉터리는 입력 밖에 있어야
합니다.

## 출력 테이블 { #output-tables }

실행할 때마다 같은 13개의 테이블 `GPO-<Table>.csv`(또는 `.json`, `.jsonl`)를 기록하며, 비어 있는 테이블도
기록합니다(요청에 따라 생략할 수 있는 것은 Affected 테이블뿐입니다).

| 테이블 | 행의 단위 |
|---|---|
| `GPOs` | GPO 하나입니다. 상태, 버전, 확장, WMI 필터, 소유자, 각 주요 특성이 마지막으로 변경된 시간, 링크, 적용 대상 수, SYSVOL 및 호스트와의 비교, 태그를 담습니다. |
| `Links` | 도메인, OU 또는 사이트의 `gPLink` 항목 하나입니다. 링크 순서, 사용 여부, 강제 여부, 상속 차단, 클라이언트의 적용 여부, 컨테이너의 링크가 마지막으로 변경된 시간을 담습니다. |
| `Permissions` | GPO DACL의 항목 하나와 소유자입니다. 그룹 정책 적용, 읽기, GPO를 편집할 수 있는 권한, 기본값이 아닌 편집자를 담습니다. |
| `WMIFilters` | WMI 필터 하나입니다. 이름, 작성자, 쿼리, 시간, 이를 사용하는 GPO를 담습니다. |
| `Affected` | GPO의 한 부분과, 그것이 적용되는(또는 거부 항목이 제외하는) 사용자 또는 컴퓨터의 조합입니다. 링크, 권한을 부여하는 그룹 체인, WMI 필터 추정 결과, 호스트의 확인 결과를 함께 담습니다. |
| `Changes` | 복제 메타데이터에서 가져온 GPO, 연결 컨테이너(`gPLink`, `gPOptions`) 또는 WMI 필터의 특성 하나입니다. 마지막으로 변경된 시간, 그 버전, 변경이 시작된 도메인 컨트롤러를 담습니다. |
| `Settings` | SYSVOL의 GPO 폴더, 컴퓨터의 그룹 정책 캐시 또는 로컬 정책에 대한 `parse-file group-policy` 레코드 하나입니다. GPO 이름과 태그를 함께 담습니다. |
| `Files` | 그 폴더들에 있는 파일 하나입니다. 크기, 발견된 그대로의 시간, SHA-256을 담습니다. |
| `AppliedOnHosts` | 수집된 컴퓨터가 컴퓨터 자체 또는 사용자에 대해 적용됨 또는 거부됨으로 나열한 GPO 하나입니다. |
| `Orphans` | 한 소스에서는 발견되었지만 다른 소스에는 없는 GPO GUID 하나입니다. |
| `TransactionLogs` | 데이터베이스 옆에 있는 트랜잭션 로그 세트의 파일 하나입니다. |
| `TransactionLogHits` | 트랜잭션 로그에서 발견된 GPO GUID 하나입니다. |
| `Problems` | 발생한 문제 하나입니다. 데이터베이스 상태, 누락된 로그, 손상된 레코드, 읽을 수 없는 파일 등이 있습니다. |

## 조사 절차 { #investigation-workflow }

1. 먼저 `GPO-Problems`를 읽으십시오. 더티 종료 상태의 데이터베이스에는 최신 변경 사항이 빠져 있을 수
   있습니다. [더티 데이터베이스](#a-dirty-database)를 참조하십시오.
2. `GPOs`에서 `Created`, `Changed` 및 `*Changed` 열로 정렬하여 새로 만들어졌거나 최근에 변경된 GPO를
   찾으십시오. `Tags`를 읽으십시오. `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog`, `NoSysvolFolder`는 살펴볼 가치가 있습니다.
3. `Changes`에서 중요한 특성(컨테이너의 `gPLink`, `versionNumber`, `nTSecurityDescriptor`,
   `gPCMachineExtensionNames`)을 각 변경을 수행한 도메인 컨트롤러와 함께 추적하십시오.
4. `Permissions`에서 `UnexpectedEditor` 행을 찾으십시오. GPO를 편집할 수 있지만 기본 편집자는 아닌
   계정입니다.
5. `Settings`에서 `ImmediateTask`, `ScheduledTask`, `Script`, `LocalAdminChange`, `cpassword`,
   `UserRight`, `Autostart`, `DefenderPolicy` 태그로 필터링하고, `Changed`를 `Changes`의 시간과
   비교하십시오.
6. `Orphans`와 `TransactionLogHits`에서 SYSVOL, 컴퓨터 또는 트랜잭션 로그만 알고 있는 GPO를 찾으십시오.
7. `Affected`에서 GPO가 누구에게 적용되는지 확인한 다음, `HostEvidence`와 `AppliedOnHosts`, 그리고
   컴퓨터의 그룹 정책 이벤트 로그([Hayabusa](https://github.com/Yamato-Security/hayabusa)로 분석)로
   이를 확인하십시오.
8. [슈퍼 타임라인](super-timeline.md)을 만들어 GPO 생성, 링크 변경, 기본 설정 변경을 다른 증거와 함께
   시간 순서로 배치하십시오.

## 해석의 한계 { #interpretation-limits }

- 그룹 구성원 자격, 계정 상태, 링크는 GPO가 적용된 시점이 아니라 데이터베이스 사본 시점의 상태입니다.
- 복제 메타데이터는 각 특성의 마지막 변경과 그 버전(변경된 횟수)만 제공합니다.
- 컴퓨터의 사이트는 도메인 파티션에 기록되지 않습니다. 사이트 링크는 나열되지만 해석되지 않으므로,
  사이트에 연결된 GPO에는 `Affected` 행이 없습니다.
- 루프백 처리는 해석되지 않습니다. 루프백 설정에는 `Settings`에서 `Loopback` 태그가 붙습니다.
- WMI 필터는 `Win32_OperatingSystem`과 `Win32_ComputerSystem`에 대한 단순한 쿼리에 한해서만 컴퓨터
  개체로부터 추정합니다. 결과에 그 사실이 표시되며, 사용자는 `Unknown`이 됩니다. `Fail`로 추정된 행도
  유지됩니다.
- 보안 필터링은 계정, 그 그룹(중첩 그룹, 주 그룹), Everyone, Authenticated Users, 그리고 도메인
  컨트롤러의 경우 ENTERPRISE DOMAIN CONTROLLERS와 도메인의 BUILTIN 그룹을 모델링합니다. 로그온 세션
  SID(INTERACTIVE, NETWORK, This Organization)는 모델링하지 않습니다.
- 클라이언트는 보통 GPO의 AD 확장 목록에 이름이 있는 클라이언트 쪽 확장만 처리합니다. 목록에 없는 확장의
  설정이 SYSVOL에 들어 있는 GPO는 한 번도 실행되지 않았을 수 있습니다. 이는 호스트 증거와 그룹 정책
  이벤트 로그로 판단합니다.
- 글로벌 카탈로그인 도메인 컨트롤러는 포리스트의 다른 도메인에 대한 읽기 전용 사본도 보관하며, 이 사본에는
  부분 특성 집합의 특성만 들어 있습니다. 그 GPO, 컨테이너, 링크는 `PartialReplica`가 설정된 채 나열되지만
  SYSVOL이나 컴퓨터와 비교되지 않으며, 그 사용자와 컴퓨터도 해석되지 않습니다. 각 도메인은 그 도메인 자체의
  도메인 컨트롤러 중 하나의 데이터베이스로 분석하십시오.
- 모든 도메인에는 각자의 Default Domain Policy와 Default Domain Controllers Policy가 있고, 그 GUID는 모든
  도메인에서 같습니다. 그래서 GPO 폴더와 컴퓨터의 항목은 도메인과 GUID로 대조합니다.
  `SYSVOL\domain\Policies`는 도메인 컨트롤러 자신의 도메인으로 간주하며, `SYSVOL\<domain>\Policies`와
  캐시의 `sysvol\<domain>\Policies`는 경로에 도메인이 나타납니다. 컴퓨터의 항목은 GPO의 `DSPath`, SYSVOL
  경로 또는 링크에서 도메인을 가져오고, 이것들이 없으면 컴퓨터 자신의 DN에서 가져옵니다. 데이터베이스가
  완전히 보관하지 않은 도메인의 항목은 `AppliedOnHosts`에 `Other domain (not analyzed)`로 나열되며, 개수에
  포함되지 않고 고아 항목으로도 취급되지 않습니다.

## 더티 데이터베이스 { #a-dirty-database }

최신 그룹 정책 변경 사항은 로그에만 남아 있을 수 있습니다. Juntei는 먼저 도메인 컨트롤러의 레지스트리(`NTDS\Parameters`)가 지정한 폴더를 확인한 다음 `ntds.dit`가 있는 폴더(일반적으로 `Windows\NTDS`)를 확인합니다. 일치하는 레지스트리 설정이 없으면 `Windows\Logs`도 확인합니다. 원본 증거를 변경하지 않고 일치하는 로그를 메모리에서 재생합니다. 안전하게 재생할 수 없거나 `--no-log-replay`를 지정하면 원본 페이지를 읽습니다. 이 경우에도 로그에서 GPO GUID를 검색합니다. GUID만으로는 트랜잭션이 커밋되었다고 단정할 수 없습니다.

일관된 사본을 얻으려면 Windows 컴퓨터에서 폴더 전체의 사본을 복구하십시오. 원본 증거에서는 절대로
실행하지 마십시오.

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

두 번째 헤더 덤프에 `State: Clean Shutdown`이 표시되어야 합니다. 그런 다음 복구된 사본에 대해
`gpo-analysis`를 실행하십시오. 로그를 수집하지 않았다면 로그에만 있던 변경 사항은 이 방법으로 되찾을 수
없습니다.

## auto-parse와 super-timeline에서 { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md)는 `ntds.dit`가 있는 수집된 모든 컴퓨터에 대해 `--hosts`를 전체 증거로
설정하여 `gpo-analysis`를 실행하므로, 수집된 모든 컴퓨터가 무엇이 적용되었는지를 확인해 줍니다. 테이블은
`LateralMovement`에 `GPO-<Table>.csv`로 저장되며(JSON은 `LateralMovement/GPO/`), `GPO-logs.txt`도 함께
생성됩니다. [`super-timeline`](super-timeline.md)은 GPO 및 WMI 필터의 생성과 변경, 그리고 각 특성의 마지막 변경에
레이블을 붙입니다. 기본 설정 편집과 각 컴퓨터의 그룹 정책 처리는 `auto-parse`가 모든 컴퓨터에 대해 함께
분석하는 정책 파일과 레지스트리의 그룹 정책 상태에서 가져옵니다.
