# PowerShell 트랜스크립트 { #powershell-transcripts }

## 트랜스크립트에 기록되는 내용 { #what-the-transcripts-record }

PowerShell은 사용자가 `Start-Transcript`를 실행하면 트랜스크립트를 기록하고, 정책으로 트랜스크립션이 켜져 있으면(그룹 정책 설정 **Turn on PowerShell Transcription** 또는 PowerShell 7의 `powershell.config.json`) 모든 세션에 대해 트랜스크립트를 기록합니다. 트랜스크립트는 다음 내용이 들어 있는 텍스트 파일입니다.

- 세션마다 있는 헤더: 시작 시간, 사용자와 RunAs 사용자, 세션 구성, 컴퓨터와 그 OS 버전, 전체 명령줄을 포함한 호스트 애플리케이션, 프로세스 ID, PowerShell 버전 테이블
- 각 명령: 프롬프트 뒤에 이어지는 명령 텍스트와, 콘솔에 표시된 그대로의 출력(오류 포함)
- 호출 헤더를 사용하는 경우(`Start-Transcript -IncludeInvocationHeader` 또는 정책의 **Include invocation headers**), 각 명령이 시작된 시간
- 트랜스크립트가 중지될 때 기록되는, 종료 시간이 포함된 푸터

<span class="evidence-strength">가장 타당한 결론:</span> 헤더에 있는 사용자가 시작 시간부터 해당 컴퓨터에서 PowerShell 세션을 실행했으며, 기록된 명령이 그 세션에서 실행되어 기록된 출력이 표시되었습니다. 호출 헤더가 있으면 각 명령은 기록된 시간에 시작되었습니다.

## 위치와 수집 { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`-Path` 없이 실행한 `Start-Transcript`는 사용자의 문서 폴더(Linux와 macOS에서는 `$HOME`)에 기록합니다. 정책에 의한 트랜스크립션은 정책의 출력 디렉터리 아래에 날짜별 폴더(`yyyyMMdd`)를 만들어 기록합니다. 출력 디렉터리가 없으면 사용자의 문서 폴더에 직접 기록하거나 날짜별 폴더를 만들어 기록합니다. 출력 디렉터리는 네트워크 공유인 경우가 많으므로 `HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription`(PowerShell 7은 `PowerShellCore`) 아래의 `OutputDirectory`에서 위치를 확인하고 그곳도 수집하십시오. Windows PowerShell 2.0~4.0은 파일 이름을 `PowerShell_transcript.<time>.txt`로 지정했습니다.

디렉터리 입력과 `auto-parse`는 `PowerShell_transcript.*.txt`라는 이름의 파일을 어느 폴더에 있든 대소문자를 구분하지 않고 찾습니다. `-Path`로 저장한 트랜스크립트는 이름이 무엇이든 될 수 있으므로 `-f`로 파싱하십시오. 이 옵션은 트랜스크립트 헤더, 푸터 또는 명령 시작 시간이 있는 파일이면 이름과 관계없이 읽습니다. Kumade는 `--command-output`을 지정하면 트랜스크립트를 수집합니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **시간은 로컬 시간이며 오프셋이 없습니다.** PowerShell은 컴퓨터의 로컬 시간을 초 단위로 기록합니다. UTC 아티팩트와 비교하기 전에 컴퓨터의 시간대(`SYSTEM` 하이브의 `TimeZoneInformation`)를 확인하십시오.
- **호출 헤더가 없으면 명령에 시간이 없습니다.** 시간이 있는 것은 세션의 시작과 종료뿐이며, 명령은 실행된 순서대로 나열됩니다.
- **모든 명령이 기록되지는 않습니다.** `-Command`, `-File` 또는 `-EncodedCommand`로 실행한 스크립트는 출력은 기록하지만 명령은 기록하지 않습니다. `-Command`의 경우 스크립트는 `HostApplication`에 있고, `-EncodedCommand`의 경우 base64로 인코딩된 UTF-16LE 텍스트로 들어 있습니다. `Enter-PSSession`에서 입력한 명령은 원격 프롬프트(`[SRV01]: PS C:\>`)와 함께 기록되지만, `Invoke-Command`가 다른 컴퓨터에서 실행한 내용은 기록되지 않습니다.
- **세션이 푸터 없이 끝날 수 있습니다.** 창을 닫거나 프로세스를 종료하면 종료 시간이 남지 않으며, 마지막 명령의 출력이 불완전할 수 있습니다.
- **트랜스크립트는 변경되거나 삭제될 수 있습니다.** 출력 디렉터리가 보호되지 않는 한, 트랜스크립트는 사용자가 쓸 수 있는 폴더에 있는 일반 텍스트입니다. Windows PowerShell 2.0(설치되어 있는 경우 `powershell.exe -Version 2`)은 정책을 무시합니다. 트랜스크립트가 없다고 해서 PowerShell이 실행되지 않았다는 뜻은 아닙니다.
- **Juntei는 PowerShell의 기본 프롬프트(`PS <location>>`)를 인식합니다.** 명령 시작 시간 다음에는 프롬프트가 어떤 형태든 다음 줄이 명령입니다. 호출 헤더가 없으면 사용자 지정 프롬프트로 입력한 명령은 출력에 남고, 기본 프롬프트로 시작하는 출력(예: `Get-Help` 출력에 있는 예제)은 명령으로 읽힙니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 집계한 파일, 세션, 레코드 수, 종료가 없는 세션, 그리고 사용자, 컴퓨터, 호스트 애플리케이션이 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 세션 시작, 명령, 세션 종료, 그리고 세션 밖의 텍스트 블록마다 레코드를 하나씩 파일 순서대로 기록합니다.

- **헤더는 위치로 읽습니다.** Windows PowerShell 5.1은 제목과 레이블을 시스템 언어로 기록하므로(독일어는 `Startzeit`와 `Befehlsstartzeit`) 값은 헤더 안의 위치로 가져옵니다. Windows PowerShell 2.0~4.0의 짧은 헤더와 `-UseMinimalHeader`도 읽습니다.
- **명령은 연속 줄과 함께 유지됩니다.** 명령 텍스트가 완결되지 않은 경우(닫히지 않은 괄호, 문자열, here-string 또는 주석, 또는 백틱이나 파이프로 끝나는 줄), 완결될 때까지 다음 줄들이 명령에 포함됩니다. 끝내 완결되지 않는 텍스트는 첫 줄만 유지합니다. 명령 뒤에 `>> `로 시작하는 줄은 PowerShell이 출력 전에 이어지는 명령에 대해 기록하는 것으로, 이 줄도 명령에 포함됩니다.
- **첫 번째 명령 전의 출력은 세션 시작에 속합니다.** 트랜스크립트 파일 이름을 알려 주는 줄이나 스크립트의 전체 출력이 여기에 해당합니다.
- **한 파일에 헤더가 여러 개 있을 수 있습니다.** `-Append`로 추가하면 같은 파일에 세션이 더해지고, 프로세스가 헤더를 다시 기록하기도 합니다(테스트에서는 정책 트랜스크립션을 사용한 PowerShell 7이 그랬습니다). 헤더마다 새 세션 번호가 시작됩니다.

손상이 있어도 실행은 중단되지 않습니다. 빈 파일이나, 트랜스크립트 헤더, 푸터, 명령 시작 시간이 하나도 없는 파일은 보고한 뒤 건너뜁니다. 256 MiB보다 큰 파일은 읽지 않습니다.

## 인코딩 { #encoding }

PowerShell은 UTF-8(Windows PowerShell은 바이트 순서 표시 포함)로 기록하거나, 내용을 추가하는 파일의 인코딩을 그대로 유지합니다. Juntei는 바이트 순서 표시가 있거나 없는 UTF-8, 바이트 순서 표시가 있는 UTF-16LE와 UTF-16BE, 그리고 바이트 순서 표시가 없는 UTF-16LE를 읽습니다. 잘못된 바이트는 U+FFFD가 되며 `Problems`에 그 사실이 표시됩니다. CRLF와 LF 줄 끝은 제거됩니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `Time` | 기록된 시간입니다. 세션의 시작 시간, 명령의 시작 시간(호출 헤더가 있는 경우) 또는 종료 시간을 컴퓨터의 로컬 시간으로 `YYYY-MM-DD HH:MM:SS` 형식으로 나타냅니다. 시작 시간이 없는 명령과 세션 밖의 텍스트에서는 비어 있습니다. |
| `TimeZone` | `Time`이 있으면 `Local`입니다. 트랜스크립트에는 오프셋이 기록되지 않습니다. |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd`, 또는 세션 밖의 텍스트인 경우 `Output`입니다. 시작 시각만 있고 명령문이 없으면 `InvocationHeader`로 표시합니다. |
| `Session` | 파일 안에서의 세션 번호이며 1부터 시작합니다. 세션 밖에서는 비어 있습니다. |
| `SessionStart` | 세션의 시작 시간입니다. |
| `Prompt` | 기록된 그대로의 명령 앞 프롬프트입니다. `PS C:\Users\alice>`, `PS>`, `PS C:\>>`(중첩 프롬프트) 또는 `[SRV01]: PS C:\>`입니다. |
| `Location` | 프롬프트에 있는 현재 폴더입니다. |
| `RemoteComputer` | 프롬프트에서 얻은 원격 세션의 컴퓨터입니다. |
| `Command` | 기록된 그대로의 명령이며, 연속 줄과 `>> ` 줄을 포함합니다. |
| `Output` | 뒤따르는 출력으로, 다음 명령, 헤더 또는 푸터까지이며 앞뒤의 빈 줄은 포함하지 않습니다. `TranscriptStart`에서는 첫 번째 명령 전의 출력입니다. |
| `User` | 헤더에 있는 사용자(`Username`)입니다. |
| `RunAsUser` | 헤더에 있는 RunAs 사용자입니다. |
| `ConfigurationName` | JEA 엔드포인트 같은 세션 구성입니다. 보통 비어 있습니다. |
| `Machine` | 컴퓨터 이름입니다. |
| `OperatingSystem` | 컴퓨터 이름 뒤에 있는 OS 버전입니다(예: `Microsoft Windows NT 10.0.19045.0`). |
| `HostApplication` | 프로그램과 그 명령줄이며, 여러 줄이면 모든 줄을 포함합니다. |
| `ProcessID` | 세션의 프로세스 ID입니다. |
| `PowerShellVersion` | 헤더의 `PSVersion`입니다. |
| `PowerShellEdition` | `Desktop`(Windows PowerShell) 또는 `Core`(PowerShell 7)입니다. |
| `Details` | `TranscriptStart`에서는 제목과 그 밖의 버전 값(`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform` 등)이고, `TranscriptEnd`에서는 제목입니다. CSV에서는 `; `로 구분한 `Label: value` 쌍이며 JSON에서는 객체입니다. |
| `SourceFile` | 읽은 파일로, 입력 디렉터리 기준의 상대 경로이며 `-f`를 사용하면 파일 이름입니다. |
| `FirstLine`, `LastLine` | 파일에서 레코드의 첫 줄과 마지막 줄입니다. |
| `Problems` | 날짜가 아닌 시간, 중간에 잘린 헤더, 파일의 첫 번째 헤더 앞에 있는 텍스트, 명령이 뒤따르지 않는 명령 시작 시간, 잘못된 텍스트 또는 유니코드가 아닌 경로입니다. 숨기지 마십시오. |

한 세션의 모든 레코드에는 `User`부터 `PowerShellEdition`까지 헤더의 값이 반복됩니다. JSON과 JSONL에는 같은 필드가 있습니다. `Session`, `FirstLine`, `LastLine`은 숫자, `Problems`는 목록, `Details`는 객체이며, 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `ShellHistory/PowerShellTranscripts.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. 이 시간에는 변환할 오프셋이 없으므로 `-Z`를 지정해도 바뀌지 않습니다. `--assume-offset`을 지정하면 `super-timeline`은 각 `Time`으로 이벤트를 하나씩 만들며, 이벤트는 `PowerShell transcript start`, `PowerShell command (transcript)`, `PowerShell transcript end`입니다. 시작 시간이 없는 명령은 이벤트를 만들지 않고 시간이 없는 레코드로 셉니다.

호출 헤더만 남은 경우 `PowerShell invocation header (command missing)`에 해당 시각을 보존합니다. 이것만으로는 어떤 명령이 실행되었는지, 성공했는지 알 수 없습니다.

## 조사 전략 { #investigation-strategy }

1. 모든 프로필의 문서 폴더, 정책의 출력 디렉터리, 그리고 `$Transcript`나 `-Path`로 지정된 폴더에서 트랜스크립트를 수집하십시오.
2. `HostApplication`을 읽어 `-Command`로 실행된 스크립트를 확인하고, `-EncodedCommand`를 디코딩하십시오.
3. 명령에서 다운로드, 인코딩된 명령, Defender 및 기타 보안 설정 변경, 자격 증명 접근, 원격 세션을 찾고, 출력을 읽어 무엇이 성공했고 무엇이 실패했는지 확인하십시오.
4. PowerShell 이벤트 로그(스크립트 블록 로깅, 이벤트 4104), [PowerShell 기록](powershell-history.md), 프로세스 생성 이벤트, Prefetch와 대조하십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 공개 파일과 테스트를 위해 기록한 트랜스크립트를 사용합니다.

- plaso의 영어 및 독일어 Windows PowerShell 5.1 트랜스크립트: 헤더 값, 명령과 출력을 plaso 자체의 예상 값과 대조했습니다.
- PowerShell 7.6.6이 Linux에서 기록한 트랜스크립트: 호출 헤더가 있는 대화형 세션, `-Command` 실행, 최소 헤더와 그 뒤에 추가된 세션, 프로세스를 강제 종료하여 끝난 세션, 정책 트랜스크립션.
- Windows PowerShell의 형식으로 테스트를 위해 작성한 파일: 여러 줄에 걸친 명령, 원격 프롬프트와 중첩 프롬프트, 존재하지 않는 날짜가 있는 추가된 세션, SYSTEM으로 실행된 스크립트의 UTF-16LE 정책 트랜스크립트, Windows PowerShell 2.0~4.0의 헤더, 시작 부분이 없는 파일, 헤더 도중에 잘린 파일.

## 추가 정보 { #further-details }

- [PowerShell 기록](powershell-history.md): 입력한 명령의 PSReadLine 기록
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: 스크립트 블록 로깅](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [plaso PowerShell 트랜스크립트 파서](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
