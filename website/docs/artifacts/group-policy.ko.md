# 그룹 정책 { #group-policy }

**어떤 정책이 이 컴퓨터에 시작 스크립트를 배포했을까요?**

로컬 캐시가 불완전해도 Windows에 링크가 남을 수 있습니다. 스크립트 등록만으로는 실행을 입증할 수 없습니다.

## 수집 위치 { #sources }

정책과 범위를 식별할 수 있도록 디렉터리 구조를 유지합니다. 자동 재생을 위해 하이브 옆의 트랜잭션 로그도 보존합니다. 도메인 컨트롤러에서는 SYSVOL의 템플릿도 확인합니다.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## 두 소스 분석하기 { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — 로컬 정책, 캐시된 템플릿, 레지스트리 설정, 보안 템플릿, 기본 설정 및 스크립트 등록 정보
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — 컴퓨터 및 사용자별 정책 링크, 정책 목록, 처리 기록, 도메인 컨트롤러 및 처리 시각

## 결과 해석 { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

정책 GUID와 도메인을 대조하고 컴퓨터와 사용자 기록을 구분합니다. 기본 설정 항목과 확장에는 각각 별도 식별자가 있습니다. 빈칸은 원본에 해당 정보가 없다는 뜻입니다.

### 그룹 정책 파일 { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. 명령과 인수를 함께 확인합니다. 순서 필드는 스크립트 번호, 정책 항목 인덱스 또는 INI 줄 번호입니다. Juntei는 명령을 실행하지 않습니다.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. 설정과 작업을 검토합니다. 정책으로 값을 삭제할 수도 있습니다. 적용 대상을 판단하기 전에 원본 항목의 대상 지정 필터를 확인합니다.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. 템플릿 버전의 상위 16비트와 하위 16비트는 각각 사용자 쪽과 컴퓨터 쪽의 변경 횟수를 나타냅니다.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### 레지스트리의 그룹 정책 상태 { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. 링크는 적용 가능한 정책을 보여 줍니다. 목록과 처리 기록, 사용 안 함 플래그, 액세스 검사 및 WMI 필터 결과를 각각 확인합니다. 이름이 기록된 경우에만 해당 도메인 컨트롤러를 식별할 수 있습니다.
- `Version` → `ContainerVersion`, `FileSystemVersion`. 레지스트리 목록에는 같은 범위에 대한 디렉터리와 파일 시스템 버전이 있습니다. 두 값이 다르면 원인을 조사합니다.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

타임라인은 기본 설정 편집 시각(UTC), 키의 마지막 쓰기 시각, 처리 시작 및 종료 시각을 구분합니다. 새로 고침 시각 문자열은 시차가 불분명하여 시각이 없는 스크립트 등록 정보와 함께 타임라인에서 제외됩니다.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

원본 경로, 트랜잭션 로그 상태 및 분석 문제를 확인합니다. 원시 데이터에 추가 설정이 남습니다. 기본 설정 XML의 암호 특성은 가려지지만 인수나 레지스트리 값에는 기밀이 남을 수 있습니다.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

레지스트리 흔적만 남은 경우 일부 파일을 수집하지 못했거나 캐시가 갱신되었을 수 있습니다. 실행 사실을 보고하기 전에 해당 호스트에서 프로세스 생성 이벤트를 확인합니다.

UTF-8과 UTF-16을 지원합니다. 32 MiB가 넘는 파일은 오류로 보고하며 DTD가 있는 XML은 거부합니다. 레지스트리 보기는 현재 키만 다룹니다. 삭제된 항목은 일반 하이브 읽기 명령으로 조사합니다.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## 추가 정보 { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
