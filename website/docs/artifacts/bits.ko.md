# BITS 작업 { #bits-jobs }

## 대기열에 기록되는 내용 { #what-the-queue-records }

BITS(Background Intelligent Transfer Service)는 프로그램을 대신해 백그라운드에서 파일을 다운로드하고 업로드합니다. Windows Update, Microsoft Edge, Defender를 비롯한 많은 프로그램이 BITS를 사용하며, `bitsadmin`과 PowerShell의 `Start-BitsTransfer`도 마찬가지입니다. 각 전송은 하나의 **작업**이며, 작업에는 하나 이상의 **파일**이 있습니다. BITS는 대기열을 ESE 데이터베이스인 `qmgr.db`에 보관합니다. 작업마다 `Jobs` 테이블에 행이 하나, 파일마다 `Files` 테이블에 행이 하나 있으며, 각 행은 GUID와 바이너리 레코드로 이루어집니다.

작업에는 이름, 설명, 유형(다운로드, 업로드, 업로드-회신), 상태, 우선순위, 소유자의 SID, 작업을 만든 프로그램, 작업이 완료되거나 실패할 때 BITS가 소유자 권한으로 실행하는 알림 명령줄(선택 사항), 프록시 설정, 오류, 재시도 설정, 그리고 세 가지 시간(작업이 생성된 시간, 마지막으로 수정된 시간, 전송이 완료된 시간)이 들어 있습니다. 파일에는 URL, 로컬 경로, 임시 파일 이름, 크기, 바이트 범위, 원본에서의 파일 시간이 들어 있습니다.

공격자는 도구를 다운로드하거나 나중에 프로그램을 다시 실행하려고 BITS를 사용합니다. 알림 명령줄은 작업이 완료되거나 실패할 때마다 실행되며, 작업은 며칠 동안 대기할 수도 있습니다(MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/)).

<span class="evidence-strength">가장 타당한 결론:</span> 소유자 권한으로 실행된 프로그램이 생성 시간에 해당 파일의 전송을 대기열에 넣었으며, BITS가 마지막으로 저장한 시점에 작업은 표시된 상태, 크기, 오류를 가지고 있었습니다. 현재 작업에 있는 알림 명령줄은 작업이 끝날 때 실행됩니다. 알림 프로그램이 이미 실행되었는지는 대기열에 기록되지 않습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

`Downloader` 폴더 전체를 수집하십시오. BITS는 데이터베이스를 계속 열어 두므로, 실행 중인 컴퓨터에서 복사한 사본은 보통 더티 상태입니다. 최신 변경 사항은 옆에 있는 트랜잭션 로그(`edb*.log`)와 체크포인트(`edb.chk`)에만 있습니다. `parse-ese bits`는 모든 `parse-ese` 명령어와 마찬가지로 이를 메모리에서 재생합니다. [ESE 로그 재생](../commands/ese-recover.md)을 참조하십시오. 디렉터리 입력과 `auto-parse`는 모든 `qmgr.db`를 찾으며, 디스크 이미지 스테이징은 로그도 함께 복사합니다.

Windows Vista부터 8.1까지(Server 2008부터 2012 R2까지)는 대기열을 다른 형식인 `qmgr0.dat`와 `qmgr1.dat`에 보관했습니다. `parse-ese bits`는 아직 이 파일을 읽지 않습니다. 디렉터리를 검색하면 이 파일을 읽지 않은 파일로 나열하고 처리를 계속합니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **완료된 작업은 대기열에서 사라집니다.** 작업을 만든 프로그램이 작업을 완료하거나 취소하면 작업이 제거되므로, 현재 작업은 대기 중이거나, 실패하고 있거나, 일시 중단되었거나, 전송은 끝났지만 아직 확인되지 않은 작업입니다. 작업의 이전 버전과 제거된 작업의 레코드는 데이터베이스 파일에 남아 있을 수 있습니다. Juntei는 이를 카빙하여 `Carved` 레코드로 기록합니다.
- **상태는 마지막으로 저장된 시점 기준입니다.** BITS는 속성이 바뀔 때마다가 아니라 작업의 상태가 바뀔 때 작업을 기록합니다. 따라서 새 설명은 나중에 다시 저장될 때까지 반영되지 않을 수 있습니다. 테스트에서는 일시적 오류 상태인 작업이 `Queued`로 저장되었으므로, 일시적 오류 상태는 전혀 나타나지 않을 수도 있습니다.
- **대부분의 작업은 정상적인 작업입니다.** Windows Update, Edge 및 기타 업데이트 프로그램은 매일 BITS를 사용합니다. 알림 명령줄, `bitsadmin.exe` 또는 `powershell.exe`가 만든 작업, IP 주소나 낯선 호스트로 향하는 URL, 사용자 폴더나 `Temp`, `ProgramData` 폴더 안의 로컬 경로를 살펴보십시오.
- **소유자는 SID로 기록됩니다.** Juntei는 잘 알려진 계정(SYSTEM, LOCAL SERVICE, NETWORK SERVICE)의 이름을 `User`에 기록합니다. 그 밖의 SID는 SAM, `ProfileList` 키 또는 Active Directory에서 확인하십시오. 알림 명령줄은 소유자 권한으로 실행됩니다.
- **생성자는 처음 작업을 만든 프로그램입니다.** `CreatorProgram`은 작업을 만든 프로그램이며, 나중에 작업을 변경한 프로그램은 기록되지 않습니다.
- **카빙한 레코드는 작업 자체가 아니라 하나의 버전입니다.** 카빙한 작업은 그 버전의 필드와 시간을 보여 주며, 그 시점의 파일 GUID를 나열합니다. Juntei는 GUID로 카빙한 작업을 파일과 연결하지 않습니다. `FileID` 값을 직접 대조하고, 같은 `JobID`의 현재 작업과 비교하십시오.
- **여유 공간에는 다른 프로그램의 레코드도 있습니다.** 오래된 Edge 업데이트처럼 작업이 없는 카빙된 파일 레코드는 흔합니다. 이러한 레코드는 파일이 전송되었다는 사실은 알려 주지만, 언제 전송되었는지는 알려 주지 않습니다.
- **사용자 지정 헤더는 암호화되어 있습니다.** BITS는 작업의 사용자 지정 HTTP 헤더를 DPAPI로 보호합니다. `CustomHeaders`는 작업에 사용자 지정 헤더가 있는지 여부만 나타냅니다.
- **원본 시간은 서버의 시간입니다.** `SourceFileTime`은 다운로드한 파일에 대해 서버가 알려 준 시간이거나, 업로드의 경우 로컬 파일의 마지막 쓰기 시간입니다. 이 컴퓨터에서 일어난 활동이 아닙니다.
- **시간은 UTC입니다.** 모든 시간은 UTC 기준의 FILETIME입니다.
- **Windows 11에서 테스트했습니다.** 레코드 레이아웃은 문서화되어 있지 않습니다. 레이아웃은 Windows 11(빌드 26300)에서 분석하고 확인했습니다. 다른 버전에서 레이아웃이 다른 필드를 만나면 해당 레코드의 읽기가 중단되며, 그때까지 읽은 내용은 유지되고 `Problems`에 중단된 위치가 표시됩니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

기본 형식인 CSV로 저장하려면 `-o`를 지정합니다. 출력 파일 없이 `-t json` 또는 `-t jsonl`을 지정하면 레코드를 표준 출력으로 보냅니다. 그 외에는 현재 및 복구된 작업과 파일, 상태 및 소유자별 현재 작업 수, 중복을 제외한 처음 20개의 알림 명령이 표시됩니다. 기존 보고서를 덮어쓰려면 `-C`를 사용합니다. 입력 데이터베이스와 트랜잭션 로그, 디렉터리 검색에서 찾은 구형 큐는 보호됩니다. 레코드를 하나도 읽지 못하면 기존 보고서가 유지됩니다.

Juntei는 각 작업의 파일마다 레코드를 하나씩 기록하며, 작업의 필드는 레코드마다 반복됩니다. 파일이 없는 작업은 레코드 하나로 기록합니다. 먼저 현재 작업을 테이블 순서대로 기록하고, 각 작업의 파일은 작업이 나열한 순서를 따릅니다. 그다음 카빙한 작업을 데이터베이스 파일에 나타나는 순서대로, 어떤 작업에도 나열되지 않은 현재 파일, 카빙한 파일을 데이터베이스 파일에 나타나는 순서대로 기록합니다. 내용이 같은 카빙한 레코드는 한 번만 기록하며, 현재 레코드의 사본은 제외합니다. 손상이 있어도 실행은 중단되지 않습니다. 끝까지 읽을 수 없는 레코드는 읽은 부분을 유지하며, `Problems`에 읽기가 중단된 위치가 표시됩니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `CreationTime` | 작업이 생성된 시간(UTC, RFC 3339)입니다. |
| `ModificationTime` | 작업이 마지막으로 변경된 시간(UTC)입니다. |
| `TransferCompletionTime` | 작업의 모든 파일이 전송된 시간(UTC)입니다. 그 전까지는 비어 있습니다. |
| `JobName` | 프로그램이 설정한 작업의 표시 이름입니다. |
| `Description` | 작업의 설명입니다. |
| `JobID` | `bitsadmin`이 표시하는 형식의 작업 GUID입니다. |
| `JobType` | `Download`, `Upload` 또는 `UploadReply`입니다. |
| `State` | `Queued`, `Connecting`, `Transferring`, `Suspended`, `Error`, `TransientError`, `Transferred`, `Acknowledged` 또는 `Cancelled`입니다. |
| `Priority` | `Foreground`, `High`, `Normal` 또는 `Low`입니다. |
| `OwnerSID` | 작업 소유자의 SID입니다. |
| `User` | 잘 알려진 SID인 경우 소유자의 이름입니다. |
| `OwnerIntegrity` | BITS가 소유자의 토큰에 대해 기록한 무결성 수준으로, `Low`, `Medium`, `High`, `System` 등이거나 16진수 RID입니다. |
| `OwnerElevated` | 소유자의 토큰이 권한 상승된 상태였는지 여부입니다. |
| `CreatorProgram` | 작업을 만든 프로그램입니다. |
| `NotifyCommandLine` | 작업이 완료되거나 실패할 때 BITS가 실행하는 명령입니다. BITS는 매개 변수의 시작 부분에 프로그램을 한 번 더 저장하는 경우가 많으며, 이때는 매개 변수만, 그렇지 않으면 프로그램 뒤에 매개 변수를 이어서 표시합니다. |
| `NotifyProgram`, `NotifyParameters` | 저장된 그대로의 알림 프로그램과 그 매개 변수입니다. |
| `NotifyFlags` | 작업이 알림을 보내는 시점으로, `JobTransferred`, `JobError`, `Disable`, `JobModification`, `FileTransferred`, `FileRangesTransferred` 또는 `None`입니다. |
| `FileCount` | 작업에 나열된 파일 수입니다. |
| `FileIndex` | 작업 목록에서 파일의 위치이며, 1부터 셉니다. |
| `FileID` | 파일의 GUID입니다. 카빙한 파일은 그 주변의 데이터베이스 행이 아직 남아 있을 때만 표시됩니다. |
| `RemoteName` | 원격 파일의 URL 또는 UNC 경로입니다(업로드의 경우 대상). |
| `LocalName` | 로컬 파일입니다. |
| `TempName` | BITS가 다운로드하는 동안 사용하고 완료 후 이름을 바꾸는 임시 파일(`BIT*.tmp`)입니다. |
| `BytesTotal` | 파일의 크기입니다. BITS가 크기를 모르는 동안에는 비어 있습니다. |
| `BytesTransferred` | 전송된 바이트 수입니다. |
| `Ranges` | 다운로드할 바이트 범위로, `offset:length` 형식입니다(`eof`는 끝까지). 파일 전체를 다운로드하면 비어 있습니다. |
| `SourceFileTime` | 다운로드의 경우 원격 파일의, 업로드의 경우 로컬 파일의 마지막 쓰기 시간(UTC)입니다. |
| `VolumePath` | 로컬 파일이 있는 볼륨으로, 볼륨 GUID 경로로 표시합니다. |
| `ReplyFile` | 업로드-회신 작업의 회신 파일입니다. |
| `HttpMethod` | `GET`이며, 업로드의 경우 `BITS_POST`입니다. |
| `ProxyUsage` | `Preconfig`(시스템 설정), `NoProxy`, `Override` 또는 `AutoDetect`입니다. |
| `ProxyList`, `ProxyBypassList` | `Override`인 경우의 프록시와 프록시를 거치지 않는 호스트입니다. |
| `CustomHeaders` | 작업에 사용자 지정 HTTP 헤더가 있는지 여부입니다(암호화되어 저장되므로 내용은 표시하지 않음). |
| `ACL-Flags` | BITS가 파일의 보안 설명자 중 어느 부분을 복사하는지를 나타내며, `Owner`, `Group`, `Dacl`, `Sacl` 또는 `None`입니다. |
| `ErrorCode` | 작업의 마지막 오류로, `0x80072EE2`(시간 초과) 같은 HRESULT입니다. |
| `ErrorContext` | 오류가 발생한 위치로, `LocalFile`, `RemoteFile`, `GeneralTransport`, `RemoteApplication` 등입니다. |
| `TransientErrorCount` | 작업에서 발생한 일시적 오류의 횟수입니다. |
| `RetryDelay` | 일시적 오류가 발생한 뒤 BITS가 다시 시도하기까지 기다리는 시간(초)입니다. |
| `NoProgressTimeout` | 진행이 없는 상태가 이 시간(초)만큼 이어지면 일시적 오류가 오류로 바뀝니다. |
| `MaxDownloadTime` | 작업이 전송에 쓸 수 있는 시간(초)입니다. |
| `TransferPolicy` | 작업이 전송할 수 있는 네트워크 비용으로, `BITS_COST_STATE` 플래그를 16진수로 나타냅니다(`0x800000FF`: 항상). |
| `Record` | `Jobs` 또는 `Files` 테이블의 행이면 `Current`, 파일의 바이트에서 찾은 레코드이면 `Carved`입니다. |
| `Page` | 행 또는 카빙한 레코드가 있는 데이터베이스 페이지입니다. |
| `Offset` | 카빙한 레코드가 파일에서 시작하는 위치입니다. |
| `SourceFile` | 데이터베이스로, 입력 디렉터리 기준의 상대 경로입니다. |
| `Problems` | 끝까지 읽을 수 없었던 레코드, GUID가 레코드 안의 GUID와 다른 행, 어떤 작업에도 나열되지 않은 파일, 또는 행이 없는 작업 파일입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 있습니다. 크기, 개수, 초, `Page`, `Offset`은 숫자, `OwnerElevated`와 `CustomHeaders`는 부울, `Ranges`는 목록이며, 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `NetworkActivity/BitsJobs.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. `super-timeline`은 레코드마다 최대 세 개의 이벤트를 만듭니다. 작업의 `CreationTime`(`BITS job created`), `ModificationTime`(`BITS job last modified`), `TransferCompletionTime`(`BITS job transfer completed`)에 해당하는 이벤트이며, URL을 경로로, 소유자를 사용자로 사용합니다. `SourceFileTime`은 세부 정보에 남습니다. 카빙한 레코드는 이벤트 ID에 오프셋을 포함하므로, 그 이벤트가 현재 작업의 이벤트와 병합되는 일은 없습니다.

## 조사 전략 { #investigation-strategy }

1. 요약에 나열된 현재 및 카빙한 알림 명령줄을 읽고, 그 명령줄이 실행하는 프로그램을 찾으십시오.
2. `bitsadmin.exe`, `powershell.exe` 등 업데이트 프로그램이 아닌 프로그램이 만든 작업과, IP 주소나 낯선 호스트로 향하는 URL을 걸러 내십시오.
3. 파일이 저장된 위치(`LocalName`, `TempName`)를 `$MFT`, USN 저널, Defender 기록에서 확인하고, 아직 남아 있는 파일의 해시를 구하십시오.
4. 카빙한 레코드를 현재 작업과 비교하십시오. 제거된 작업이나 이전의 URL 또는 명령줄이 남아 있을 수 있습니다.
5. 시간을 `Microsoft-Windows-Bits-Client/Operational` 이벤트 로그(이벤트 3, 59, 60: 작업 생성, 전송 시작, 전송 중지) 및 `bitsadmin.exe`의 프로세스 생성 이벤트와 대조하십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 테스트 목적으로 만든 작업 16개가 들어 있는 실제 Windows 11(빌드 26300) 대기열을 사용합니다. SYSTEM 및 NETWORK SERVICE 작업, 업로드와 업로드-회신, 알림 명령줄, 프록시를 거쳐 전송하는 여러 파일, 전송 완료, 실패, 일시 중단된 작업, ASCII가 아닌 이름이 포함되며, 여유 공간에는 작업의 이전 버전과 오래된 Edge 다운로드가 남아 있습니다. 같은 작업에 대해 `Get-BitsTransfer`와 `bitsadmin`이 보고한 내용과 568개의 값이 일치했고, 독립적인 판독에서도 같은 레코드가 나왔습니다. Windows 자체의 ESE로 만든 합성 더티 대기열은 Windows의 복구와 같은 방식으로 읽힙니다. Mandiant의 BitsParser는 그 레이아웃이 다루는 범위에서 같은 값을 읽습니다. Windows 10 대기열은 테스트하지 않았습니다. [파서 검증](../resources/validation.md#bits-jobs)을 참조하십시오.

## 추가 정보 { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md): CryptoAPI와 `certutil`이 다운로드한 항목
- [Persistence Hunter](../commands/persistence-hunter.md): BITS 알림 명령줄을 카빙합니다
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
