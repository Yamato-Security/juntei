# ESE 로그 재생 { #ese-log-replay }

SRUM(`SRUDB.dat`), Internet Explorer와 레거시 Edge의 WebCache(`WebCacheV01.dat`), Windows Search
색인(`Windows.edb`), 사용자 액세스 로깅(`Current.mdb`와 그 밖의 `.mdb` 파일)은 ESE(Extensible Storage
Engine) 데이터베이스입니다. ESE는 모든 변경 사항을 먼저 트랜잭션 로그에 기록하고, 데이터베이스 파일에는
나중에 기록합니다. 따라서 Windows가 열어 둔 상태에서 복사한 데이터베이스는 보통 *더티* 상태입니다. 헤더에는
Dirty Shutdown으로 기록되어 있고, 커밋된 트랜잭션의 최신 변경 사항은 아직 로그에만 있습니다.

Juntei는 이 로그를 읽어 Windows 자체의 소프트 복구(`esentutl /r`)와 같은 방식으로 메모리에서 재생하며,
데이터베이스와 로그는 변경하지 않습니다.

## 로그 스트림을 구성하는 파일 { #files-of-a-log-stream }

로그는 데이터베이스 옆에 있으며, 세 글자로 된 기본 이름을 공유합니다.

| 파일 | 내용 |
|---|---|
| `<base>.log` | 현재 로그 세대입니다. |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | 완료된 세대이며, 16진수로 번호가 매겨집니다. |
| `<base>.chk` | 체크포인트이며, 재생을 시작할 위치를 나타냅니다. |
| `<base>res00001.jrs`, `<base>tmp.log` | 예약 로그이며, 재생에는 필요하지 않습니다. |

| 데이터베이스 | 폴더 | 기본 이름 |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `qmgr.db` | `C:\ProgramData\Microsoft\Network\Downloader\` | `edb` |
| `<CA name>.edb` | `C:\Windows\System32\CertLog\` | `edb` |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

각 데이터베이스는 로그 파일도 함께 수집되도록 폴더 전체를 수집하십시오. 폴더에 다른 데이터베이스의 로그도 있으면, Juntei는 파일 이름과 관계없이 파일 안의 서명으로 이 데이터베이스의 로그 파일을 구별하고 나머지는 무시합니다.

로그 없이 데이터베이스 파일만 읽으려면 `auto-parse --no-log-replay`를 사용합니다. 이 경우 테이블과 JSONL 타임라인에는 파일 자체에 들어 있는 내용만 표시됩니다. `ese-recover`에서는 `-l`로 로그를 찾을 폴더 하나를 지정합니다. `-C`를 지정해도 복구된 사본이 원본 데이터베이스나 로그를 대체하지 않습니다.

### 다른 폴더에 있는 도메인 컨트롤러 로그 { #domain-controller-logs-in-another-folder }

도메인 컨트롤러는 Active Directory 데이터베이스를 `ntds.dit`에 저장하며, 보통 로그 파일과 함께 `C:\Windows\NTDS`에 둡니다. 관리자는 로그 파일과 체크포인트를 다른 폴더로 옮길 수 있으며, `D:\NTDS\Logs`처럼 다른 드라이브에 두는 경우가 많습니다. 이 경우 Juntei는 로그를 재생하기 전에 먼저 그 위치를 찾아야 합니다.

이 파일들의 위치는 도메인 컨트롤러의 `SYSTEM` 레지스트리 하이브에 있는 `Services\NTDS\Parameters`의 세 값에 기록됩니다.

| 레지스트리 값 | 가리키는 위치 |
|---|---|
| `DSA Database file` | `ntds.dit` |
| `Database log files path` | 로그 파일(`edb.log`, `edb00001.log` 등)의 폴더 |
| `DSA Working Directory` | 체크포인트(`edb.chk`)의 폴더 |

수집된 데이터에 이 하이브가 있고 하이브가 가리키는 위치에서 `ntds.dit`를 수집했다면, Juntei는 하이브가 가리키는 폴더에서 로그와 체크포인트를 찾습니다. 이 폴더는 같은 수집 데이터의 다른 드라이브에 있어도 됩니다. Juntei는 폴더 이름으로 드라이브를 구별합니다. 이름은 `C`나 `D` 같은 드라이브 문자이거나 `Volume2`나 `Volume-2` 같은 번호입니다. 폴더 안의 로그 파일이 이 데이터베이스의 것일 때만 그 폴더를 사용합니다.

하이브가 없으면 `Windows\NTDS` 옆의 `Windows\Logs` 폴더도 찾습니다. 일부 도메인 컨트롤러는 이곳에 로그를 둡니다.

## 파서에서의 동작 { #in-the-parsers }

`parse-ese bits`, `parse-ese certlog`, `parse-ese ntds`, `parse-ese srum`, `parse-ese ual`, `parse-ese webcache`, `parse-ese windows-search`는 데이터베이스가 더티
상태이고 그 옆에 로그와 체크포인트가 있으면 기본적으로 로그를 재생합니다. 콘솔에는 재생한 내용이
표시됩니다.

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

결과 요약에는 이렇게 복구된 데이터베이스 수(`Recovered with transaction logs (in memory)`)와 여전히 더티
상태인 데이터베이스 수가 집계됩니다. [`auto-parse`](auto-parse.md)에서는 `manifest.json`에 있는 각 작업의
레코드가 `EseLogReplay`에 더티 데이터베이스를 나열합니다. 여기에는 사용한 파일, 세대, 레코드 수와 트랜잭션
수, 또는 재생이 거부된 이유가 기록됩니다. `--vhdx` 또는 `--e01`을 사용하면 복사되는 데이터베이스 옆의 로그
스트림 파일도 함께 복사됩니다.

`--no-log-replay`를 지정하면 이전 버전의 Juntei처럼 더티 데이터베이스를 있는 그대로 읽습니다. 파일 자체에
무엇이 들어 있는지 확인할 때, 예를 들어 재생한 결과와 비교할 때 사용하십시오.

## 재생이 거부되는 경우 { #when-replay-is-refused }

Juntei는 추측하지 않고 재생을 거부합니다. 이 경우 데이터베이스를 있는 그대로 읽고, 이유를 출력하고, 문제로
보고하며, 해당 데이터베이스를 더티 상태로 남은 것으로 집계합니다. 다음과 같은 경우에 거부합니다.

- 로그 세대가 없거나, 손상되었거나, 다른 로그 스트림에서 온 경우입니다(각 세대는 생성 시각과 체크섬이
  일치하는 상태로 바로 앞 세대에 이어져야 합니다).
- 데이터베이스가 발견된 가장 새로운 로그보다 더 새로운 로그 세대를 필요로 하는 경우입니다.
- 로그 레코드가 Juntei가 재생하지 않는 유형인 경우입니다. 데이터베이스 축소, 페이지 이동, 스크러빙,
  Windows 7의 로그 형식이 이에 해당합니다.
- 페이지가 로그가 예상하는 상태와 다른 경우입니다.
- 재생하려면 1 GiB를 넘는 변경 페이지를 보관하거나, 5천만 개를 넘는 로그 레코드를 읽거나, 4 GiB를 넘는
  로그를 읽어야 하는 경우입니다.

자체 로그 스트림이 옆에 없는 더티 데이터베이스는 이전과 마찬가지로 있는 그대로 읽고 더티 상태로 남은 것으로
집계합니다.

## `ese-recover` { #ese-recover }

`juntei ese-recover`는 일관된 데이터베이스만 읽는 도구를 위해 더티 데이터베이스의 복구된 사본을 기록합니다.
이 사본은 로그가 재생되고 헤더가 Clean Shutdown으로 표시된 상태입니다. 데이터베이스와 로그는 읽기만 하며,
`-C`를 지정하더라도 사본이 그중 하나가 되는 일은 없습니다.

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

콘솔에는 재생한 파일, 세대와 그 시각, 각종 집계, 그리고 데이터베이스와 사본의 SHA-256이 표시됩니다. 이미
정상적으로 종료된 데이터베이스는 변경 없이 복사됩니다. 데이터베이스의 로그를 찾지 못하거나 재생이 거부되면
`ese-recover`는 종료 코드 1로 끝나며 아무것도 기록하지 않습니다.

## `esentutl /r`와의 비교 { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| 증거 파일 | 읽기만 합니다. 재생은 메모리에서 이루어지거나, `ese-recover`가 새 파일에 기록합니다. | 데이터베이스와 로그를 그 자리에서 변경하므로 사본에서 실행해야 합니다. |
| 플랫폼 | Linux, macOS, Windows에서 동작합니다. | Windows에서만 동작합니다. |
| 데이터베이스 버전 | Windows 8 및 Windows Server 2012 이후의 로그를 지원합니다. | 자체 ESE 버전이 지원하는 버전만 지원합니다. 이전 Windows는 더 새로운 데이터베이스를 거부할 수 있습니다. |
| 로그 누락 또는 손상 | 이유와 함께 거부하며, 데이터베이스는 있는 그대로 읽습니다. | 오류를 내고 중지합니다. |
| 열린 채 남은 트랜잭션 | 롤백합니다. | 롤백합니다. |
| Windows 7 로그 | 거부합니다. | 이를 지원하는 Windows 버전에서 재생됩니다. |

## 검증 { #validation }

재생 기능은 Microsoft Extensible Storage Engine(MIT 라이선스)의 복구 코드를 이식한 것이며,
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)에 들어 있습니다. Windows 11의 ESE로
생성한 19개 시나리오(삽입, 페이지 분할, 업데이트, 삭제와 병합, 긴 값, 보조 인덱스, 에스크로 업데이트, 열린
채 남은 트랜잭션, 4 KB·8 KB·32 KB 페이지, 이전 데이터베이스 형식)와 실제 시스템에서 얻은 더티 상태의
Windows 11 `SRUDB.dat`에서, 재생 결과의 모든 테이블, 인덱스, 긴 값이 Windows 자체 복구 결과와 일치합니다.
Windows 7 로그는 테스트할 샘플이 없었기 때문에 거부합니다.
