# Active Directory의 그룹 정책 { #group-policy-in-active-directory }

## 그룹 정책이 저장되는 방식 { #how-group-policy-is-stored }

그룹 정책 개체(GPO)는 두 부분으로 이루어집니다.

- **그룹 정책 컨테이너**(GPC)는 Active Directory 도메인 파티션의 `CN=Policies,CN=System,<domain>` 아래에
  있는 `groupPolicyContainer` 개체입니다. GPO의 이름(GUID), 표시 이름, 상태(`flags`: 1은 사용자 설정을,
  2는 컴퓨터 설정을 사용하지 않도록 합니다), 버전(`versionNumber`: 상위 16비트는 사용자 버전, 하위
  16비트는 컴퓨터 버전입니다), 각 부분(컴퓨터 구성과 사용자 구성)에 필요한 클라이언트 쪽 확장
  (`gPCMachineExtensionNames`, `gPCUserExtensionNames`), WMI 필터(`gPCWQLFilter`), 권한을 보관합니다.
- **그룹 정책 템플릿**(GPT)은 SYSVOL의 `Policies\{GUID}\` 폴더로, 모든 도메인 컨트롤러에 복제됩니다.
  `GPT.INI`(같은 버전)와 설정, 즉 `Registry.pol`, 스크립트, 보안 템플릿 `GptTmpl.inf`, 그룹 정책 기본
  설정 XML 파일, 소프트웨어 설치 패키지를 보관합니다.

GPO는 연결되기 전까지는 아무 작업도 하지 않습니다. 도메인, OU 또는 사이트의 `gPLink` 특성은 GPO를
`[LDAP://<GPO DN>;<options>]` 항목으로 나열합니다. 옵션 1은 링크를 사용하지 않도록 하고, 옵션 2는 링크를
강제합니다. 마지막 항목의 링크 순서가 1이며 우선 순위가 가장 높습니다. 컨테이너의 `gPOptions`가 1이면
상속이 차단됩니다. 상위 컨테이너의 링크는 강제된 링크를 제외하고 더 이상 적용되지 않습니다. 컴퓨터나
사용자는 자신의 도메인과 그 위에 있는 각 OU의 링크 범위에 속합니다. 그룹 정책 클라이언트는 `CN=Users`,
`CN=Computers` 같은 `CN=` 컨테이너의 링크를 읽지 않습니다.

범위에 속한 GPO는 그 권한이 계정에 **읽기**와 **그룹 정책 적용** 확장 권한을 모두 부여하고(보안 필터링),
WMI 필터가 있는 경우 필터의 모든 쿼리가 해당 컴퓨터에서 결과를 반환할 때에만 그 계정에 적용됩니다.
기본적으로 Authenticated Users에게 두 권한이 모두 있으며, Domain Admins, Enterprise Admins, SYSTEM은
GPO를 편집할 수 있습니다.

<span class="evidence-strength">가장 타당한 결론:</span> 데이터베이스는 사본 시점에 어떤 GPO가 있었는지,
어떻게 연결되어 있었는지, 누가 적용하고 편집할 수 있었는지, 각 특성이 마지막으로 언제 변경되었는지를 알려
줍니다. 이 규칙에 따라 어떤 계정이 범위에 속했는지를 보여 주지만, GPO가 실제로 어떤 컴퓨터에서 실행되었다는
사실은 그 컴퓨터 자체의 증거로 확인됩니다.

## 컴퓨터에 기록되는 내용 { #what-the-computers-record }

각 컴퓨터는 마지막 그룹 정책 처리 결과를 `SOFTWARE` 하이브의
`Microsoft\Windows\CurrentVersion\Group Policy` 아래에 기록합니다.

| 키 | 보관하는 내용 |
|---|---|
| `State\Machine` 및 `State\<user SID>` | 마지막 처리 시점의 계정 DN과 사이트, 그리고 그 처리의 시작과 종료(`Extension-List\{00000000-…}`)를 보관합니다. |
| `State\…\GPO-List\<n>` | 처리된 모든 GPO를 보관합니다. GUID, 표시 이름, 버전, 링크, 그리고 보안 필터링(`AccessDenied`) 또는 WMI 필터(`WQLFilterPass`)로 거부되었는지 여부가 들어 있습니다. |
| `History\{CSE}\<n>` 및 `Shadow\{CSE}\<n>` | 각 클라이언트 쪽 확장이 컴퓨터에 적용한 GPO를 보관합니다. |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | 사용자에 대해 같은 내용을 보관합니다. |

그룹 정책 캐시(`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)에는
컴퓨터가 적용한 GPO 폴더의 사본이 보관되며, `C:\Windows\System32\GroupPolicy\`에는 로컬 정책이 있습니다.
Juntei는 이들을 SYSVOL과 같은 방식으로 읽습니다.
[그룹 정책 파일과 레지스트리의 그룹 정책 상태 가이드](group-policy.md)에서 이 키와 파일을 설명하며,
`gpo-analysis`는 같은 파서로 이들을 읽습니다. 이에 대응하는 이벤트 로그는
`Microsoft-Windows-GroupPolicy/Operational` 로그입니다. 이벤트 5312와 5313은 적용된 GPO와, 필터링되어
제외된 GPO를 `Denied (WMI Filter)` 또는 `Denied (Security)` 같은 이유와 함께 나열합니다. 이 로그는
[Hayabusa](https://github.com/Yamato-Security/hayabusa)로 분석하십시오. `gpo-analysis`는 이벤트 로그를
읽지 않습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

데이터베이스의 폴더는 다를 수 있습니다(경로는 도메인 컨트롤러의 `SYSTEM` 하이브
`Services\NTDS\Parameters`에 있습니다). 폴더 전체를 수집하십시오. 도메인 컨트롤러가 실행되는 동안
데이터베이스는 열려 있으며, 최신 변경 사항은 데이터베이스에 기록될 때까지 트랜잭션 로그에만 있습니다. 같은
도메인 컨트롤러에서 SYSVOL을 수집하고, 다른 컴퓨터에서는 `SOFTWARE` 및 `NTUSER.DAT` 하이브를 트랜잭션
로그와 함께, 그리고 `System32\GroupPolicy` 폴더를 수집하십시오. 로그가 재생되지 않은 사본에 대해서는
[더티 데이터베이스](../commands/gpo-analysis.md#a-dirty-database)를 참조하십시오.

같은 키에는 트랜잭션 로그 폴더(`Database log files path`)와 체크포인트 폴더(`DSA Working Directory`)도 기록되며, 다른 볼륨에 있을 수 있습니다. 이 폴더도 수집하십시오. 수집된 데이터에 `SYSTEM` 하이브가 있으면 Juntei가 여기서 로그를 찾습니다.

## 테이블 읽기 { #reading-the-tables }

### GPOs { #gpos }

- `Domain`은 GPO의 도메인입니다. `PartialReplica`는 글로벌 카탈로그가 보관하는 다른 도메인 GPO의 읽기 전용
  사본을 표시합니다. 이 GPO는 나열되지만 개수와 SYSVOL 및 호스트 열은 비어 있습니다
  ([gpo-analysis](../commands/gpo-analysis.md)의 해석의 한계 참조).
- `Status`, `Flags`, `VersionNumber`, `UserVersion`, `ComputerVersion`은 AD에 보관된 그대로입니다.
  버전이 0인 부분에는 클라이언트가 사용할 설정이 없습니다(`HalfEmpty`는 이 때문에 제외되는 계정 수를
  셉니다).
- `MachineExtensions`와 `UserExtensions`는 각 부분에 필요한 클라이언트 쪽 확장을 나타냅니다. 클라이언트는
  보통 이 확장만 실행합니다.
- `Created`와 `Changed`는 `whenCreated`와 `whenChanged`입니다. `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged`, `NameChanged`는 복제 메타데이터에서 가져온 각 특성의
  마지막 변경입니다. `LastChangeDC`는 그중 가장 최근의 변경을 수행한 도메인 컨트롤러입니다.
- `Links`는 사용 중인 링크 수를 세고, `LinkedTo`는 모든 링크를 나열합니다. `InScopeUsers`와
  `InScopeComputers`는 링크 범위에 속한 계정 수를, `AffectedUsers`와 `AffectedComputers`는 GPO가
  적용되는 계정 수를 셉니다. `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled`, `HalfEmpty`는
  그 밖의 계정 수를, `WMI-FilterPass`, `WMI-FilterFail`, `WMI-FilterUnknown`은 WMI 필터 추정 결과를
  셉니다.
- SYSVOL이 있으면 `SysvolFolder`, `SysvolVersion`(각 부분의 버전 포함), `VersionMismatch`가 채워집니다.
  `GPT.INI` 버전이 AD의 버전과 다르면 그룹 정책 도구를 거치지 않고 SYSVOL이 편집되었다는 뜻일 수
  있습니다. `UnregisteredExtensions`는 SYSVOL 내용에는 필요하지만 AD에는 나열되지 않은 확장을 나열합니다.
- 수집된 컴퓨터가 있으면 `CacheVersions`(각 컴퓨터 캐시의 버전), `HostsApplied`, `HostsDenied`,
  `HostsNotListed`, `HostVersions`가 채워집니다. `HostVersionDiffers`는 AD와 다른 버전을 적용한 컴퓨터
  수를 세며, 변경 시점을 추정하는 데 도움이 됩니다.
- `Tags`에는 `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`가 있습니다.

### Links { #links }

`gPLink` 항목마다 저장된 순서(`Position`)대로 한 행이 있습니다. `LinkOrder`는 GPMC에 표시되는
순서입니다(1은 우선 순위가 가장 높은 마지막 항목입니다). 그 밖에 `LinkEnabled`, `Enforced`,
`BlockInheritance`(컨테이너의 `gPOptions`)와, 클라이언트가 그 링크를 사용하는지를 나타내는 `Applies`가
있습니다. 삭제된 컨테이너의 링크, `CN=` 컨테이너의 링크, 사용하지 않도록 설정된 링크, 존재하지
않거나 삭제된 GPO에 대한 링크는 적용되지 않으며, 사이트 링크는 오프라인으로 판단할 수 없습니다.
`DuplicateLink`는 같은 `gPLink`에 다시 나열된 GPO를 표시합니다(첫 번째 항목만 유효합니다).
`PartialReplica`는 글로벌 카탈로그가 보관하는 다른 도메인 사본의 컨테이너에 있는 링크 또는 그런 도메인의
GPO에 대한 링크를 표시하며, 이런 링크는 분석되지 않습니다. 데이터베이스가 보관하지 않은 도메인의 GPO에 대한
링크는 대상이 `GPO of another domain`입니다.
`LinksChanged`, `LinksChangedOn`, `LinksVersion`은 컨테이너 `gPLink`의 마지막 변경이고,
`BlockInheritanceChanged`는 `gPOptions`의 마지막 변경입니다.

### Permissions { #permissions }

DACL 항목마다 순서대로 한 행이 있고, 소유자에 대해 한 행이 더 있습니다. `ApplyGroupPolicy`와 `Read`는 해당
항목이 보안 필터링에 필요한 권한을 부여하는지를, `CanEdit`와 `EditRights`는 트러스티가 GPO를 변경(쓰기,
만들기, 삭제, 권한 또는 소유자 변경)할 수 있게 하는지를 나타냅니다. `UnexpectedEditor`는 Domain Admins,
Enterprise Admins, SYSTEM, CREATOR OWNER 이외의 편집자, 또는 이들과 Administrators 그룹, Group Policy
Creator Owners 및 그 구성원 이외의 소유자를 표시합니다. `Inherit only`로 표시된 항목은 GPO
자체에는 적용되지 않습니다. GPO의 설정을 편집하려면 SYSVOL 폴더에 대한 쓰기 권한도 필요하지만,
데이터베이스는 이를 기록하지 않습니다.

### Affected { #affected }

GPO의 부분과 계정의 조합마다 한 행이 있습니다. 컴퓨터에는 컴퓨터 구성이, 사용자에게는 사용자 구성이
해당합니다. `Status`는 `Applies`이며, 거부 항목이 계정을 제외하면 `Denied (Apply Group Policy)` 또는
`Denied (Read)`입니다(단순히 권한을 부여받지 않은 계정은 개수만 셉니다). `Precedence`는 계정에 적용되는
GPO의 순위입니다(충돌 시 1이 우선합니다). `Link`, `LinkOrder`, `LinkEnforced`, `Inheritance`,
`AllLinks`는 GPO가 계정에 도달하는 방식을, `AllowedBy`와 `AllowedChain`은 어떤 트러스티가 어떤 그룹을 거쳐
그룹 정책 적용 권한을 부여하는지를 나타냅니다(예: `alice -> CORP\Helpdesk -> CORP\IT`).
`WMI-FilterResult`는 `Pass (estimated from AD)`, `Fail (estimated from AD)`, `Unknown: <reason>` 또는
`No WMI filter`이며, `WMI-FilterBasis`는 비교한 값을 나열합니다. `HostEvidence`는 `Confirmed applied`,
`Denied on host (security filtering)`, `Denied on host (WMI filter)`, `Disabled on host`,
`Applied earlier (extension history only)`, `Not in the host's applied list` 또는 `No host evidence`이며,
`HostVersion`과, `AD-Version`과 비교한 `HostVersionStatus`가 함께 있습니다.

### Changes { #changes }

GPO, 연결 컨테이너(`gPLink`, `gPOptions`만) 또는 WMI 필터의 특성마다 한 행이 있습니다. `Version`은 특성의
변경 횟수를 셉니다(1은 설정된 후 한 번도 변경되지 않았다는 뜻입니다). `Changed`와 `OriginatingDC`는 마지막
변경이 언제, 어디에서 이루어졌는지를 나타냅니다. 도메인 컨트롤러가 그 후 새 호출 ID(invocation ID)를 받은
경우(복원 후 또는 가상 머신 스냅샷을 되돌린 후) `InvocationState`는 `retired`이며,
`InvocationRetiredTime`이 함께 있습니다.

### Settings와 Files { #settings-and-files }

`Settings`에는 모든 GPO 폴더에 대한 `parse-file group-policy`의 레코드가 같은 열로 들어 있습니다
([그룹 정책 파일](group-policy.md#files) 참조). 이 열들 앞에는 `Host`(캐시 또는 로컬 정책의 컴퓨터)와
`GPO`(AD에서의 GPO 이름)가, 뒤에는 `Tags`가 있습니다. `RecordType`은 무엇을 읽었는지를 나타냅니다.
`Preference`(항목은 `Section`에 있으며, 작업의 경우 `Command`와 `Parameters` 포함), `Script`,
`RegistryPolicy`, `SecurityTemplate`, `PolicyMetadata` 등이 있습니다. `Changed`는 기본 설정 항목이
마지막으로 변경된 시간이며, MS-GPPREF에 따라 UTC입니다. `Tags`는 설정의 종류를 나타냅니다
(`ImmediateTask`, `ScheduledTask`, `Script`, `LocalAdminChange`, `LocalAccount`, `LocalGroup`,
`cpassword`, `UserRight`, `GroupMembership`, `Service`, `FileCopy`, `Autostart`, `DefenderPolicy`,
`FirewallPolicy`, `CredentialSetting`, `RemoteDesktop`, `Loopback`, `Shortcut`, `DriveMap`). 태그는
의도에 대해서는 아무것도 알려 주지 않습니다. `Files`는 그 폴더들의 모든 파일을 `Source`(`SYSVOL`,
`SYSVOL (DfsrPrivate copy)`, `GP cache on <computer>` 또는 `Local policy on <computer>`), SHA-256,
수집된 사본의 시간, `ExecutableOrScript` 및 `SoftwareInstallation` 태그와 함께 나열합니다. 파일 자체의
NTFS 시간은 볼륨의 `$MFT`를 사용하십시오.

### AppliedOnHosts, Orphans 및 트랜잭션 로그 { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts`에는 `parse-registry group-policy`의 레코드에서 가져온, 컴퓨터의 목록(`List`: `State`,
`History`, `Shadow`, `DataStore`, `User History`)에 있는 GPO마다 한 행이 있으며, GPO의 `Domain`, AD 버전과
비교한 적용 버전, 링크, 컴퓨터의 사이트, 키의 마지막 쓰기 시간, 마지막 처리 시간을 담습니다. `InAD`는 `Yes`,
`Deleted`, `No`이거나, 데이터베이스가 완전히 보관하지 않은 도메인의 GPO인 경우
`Other domain (not analyzed)`입니다. `Orphans`는 GPO의 `Domain`과 함께 `SYSVOL folder without a GPO in ntds.dit`,
`SYSVOL folder of a deleted GPO`, `GPO without a SYSVOL folder`, `Link to a GPO that isn't in ntds.dit`,
`Link to a deleted GPO`, `Applied on a host but not in ntds.dit`,
`In a host's Group Policy cache but not in ntds.dit`를 나열합니다. 악성 GPO의 경우 이런 행이 유일한 증거일
수 있습니다. `TransactionLogHits`는 각 트랜잭션 로그에서 각 GPO GUID가 나타난 횟수를 UTF-16과 ASCII로
셉니다. `ntds.dit`에 없는 GUID라면 그 GPO의 개체가 재생되지 않은 로그에만 있을 수 있습니다.

## 분석 시 주의 사항 { #analyst-cautions }

- 테이블은 데이터베이스 사본을 반영합니다. 제거된 그룹 구성원 자격, 이전 링크, 이전 값은 남아 있지 않으며,
  복제 메타데이터는 각 특성의 마지막 변경만 보관합니다.
- 도메인 컨트롤러의 시계와 복제 지연은 모든 디렉터리 시간에 영향을 줍니다. `OriginatingDC`는 변경이
  이루어진 도메인 컨트롤러를 나타낼 뿐, 변경한 계정을 나타내지는 않습니다. 그 계정은 Security 이벤트
  로그(디렉터리 서비스 변경 감사를 사용하는 경우 이벤트 5136)로 알 수 있습니다.
- `Affected`는 범위를 오프라인으로 추정합니다. 사이트, 루프백 처리, 항목 수준 대상 지정, 대부분의 WMI
  필터는 판단할 수 없으며, 꺼져 있거나 오프라인이었던 컴퓨터는 아무것도 적용하지 않았습니다.
- GPP `cpassword` 값은 Microsoft가 공개한 키로 암호화되어 있습니다(MS14-025). 날짜와 관계없이 모든
  `cpassword` 행을 노출된 자격 증명으로 취급하십시오.
- 삭제된 GPO는 제거될 때까지 적은 수의 특성만 가진 채 `CN=Deleted Objects`에 남아 있습니다. 그 SYSVOL
  폴더는 보통 GPO와 함께 삭제됩니다.
