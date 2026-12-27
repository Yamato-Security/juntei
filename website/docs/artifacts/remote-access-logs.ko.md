# 원격 액세스 도구 로그 { #remote-access-tool-logs }

## 로그에 기록되는 내용 { #what-the-logs-record }

원격 액세스 도구는 자신이 실행되는 컴퓨터에 자체 로그를 기록합니다. 이러한 도구는 서명되어 있고 허용되는 경우가
많으므로, 공격자는 대화형 액세스와 파일 전송을 위해 이 도구를 설치합니다. 로그에는 상대방의 ID, 이름, 주소,
연결이 승인된 방식, 연결의 시작과 종료, 전송된 파일, 실행된 명령이 기록됩니다. `parse-file remote-access`는 다음 로그를
읽습니다.

- **AnyDesk:**
  - `connection_trace.txt`: 연결 요청마다 한 줄이며, 방향, 요청이 끝난 방식(로컬 사용자가 수락한 요청은
    `User`, 암호는 `Passwd`, 저장된 로그인은 `Token`, 거부는 `REJECTED`), 상대방의 AnyDesk ID가 기록됩니다.
  - `file_transfer_trace.txt`: 각 파일 전송의 시작과 완료가 파일 이름과 함께 기록됩니다.
  - 트레이스 로그(`ad.trace`, `ad_svc.trace` 및 사용자 지정 빌드의 로그): 세션 요청, 상대방의 ID, 주소,
    운영 체제와 버전, 인증 결과, 각 세션의 종료, 파일을 보낸 폴더, AnyDesk를 시작한 명령줄이 기록됩니다.
- **TeamViewer:**
  - `Connections_incoming.txt`: 종료된 각 수신 연결이 상대방의 ID와 이름, 시작과 종료, 로컬 사용자, 연결
    유형과 함께 기록됩니다.
  - `Connections.txt`: 각 발신 연결이 이름을 제외한 같은 필드와 함께 기록됩니다.
  - `TeamViewer<version>_Logfile.log`: 수신 및 발신 세션 요청, 각 세션의 참가자, 상대방의 주소, 파일 전송,
    각 세션의 종료가 기록됩니다.
- **Splashtop Streamer:**
  - `SPLog.txt`: 연결한 클라이언트와 그 이름 및 주소, 세션, 파일 전송, 연결 끊김이 기록됩니다.
  - `FTCLog.txt`: 파일 전송마다 한 줄이며, 파일, 크기, 방향, 결과, 상대방의 이름과 주소가 기록됩니다.
- **RustDesk:** `log` 폴더에 있는 로그에 각 연결이 들어온 주소, 인증 방식, 연결이 닫힌 이유가 기록됩니다.
- **Atera:** 각 에이전트 패키지의 `log.txt`입니다. 콘솔의 터미널(`AgentPackageRunCommandInteractive`)은
  기술자가 실행한 각 명령, 명령을 실행한 폴더, 그 출력을 기록합니다.
- **ScreenConnect:** 클라이언트의 `user.config`입니다. 클라이언트가 연결한 릴레이 호스트와 각 호스트 이름이
  확인된 주소(`HostToAddressMap`), 파일을 마지막으로 보낸 폴더(`SendFilesDirectory`)가 들어 있습니다.
  시간은 들어 있지 않습니다.

<span class="evidence-strength">가장 타당한 결론:</span> 도구가 기록된 시각에 나열된 ID 또는 주소와의 연결,
그리고 로그에 남긴 파일 전송을 기록했습니다. 연결 레코드로는 상대편에 누가 있었는지, 세션 중에 무엇을 했는지
알 수 없습니다. 로그온, 프로세스 생성, 파일 시스템 증거로 확인하십시오.

## 위치와 수집 { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

설치된 AnyDesk는 서비스 파일을 `ProgramData`에 기록하고, 포터블 사본은 사용자의 `AppData`에 기록합니다.
사용자 지정 AnyDesk 빌드는 `ad_<name>` 하위 폴더를 사용합니다. TeamViewer는
`TeamViewer<version>_Logfile.log`를 프로그램 옆에 기록하며, 설치하지 않고 실행하면 사용자의 `AppData`에도
기록합니다. 디렉터리 입력과 `auto-parse`는 이 로그를 이름으로 찾습니다. 다른 프로그램도 같은 이름을
사용하므로, `Connections.txt`는 `TeamViewer` 폴더 안에 있을 때만, RustDesk의 로그는 `RustDesk` 폴더 안에
있을 때만 찾습니다. Atera의 `log.txt`는 `AgentPackage<name>` 폴더 안에 있을 때만, `user.config`는
`ScreenConnect Client` 폴더 안에 있을 때만 읽습니다. 단일 파일에는 `-f`를 사용하십시오. 이때도 파일 이름과
폴더에 따라 읽는 방식이 정해집니다.

도구는 로그를 순환하며(`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) 최근 로그만 보관합니다. 순환된
사본까지 포함해 폴더 전체를 수집하십시오. Kumade는 AnyDesk, TeamViewer, Splashtop, RustDesk 로그를 기본으로
수집합니다. 선택 그룹인 `--remote-logs`는 Atera의 패키지 로그를 추가하고, `--remote-profiles`는
ScreenConnect의 `user.config`를 추가하며 사용자 프로필과 시스템 프로필에서도 수집합니다.

ScreenConnect 클라이언트는 연결, 명령, 파일 전송을 파일이 아니라 Application 이벤트 로그에 기록합니다. 이
기록은 Hayabusa로 읽으십시오. 자체 호스팅 ScreenConnect 서버는 세션을 `App_Data\Session.db`에 보관하지만,
이 명령은 아직 이 파일을 읽지 않습니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **도구와 로그마다 시계가 다릅니다.** `TimeZone`은 각 `Time`이 어떻게 만들어졌는지 나타냅니다.
  - `UTC`: 도구가 UTC로 기록합니다. AnyDesk의 트레이스 로그가 그렇고, Windows에서는 AnyDesk의 두 목록도
    UTC로 기록합니다. TeamViewer의 두 연결 목록도 UTC로 기록합니다.
  - `+09:00` 같은 오프셋: 로그가 오프셋을 기록합니다. RustDesk는 모든 줄에 오프셋을 기록합니다.
    TeamViewer는 로그의 `Start:` 줄에 컴퓨터의 오프셋을 기록합니다. 각 줄은 그 앞에 있는 `Start:` 줄의
    오프셋을 사용하고, 그런 줄이 앞에 하나도 없는 줄은 첫 번째 줄의 오프셋을 사용합니다. 실행 중에 시계가
    바뀌면(일광 절약 시간) 다음 `Start:` 줄까지 시간이 한 시간 어긋납니다.
  - `Local`: 오프셋이 기록되지 않은 컴퓨터의 로컬 시간입니다(Splashtop의 `FTCLog.txt`, Atera의 로그, Linux와 macOS의
    AnyDesk 목록, `Start:` 줄이 없는 TeamViewer 로그). 이때는 `Time`에도 오프셋이 없으며,
    `super-timeline`은 `--assume-offset`을 지정한 경우에만 이 시간을 사용합니다.
  - `Local (no year)`: Splashtop의 `SPLog.txt`는 연도 없이 월과 일을 기록하므로 `Time`은 비어 있습니다.
    `TimeWritten`에는 기록된 그대로의 시간이 남습니다.

  Juntei는 파일 자체의 시간에서 시간을 가져오지 않습니다.
- **Atera는 컴퓨터의 지역 형식으로 날짜를 기록합니다.** 예를 들어 일본어 환경의 컴퓨터에서는 `2022/12/27`,
  프랑스어 환경의 컴퓨터에서는 `01/09/2022`처럼 기록합니다. Juntei는 파일 전체에서 일과 월의 순서를 판단합니다.
  일이 12보다 큰 날짜가 있으면 순서를 알 수 있습니다. 순서를 알 수 있는 날짜가 없으면 `Time`은 비어 있고
  `Problems`에 그 이유가 표시됩니다. 이때는 그 컴퓨터의 지역 설정에 맞춰 `TimeWritten`을 읽으십시오.
- **AnyDesk의 목록은 분 단위이며 실패한 시도는 기록하지 않습니다.** Windows에서는 수락되지 않은 암호
  시도에 별도의 줄이 없습니다. 시도(`AuthenticationFailed`)와 각 세션이 시작되고 끝난 초 단위의 시각은
  트레이스 로그에서 확인하십시오.
- **누구의 주소입니까?** AnyDesk의 `Logged in from` 줄(`Detail`에 `relay`가 있는 `RemoteAddress`)은
  상대방이 AnyDesk의 릴레이를 통해 연결한 주소를 나타냅니다. 두 컴퓨터가 같은 공인 주소를 공유하면 양쪽 모두
  같은 주소입니다. `External address`(`LocalAddress`)는 이 컴퓨터 자신의 공인 주소입니다.
  `[address] Incoming connection`은 직접 연결에서 상대방의 주소이며, 사설 주소인 경우가 많습니다.
- **방향은 로그를 기록한 쪽에서 본 것입니다.** `file_transfer_trace.txt`에서 이 컴퓨터로 보낸 파일은
  `download`, 이 컴퓨터에서 보낸 파일은 `upload`입니다. TeamViewer의 `Send file`은 이 컴퓨터에서 보내는
  것이고, `Write file`은 받은 파일을 이 컴퓨터에 쓰는 것입니다.
- **상대방의 ID는 사람이 아닙니다.** ID는 설치본을 식별합니다. 공격자는 어느 컴퓨터에든 도구를 설치할 수
  있으며, 일부 버전에서는 사용자가 별칭을 설정할 수 있습니다.
- **TeamViewer 참가자에는 이 컴퓨터도 포함됩니다.** TeamViewer가 로그인할 때 사용한 ID를 가진
  `Participant`는 그 ID가 `RemoteID`가 아니라 `LocalID`에 들어갑니다.
- **`127.0.0.1`에서 온 Splashtop 연결**은 Splashtop 자체 프로세스이므로 이벤트에서 제외됩니다.
  `--all-lines`를 사용하면 모든 줄이 그대로 남습니다.
- **모든 메시지가 이벤트는 아닙니다.** Juntei는 `EventType`에 나열된 메시지를 보고합니다. 도구는 버전마다
  메시지를 바꾸므로, `--all-lines`를 추가해 모든 줄을 유지하고 `Message`를 검색하십시오.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를
stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 집계한 로그와 이벤트 수, 그리고 가장
자주 나타난 원격 ID, 원격 주소, 파일이 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를
지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 이벤트마다 레코드를 하나씩 파일과 줄 순서대로 기록합니다. `--all-lines`를 사용하면 그 밖의 모든 줄도
레코드가 되며, 그 `EventType`은 `Line`입니다. 각 `Start:` 줄 뒤에 TeamViewer가 기록하는 블록이나 여러 줄에
걸친 메시지의 나머지 부분처럼 자체 시간이 없는 줄은 앞 줄의 `Message`에 추가됩니다.

손상이 있어도 실행은 중단되지 않습니다. 빈 로그처럼 해당 로그 형식의 줄이 하나도 없는 파일은 보고한 뒤
건너뜁니다. 존재하지 않는 날짜가 있는 줄은 `Time` 없이 레코드를 유지하며, `Problems`에 그 이유가 표시됩니다.
유효한 UTF-8이나 UTF-16이 아닌 파일은 잘못된 바이트를 대체하여 읽으며, `Problems`에 그 사실이 표시됩니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `Time` | 이벤트의 시간입니다. 도구가 UTC나 오프셋을 기록하면 UTC(RFC 3339, `Z`로 끝남), 둘 다 기록하지 않으면 오프셋 없는 로컬 시간이며, 완전한 날짜가 없거나(Splashtop의 `SPLog.txt`), 시간이 전혀 없거나(ScreenConnect의 `user.config`), 일과 월을 구별할 수 없으면(Atera) 비어 있습니다. 정밀도는 기록된 그대로입니다. |
| `EndTime` | TeamViewer 연결 목록에 있는 연결 종료 시간(UTC)입니다. |
| `TimeWritten` | 로그에 기록된 그대로의 날짜와 시간입니다. |
| `TimeZone` | `Time`을 만든 방식입니다: `UTC`, `+09:00` 같은 기록된 오프셋, `Local` 또는 `Local (no year)`. 오프셋이 잘못된 경우 `Time`은 비워 둡니다. `Problems`를 확인하십시오. |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` 또는 `ScreenConnect`입니다. |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting`, 또는 `--all-lines` 사용 시 `Line`입니다. |
| `Direction` | 로그에 나와 있는 경우, 로그를 기록한 쪽에서 본 `Incoming` 또는 `Outgoing`입니다. |
| `RemoteID` | 상대방의 AnyDesk 또는 TeamViewer ID입니다. AnyDesk의 `RemoteAddress`에는 같은 프로세스와 스레드에서 바로 앞에 기록된 ID를 한 번만 연결합니다. 파이버가 기록된 경우 파이버도 같아야 합니다. |
| `RemoteName` | 상대방이 밝힌 그대로의 이름입니다: 컴퓨터 이름, TeamViewer 계정 이름 또는 Splashtop 표시 이름. ScreenConnect에서는 릴레이 호스트입니다. |
| `RemoteAddress` | 기록된 그대로의 상대방 주소와 포트입니다. |
| `LocalID` | 같은 로그의 앞 줄에서 얻은 이 컴퓨터의 AnyDesk 또는 TeamViewer ID입니다. |
| `LocalAddress` | AnyDesk가 본 이 컴퓨터의 공인 주소(`External address`)입니다. |
| `LocalUser` | TeamViewer가 연결에 대해 기록한 Windows 사용자입니다. |
| `ProfileUser` | 로그가 들어 있는 프로필, 즉 `AppData` 바로 위의 폴더입니다(예: RustDesk 서비스의 경우 `LocalService`). 프로필 밖에 있는 로그에서는 비어 있습니다. |
| `Authentication` | 기록된 그대로의 연결 승인 방식입니다: AnyDesk의 `User`, `Passwd`, `Token` 또는 `REJECTED`, `Authenticated by local user`, `Passphrase not accepted`, Splashtop의 `ok`. |
| `ConnectionType` | `RemoteControl`이나 `FileTransfer` 같은 TeamViewer의 연결 유형입니다. |
| `ConnectionID` | TeamViewer의 연결 GUID, Splashtop의 세션 ID 또는 RustDesk의 연결 번호(`#7`)입니다. |
| `File` | 기록된 그대로의 전송 파일 또는 폴더, Atera의 작업 폴더 또는 ScreenConnect의 `SendFilesDirectory`입니다. |
| `FileAction` | 파일에 일어난 일입니다(예: `download start`, `upload finish`, `prepare`, `send`, `write`, `upload completed`). |
| `Detail` | 이벤트의 나머지 정보입니다: 릴레이, 지문, 운영 체제나 버전, 세션이 닫힌 이유, 전송 방식과 크기, 명령줄, Atera 명령이나 그 출력, ScreenConnect 설정. |
| `Message` | 이어지는 줄을 포함한 원본 기록입니다. ScreenConnect 릴레이가 여러 개이면 `Setting`에 해당 설정의 전체 XML을, 각 `RemoteAddress`에 해당 호스트와 주소의 매핑을 저장합니다. |
| `Log` | 도구의 어느 로그인지 나타냅니다: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` 또는 `user.config`. |
| `SourceFile` | 읽은 파일로, 입력 디렉터리 기준의 상대 경로이며 `-f`를 사용하면 파일 이름입니다. |
| `Line` | 파일에서 해당 줄의 번호입니다. `user.config`에서는 설정이 시작되는 줄입니다. |
| `Problems` | 존재하지 않는 날짜, 잘못된 텍스트 또는 유니코드가 아닌 경로입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 있습니다. `Line`은 숫자, `Problems`는 목록이며, 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `LateralMovement/RemoteAccessLogs.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된
`-j` 타임라인에 추가합니다. `-Z`를 지정하면 UTC 시간이 해당 오프셋으로 표시되며, `TimeWritten`과 로컬 시간은
그대로 둡니다. `super-timeline`은 각 레코드의 `Time`으로 이벤트를 하나 만들어 `AnyDesk session request`처럼
도구와 이벤트로 레이블을 붙이고, 연결의 `EndTime`으로 두 번째 이벤트를 만듭니다. 오프셋 없는 로컬 시간은
`--assume-offset`을 지정한 경우에만 이벤트가 되며, 완전한 날짜가 없는 레코드는 시간이 없는 레코드로
집계됩니다.

## 조사 전략 { #investigation-strategy }

1. `Connection` 레코드를 나열하여 상대방의 ID, 각 요청이 승인된 방식(`Authentication`)과 그 시각을
   확인하십시오. `Passwd` 또는 `Token` 연결에는 키보드 앞에 아무도 있을 필요가 없었습니다.
2. 트레이스 로그와 TeamViewer 로그에서 그 ID를 찾아, 연결해 온 주소(`RemoteAddress`)와 세션의 정확한 시작과
   종료를 확인하십시오.
3. 반입된 도구나 반출된 데이터를 찾기 위해 `FileTransfer` 레코드를 나열하고, 파일 이름을 기준으로 `$MFT`,
   USN 저널, Defender로 피벗하십시오.
4. `CommandLine` 레코드에서 `--install`, `--set-password` 또는 `--start-with-win`을 확인하십시오. 이는 무인
   설치를 나타냅니다. Atera의 `Command`와 `CommandOutput` 레코드를 읽어 무엇이 실행되었고 무엇이
   반환되었는지 확인하십시오.
5. ScreenConnect의 릴레이 호스트와 주소를 지표로 사용하십시오. 다른 컴퓨터에서 같은 인스턴스가 보이면 같은
   운영자를 가리킵니다.
6. 서비스 생성 및 로그온 이벤트, 도구의 첫 실행을 보여 주는 Prefetch와 Amcache, 그리고 해당 주소에 대한
   방화벽이나 프록시 로그로 확인하십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 다른 도구가 독립적으로 읽은 결과가 있는 공개 파일을 사용합니다.

- DLEAPP 실습 데이터에 있는 Windows 11의 AnyDesk 9.8.3과 Ubuntu의 AnyDesk 8.1.0: DLEAPP의 예상 결과와
  대조했습니다.
- plaso 테스트 파일에 있는 Windows 10의 TeamViewer 15.50.5: plaso의 TeamViewer 파서와 대조했습니다. 로그에
  있는 세션을 UTC로 나타내면 수신 연결의 시작 및 종료와 일치합니다.
- DFIRArtifactMuseum에 있는, Synacktiv 실습 환경의 AnyDesk 7.0 및 Splashtop 3.52 로그 발췌본.
- 테스트를 위해 RustDesk 형식으로 작성한 RustDesk 로그.
- Synacktiv(프랑스어 환경의 컴퓨터)와 JPCERT/CC 및 Trend Micro(일본어 환경의 컴퓨터)가 공개한 줄로 테스트를 위해 작성한
  Atera 명령 로그: 각각 일 우선 형식과 연도 우선 형식으로 읽습니다.
- 테스트를 위해 작성한 ScreenConnect `user.config`: 비교할 공개 파일은 찾지 못했습니다.
- 빈 파일, 다른 내용의 파일, 유효한 UTF-8이나 UTF-16이 아닌 텍스트, 존재하지 않는 날짜.

더 새로운 Splashtop 로그 레이아웃과 TeamViewer 10은 공개된 분석 글에 실린 줄로 확인했습니다. ScreenConnect의
서버 데이터베이스(`Session.db`)는 아직 읽지 않습니다. 시간을 어떻게 저장하는지 보여 주는 공개 샘플이 없기
때문입니다.

## 추가 정보 { #further-details }

- [원격 액세스 (사용자 측)](remote-access.md): 사용자가 이 컴퓨터에서 한 연결
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: 트레이스 파일이란?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: 로그 파일 찾기](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [DLEAPP AnyDesk 아티팩트](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [plaso TeamViewer 파서](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC 및 Trend Micro: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
