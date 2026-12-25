# Unix 셸 및 REPL 기록 { #unix-shell-and-repl-history }

## 기록에 저장되는 내용 { #what-the-histories-record }

Unix 셸과 Python 및 Node.js 프롬프트(REPL)는 입력된 명령을 사용자 홈 폴더의 파일에 저장합니다. Windows에서 이 파일은 Git Bash, Windows에서 실행한 Python과 Node.js, 그리고 WSL 배포판의 Linux 파일 시스템에서 나옵니다.

| 파일 | 기록하는 프로그램 | 시간 |
|---|---|---|
| `.bash_history` | bash(Git Bash, WSL, Cygwin, MSYS2) | `HISTTIMEFORMAT`이 설정된 경우에만: 각 명령 앞에 `#<seconds>` 줄이 있음 |
| `.sh_history` | ksh93(바이너리 파일) 또는 POSIX 모드의 bash(텍스트) | 없음 |
| `.zsh_history`, `.zhistory` | zsh | `EXTENDED_HISTORY`를 사용하는 경우에만: 각 명령의 시작 시간과 실행 시간 |
| `.local\share\fish\fish_history` | fish | 각 명령의 마지막 실행(`when`). fish 4.8 이상에서는 두 번 이상 실행된 명령의 첫 실행(`added_when`)도 기록 |
| `.python_history` | Python 프롬프트: GNU readline, libedit(macOS 등) 또는 Python 3.13 이상의 새 REPL(Windows에서도 사용) | 없음 |
| `.node_repl_history` | Node.js 프롬프트(스크립트 없이 실행한 `node`) | 없음 |

<span class="evidence-strength">가장 타당한 결론:</span> 누군가가 해당 사용자의 계정(또는 WSL 사용자의 계정)에서 그 프로그램의 프롬프트에 명령을 입력했으며, 시간이 있으면 셸이 그 시간을 기록한 시점에 입력했습니다. 기록 항목만으로는 명령이 성공했는지, 무엇을 했는지 알 수 없습니다.

## 위치와 수집 { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

이 모든 홈 폴더와 서비스 및 시스템 프로필(`C:\Windows\ServiceProfiles\<account>`, `C:\Windows\System32\config\systemprofile`)에서 같은 이름의 파일을 읽습니다. WSL 1은 각 배포판의 파일을 `rootfs` 폴더에 보관합니다. WSL 2는 파일을 `ext4.vhdx` 디스크에 보관하는데, Juntei는 이 디스크를 읽지 않습니다. 디스크에서 기록 파일을 복사한 다음(예: Linux에서 디스크를 마운트하여) `-d` 또는 `-f`로 파싱하십시오.

디렉터리 입력과 `auto-parse`는 프로필이나 WSL 홈 폴더에 있는 이 이름의 파일만 대소문자를 구분하지 않고 읽습니다. 예를 들어 `Documents`에 있는 `.bash_history`는 읽지 않습니다. `HISTFILE`, `PYTHON_HISTORY`, `NODE_REPL_HISTORY`와 `fish_history` 변수를 사용하면 기록을 다른 이름이나 다른 위치에 저장할 수 있고, Cygwin과 MSYS2에는 자체 홈 폴더(`C:\cygwin64\home\<user>`, `C:\msys64\home\<user>`)가 있습니다. 이러한 파일은 `-f`로 파싱하십시오. 이 옵션은 어떤 파일이든 읽으며, 이름으로 형식을 알 수 없으면 내용으로 형식을 인식합니다. Kumade는 사용자 프로필과 WSL 배포판에 있는 기록을 수집합니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **대부분의 항목에는 시간이 없습니다.** bash는 파일을 저장한 셸에 `HISTTIMEFORMAT`이 설정되어 있었을 때만 타임스탬프를 기록하며(대부분의 배포판은 이를 설정하지 않습니다), zsh는 `EXTENDED_HISTORY`를 사용할 때만 기록하고, Python, Node.js, ksh93은 전혀 기록하지 않습니다. 시간이 없는 항목은 저장된 순서대로 나열됩니다. 파일의 수정 시각과 다른 아티팩트를 사용하여 이러한 항목의 시점을 추정하십시오.
- **시간은 셸이 명령을 기록한 시점입니다.** bash와 fish는 명령이 실행되기 전, 입력된 시간을 기록하고, zsh는 시작 시간과 실행 시간을 기록합니다. 여러 번 실행된 fish 항목은 fish가 파일을 다시 쓰고 나면 마지막 실행 시간을 `when`에 유지하며, fish는 약 25개의 명령마다 파일을 다시 씁니다. fish 4.8 이상은 첫 실행도 항목의 `added_when`에 유지합니다.
- **기록은 셸이 종료될 때 저장됩니다.** bash, Python, Node.js, zsh(`INC_APPEND_HISTORY` 또는 `SHARE_HISTORY`가 설정되지 않은 경우)는 세션이 끝날 때 기록을 쓰고, fish는 명령을 실행할 때마다 씁니다. 창을 닫거나 프로세스를 강제 종료하면 해당 세션이 빠질 수 있으며, 수집 시점에 아직 실행 중인 세션의 명령은 파일에 없습니다.
- **모든 명령이 저장되지는 않습니다.** 사용자는 기록을 끄거나 지울 수 있고(`unset HISTFILE`, `history -c`, `HISTFILE=/dev/null`, `fish --private`), 공백으로 시작하는 명령(bash의 `HISTCONTROL`, zsh의 `HIST_IGNORE_SPACE`, fish는 기본적으로)이나 반복된 명령을 저장하지 않게 할 수 있으며, 파일을 편집하거나 삭제할 수도 있습니다. 또한 셸은 최신 항목만 유지합니다(기본값은 bash 500개, Node.js 1,000개). 명령이 없다고 해서 무엇이 증명되지는 않습니다.
- **bash의 여러 줄 명령.** 타임스탬프가 있으면 타임스탬프 줄 다음부터 다음 타임스탬프 줄 전까지의 줄이 하나의 항목이 되며, 이는 `HISTTIMEFORMAT`이 설정되어 있을 때 bash가 읽는 방식과 같습니다. `HISTTIMEFORMAT`이 없는 셸이 나중에 이런 파일에 추가한 명령도 똑같이 보이므로 앞 항목의 일부가 됩니다. 긴 항목은 한 줄씩 읽으십시오. 타임스탬프가 없으면 bash는 여러 줄 명령을 한 줄에 저장하거나(`cmdhist`), `lithist`를 사용할 때는 여러 줄에 저장하는데, 이 줄들은 별개의 명령과 구별할 수 없습니다.
- **Node.js는 이전 텍스트를 남깁니다.** Node.js는 파일을 줄이지 않고 파일 시작 부분부터 기록을 덮어씁니다. 따라서 기록이 짧아지면 이전의 더 긴 줄의 끝부분이 새 줄 뒤에 남으며, 마지막 줄이 두 명령이 섞인 것일 수 있습니다(Juntei의 테스트에도 그런 예가 있습니다).
- **ksh93은 `r` 또는 `hist -s`로 실행한 명령을 두 번 기록합니다.** 입력한 내용(`r print`)을 기록하고 취소 표시를 한 다음, 실제로 실행된 명령을 기록합니다. Juntei는 취소된 명령을 `EntryNumber`가 없는 행으로 유지합니다.
- **사용자는 폴더 이름입니다.** `User`는 Windows 프로필 폴더(`Users\<name>`) 또는 Linux 홈 폴더(`home\<name>` 또는 `root`)이며, 후자는 Windows 계정이 아니라 WSL의 Linux 계정입니다. 프로필 폴더 이름은 계정 이름과 다를 수 있습니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 셸별 파일 및 항목 수, 시간이 있는 항목 수, 가장 이른 시간과 가장 늦은 시간, 사용자가 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 기록 항목마다 레코드를 하나씩 파일 순서대로 기록하며, 각 형식을 그 형식을 기록하는 프로그램이 다시 읽는 방식대로 읽습니다.

- **bash**: 한 줄에 명령 하나입니다. `#`로 시작하고 그 뒤에 숫자가 오는 줄은 타임스탬프(bash 5.3의 `HIST_TIMESTAMP_START`)이며, 그 뒤의 줄들이 하나의 명령이 됩니다. 값이 0이거나, 너무 크거나, 2004년(bash가 타임스탬프를 기록하기 시작한 해) 이전이거나, `#` 뒤에 숫자 이외의 문자가 있는 타임스탬프는 명령의 한 줄일 수 있으므로 시간으로 사용하지 않으며, `Problems`에 그 사실을 표시합니다. 뒤에 명령이 없는 타임스탬프는 명령이 없는 행이 됩니다. 줄 바꿈 앞의 CR은 제거합니다. bash는 줄 바꿈이 없는 마지막 줄을 읽지 않지만, Juntei는 그 줄을 보여 주고 그 사실을 기록합니다.
- **zsh**: `\`로 끝나는 줄은 다음 줄로 이어집니다. `: <start>:<elapsed>;<command>`에서 시작 시간과 실행 시간을 얻습니다(이전 버전이 기록한 종료 시간으로도 실행 시간을 구합니다). zsh의 메타화된 바이트는 디코딩하며, 맨 앞의 `\:`는 `:`로 처리합니다. `:`로 시작하지만 이 형식이 아닌 줄은 줄 전체를 표시합니다(zsh는 이 줄에서 빈 명령을 읽습니다).
- **fish**: 각 `- cmd:` 항목을 그 `when`, `added_when`, `paths` 줄과 함께 읽습니다. 이스케이프는 `\\`와 `\n`뿐입니다. fish가 무시하는 줄은 `EntryNumber`가 없는 행으로 유지하고 그 이유를 함께 표시합니다.
- **Python**: 한 줄에 명령 하나입니다. 새 REPL은 여러 줄 명령의 마지막 줄을 제외한 각 줄을 CR로 끝내며, 이 줄들은 하나의 명령이 됩니다. `_HiStOrY_V2_`로 시작하는 파일은 libedit의 파일이며, 그 이스케이프(`\040`, `\M-`, `\^`)를 디코딩합니다.
- **Node.js**: 한 줄에 명령 하나이며, 최신 명령이 먼저 옵니다. 따라서 첫 줄의 `EntryNumber`가 가장 큽니다. Node.js 24 이상은 여러 줄 명령을 한 줄에 저장하며, 각 줄을 역순으로 CR로 구분하여 넣습니다. Juntei는 이를 입력된 순서대로 보여 줍니다.
- **ksh93**: 바이트 0x81로 시작하는 `.sh_history`는 ksh93의 바이너리 기록입니다. 명령은 NUL로 끝나며, 명령 번호 표시와 취소 표시 사이에 있습니다. 0x81로 시작하지 않는 `.sh_history`는 bash의 기록으로 읽습니다.

`-f`를 사용하면 이름이 위의 어느 것에도 해당하지 않는 파일은 내용으로 판별합니다. 판별 근거는 zsh의 확장 형식 줄, bash의 타임스탬프, fish의 항목, libedit의 첫 줄 또는 ksh93의 첫 바이트입니다. 그 밖의 텍스트는 한 줄에 명령 하나로 읽으며, `Problems`에 형식을 인식하지 못했다고 표시합니다.

손상이 있어도 실행은 중단되지 않습니다. 잘못된 UTF-8은 U+FFFD가 되고, 1 MiB보다 긴 명령은 잘리며, 256 MiB보다 큰 파일은 그 크기까지만 읽습니다. 각 경우 모두 `Problems`에 기록됩니다. 항목이 없는 파일(빈 파일 또는 헤더만 있는 파일)은 보고한 뒤 건너뜁니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `Time` | 셸이 명령을 기록한 시간(UTC)입니다. bash의 타임스탬프, zsh의 시작 시간 또는 fish의 `when`(마지막 실행)입니다. 파일에 해당 항목의 시간이 없으면 비어 있습니다. |
| `DurationSeconds` | zsh의 확장 기록에서 얻은 명령의 실행 시간입니다. |
| `FirstRunTime` | fish의 `added_when`입니다. 명령이 처음 실행된 시간(UTC)이며, fish가 반복된 실행을 하나의 항목으로 합칠 때도 유지됩니다. |
| `Shell` | `bash`, `sh`(bash의 텍스트 `.sh_history`), `ksh`, `zsh`, `fish`, `python` 또는 `node`입니다. `-f`로 읽은 파일의 형식을 인식하지 못하면 비어 있습니다. |
| `Command` | 프로그램이 다시 읽는 그대로의 명령이며, 여러 줄 명령의 줄 바꿈을 포함합니다. 명령이 없는 타임스탬프에서는 비어 있습니다. |
| `EntryNumber` | 프로그램이 세는 방식대로의 항목 번호이며, 가장 오래된 항목이 1입니다. 프로그램이 세지 않는 행에서는 비어 있습니다. 명령이 없는 bash 타임스탬프, fish가 무시하는 줄, 취소되었거나 중간에 잘린 ksh93 명령이 여기에 해당합니다. |
| `LineNumber` | 파일에서 항목의 첫 줄입니다. ksh93의 바이너리 파일에서는 비어 있습니다. |
| `Offset` | 항목의 첫 줄 또는 ksh93 명령의 바이트 오프셋입니다. |
| `User` | 프로필 폴더(`Users\<name>`, 시스템 프로필은 `SYSTEM`) 또는 WSL 홈 폴더(`home\<name>`, `root`)에서 얻은 사용자입니다. |
| `UserSource` | `ProfilePath`(Windows 프로필 폴더) 또는 `HomePath`(WSL 배포판 안의 Linux 홈 폴더)입니다. |
| `Profile` | 파일 또는 WSL 배포판이 있는 Windows 프로필 폴더입니다. |
| `Distribution` | WSL 배포판입니다. 패키지 이름(`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`), `AppData\Local\wsl` 또는 다른 `WSL` 폴더 아래의 폴더, 또는 첫 번째 WSL 릴리스인 경우 `lxss`입니다. |
| `Paths` | fish가 명령과 함께 저장한 경로입니다. CSV에서는 `; `로 구분합니다. |
| `SourceFile` | 읽은 파일로, 입력 디렉터리 기준의 상대 경로이며 `-f`를 사용하면 파일 이름입니다. |
| `Problems` | 프로그램이 기록하는 형태와 다른 모든 것입니다. 이상한 타임스탬프, 프로그램이 무시하는 줄, 취소되었거나 잘린 명령, 파일 끝의 줄 바꿈 없는 줄, 잘못된 텍스트, 내용으로 인식한 형식 등입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 있습니다. `DurationSeconds`, `EntryNumber`, `LineNumber`, `Offset`은 숫자, `Paths`와 `Problems`는 목록이며, 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `ShellHistory/ShellHistory.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. `-Z`를 지정하면 시간이 해당 오프셋으로 표시됩니다. `super-timeline`은 시간이 있는 각 항목으로 `<shell> command (history)`(예: `bash command (history)`) 이벤트를 만들고 명령을 경로로 넣으며, 각 `FirstRunTime`으로 `<shell> command first run (history)` 이벤트를 만듭니다. 명령이 없는 bash 타임스탬프는 `Shell history time stamp without a command` 이벤트가 됩니다. 시간이 없는 항목은 이벤트를 만들지 않습니다.

## 조사 전략 { #investigation-strategy }

1. 모든 프로필, 서비스 및 시스템 프로필, 모든 WSL 배포판에서 기록을 수집하고, WSL 2 디스크에서도 기록을 복사하십시오.
2. 다운로드(`curl`, `wget`), 원격 접근(`ssh`, `scp`), 압축 파일, 자격 증명 파일, 기록 설정 변경, 파일 삭제를 찾으십시오.
3. 시간이 없는 명령을 시간이 있는 명령, 파일의 수정 시각, 다른 아티팩트 사이에 배치하십시오.
4. [PowerShell 기록](powershell-history.md), 프로세스 생성 이벤트, Windows에서 실행된 프로그램의 경우 [Prefetch](prefetch.md)와 [Amcache](amcache.md), 그리고 명령이 만든 파일과 대조하십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 공개 파일과 테스트를 위해 기록한 파일을 사용합니다.

- plaso의 bash, zsh, fish 샘플: plaso 자체의 예상 값과 대조했습니다.
- GNU bash 5.3(타임스탬프 있음·없음, POSIX 모드), zsh 5.9(`EXTENDED_HISTORY` 있음·없음), fish 4.9, ksh 93u+m 1.0.10, Python 3.14(새 REPL과 GNU readline), libedit 3.1, Node.js 22 및 24가 Linux에서 기록한 기록 파일: 각각 기록한 프로그램으로 다시 읽어 Juntei와 같은 명령과 시간이 나오는 것을 확인했습니다.
- 테스트를 위해 작성한 파일: 각 형식의 손상된 파일과 특이한 파일.

## 추가 정보 { #further-details }

- [PowerShell 기록](powershell-history.md): PowerShell의 PSReadLine 기록
- [GNU Bash 매뉴얼: Bash History Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [zsh 매뉴얼: History options](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [fish 문서: history](https://fishshell.com/docs/current/cmds/history.html)
- [Python 문서: 대화형 인터프리터의 기록](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Node.js 문서: REPL 영구 기록](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft: WSL 파일 시스템](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [plaso bash 기록 파서](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
