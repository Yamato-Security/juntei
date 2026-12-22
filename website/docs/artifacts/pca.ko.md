# 프로그램 호환성 관리자 로그 { #program-compatibility-assistant-logs }

## 로그에 기록되는 내용 { #what-the-logs-record }

프로그램 호환성 관리자(PCA) 서비스(`PcaSvc`)는 프로그램에 호환성 문제가 있는지 감시합니다. Windows 11
22H2부터는 텍스트 파일 세 개도 보관합니다. `parse-file pca`는 다음 파일을 읽습니다.

- **`PcaAppLaunchDic.txt`**: 프로그램마다 한 줄이며, 전체 경로와 프로그램이 마지막으로 실행된
  시간(`LastLaunch`)이 기록됩니다. 프로그램을 다시 실행하면 해당 줄이 갱신됩니다. Sygnia의 테스트에서는 바탕
  화면과 다른 프로그램의 창(탐색기, 브라우저의 다운로드 페이지, 7-Zip)에서 실행한 경우가 RDP를 통한 경우까지
  기록되었지만, 명령줄에서, 예약된 작업으로 또는 PsExec로 실행한 경우는 기록되지 않았습니다.
- **`PcaGeneralDb0.txt` 및 `PcaGeneralDb1.txt`**: 호환성 이벤트마다 한 줄이며, 시간, 레코드 유형, 프로그램
  경로, 파일의 설명, 공급업체와 버전, 프로그램 ID, 메시지가 기록됩니다. Sygnia는 네 가지 레코드 유형을
  확인했습니다.
  - `0`: 설치에 실패했거나 설치 중에 종료된 설치 프로그램(`InstallerFailed`)입니다.
  - `1`: Windows가 차단한 드라이버(`DriverBlocked`)이며, `BlockReasonHvci` 같은 이유가 함께 기록됩니다.
  - `2`: 0이 아닌 종료 코드로 종료된 프로그램(`AbnormalExit`)이며, 그 코드가 함께 기록됩니다.
  - `3`: PCA 리졸버 호출(`PcaResolve`)이며, 리졸버의 이름과 결과가 함께 기록됩니다.

<span class="evidence-strength">가장 타당한 결론:</span> 기록된 경로의 프로그램이 기록된 시간에
실행되었거나(`LastLaunch`), 실행된 뒤 기록된 코드로 종료되었습니다(`AbnormalExit`). 실행 시간은 실행 사전에
기록된 마지막 실행일 뿐입니다. 엔트리가 없다고 해서 프로그램이 한 번도 실행되지 않았다는 뜻은 아닙니다.

## 위치와 수집 { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

디렉터리 입력과 `auto-parse`는 이 파일들이 어느 폴더에 있든 이름으로 찾습니다. Windows는 한쪽 일반
데이터베이스가 약 2 MB에 이를 때까지 그 파일에 기록한 다음, 다른 쪽을 비우고 그곳에 이어서 기록합니다.
따라서 2~4 MB 분량의 이벤트가 보관됩니다. `pca` 폴더 전체를 수집하십시오. Kumade는 이 폴더를 기본으로
수집합니다.

프로그램 호환성 관리자의 레지스트리 데이터(`Compatibility Assistant\Store`)는 별개의 아티팩트입니다.
[애플리케이션 호환성](appcompat.md)을 참조하십시오.

## 분석 시 주의 사항 { #analyst-cautions }

- **시간은 UTC입니다.** Sygnia는 실행 사전의 시간이 UTC임을 확인했습니다. 일반 데이터베이스도 같은 시계를
  사용합니다. 공개 테스트 VM에서 MusicBee의 마지막 실행은 16:07:48.304이고, 그로 인해 생긴 PCA 리졸브
  레코드는 16:07:48.536입니다.
- **일부 실행만 기록됩니다.** 명령줄, 스크립트, 서비스, 예약된 작업에서 시작되거나 원격으로 시작된 프로그램은
  실행 줄을 남기지 않습니다. 공개 테스트 VM에서 FreeFileSync에는 마지막으로 기록된 실행 이후의 비정상 종료가
  있습니다. 실행 사전이 기록하지 않는 방식으로 다시 실행된 것입니다.
- **실행 줄의 시간이 사라질 수 있습니다.** Windows는 실행 사전을 ANSI 코드 페이지(CP-1252)로 기록하며, 키릴
  문자나 일본어 문자처럼 이 코드 페이지에 없는 첫 문자에서 줄을 자릅니다. 잘린 경로는 `Time` 없이 남고,
  `Problems`에 그 이유가 표시됩니다. Sygnia는 그 뒤로 Windows가 이 파일에 새 프로그램을 더 이상 추가하지
  않는다는 사실도 확인했습니다.
- **일반 데이터베이스는 경로를 바꿉니다.** 경로는 소문자로 바뀌고, 드라이브 문자는 제거되며, 폴더는
  `%programfiles%`나 `%USERPROFILE%` 같은 변수로 바뀌는 경우가 많고, 사용자 이름도 바뀝니다(`%USERNAME%`
  또는 `\users\` 뒤의 `x` 문자). 실행 사전 및 다른 아티팩트와는 경로의 끝부분으로 대조하십시오.
- **`ProgramID`는 Amcache 프로그램 ID입니다.** Amcache의 `InventoryApplication`과
  `InventoryApplicationFile`에서 이 ID를 검색하십시오.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를
stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 집계한 파일과 레코드 수, 최근 실행,
그리고 비정상 종료가 가장 많은 프로그램이 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를
지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 줄마다 레코드를 하나씩 파일 순서대로 기록합니다. 손상이 있어도 실행은 중단되지 않습니다. 빈
파일이나, 이름은 맞지만 해당 형식의 줄이 하나도 없는 파일은 보고한 뒤 건너뜁니다. 중간에 잘린 줄이나 존재하지
않는 날짜가 있는 줄은 레코드를 유지하며, `Problems`에 무엇이 잘못되었는지 표시됩니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `Time` | 기록된 시간을 UTC(RFC 3339, `Z`로 끝남)로 밀리초까지 나타낸 것입니다. 줄에 유효한 시간이 없으면 비어 있습니다. |
| `TimeZone` | `Time`이 있으면 `UTC`입니다. |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0` 또는 `PcaGeneralDb1`입니다. |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve`, 또는 다른 레코드 유형의 경우 `Other`입니다. |
| `RecordType` | 기록된 그대로의 일반 데이터베이스 레코드 유형(`0`~`4`)입니다. 다른 도구에서는 실행 상태(run status)라고 부릅니다. |
| `Path` | 기록된 그대로의 프로그램 경로입니다. |
| `PathUser` | 볼륨 루트의 `Users` 아래에 있는 프로필 폴더 이름입니다. 이름이 가려졌거나 네트워크 공유 또는 다른 위치에 있는 동명의 폴더이면 비워 둡니다. 경로만으로 프로그램 실행자를 확인할 수 없습니다. |
| `Description` | 일반 데이터베이스에서 얻은 파일 설명입니다. |
| `Vendor` | 일반 데이터베이스에서 얻은 파일 공급업체(회사)입니다. |
| `Version` | 일반 데이터베이스에서 얻은 파일 버전입니다. |
| `ProgramID` | 일반 데이터베이스에서 얻은 Amcache 프로그램 ID입니다. |
| `ExitCode` | 메시지에서 얻은 비정상 종료의 종료 코드(`0xc0000005`)입니다. |
| `Message` | 기록된 그대로의 일반 데이터베이스 메시지입니다. |
| `SourceFile` | 읽은 파일로, 입력 디렉터리 기준의 상대 경로이며 `-f`를 사용하면 파일 이름입니다. |
| `Line` | 파일에서 해당 줄의 번호입니다. |
| `Problems` | 잘리거나 손상된 줄, 잘못된 텍스트 또는 유니코드가 아닌 경로입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 있습니다. `Line`은 숫자, `Problems`는 목록이며, 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `ProcessExecution/PCA.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j`
타임라인에 추가합니다. `-Z`를 지정하면 시간이 해당 오프셋으로 표시됩니다. `super-timeline`은 각 레코드의
`Time`으로 이벤트를 하나씩 만들며, 이벤트는 `PCA last launch`, `PCA abnormal process exit`,
`PCA installer failed`, `PCA driver blocked` 또는 `PCA resolve called`입니다.

## 조사 전략 { #investigation-strategy }

1. 사용자가 쓰기 가능한 폴더(`Downloads`, `AppData`, `Temp`)와 이동식 드라이브 또는 네트워크 드라이브에 있는
   `LastLaunch` 레코드와 그 시간을 나열하십시오.
2. 디스크에 더 이상 존재하지 않는 프로그램을 찾으십시오. 파일이 삭제된 뒤에도 실행 줄은 남아 있습니다.
3. `AbnormalExit` 레코드를 읽어 충돌했거나 중지된 도구를 찾고, `DriverBlocked` 레코드에서 공격자가 로드하려
   한 취약한 드라이버를 찾으십시오.
4. `ProgramID`로 Amcache와 조인하여 파일의 해시를 확인하고, 시간을 Prefetch, BAM 및 이벤트 로그와
   비교하십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 다른 도구가 독립적으로 읽은 결과가 있는 공개 파일을 사용합니다.

- DFIRArtifactMuseum에 있는 Windows 11 Pro 22H2 파일: Andrew Rathbun의 분석 글에 사용된 VM의 파일이며, 그의
  PCAParser와 대조했습니다. 231개 행 모두에서 모든 필드가 일치합니다.
- plaso의 테스트 파일: plaso의 PCA 파서와 대조했습니다.
- Sygnia의 연구를 바탕으로 테스트를 위해 작성한 파일: CP-1252 경로, CP-1252에 없는 문자에서 잘린 줄, CRLF
  줄 끝, 일반 데이터베이스의 유형별 레코드 하나씩, 중간에 잘린 줄, 존재하지 않는 날짜, 빈 파일.

## 추가 정보 { #further-details }

- [애플리케이션 호환성](appcompat.md): 프로그램 호환성 관리자의 레지스트리 데이터
- [Amcache](amcache.md): 해시를 포함한 프로그램 ID
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [plaso PCA 파서](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
