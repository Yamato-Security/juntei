# Active Directory 계정 { #active-directory-accounts }

## 데이터베이스에 기록되는 내용 { #what-the-database-records }

도메인 컨트롤러는 Active Directory 사본을 ESE 데이터베이스인 `ntds.dit`에 보관합니다. 도메인의 모든 개체는 이 데이터베이스의 `datatable`에 있는 행입니다. 사용자, 컴퓨터, 그룹, 관리 서비스 계정, 트러스트 계정, 외부 보안 주체가 여기에 해당하며, 외부 보안 주체는 다른 도메인의 계정과 잘 알려진 ID를 나타냅니다. 글로벌 카탈로그는 포리스트에 있는 다른 도메인의 읽기 전용 부분 사본도 보관합니다. 그룹 구성원 자격은 `link_table`의 행이며, 각 그룹의 `member` 특성 값마다 한 행씩 있습니다.

`parse-ese ntds`는 데이터베이스에 있는 모든 보안 주체를 삭제된 것까지 포함하여 다음 정보와 함께 나열합니다.

- ID: 계정 이름, UPN, SID, RID, 고유 이름, 개체 GUID
- 계정 상태: 이름으로 표시한 `userAccountControl` 플래그, `adminCount`, 기본 그룹, 그룹 범위와 종류, SPN, 위임
- 설명, 호스트 이름, 운영 체제
- 시간: 생성, 변경, 암호 설정, 두 종류의 마지막 로그온, 마지막 잘못된 암호, 만료, 삭제
- 직접 그룹 구성원 자격(이름과 SID, 각각이 추가된 시간), 그리고 그 후 제거된 구성원 자격과 제거된 시간

이를 통해 다음과 같은 질문에 답할 수 있습니다. 침입 전후에 생성되거나 삭제된 계정은 무엇인가, 위임할 수 있는 계정은 무엇인가, `adminCount`로 보호 대상 표시가 된 계정은 무엇인가, 어떤 계정이 언제 이 도메인 컨트롤러에 로그온했는가, 누가 언제 권한 있는 그룹에 추가되었는가.

암호 해시, 암호 기록, Kerberos 키, 트러스트 암호 및 기타 비밀 정보는 읽지 않습니다. [비밀 정보](#secrets)를 참조하십시오.

## 위치와 수집 { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

데이터베이스 폴더는 다를 수 있습니다. 도메인 컨트롤러의 `SYSTEM` 하이브는 `Services\NTDS\Parameters`에 데이터베이스 폴더와 함께 트랜잭션 로그와 체크포인트의 폴더도 기록하며, 이 폴더들은 다른 볼륨에 있을 수 있습니다. 로그를 포함하여 폴더 전체를 수집하십시오. 데이터베이스는 도메인 컨트롤러가 실행되는 동안 열려 있으므로, 볼륨 섀도 복사본에서 가져온 사본은 보통 더티 상태이며 최신 변경 사항은 로그에만 있습니다. Juntei는 [ESE 로그 재생](../commands/ese-recover.md)에서 설명하는 대로 이 로그를 메모리에서 재생합니다. 미디어에서 설치(`ntdsutil ifm`)용으로 만든 사본은 이미 일관된 상태입니다.

데이터베이스에는 도메인의 모든 암호 해시가 `SYSTEM` 하이브에 보관된 키로 암호화되어 들어 있습니다. Juntei는 이를 읽지 않지만 파일에는 여전히 남아 있으므로, 증거 가운데 가장 민감한 부분으로 보관하고 공유하십시오.

도메인 컨트롤러마다 자체 사본이 있습니다. 복제되는 특성은 복제가 따라잡으면 도메인 컨트롤러 간에 일치하지만, `lastLogon`, `badPasswordTime` 같은 복제되지 않는 특성은 서로 다릅니다. 따라서 로그온이 중요하다면 모든 도메인 컨트롤러를 수집하십시오.

AD LDS(ADAM) 인스턴스는 디렉터리를 `adamntds.dit`에 보관합니다. 그 스키마에는 계정 특성이 없으므로, `parse-ese ntds`는 개체를 나열하지 않고 읽지 않았다고 보고합니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **시간마다 의미가 다릅니다.** `Created`, `PasswordLastSet`, `LastLogonTimestamp`, `AccountExpiration`, `DeletionTime`은 복제되므로 모든 도메인 컨트롤러에서 값이 같습니다. `LastLogon`과 `BadPasswordTime`은 이 도메인 컨트롤러만의 값이며, `Changed`는 이 도메인 컨트롤러가 개체를 마지막으로 기록한 시간으로, 복제된 변경도 마찬가지입니다.
- **`LastLogonTimestamp`는 늦습니다.** Windows는 저장된 값이 `msDS-LogonTimeSyncInterval`(기본값 14일에서 최대 5일의 임의 값을 뺀 기간)보다 오래된 경우에만 이 값을 갱신합니다. 따라서 최근 로그온보다 최대 14일 늦을 수 있습니다. 오래 사용되지 않은 계정을 찾기 위한 값이지, 로그온 시점을 특정하기 위한 값이 아닙니다.
- **빈 시간은 0을 뜻할 수 있습니다.** Windows는 한 번도 일어나지 않은 로그온이나 잘못된 암호에 0을 기록하고, 만료되지 않는 `accountExpires`에도 0을 기록합니다. 만료되지 않음은 0x7FFFFFFFFFFFFFFF로도 표시됩니다. Juntei는 이 값들을 1601년이나 30828년으로 쓰지 않고 비워 둡니다. `PasswordLastSet`이 0이면 암호가 한 번도 설정되지 않았거나 다음 로그온 때 변경해야 한다는 뜻입니다.
- **삭제된 개체는 특성을 잃습니다.** AD 휴지통이 없으면 삭제된 개체는 삭제 표시(tombstone)가 되어 일부 특성(SID, 계정 이름, 마지막 부모 등)만 남기고 그룹 구성원 자격을 잃습니다. AD 휴지통이 있으면 삭제된 개체는 삭제된 개체 수명(기본값 180일) 동안 특성을 유지한 뒤 삭제 표시가 됩니다. 삭제 표시는 삭제 표시 수명(기본값 180일)이 지나면 제거됩니다. 두 경우 모두 `Deleted`는 `true`입니다.
- **부분 사본에는 일부 특성만 있습니다.** 글로벌 카탈로그가 보관하는 다른 도메인의 사본에는 부분 특성 집합에 속한 특성만 있습니다. 기본적으로 `PasswordLastSet`, `LastLogon`, `BadPasswordTime`, `AdminCount`, 운영 체제가 빠지며, 구성원이 남는 것은 유니버설 그룹뿐입니다. `PartialReplica`가 이러한 보안 주체를 표시합니다. 나머지 정보는 해당 도메인 자체의 도메인 컨트롤러를 읽어 확인하십시오.
- **구성원 자격의 시간에는 연결된 값 복제가 필요합니다.** 포리스트가 연결된 값 복제(Windows Server 2003 포리스트 기능 수준)를 사용하기 전에 추가된 구성원 자격에는 시간이 없습니다. 제거된 구성원 자격은 삭제 표시 수명이 지날 때까지 데이터베이스에 남아 있습니다.
- **`adminCount`는 잘 지워지지 않습니다.** 계정이 보호된 그룹에 속했을 때 1로 설정되며, 계정이 그룹에서 빠져도 Windows는 이 값을 지우지 않습니다. 단서일 뿐, 현재 구성원 자격을 나타내지는 않습니다.
- **위임 설정은 구성일 뿐입니다.** Kerberos가 그 계정에 무엇을 허용하는지 나타낼 뿐, 위임이 사용되었다는 뜻은 아닙니다. 실제 사용 여부는 도메인 컨트롤러의 Security 이벤트 로그(이벤트 4769와 4624)로 확인하십시오.
- **그룹 구성원 자격은 직접 구성원 자격만 나타냅니다.** 중첩 그룹을 통한 구성원 자격과 기본 그룹은 펼치지 않습니다. `MemberOf`를 따라 그룹의 레코드를 확인하고, `PrimaryGroup`도 읽으십시오.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

기본 파일 형식은 CSV입니다. `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 두 옵션 모두 없으면 다음과 같은 요약만 표시합니다.

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

요약에는 로그를 재생했는지 여부도 표시되며, AD LDS 데이터베이스, Active Directory 데이터베이스가 아닌 파일, 문제도 나열됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 보안 주체마다 레코드를 하나씩, 데이터베이스별로 데이터베이스 안의 순서대로 기록합니다. 종류는 개체의 클래스와, 계정이라면 `userAccountControl`로 판단합니다. `server_trust_account`가 있는 컴퓨터는 도메인 컨트롤러, `partial_secrets_account`가 있는 컴퓨터는 읽기 전용 도메인 컨트롤러, `interdomain_trust_account`가 있는 사용자는 트러스트 계정입니다. 연락처나 `trustedDomain` 개체처럼 다른 클래스의 개체는 보안 주체가 아니므로 제외됩니다.

완전히 읽을 수 없는 데이터베이스도 읽은 부분은 유지합니다. 중간에 잘렸거나 손상된 파일에서는 읽을 수 있었던 페이지에 있는 보안 주체를 얻고, Active Directory 데이터베이스가 아닌 파일에는 그 이유를 알리는 메시지가 표시됩니다. Juntei는 손상이 있어도 멈추지 않습니다.

## 출력 필드 { #output-fields }

목록은 CSV에서는 `|`로 연결하고, JSON과 JSONL에서는 배열로 출력합니다. 시간은 RFC 3339 형식의 UTC입니다.

| 필드 | 해석 |
|---|---|
| `Domain` | 보안 주체가 속한 도메인의 DNS 이름입니다. 구성 파티션에 있는 잘 알려진 보안 주체이면 비어 있습니다. |
| `AccountName` | `sAMAccountName`입니다. 컴퓨터, 관리 서비스, 트러스트 계정은 `$`로 끝납니다. 외부 보안 주체이면 비어 있습니다. |
| `UserPrincipalName` | 설정된 경우의 `userPrincipalName`입니다. |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` 또는 `Foreign security principal`입니다. |
| `ObjectClass` | 개체의 가장 구체적인 클래스로, `user`, `inetOrgPerson`, `computer`, `msDS-GroupManagedServiceAccount` 등입니다. |
| `SID` | `objectSid`입니다. |
| `RID` | SID의 상대 식별자로, 하위 기관이 둘 이상인 SID에 대해 출력합니다. |
| `DistinguishedName` | 데이터베이스의 트리로 구성한 개체의 DN으로, 쉼표 등의 특수 문자는 이스케이프됩니다. 삭제된 개체의 DN은 `CN=Deleted Objects` 아래에 있으며, 이름에 `\0ADEL:<GUID>`가 들어 있습니다. |
| `ObjectGUID` | `objectGUID`입니다. |
| `Deleted` | 삭제된 개체(`isDeleted`)이면 `true`입니다. 삭제 표시와 휴지통에 있는 개체가 모두 해당합니다. |
| `Enabled` | `userAccountControl`에 `disabled`가 있으면 `false`입니다. 그룹과 외부 보안 주체이면 비어 있습니다. |
| `UserAccountControlFlags` | 이름으로 표시한 `userAccountControl` 플래그로, `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account`, `use_aes_keys`입니다. 그 밖의 비트는 16진수로 표시합니다. `locked_out`과 `password_expired`는 요청할 때 Windows가 계산하는 값이며, 저장된 값에서는 최신 상태로 유지되지 않습니다. |
| `UserAccountControl` | 저장된 값을 숫자로 나타낸 것입니다. |
| `AdminCount` | `adminCount`입니다. 계정이 보호된 그룹에 속해 있거나 속했던 적이 있으면 1입니다. |
| `PrimaryGroupID` | `primaryGroupID`로, 계정의 기본 그룹의 RID입니다(513 Domain Users, 515 Domain Computers, 516 Domain Controllers). |
| `PrimaryGroup` | 데이터베이스에 있는 경우 기본 그룹의 이름입니다. |
| `GroupType` | 그룹의 범위와 종류입니다. `builtin`, `global`, `domain_local` 또는 `universal`(그리고 `app_basic` 또는 `app_query`) 뒤에 `security` 또는 `distribution`이 옵니다. |
| `ServicePrincipalNames` | `servicePrincipalName`입니다. SPN이 있는 사용자 계정에 대해서는 모든 도메인 사용자가 서비스 티켓을 요청할 수 있습니다. |
| `Delegation` | `unconstrained`(`trusted_for_delegation`), `protocol_transition`(`trusted_to_auth_for_delegation`), `constrained`(`msDS-AllowedToDelegateTo`가 설정됨), `resource_based`(`msDS-AllowedToActOnBehalfOfOtherIdentity`가 설정됨)입니다. |
| `AllowedToDelegateTo` | 제한된 위임의 서비스로, `msDS-AllowedToDelegateTo`에서 가져옵니다. |
| `AllowedToActOnBehalfOf` | `msDS-AllowedToActOnBehalfOfOtherIdentity`에 직접 지정된 리소스 기반 위임 후보를 `name (SID)` 또는 SID로 표시합니다. 제어 액세스 권한과 직접 적용되는 거부 항목을 확인합니다. 그룹 소속과 조건부 권한에 따라 실제 액세스 권한은 달라질 수 있습니다. |
| `Description` | `description`입니다. |
| `HostName` | 컴퓨터의 `dNSHostName`입니다. |
| `OperatingSystem`, `OperatingSystemVersion` | 컴퓨터의 `operatingSystem`과 `operatingSystemVersion`으로, 컴퓨터가 마지막으로 기록한 값입니다. |
| `Created` | `whenCreated`입니다. 개체를 만든 도메인 컨트롤러에서 개체가 생성된 시간입니다(초 단위). |
| `Changed` | `whenChanged`입니다. 이 도메인 컨트롤러가 개체를 마지막으로 기록한 시간입니다(초 단위). |
| `PasswordLastSet` | `pwdLastSet`입니다. 0이면 비어 있습니다(설정된 적이 없거나 다음 로그온 때 변경해야 함). |
| `LastLogon` | `lastLogon`입니다. 이 도메인 컨트롤러가 처리한 마지막 로그온이며, 복제되지 않습니다. |
| `LastLogonTimestamp` | `lastLogonTimestamp`입니다. 복제되는 마지막 로그온으로, 최대 14일 늦습니다. |
| `BadPasswordTime` | `badPasswordTime`입니다. 이 도메인 컨트롤러에 대해 마지막으로 잘못된 암호가 시도된 시간이며, 복제되지 않습니다. |
| `AccountExpiration` | 날짜인 경우의 `accountExpires`입니다. 0이거나 "만료 없음"(0x7FFFFFFFFFFFFFFF)이면 비어 있습니다. |
| `DeletionTime` | 개체가 삭제된 시간입니다. `isDeleted` 특성의 복제 메타데이터에 있는 시간으로, 삭제가 이루어진 도메인 컨트롤러의 시간입니다(초 단위). |
| `LastKnownParent` | 삭제된 개체가 삭제되기 전에 있던 컨테이너입니다. |
| `MemberOf`, `MemberOfSID` | 보안 주체가 현재 직접 속해 있는 그룹의 이름과 SID입니다. 이름은 도메인 보안 주체이면 `DOMAIN\name`, 기본 제공 그룹이면 `BUILTIN\name`, 잘 알려진 ID이면 Windows가 표시하는 그대로입니다. |
| `MemberOfAddedTime` | `MemberOf`의 각 그룹에 대해 구성원 자격이 마지막으로 추가된 시간입니다(`member` 값의 복제 메타데이터). 연결된 값 복제 이전에 추가된 구성원 자격이면 비어 있습니다. |
| `RemovedFrom`, `RemovedFromSID` | 보안 주체가 제거된 그룹 가운데, 제거된 값이 아직 데이터베이스에 남아 있는 그룹입니다. 비활성화된 값(`link_deactivetime`)도 여기에 나열됩니다(공개 샘플에는 없음). |
| `RemovedFromAddedTime` | `RemovedFrom`의 각 그룹에 대해 구성원 자격이 처음 추가된 시간입니다. |
| `RemovedFromTime` | `RemovedFrom`의 각 그룹에 대해 구성원 자격이 제거된 시간입니다. 비활성화된 값이면 비어 있습니다. |
| `Members`, `MemberSID` | 그룹의 현재 직접 구성원의 이름과 SID입니다. 다른 도메인의 구성원이나 잘 알려진 ID는 외부 보안 주체로 저장됩니다. Juntei는 같은 SID를 가진 계정이 데이터베이스에 있으면(글로벌 카탈로그의 부분 사본에서) 그 계정의 이름으로, 없으면 잘 알려진 이름으로, 그것도 없으면 SID로 표시합니다. |
| `PartialReplica` | 글로벌 카탈로그가 보관하는 다른 도메인의 읽기 전용 부분 사본에 있는 보안 주체이면 `true`입니다. |
| `SourceDC` | 이 데이터베이스의 도메인 컨트롤러입니다. |
| `SourceFile` | 데이터베이스로, 입력 디렉터리 기준의 상대 경로입니다. |
| `Problems` | 손상된 위임 보안 설명자나 복제 메타데이터처럼 읽을 수 없었던 값입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 있습니다. `RID`, `UserAccountControl`, `AdminCount`, `PrimaryGroupID`는 숫자, `Deleted`, `Enabled`, `PartialReplica`는 부울, 목록은 배열이며, 빈 값은 `null`입니다.

## 비밀 정보 { #secrets }

Juntei는 값을 디코딩하기 전에, 읽는 모든 테이블에서 다음 특성의 열을 제외하고 모든 행에서 그 값을 비웁니다. 대상은 `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`, `supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`, `trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`, `msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`, `msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`, `msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword`, 그리고 LAPS 암호(`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`, `msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword`, `msLAPS-EncryptedDSRMPasswordHistory`)입니다. 테스트에서는 이 값들이 CSV, JSON, JSONL 출력이나 요약에 전혀 나타나지 않는지 확인합니다.

## 자동 분석 { #automatic-parsing }

`auto-parse`는 `ntds.dit`가 있는 모든 수집된 컴퓨터에서 `parse-ese ntds`를 실행하고, 레코드를 [`gpo-analysis`](../commands/gpo-analysis.md)의 `GPO-<Table>` 테이블 옆에 `LateralMovement/NTDS.csv`(또는 `.json`/`.jsonl`)로 저장합니다. 컴퓨터의 `SYSTEM` 하이브가 수집물의 다른 볼륨에 있는 데이터베이스를 가리키면 그 데이터베이스를 읽습니다. VHDX와 E01 이미지에서는 데이터베이스와 그 로그를 스테이징합니다.

## 타임라인 동작 { #timeline-behavior }

`super-timeline`은 보안 주체마다 다음 이벤트를 만듭니다. 계정이면 계정 이름을 사용자로, DN을 경로로 사용하고, 종류, 도메인, SID, 플래그, 위임을 세부 정보에 넣습니다.

| 이벤트 | 출처 |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`(날짜인 경우에만) |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed`와 `BadPasswordTime`은 레코드에 남지만 이벤트는 만들지 않습니다. 만료 날짜는 설정된 기한일 뿐, 실제로 일어난 일이 아닙니다.

## 조사 전략 { #investigation-strategy }

1. 사고 시점 전후를 `Created`와 `DeletionTime`으로 정렬하십시오. 침입자가 만들고 제거한 계정과 예상치 못한 컴퓨터 계정(기본적으로 모든 도메인 사용자가 10개까지 추가할 수 있음)을 찾습니다.
2. 권한 있는 그룹(Domain Admins, Enterprise Admins, Administrators, Backup Operators, DnsAdmins 등)의 구성원 자격 시간을 `MemberOfAddedTime`과 `RemovedFrom` 열 모두에서 확인하십시오. 잠깐 동안만 유지된 구성원 자격은 제거된 값만 남깁니다.
3. 위임을 확인하십시오. 도메인 컨트롤러가 아닌 곳의 `unconstrained`, `protocol_transition`, 그리고 컴퓨터의 `AllowedToActOnBehalfOf`입니다. 이 값은 침입자가 컴퓨터를 장악하기 위해 설정할 수 있습니다.
4. `ServicePrincipalNames`가 있는 사용자 계정(Kerberoasting 대상), `dont_require_preauth`(AS-REP Roasting), `password_not_required`, `dont_expire_password`를 확인하십시오.
5. 도메인 컨트롤러들의 데이터베이스에서 `LastLogon`을 비교하고, 각 도메인 컨트롤러의 Security 이벤트 로그(4624, 4768, 4769)로 로그온을 확인하십시오.
6. 계정 변경을 도메인 컨트롤러의 이벤트 4720, 4726, 4728, 4732, 4756, 4738과 연관 지어 분석하고, 같은 시기에 이루어진 정책 변경은 [Active Directory의 그룹 정책](group-policy-ad.md)과 대조하십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 공개 데이터베이스 두 개를 사용합니다. DFIR Artifact Museum의 Windows Server 2012 R2 도메인 컨트롤러(트랜잭션 로그가 있는 더티 상태)와, dissect.database 테스트에 포함된 GOAD 랩의 도메인 컨트롤러(Windows Server 2019, 자식 도메인의 부분 사본을 가진 글로벌 카탈로그로, 트러스트 세 개, 삭제된 개체, 제거된 그룹 구성원 자격이 있음)입니다. 두 데이터베이스와 dissect.database의 `large` 및 `fve` 샘플(보안 주체 41,439개 추가)에서 모든 보안 주체의 모든 열이 dissect.database로 독립적으로 읽은 결과와 일치하며, `link_table`의 행은 impacket의 ESE 리더로도 교차 확인합니다. AD LDS 데이터베이스와 손상된 사본도 테스트합니다. [파서 검증](../resources/validation.md#active-directory-accounts)을 참조하십시오.

제한된 위임이나 리소스 기반 제한된 위임, 그룹 관리 서비스 계정, 만료 날짜가 있는 계정을 담은 공개 데이터베이스는 없습니다. 이러한 경우는 합성 값을 사용한 단위 테스트로 다룹니다.

## 추가 정보 { #further-details }

- [Active Directory의 그룹 정책](group-policy-ad.md): 같은 데이터베이스에 있는 GPO
- [ESE 로그 재생](../commands/ese-recover.md): 트랜잭션 로그를 찾고 재생하는 방법
- [SAM 로컬 계정](sam.md): 구성원 서버와 워크스테이션의 로컬 계정
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
