# 예약된 작업 파일 { #scheduled-task-files }

## 파일에 기록되는 내용 { #what-the-files-record }

작업 스케줄러 2.0(Windows Vista 이상)은 등록된 모든 작업을 `C:\Windows\System32\Tasks` 아래에 XML 파일로 보관합니다. 파일 이름은 작업의 이름이고 확장자는 없으며, 폴더 구조도 작업 자체의 경로와 같습니다. 예를 들어 `\Microsoft\Windows\Defrag\ScheduledDefrag`는 `Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`에 있습니다. 파일은 바이트 순서 표시(BOM)가 있는 UTF-16LE입니다. `schtasks /query /xml`과 작업 스케줄러 콘솔도 같은 XML을 내보냅니다.

각 파일은 Microsoft의 작업 스케줄러 스키마를 따릅니다.

- **`RegistrationInfo`**: 작업의 URI(이름), 작성자, 설명, 등록 날짜, 원본, 버전, 문서, 보안 설명자입니다.
- **`Triggers`**: 작업이 시작되는 시점입니다. 지정한 시간, 매일·매주·매월 일정, 시스템 시작 시, 로그온 시, 유휴 상태일 때, 이벤트 로그에 이벤트가 기록될 때, 작업이 등록될 때, 세션 상태가 바뀔 때(연결, 연결 끊기, 잠금, 잠금 해제), 그리고 Windows 8 이상의 기본 제공 작업에서는 WNF 상태가 바뀔 때가 있습니다. 각 트리거에는 선택적인 시작 경계와 종료 경계(트리거가 활성화되는 시점과 만료되는 시점), 반복, 지연, 시간 제한이 있습니다.
- **`Principals`**: 작업을 실행하는 계정(사용자 또는 그룹)과 그 로그온 유형 및 실행 수준입니다.
- **`Settings`**: 작업의 사용 여부와 숨김 여부, 시간 제한, 유휴, 네트워크, 전원, 다시 시작 설정 등입니다.
- **`Actions`**: 실행하는 대상입니다. 인수와 작업 디렉터리를 지정한 프로그램, COM 처리기(클래스 ID와 데이터), 그리고 오래된 시스템에서는 이메일과 메시지 상자가 있습니다.

Windows Vista 이상은 이전 작업 스케줄러 1.0 인터페이스를 통해 등록된 각 작업에 대해 작업 XML과 함께 이진 `.job` 파일도 `C:\Windows\Tasks`에 기록합니다. 이러한 작업은 `at.exe`나, 오래된 설치 프로그램이나 일부 업데이트 프로그램처럼 이전 인터페이스를 사용하는 프로그램이 등록합니다. 파일 이름은 작업의 이름을 따릅니다. 예를 들어 `At1.job`은 작업 `\At1`입니다. 이 형식의 사양에는 이 파일을 기록하는 제품 버전으로 Windows Vista, 7, 8, 8.1, 10의 버전이 나열되어 있습니다. 이 형식은 Microsoft의 [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) 섹션 2.4에 다음과 같이 설명되어 있습니다.

- **고정 길이 섹션**(68바이트): 파일을 기록한 Windows의 버전(제품 버전), 파일 형식 버전, 작업의 UUID, 문자열과 트리거의 오프셋, 재시도 및 유휴 설정, 우선순위, 최대 실행 시간, 그리고 **가장 최근 실행**의 종료 코드, 상태, 시간입니다.
- **가변 길이 섹션**: 실행 중인 인스턴스 수, 프로그램(애플리케이션 이름), 그 매개 변수와 작업 디렉터리, 작성자, 주석, 작업을 만든 프로그램이 저장한 데이터, 예약 데이터(마지막 시작 오류), 트리거, 선택적인 작업 서명입니다. 트리거는 시작 날짜와 시작 시간부터 한 번, 매일, 매주, 매월 특정 날짜 또는 특정 요일, 유휴 상태일 때, 시스템 시작 시 또는 로그온 시에 작업을 시작하며, 종료 날짜, 기간, 반복 간격은 선택 사항입니다.

<span class="evidence-strength">가장 타당한 결론:</span> 이 정의를 가진 작업이 컴퓨터에 등록되어 있었습니다. 즉, 이 트리거가 발생하면 이 동작들이 이 계정으로 실행됩니다. 작업 XML만으로는 작업이 실행되었는지, 언제 실행되었는지 알 수 없습니다. 마지막 실행 시간이 있는 `.job` 파일은 작업 스케줄러 서비스가 마지막으로 그 현지 시간에 작업을 시작했으며 그때의 상태와 종료 코드가 무엇이었는지 보여 줍니다. 그 이전의 실행은 남지 않습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

`System32\Tasks` 트리 전체와 `Windows\Tasks`의 `.job` 파일을 `SOFTWARE` 하이브(그 `TaskCache` 키에는 모든 작업의 레지스트리 측 정보와 마지막 실행 시간이 있습니다) 및 `Microsoft-Windows-TaskScheduler/Operational` 이벤트 로그와 함께 수집하십시오. 디렉터리 입력과 `auto-parse`는 각 `Windows\System32\Tasks` 폴더 아래의 모든 파일과 각 `Windows\Tasks` 폴더 바로 아래의 `.job` 파일을 읽습니다. `Windows\Tasks`에 있는 `SA.DAT`(서비스의 상태 파일)와 `desktop.ini`는 작업 파일이 아닙니다. `-d`로 지정한 폴더 자체의 이름이 `Tasks`이면(복사한 `Tasks` 폴더), 그 안의 모든 파일을 읽으며 작업 이름은 그 폴더를 기준으로 합니다. 그 바로 아래의 `.job` 파일은 `.job` 파일로 읽습니다. `-f`는 위치에 관계없이 작업 파일, `.job` 파일 또는 내보낸 XML 파일 하나를 읽습니다. `Tasks` 폴더 밖에서는 작업의 이름으로 URI를, `.job` 파일의 이름으로 파일 이름에서 `.job`을 뺀 것(`\At1`)을 사용합니다. 각 파일은 내용을 보고 읽습니다. `.job` 이름으로 저장된 작업 XML은 XML로, 다른 이름의 `.job` 파일은 `.job` 파일로 읽습니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **등록 날짜는 등록한 프로그램이 기록한 값입니다.** `RegistrationInfo/Date`는 파일 시스템이 아니라 XML에서 가져옵니다. 콘솔과 `schtasks /create`는 보통 등록한 시간을 기록하지만, 설치 프로그램이나 공격자의 도구는 이 값을 생략하거나 임의의 값을 기록할 수 있습니다. 또한 기본 제공 작업에는 Microsoft가 작업을 만든 시기의 오래된 날짜(2005년~2010년)가 들어 있는 경우가 많습니다.
- **대부분의 시간에는 오프셋이 없습니다.** 등록 날짜와 트리거 경계는 XML 날짜로 기록됩니다. 오프셋이 없으면 컴퓨터의 현지 시간이고, `Z`는 UTC를 뜻하며, `-08:00` 같은 오프셋이 있는 경우도 있습니다. Juntei는 모든 값을 기록된 그대로 유지하고, 어떤 기준의 시간인지를 `RegistrationTimeZone`과 각 경계의 `StartBoundaryTimeZone` 또는 `EndBoundaryTimeZone`에 표시합니다(`Local`, `UTC` 또는 오프셋).
- **트리거는 일정이지 실행이 아닙니다.** 시작 경계는 트리거가 활성화되는 시점이며, 작업이 등록되기 훨씬 전일 수도 있고 훨씬 후일 수도 있습니다. 작업이 실행되었다는 증거가 아닙니다. 마지막 실행 시간과 결과는 [TaskCache](taskcache.md)에 있고, 작업 스케줄러 로그는 각 실행을 기록합니다(이벤트 100, 102, 200, 201).
- **파일과 레지스트리의 내용이 다를 수 있습니다.** 작업 스케줄러는 각 작업의 사본을 `TaskCache`에 보관합니다. 변조, 불완전한 등록 또는 손상 이후에는 작업이 한쪽에만 있거나 양쪽의 동작이 서로 다를 수 있습니다. 둘을 비교하십시오. 이 명령과 `parse-registry taskcache`의 동작 행은 `TaskName`과 0부터 시작하는 `ActionIndex`를 공유합니다.
- **여기서 `Hidden`은 작업의 설정입니다.** `Settings/Hidden`이 설정된 작업은 "숨겨진 작업 표시"를 선택하지 않으면 콘솔에 표시되지 않습니다. 많은 기본 제공 작업이 이 설정을 사용합니다. TaskCache의 `Hidden`은 다른 것으로, 레지스트리 항목을 변경하여 숨긴 작업을 뜻합니다.
- **이름, 작성자, 설명은 자유 텍스트입니다.** 기본 제공 작업은 `$(@%SystemRoot%\system32\defragsvc.dll,-801)` 같은 리소스 문자열을 사용합니다. 작업을 등록하는 사람은 누구나 작성자를 마음대로 기록할 수 있으므로, Microsoft의 작업인 것처럼 꾸미고 `\Microsoft\` 폴더에 들어 있는 작업도 있을 수 있습니다.
- **URI가 파일의 경로와 다르면** 파일의 이름이 바뀌었거나 다른 이름으로 복사되어 들어왔다는 뜻입니다. 이 경우 `PathMatchesURI`는 `false`가 되고, 요약에 이러한 작업이 표시됩니다. 일부 기본 제공 작업은 URI 앞에 백슬래시가 없는데, 이는 차이로 세지 않습니다.
- **계정은 주체의 계정입니다.** 동작은 그 `Context`가 지정하는 주체로 실행되며, `Context`가 없으면 유일한 주체로 실행됩니다. `User`는 그 주체의 사용자이며, 사용자가 없으면 그룹입니다(어느 쪽인지는 `UserSource`에 표시됩니다). Juntei는 `S-1-5-18`(`NT AUTHORITY\SYSTEM`), `S-1-5-4`(`INTERACTIVE`) 같은 잘 알려진 SID에 이름을 붙이며, 그 밖의 SID는 기록된 그대로 둡니다. `LogonType`이 `Password`이면 작업을 등록할 때 암호가 저장되었다는 뜻이고, `RunLevel`이 `HighestAvailable`이면 작업이 해당 계정의 가장 높은 권한으로(관리자라면 권한이 상승된 상태로) 실행됩니다.
- **COM 처리기 동작은 DLL을 실행합니다.** 어떤 DLL인지 확인하려면 `SOFTWARE` 하이브에서 해당 클래스 ID를 찾아보십시오(`Classes\CLSID\{…}\InprocServer32`).
- **이메일 및 메시지 동작은 오래된 기능입니다.** Windows 8 이상에서는 더 이상 지원되지 않으므로, 최근에 등록된 작업에 이 동작이 있다면 이례적입니다.
- **손상되어도 읽은 내용은 유지됩니다.** 중간에 잘렸거나 XML이 깨진 파일에서는 손상 지점 이전에 읽은 값으로 레코드가 만들어지고, `Problems`에 읽기가 멈춘 위치가 표시됩니다. 스키마에 없는 요소와 속성은 `UnknownXML`에 기록된 그대로 유지됩니다. 작업 XML이 아닌 파일(빈 파일, 다른 종류의 XML)은 출력에 읽지 않은 파일로 이름이 표시되고 요약에서 집계됩니다.

`.job` 파일에 대해서는 다음 사항에 주의하십시오.

- **`.job` 파일에는 가장 최근 실행만 남습니다.** 실행할 때마다 `LastRunTime`, `ExitCode`, `Status`를 덮어씁니다. 이전 실행은 작업 스케줄러 이벤트 로그에 있습니다. 한 번도 실행되지 않은 작업에는 마지막 실행 시간이 없으며, 상태는 `SCHED_S_TASK_HAS_NOT_RUN`입니다.
- **마지막 실행 시간은 현지 시간입니다.** 시간대가 없는 SYSTEMTIME으로, 서비스가 기록할 당시 컴퓨터의 현지 시간입니다. `LastRunTimeZone`은 `Local`입니다. 변환하기 전에 그 날짜의 컴퓨터 시간대(`SYSTEM` 하이브)를 확인하고, `super-timeline`에 `--assume-offset`을 지정하십시오. Juntei는 저장된 요일이 날짜와 맞는지 확인하고, 맞지 않으면 보고합니다.
- **종료 코드는 마지막 실행의 것입니다.** `ExitCode`는 마지막 실행이 끝났을 때(`SCHED_S_TASK_READY`) 프로그램의 종료 코드입니다. 실행 중이거나 작업이 한 번도 실행되지 않았다면 아무것도 알려 주지 않습니다. 프로그램이 시작되지 못하게 한 오류도 종료 코드로 전달됩니다. `Status`는 작업의 상태로, 준비, 실행 중, 사용 안 함, 실행되지 않음, 종료됨(실행이 중지됨) 또는 그 밖의 `SCHED_S_*`나 `SCHED_E_*` 값입니다. `JobDetails.StartError`에는 마지막 시작 오류가 들어 있습니다. 이름이 있는 값은 `SCHED_S_TASK_RUNNING (0x00041301)`처럼 이름과 함께 표시됩니다.
- **`.job` 파일에는 실행 계정이 없습니다.** 계정은 파일이 아니라 서비스가 저장하므로 `User`는 비어 있습니다. `Author`는 작업을 만든 프로그램이 기록한 자유 텍스트입니다(보통 작업을 만든 사용자입니다). 같은 이름의 작업 XML에 계정이 있습니다.
- **같은 작업이 두 번 나타날 수 있습니다.** 1.0 인터페이스를 통해 등록된 작업에는 `.job` 파일과 작업 XML이 모두 있습니다. 두 레코드의 `TaskName`은 같으며(`\At1`), `Format`으로 구별합니다. XML에는 계정과 등록 정보가, `.job` 파일에는 마지막 실행이 있습니다. 작업 XML이 없는 `.job` 파일이나 그 반대가 있다면, 한쪽이 제거되었거나 복사되어 들어왔다는 뜻일 수 있습니다.
- **서명은 확인하지 않습니다.** Windows는 소유자의 SID, UUID, 프로그램의 해시로 `.job` 파일에 서명할 수 있습니다. 서명은 `JobDetails.Signature`에 보존되지만, 해당 컴퓨터의 키가 없으면 확인할 수 없습니다.
- **정의되지 않은 플래그 비트는 흔합니다.** Windows가 기록하는 파일에는 사양에 이름이 없는 작업 플래그 비트가 설정될 수 있습니다. plaso의 Windows 7 테스트 파일에는 `0x20800000`이 설정되어 있습니다. 이러한 비트는 `Settings.UndefinedFlags`에 보존되며, 그 자체만으로는 변조의 징후가 아닙니다.
- **오프셋과 길이를 확인합니다.** 모든 오프셋, 문자열 길이, 트리거 수를 파일과 대조해 확인합니다. 손상된 파일에서도 읽을 수 있는 내용은 유지됩니다. 파일 끝을 넘어가는 문자열은 읽을 수 있는 부분이 남고, 트리거 앞의 데이터를 읽을 수 없으면 오프셋으로 트리거를 찾으며, 트리거는 최대 256개까지 디코딩합니다. 알 수 없는 제품 버전이나 파일 버전, 트리거 유형, 우선순위는 `Problems`에 보고되며, 파일은 그래도 읽습니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 작업(사용 안 함 및 숨겨진 작업의 수 포함), 형식(`.job` 파일이 있으면 마지막 실행 시간이 있는 파일의 수 포함), 유형별 동작과 트리거, 작업을 실행하는 계정, URI가 경로와 다른 작업, `\Microsoft\` 밖의 각 작업이 실행하는 대상(`.job` 파일은 마지막 실행 포함)이 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 **동작마다 레코드를 하나씩**, 작업별로 경로 순서대로 기록합니다. 동작이 세 개인 작업은 레코드 세 개가 되고, 동작이 없는 작업도 레코드 하나가 됩니다. 각 레코드에는 작업 전체가 들어 있으므로 명령, 계정 또는 설정으로 필터링하면 조인 없이 작업을 찾을 수 있으며, 행은 TaskCache의 행과 대응합니다. 트리거는 `Triggers`에 `Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00`이나 `At logon of any user, delay 30 seconds` 같은 문장으로 들어 있고, `TriggerDetails`에 전체 내용이 들어 있습니다. `.job` 파일에는 프로그램이 하나뿐이므로 레코드도 하나입니다. 애플리케이션 이름이 `Command`, 매개 변수가 `Args`, 주석이 `Description`이 되며, 트리거는 작업 XML의 트리거와 같은 문장으로 나타냅니다(`Every 3 days from 2024-03-05T09:00:00 (local time)`).

읽기에는 한도가 있습니다. 8 MiB를 넘는 파일은 읽지 않으며, 파일 하나에서 읽는 양은 요소 65,536개, 깊이 128단계, 트리거·동작·주체 각각 256개, 그리고 각각 최대 16,384자인 알 수 없는 요소 256개까지입니다. 문서 형식 선언은 사용하지 않으며 엔터티는 절대 확장하지 않습니다. `.job` 파일은 트리거 256개와 그 뒤의 데이터 4,096바이트까지 읽습니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `RegistrationDate` | 기록된 그대로의 `RegistrationInfo/Date`입니다. 작업에 없으면 비어 있습니다. 파일 시스템 시간이 아니며, 작업이 언제 만들어졌는지를 증명하지도 않습니다. |
| `RegistrationTimeZone` | 날짜의 기준입니다. `Local`(오프셋 없음, 컴퓨터의 현지 시간), `UTC` 또는 오프셋(`+09:00`)입니다. 값이 날짜가 아니면 비어 있습니다. |
| `LastRunTime` | `.job` 파일의 가장 최근 실행을 기록된 그대로(`2024-03-05T09:14:22.123`), 컴퓨터의 현지 시간으로 보여 줍니다. 작업이 실행되지 않았거나, 작업 XML이거나, 값이 날짜와 시간이 아니면 비어 있습니다(원시 값은 `JobDetails.LastRunSystemTime`에 있습니다). |
| `LastRunTimeZone` | 마지막 실행 시간이 있으면 `Local`입니다. |
| `TaskName` | `Tasks` 폴더 아래에서의 작업 경로(`\Microsoft\Windows\Defrag\ScheduledDefrag`) 또는 `.job` 파일의 이름에서 `.job`을 뺀 것(`\At1`)입니다. `Tasks` 폴더 밖에서는 작업 XML의 URI이며, URI가 없으면 파일 이름입니다. |
| `Enabled`, `Hidden` | 작업의 `Settings/Enabled`와 `Settings/Hidden`입니다. 파일에 값이 없으면 스키마의 기본값(사용, 숨기지 않음)이 적용됩니다. `.job` 파일에서는 `TASK_FLAG_DISABLED` 및 `TASK_FLAG_HIDDEN` 플래그를 나타냅니다. 값이 true나 false가 아니면 비어 있습니다. |
| `ActionIndex` | 작업 안에서 동작의 위치이며, 0부터 시작합니다. 동작이 없는 작업에서는 비어 있습니다. |
| `ActionCount` | 작업에 있는 동작의 수입니다. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` 또는 `ShowMessage`입니다(그 밖의 이름은 손상되었거나 임의로 만든 파일에만 나타나며, `Problems`에 기록됩니다). |
| `Command`, `Args`, `WorkingDirectory` | 프로그램 동작의 명령, 인수, 작업 디렉터리(`.job` 파일에서는 애플리케이션 이름, 매개 변수, 작업 디렉터리)를 기록된 그대로 보여 줍니다. 환경 변수는 확장하지 않습니다. |
| `COM-ClassID` | COM 처리기의 클래스 ID입니다. |
| `ActionData` | COM 처리기의 데이터(요소가 들어 있으면 기록된 그대로의 XML), 이메일의 `From -> To: Subject` 또는 메시지의 `Title: Body`입니다. |
| `User` | 동작을 실행하는 계정이며, 잘 알려진 SID에는 이름이 붙습니다. `.job` 파일은 계정을 기록하지 않으므로 비어 있습니다. |
| `UserSource` | `Principal UserId` 또는 `Principal GroupId`입니다. |
| `LogonType`, `RunLevel` | 주체의 로그온 유형(`InteractiveToken`, `Password`, `S4U`, …)과 실행 수준(`LeastPrivilege` 또는 `HighestAvailable`)입니다. |
| `Triggers` | 모든 트리거를 파일 순서대로 문장으로 나타냅니다. 오프셋이 없는 경계와 `.job` 파일의 모든 날짜에는 `(local time)`이 붙습니다. |
| `ExitCode` | `.job` 파일에 있는 마지막 실행의 종료 코드를 16진수로 보여 주며, `SCHED_*` 값이면 이름도 붙습니다. |
| `Status` | `.job` 파일의 상태입니다. `SCHED_S_TASK_READY (0x00041300)`, `SCHED_S_TASK_RUNNING`, `SCHED_S_TASK_HAS_NOT_RUN`, `SCHED_S_TASK_DISABLED`, `SCHED_S_TASK_TERMINATED` 또는 그 밖의 값입니다. |
| `Author`, `Description`, `URI` | 기록된 그대로의 등록 정보입니다(`.job` 파일에서는 작성자와 주석이며, URI는 없습니다). |
| `PathMatchesURI` | URI가 작업의 경로와 같은지 여부입니다(앞의 백슬래시와 대소문자는 무시). `Tasks` 폴더 밖에서 `-f`를 사용했거나 URI가 없으면 비어 있습니다. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version`, `Documentation`입니다. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`로, 기록된 그대로의 SDDL 문자열입니다. |
| `Context` | 동작의 `Context`가 지정하는 주체 ID입니다. |
| `UserID`, `GroupID` | 그 주체의 `UserId`와 `GroupId`를 기록된 그대로 보여 줍니다. |
| `Settings` | 모든 설정을 기록된 그대로(`"true"`, `"PT72H"`) 보여 주며, 중첩된 설정(`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`)은 객체로 나타냅니다. `.job` 파일에서는 `ErrorRetryCount`, `ErrorRetryIntervalMinutes`, `IdleDeadlineMinutes`, `IdleWaitMinutes`, `Priority`(우선순위 클래스), `MaximumRunTimeMilliseconds`, 그리고 `FlagNames` 및 `UndefinedFlags`가 함께 붙은 `Flags`입니다. |
| `TriggerDetails` | 트리거마다 하나의 객체입니다. `Type`, `ID`와 기록된 그대로의 모든 값, `StartBoundaryTimeZone`과 `EndBoundaryTimeZone`, 일정, 반복, 그리고 이벤트 트리거의 `Subscription`과 `ValueQueries`가 들어 있습니다. `UserID`에는 그 `User` 이름이 함께 붙습니다. `.job` 파일에서는 `Type`(`ONCE`, `DAILY`, `WEEKLY`, `MONTHLYDATE`, `MONTHLYDOW`, `EVENT_ON_IDLE`, `EVENT_AT_SYSTEMSTART`, `EVENT_AT_LOGON`), `BeginDate`, `StartTime`, `EndDate`, `DurationMinutes`, `IntervalMinutes`, `FlagNames`가 함께 붙은 `Flags`, 유형에 따른 `DaysInterval`, `WeeksInterval`, `DaysOfWeek`, `DaysOfMonth`, `WhichWeek`, `Months`, 원시 `TriggerSpecific` 값, `TriggerSize`입니다. |
| `PrincipalDetails` | 주체마다 하나의 객체로, 모든 값과 `User` 또는 `Group` 이름이 들어 있습니다. |
| `ActionDetails` | 레코드의 동작에 있는 모든 값입니다(이메일의 `HeaderFields`와 `Attachments` 포함). |
| `TaskData` | 작업 자체의 `Data` 요소 또는 `.job` 파일의 사용자 데이터(16진수)입니다. |
| `JobDetails` | `.job` 파일의 나머지 내용입니다. `ProductVersion`과 `ProductName`(파일을 기록한 Windows 버전), `FileVersion`, `UUID`, `ApplicationNameOffset`, `TriggerOffset`, `LastRunSystemTime`(원시 필드), `RunningInstanceCount`, `UserDataSize`, `StartError` 및 `TaskFlags`가 함께 붙은 `ReservedDataSize`, `TriggerCount`, `Signature`, 그리고 트리거 뒤의 데이터가 들어 있습니다. 작업 XML에서는 비어 있습니다. |
| `UnknownXML` | 스키마에 없거나 다른 네임스페이스에 있는 요소와 속성을 기록된 그대로, 그 위치와 함께 보여 줍니다(`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML`과 `<Task>`의 `version` 속성(작업이 어느 스키마 버전에 맞춰 저장되었는지), 또는 `JOB`과 `.job` 파일의 형식 버전(`1`)입니다. |
| `SourceFile` | 작업 파일로, 입력 디렉터리 기준의 상대 경로이며 `-f`를 사용하면 파일 이름입니다. |
| `Problems` | XML 오류와 읽기가 멈춘 위치, 날짜나 부울 값이 아닌 값, 누락된 명령이나 클래스 ID, 어떤 주체도 가리키지 않는 `Context`, 둘 이상의 주체, 유효한 UTF-16이나 UTF-8이 아닌 텍스트입니다. `.job` 파일에서는 파일에 맞지 않는 오프셋, 길이, 개수, 알 수 없는 버전, 우선순위, 트리거 유형, 유효하지 않은 날짜와 시간, 그리고 트리거 뒤에 있는 서명이 아닌 데이터입니다. 숨기지 마십시오. |

CSV에서는 텍스트 목록을 `; `로 연결하고, 세부 정보는 압축된 JSON으로 나타냅니다. JSON과 JSONL에는 같은 필드가 있습니다. `Enabled`, `Hidden`, `PathMatchesURI`는 부울 값, `ActionIndex`와 `ActionCount`는 숫자, `Triggers`, `UnknownXML`, `Problems`는 목록, 세부 정보(`JobDetails` 포함)는 객체와 목록이며, 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `Persistence/ScheduledTasks.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. `super-timeline`은 각 동작마다 해당 작업의 `RegistrationDate`에 `Scheduled task registration date (as written in the task)` 이벤트를 하나씩 만들며, 작업 이름을 경로로, 계정을 사용자로 넣고 명령 또는 클래스 ID를 세부 정보에 넣습니다. 오프셋이 없는 날짜는 현지 시간이므로 `--assume-offset`이 필요합니다. `.job` 파일의 작업은 그 `LastRunTime`에 `Scheduled task last recorded run (.job file)` 이벤트가 되며, 명령, 종료 코드, 상태가 세부 정보에 들어갑니다. 이는 작업 스케줄러 서비스가 기록한 실행이며, 가장 최근의 한 번뿐입니다. 항상 현지 시간이므로 `--assume-offset`이 필요합니다. 두 시간이 모두 없는 작업은 파싱 결과에만 남습니다. 트리거 경계와 날짜는 이벤트가 되지 않습니다. 이들은 일정일 뿐, 실제로 일어난 일이 아니기 때문입니다.

## 조사 전략 { #investigation-strategy }

1. 요약에서 `\Microsoft\` 밖의 작업이 실행하는 명령 목록을 읽은 다음, `\Microsoft\` 안에 있는 작업 중 명령이 Windows 프로그램이 아닌 작업을 찾으십시오.
2. 숨겨진 작업, `LogonType`이 `Password` 또는 `S4U`인 작업, `RunLevel`이 `HighestAvailable`인 작업, 그리고 사용자가 쓸 수 있는 폴더(`AppData`, `ProgramData`, `Users\Public`, `Temp`)에 있는 명령이나 스크립트 호스트를 실행하는 명령(`powershell -enc`, `cmd /c`, `mshta`, `rundll32`, `regsvr32`, `wscript`)으로 필터링하십시오.
3. 짧은 반복 간격과, 프로그램을 계속 실행되게 하는 로그온, 시스템 시작, 이벤트 트리거를 확인하십시오.
4. `TaskName`과 `ActionIndex`로 `parse-registry taskcache`의 결과와 비교하고, 그 마지막 실행 시간과 결과를 확인하십시오.
5. 작업 이름을 Security 이벤트 4698~4702 및 작업 스케줄러 이벤트 106(등록), 140(업데이트), 141(삭제), 200과 201(동작 시작 및 완료)과 상관 분석하고, 명령은 Prefetch 및 프로세스 생성 이벤트와 상관 분석하십시오.
6. `.job` 파일은 이전 인터페이스를 통해 등록된 작업(`at` 작업이나 오래된 설치 프로그램)을 나타내므로, 같은 `TaskName`의 작업 XML과 비교하십시오.

## 테스트한 버전 { #tested-versions }

DFIR Artifact Museum의 Windows 10 및 Windows Server 2022 작업 파일(204개 전체, 그중 15개는 Juntei의 테스트에 포함)과, 모든 트리거 및 동작 유형, 모든 설정, 두 바이트 순서의 UTF-16, UTF-8, 패딩, 알 수 없는 요소, 손상된 파일을 다루는 합성 파일을 사용합니다. Python의 ElementTree를 사용한 독립적인 판독에서도 204개 공개 파일 모두에서 같은 값이 나옵니다.

`.job` 파일: plaso의 테스트 데이터에 있는 Windows 7 파일(`wintask.job`)과, Windows Vista, 7, 8, 8.1, 10의 제품 버전으로 사양에 따라 작성한 합성 파일을 사용합니다. 합성 파일은 모든 필드, 모든 트리거 유형, 상태 코드, 작업 서명, 손상된 파일을 다룹니다. Python의 `struct` 모듈을 사용한 독립적인 판독에서도 모든 파일에서 같은 값이 나오며, `wintask.job`에서는 plaso의 테스트가 예상하는 값이 나옵니다. 호환되는 라이선스로 공개된 다른 `.job` 파일은 찾지 못했으므로, Windows Vista, 8, 8.1, 10이 기록한 파일은 테스트하지 않았습니다.

## 추가 정보 { #further-details }

- [작업 스케줄러 캐시](taskcache.md): 각 작업의 레지스트리 측 정보와 마지막 실행 시간
- [Persistence Hunter](../commands/persistence-hunter.md): 작업 동작을 다른 지속성 항목과 함께 평가합니다
- [Microsoft: 작업 스케줄러 스키마](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: MS-TSCH 섹션 2.4, .JOB 파일 형식](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft: 작업 스케줄러 오류 및 성공 상수](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso: Windows 작업 스케줄러 .job 파일 파서](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
