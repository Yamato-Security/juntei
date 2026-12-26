# Windows 방화벽 로그 { #windows-firewall-logs }

## 로그에 기록되는 내용 { #what-the-log-records }

로깅이 켜져 있으면 Windows 방화벽은 텍스트 로그를 기록합니다. 허용한 연결이나 드롭한 패킷마다 한 줄씩입니다. 각 줄에는 프로토콜, 출발지와 목적지의 주소 및 포트, 방향, 패킷 크기, TCP 또는 ICMP 세부 정보가 들어 있습니다. 최근 Windows 11 버전에서는 소켓을 소유한 프로세스의 ID도 추가됩니다. 이 로그는 Security 및 Sysmon 이벤트 로그와 별개이므로, 이러한 이벤트 로그가 꺼져 있었거나 지워졌거나 수집되지 않은 컴퓨터에서도 네트워크 활동을 보여 줄 수 있습니다.

로그는 W3C 형식과 비슷한 헤더로 시작하며, `#Fields` 줄이 그 뒤에 오는 모든 줄의 필드를 지정합니다.

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista부터 Windows 10까지는 `pid`가 빠진 같은 필드 목록을 기록합니다. Juntei는 각 줄을 그 위에 있는 `#Fields` 줄에 따라 읽으므로, 두 레이아웃은 물론 순서가 다른 필드 목록과 Windows가 기록하지 않는 필드도 읽을 수 있습니다.

- **`ALLOW`**: 방화벽이 연결을 허용했습니다. Windows는 패킷마다가 아니라 연결이 설정될 때 한 번 기록합니다. `SEND`는 아웃바운드, `RECEIVE`는 인바운드입니다.
- **`DROP`**: 방화벽이 패킷을 드롭했습니다. 규칙이 차단한 인바운드 연결 시도가 그 예입니다.
- **`INFO-EVENTS-LOST`**: Windows가 모든 줄을 기록하지 못했습니다. `Info`는 손실된 줄의 수입니다.

<span class="evidence-strength">가장 타당한 결론:</span> 기록된 시간에 컴퓨터의 방화벽이 이 주소와 포트 사이의 연결을 허용했거나 패킷을 드롭했습니다. 그 연결이 이후에 성공했는지, 어떤 사용자가 연결했는지, 무엇이 전송되었는지는 로그로 알 수 없습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

로깅은 기본적으로 꺼져 있습니다. 로깅은 프로필(도메인, 개인, 공용)마다, 그리고 허용된 연결과 드롭된 패킷에 대해 따로 설정하며, 방화벽이 켜져 있는 프로필만 줄을 기록합니다. 관리자나 그룹 정책은 다른 경로와 파일 이름을 지정할 수 있고, 프로필마다 별도의 로그를 둘 수도 있습니다. 로그가 최대 크기(기본값 4,096KB, 최대 32,767KB)에 도달하면 Windows는 로그 이름을 `pfirewall.log.old`로 바꾸고(이전 `.old` 파일은 교체됩니다) 새 로그를 시작합니다. 트래픽이 많은 컴퓨터에서는 몇 시간 만에 두 파일이 모두 찰 수 있습니다.

설정은 `SYSTEM` 하이브의 `ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging` 아래에 있고(`LogFilePath`, `LogFileSize`, `LogDroppedPackets`, `LogSuccessfulConnections`. 프로필은 `DomainProfile`, 개인 프로필인 `StandardProfile`, `PublicProfile`입니다), 그룹 정책은 `SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging` 아래에 설정을 기록합니다. 로그가 없거나 허용된 연결이 없을 때 그것이 로깅이 꺼져 있었기 때문인지 알려면 이 설정을 확인하십시오. 실행 중인 컴퓨터에서는 `Get-NetFirewallProfile`로 설정을 볼 수 있습니다.

`Firewall` 폴더와, 설정에 지정된 경로에 있는 로그를 수집하십시오. 디렉터리 입력과 `auto-parse`는 모든 `pfirewall.log`와 `pfirewall.log.old`를 읽으며, 방화벽의 헤더(`#Software: Microsoft Windows Firewall`)로 시작하는 다른 `.log` 또는 `.old` 파일도 읽습니다. 정책이 지정한 경로에 있는 `domainfw.log`가 그 예입니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **시간은 로컬 시간입니다.** Windows는 컴퓨터의 로컬 시간을 오프셋 없이 기록하며, 헤더에는 `#Time Format: Local`이라고 적혀 있습니다. `TimeZone`은 `Local`이며, 헤더에 UTC라고 적혀 있으면 `UTC`, 헤더에 적혀 있지 않거나 로그에 헤더가 없으면 `Unknown`입니다. Juntei는 시간을 기록된 그대로 둡니다. `parse-registry system-info`로 컴퓨터의 표준 시간대를 확인하고, 그 오프셋을 `--assume-offset`으로 `super-timeline`에 지정하십시오. 일광 절약 시간이 시작되거나 끝나는 시점에 걸친 로그에서는 하나의 오프셋이 로그의 일부에 맞지 않습니다.
- **설정된 항목만 기록됩니다.** 드롭된 패킷의 로깅이 꺼져 있으면 `DROP` 줄이 없고, 허용된 연결의 로깅이 꺼져 있으면 `ALLOW` 줄이 없습니다. 방화벽이 꺼져 있는 프로필은 아무것도 기록하지 않습니다. Windows 11에서 테스트한 결과, 어떤 프로그램도 수신 대기하지 않는 포트로의 연결 시도는 줄을 전혀 남기지 않았고, 수신 대기 중인 포트로의 시도 중 규칙이 차단한 것은 `DROP`으로 기록되었습니다. 포트 스캔은 보낸 패킷보다 훨씬 적은 줄을 남길 수 있습니다.
- **`ALLOW` 줄이 성공한 세션을 뜻하지는 않습니다.** 방화벽은 연결 설정을 허용했을 뿐입니다. 서비스가 그 연결을 거부했을 수도 있으며, 로그에는 세션의 길이나 전송된 바이트 수가 없습니다. `Size`는 드롭된 패킷의 크기이며, 허용된 연결에는 Windows가 0을 기록합니다.
- **방향은 그 컴퓨터를 기준으로 합니다.** `SEND`에서는 출발지가, `RECEIVE`에서는 목적지가 그 컴퓨터 자신입니다. 주소가 여러 개인 컴퓨터는 각 주소로 나타날 수 있습니다.
- **프로세스 ID는 프로세스를 가리킬 뿐, 프로그램이나 사용자를 가리키지 않습니다.** `ProcessID`는 `pid` 필드가 있는 로그에만 있습니다. 프로세스 ID는 재사용되므로, 같은 시간대의 프로세스 생성 이벤트(Security 4688 또는 Sysmon 1)와 대조하십시오. 프로세스 ID 4는 System 프로세스입니다. 커널의 SMB 서버, HTTP.sys(WinRM과 IIS의 요청을 처리함), ICMP가 이 ID로 기록됩니다.
- **줄은 순서가 뒤바뀌거나 손실될 수 있습니다.** Windows는 로그를 일괄로 기록합니다. `INFO-EVENTS-LOST` 줄에는 Windows가 그 줄을 기록한 시간이 들어 있어, 그 뒤에 오는 줄보다 늦을 수 있으며, 손실된 줄은 되찾을 수 없습니다.
- **로그는 변경될 수 있습니다.** 로그는 텍스트 파일이므로 관리자 권한이 있으면 누구나 로깅을 끄거나 로그를 변경하거나 삭제할 수 있습니다. 기록이 비어 있는 구간이 변조의 증거는 아니지만, 설정과 함께 해당 파일에 대한 `$MFT` 및 USN 저널을 확인하십시오.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 로그와 그 헤더 버전, 동작 및 방향별 레코드 수, 기록된 그대로의 처음과 마지막 시간, Windows가 기록하지 못한 줄, 드롭된 패킷의 출발지, 프로토콜과 로컬 포트별로 집계한 허용된 인바운드 연결이 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 로그의 줄마다 레코드를 하나씩, 로그별로 경로 순서에 따라 기록하며, 각 로그를 한 줄씩 읽습니다. `-f`를 사용하면 방화벽의 헤더로 시작하는 파일은 이름에 관계없이 읽습니다. 파일 앞부분이 잘려 나가는 등의 이유로 헤더가 없는 로그는 Windows가 사용하는 이름(`pfirewall.log`와 `pfirewall.log.old`)일 때만 Windows의 필드 순서로 읽으며, `Problems`에 그 사실을 표시합니다. 손상이 있어도 실행은 중단되지 않습니다. 중간에 잘린 줄, 마지막 필드 뒤에 값이 더 있는 줄, 필드에 맞지 않는 값이 있는 줄, NUL 바이트가 들어 있는 줄, 8,192바이트보다 긴 줄은 읽을 수 있는 부분을 유지하며, `Problems`에 무엇이 잘못되었는지 표시됩니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `Time` | 줄의 `date`와 `time`을 기록된 그대로 나타낸 값(`YYYY-MM-DD HH:MM:SS`)이며, 헤더에 로그가 UTC라고 적혀 있으면 `Z`가 붙습니다. 줄에 유효한 날짜나 시간이 없으면 비어 있습니다. |
| `TimeZone` | 로그의 `#Time Format` 줄에서 얻은 `Local`, `UTC` 또는 `Unknown`입니다. 위의 주의 사항을 참조하십시오. |
| `Action` | `ALLOW`, `DROP` 또는 `INFO-EVENTS-LOST`입니다. 그 밖의 동작은 기록된 그대로 둡니다. |
| `Protocol` | `TCP`, `UDP`, `ICMP`(ICMPv6 포함) 또는 IGMP를 나타내는 `2` 같은 프로토콜 번호입니다. |
| `SourceIP`, `SourcePort` | 연결이나 패킷의 출발지입니다. |
| `DestinationIP`, `DestinationPort` | 연결이나 패킷의 목적지입니다. |
| `Direction` | `path` 필드로, `SEND`(아웃바운드), `RECEIVE`(인바운드), `FORWARD` 또는 `UNKNOWN`입니다. |
| `ProcessID` | 소켓을 소유한 프로세스입니다(`pid`, 최근 Windows 11 버전에만 있음). |
| `Size` | 패킷의 크기(바이트)입니다. 허용된 연결에서는 0입니다. |
| `TcpFlags` | 드롭된 TCP 패킷의 플래그로, `A`(ACK), `F`(FIN), `P`(PSH), `R`(RST), `S`(SYN), `U`(URG)입니다. |
| `TcpSyn`, `TcpAck` | TCP 시퀀스 번호와 확인 응답 번호입니다. |
| `TcpWin` | TCP 창 크기입니다. |
| `IcmpType`, `IcmpCode` | ICMP 패킷의 유형과 코드입니다. |
| `Info` | `INFO-EVENTS-LOST`의 경우 손실된 줄의 수입니다. |
| `Details` | Windows가 기록하지 않는 필드와 마지막 필드 뒤의 값(`Extra1`, `Extra2` 등)을 `name: value` 쌍으로 나타냅니다. |
| `SourceFile` | 로그로, 입력 디렉터리 기준의 상대 경로입니다. |
| `Line` | 로그 안에서의 줄 번호입니다. |
| `LinePart` | NUL 바이트로 한 줄이 여러 부분으로 나뉘었을 때 1부터 시작하는 순번입니다. 나뉘지 않은 줄은 빈칸입니다. |
| `Problems` | 중간에 잘리거나 손상된 줄, 필드에 맞지 않는 값, 헤더가 없는 로그 또는 시간 형식이 없는 헤더입니다. 숨기지 마십시오. |

로그의 각 `-`는 빈 값입니다. JSON과 JSONL에는 같은 필드가 있습니다. `Line`은 숫자, `Details`는 개체, `Problems`는 목록이며, 빈 값은 `null`입니다. 로그에는 컴퓨터나 사용자의 이름이 없습니다. 해당 컴퓨터는 그 로그가 들어 있던 디스크의 컴퓨터입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `NetworkActivity/FirewallLogs.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. `-Z`를 지정하면 UTC 시간이 해당 오프셋으로 표시되며, 로컬 시간과 알 수 없는 시간은 그대로 둡니다. `super-timeline`은 각 줄의 `Time`으로 이벤트를 하나씩 만듭니다. 이벤트는 `Windows Firewall allowed outbound connection`, `Windows Firewall allowed inbound connection`, `Windows Firewall dropped inbound packet`, `Windows Firewall dropped outbound packet` 또는 `Windows Firewall could not log every event`이며, `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` 같은 값이 경로로 들어갑니다(IPv6 주소는 대괄호로 묶음). 로컬 시간은 `--assume-offset`을 지정한 경우에만 이벤트가 됩니다.

모든 줄이 포함됩니다. Windows가 보관하는 파일은 최대 32MB인 파일 두 개, 파일마다 수십만 줄 정도에 불과하며, 차단된 스캔과 예상치 못한 연결이야말로 조사자가 타임라인에서 찾는 것이기 때문입니다.

## 조사 전략 { #investigation-strategy }

1. 요약을 읽으십시오. 드롭된 패킷의 출발지와 로컬 포트별로 허용된 인바운드 연결을 보면 스캔과 노출된 서비스를 한눈에 알 수 있습니다.
2. 예상치 못한 주소에서 원격 액세스 포트(RDP 3389, SMB 445, WinRM 5985 및 5986, SSH 22)로 들어온 인바운드 연결과, 낯선 주소로 나간 아웃바운드 연결을 찾으십시오. 특히 의심스러운 프로세스와 일치하는 프로세스 ID의 연결에 주목하십시오.
3. 연결이 없었다고 결론 내리기 전에 로깅 설정과 `INFO-EVENTS-LOST` 줄을 확인하십시오.
4. 컴퓨터의 오프셋으로 시간을 변환한 다음, 로그온 이벤트(로그온 유형 3 또는 10의 Security 4624), 프로세스 생성 이벤트, [SRUM](srum.md)의 네트워크 사용량, 원격 컴퓨터의 로그와 비교하십시오. 필터링 플랫폼 연결 감사가 켜져 있었다면 Security 이벤트 5156(허용)과 5157(차단)이 같은 판단을 프로그램 경로와 함께 기록합니다.

## 테스트한 버전 { #tested-versions }

테스트에는 실습용 VM에서 Windows 11 버전 26H2(빌드 26300)가 기록한 로그를 사용합니다. IPv4와 IPv6를 통해 허용되거나 드롭된 TCP, UDP, ICMP 트래픽, `pfirewall.log.old`로의 순환, Windows가 헤더 뒤에 기록한 NUL 패딩, 실제 `INFO-EVENTS-LOST` 줄이 포함됩니다. 주소는 문서용 주소로 바꾸었습니다. Windows Vista부터 Windows 10까지의 17개 필드 레이아웃은 plaso의 공개 테스트 로그와 합성 로그로 다루고, 합성 로그로는 다른 경로의 로그, 반복되는 헤더, 다른 필드 순서와 시간 형식, 헤더가 없는 로그, 손상된 줄도 다룹니다. Juntei는 plaso 자체 테스트가 예상하는 값을 내며, 별도로 작성한 Python 판독기는 모든 줄의 모든 필드에서 같은 값을 얻습니다. [파서 검증](../resources/validation.md#windows-firewall-logs)을 참조하십시오.

## 추가 정보 { #further-details }

- [보안 설정](security-settings.md): 방화벽 프로필이 켜져 있는지 여부
- [시스템 정보](system-info.md): `--assume-offset`에 사용할 컴퓨터의 표준 시간대
- [SRUM](srum.md): 애플리케이션별 네트워크 사용량
- [Microsoft: Windows 방화벽 로깅 구성](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [plaso의 Windows 방화벽 파서](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
