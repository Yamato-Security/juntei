# 메모장 탭 { #notepad-tabs }

## 파일에 기록되는 내용 { #what-the-files-record }

Microsoft Store 앱인 Windows 11 메모장은 마지막으로 닫을 때 열려 있던 탭을 저장되지 않은 텍스트까지 포함해 다시 연 상태로 시작합니다. 메모장은 이 세션을 패키지 폴더 안의 두 폴더에 보관합니다.

- **`TabState`**: 탭마다 `<GUID>.bin` 파일이 하나씩 있습니다. 파일에서 연 탭에는 그 파일의 경로, 메모장이 파일을 읽거나 저장했을 때의 크기와 마지막 쓰기 시간, 인코딩, 줄 끝 형식이 들어 있습니다. 모든 탭에는 선택 영역, 설정(자동 줄 바꿈, 오른쪽에서 왼쪽 읽기 순서, Unicode 제어 문자, 그리고 Markdown을 지원하는 버전에서는 서식)과 텍스트가 들어 있습니다. 메모장이 실행되는 동안에는 변경할 때마다 텍스트 뒤에 편집 청크가 추가됩니다. 편집 청크에는 변경이 시작된 위치, 삭제된 문자 수, 입력하거나 붙여 넣은 문자가 들어 있습니다. 메모장은 닫힐 때 변경된 텍스트로 이전 텍스트를 덮어쓰고 청크를 버립니다. 메모장은 탭 파일 옆에 그 탭의 더 새로운 선택 영역과 설정을 담은 작은 상태 파일 두 개(`<GUID>.0.bin`, `<GUID>.1.bin`)를 둘 수 있습니다.
- **`WindowState`**: 창마다 `<GUID>.0.bin`과 `<GUID>.1.bin`의 두 사본이 있습니다. 각 사본에는 창의 탭이 ID로 순서대로 나열되고, 활성 탭과 창의 위치 및 크기가 들어 있습니다. 메모장은 두 사본을 번갈아 기록하므로, 오래된 사본은 변경 한 번만큼 뒤처져 있으며 방금 닫은 탭이 아직 나열되어 있을 수 있습니다.

메모장은 저장되지 않은 텍스트를 이 파일들 외에는 어디에도 보관하지 않습니다. 제목 없는 탭에 입력한 메모나 저장하지 않은 파일 변경 내용은 이 파일들에만 있습니다. 파일의 각 부분은 CRC32 체크섬으로 끝납니다.

<span class="evidence-strength">가장 타당한 결론:</span> 메모장이 마지막으로 세션을 기록했을 때, 이 사용자의 메모장에 이 탭들이 이 텍스트와 함께 열려 있었고 이 파일들이 메모장에서 열려 있었습니다. 탭이 언제 열렸는지, 텍스트가 언제 입력되었는지는 이 파일들로 알 수 없습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

모든 프로필에서 두 폴더를 모두 수집하십시오. 디렉터리 입력과 `auto-parse`는 `TabState` 또는 `WindowState`라는 이름의 폴더에 있는, GUID를 이름으로 하는 모든 파일(`<GUID>.bin`, `<GUID>.0.bin`, `<GUID>.1.bin`)을 읽으며, 같은 `LocalState` 폴더 아래에 있는 두 폴더는 함께 읽습니다. 사용자는 패키지 폴더가 들어 있는 프로필 폴더입니다.

탭을 닫으면 메모장은 그 탭의 파일을 삭제합니다. 저장되지 않은 텍스트가 있으면 저장할지 먼저 묻습니다. 닫힌 탭의 파일은 `$MFT`, USN 저널 또는 할당되지 않은 공간에 삭제된 파일로 남아 있을 수 있으며, 오래된 WindowState 사본에 그 탭이 아직 나열되어 있을 수도 있습니다. 메모장의 설정은 패키지의 `Settings\settings.dat`에 있으며, 이 명령은 이 파일을 읽지 않습니다. Windows 10 및 이전 버전의 기존 메모장은 세션을 보관하지 않으며, Notepad++ 같은 다른 편집기는 세션을 다른 곳에 보관합니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **마지막 세션만 남습니다.** 저장했거나 버렸거나 닫은 텍스트는 이 파일들에 남지 않으며, 메모장이 마지막으로 닫힐 때 텍스트에 반영한 편집도 개별 편집으로는 남지 않습니다. 테스트에서 편집 청크는 메모장이 실행 중일 때만 파일에 있었으므로, 실행 중인 컴퓨터에서 수집한 파일에는 편집 청크가 있을 수 있습니다. Juntei는 편집 청크를 재생하므로 `Text`는 탭에 표시되던 내용입니다.
- **변경 사항이 없는 저장된 파일의 탭에는 텍스트가 없습니다.** 최근 메모장 버전은 이런 탭의 텍스트, 크기, 시간을 보관하지 않습니다. 텍스트는 파일에 있기 때문입니다. 2024년 버전은 텍스트와 파일의 SHA-256도 보관했습니다. 저장되지 않은 변경 사항이 있는 탭에서는 `Text`에 변경된 내용이 들어 있으며, 디스크의 파일과 다를 수 있습니다.
- **`FileModified`는 파일의 시간이지 사용자의 시간이 아닙니다.** 메모장이 파일을 읽거나 마지막으로 저장했을 때의 파일 마지막 쓰기 시간이며, 100나노초 단위입니다. 메모장은 디스크의 파일이 변경되었는지 알아차리기 위해 이 시간을 보관합니다. 최근 버전은 탭에 저장되지 않은 변경 사항이 있는 동안에만 이 시간을 보관합니다. 파일의 `$MFT` 마지막 쓰기 시간이 이와 다르면, 메모장이 파일을 읽은 뒤 파일이 변경된 것입니다.
- **삭제된 텍스트는 재구성한 것입니다.** `DeletedText`는 편집 청크가 제거한 문자를 순서대로 나열합니다. Backspace나 Delete를 연달아 눌러 지운 것은 하나의 항목이 되고, 선택한 뒤 덮어 입력한 텍스트는 또 다른 항목이 됩니다. 모든 오타가 포함되며, 메모장이 마지막으로 닫힌 이후의 편집만 다룹니다. Markdown 탭에는 편집 청크가 없습니다. 메모장이 텍스트 전체를 다시 기록하기 때문입니다.
- **줄 바꿈과 위치.** 메모장은 탭 안의 줄 바꿈을 CR로 보관하며, Juntei는 이를 LF로 표시합니다. 파일 자체의 줄 끝 형식은 `LineEndings`에 있습니다. 선택 영역은 UTF-16 코드 단위로 세며, 줄 바꿈은 하나로 셉니다. 테스트에서 줄 바꿈이 CR뿐인 파일의 `LineEndings`는 CRLF였습니다.
- **창 정보는 변경 한 번만큼 뒤처질 수 있습니다.** 현재 WindowState 사본은 온전하고 CRC32 검사를 통과한 사본 중 더 새로운 것입니다. 어떤 창에도 나열되지 않은 탭에는 위치가 없습니다. WindowState 파일이 모두 수집되었는지 확인하십시오.
- **손상이 있어도 읽을 수 있는 부분은 유지합니다.** 중간에 잘렸거나 CRC32 검사에 실패한 탭 파일은 손상 지점 전에 읽은 값을 유지하며, `Problems`에 무엇이 잘못되었는지 표시됩니다. 손상된 편집 청크는 읽은 그대로 적용합니다. 이런 텍스트는 다른 출처와 대조하십시오.
- **사용자는 폴더에서 얻습니다.** 프로필의 패키지 폴더 밖에 있는 사본에는 사용자가 없습니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 사용자별 메모장 폴더, 유형 및 상태별 탭, WindowState 파일, 그리고 저장되지 않은 텍스트가 있는 모든 탭이 그 텍스트의 앞부분 및 저장되지 않은 편집 수와 함께 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

`-f`를 사용하면 Juntei는 같은 폴더에 있는 같은 탭의 파일(또는 같은 창의 다른 사본)도 읽습니다. 따라서 탭 파일을 지정하면 그 상태 파일도, 상태 파일을 지정하면 그 탭 파일도 함께 읽습니다. 내보낸 사본처럼 이름이 다른 파일은 내용으로 인식합니다. 128MiB보다 큰 파일은 읽지 않습니다. 손상이 있어도 실행은 중단되지 않습니다. 메모장의 파일이 아니거나 비어 있는 파일은 읽지 않은 파일로 나열되며, 그 밖의 파일은 읽을 수 있는 부분을 유지합니다.

## 출력 필드 { #output-fields }

각 탭 파일(또는 탭 파일이 없는 상태 파일)은 `Tab` 행이 되고, 각 WindowState 사본은 `Window` 행이 됩니다. Tab 행은 해당 창의 탭 순서를 따르며, Window 행은 그 뒤에 현재 사본부터 나옵니다.

| 필드 | 해석 |
|---|---|
| `RecordType` | `Tab` 또는 `Window`입니다. |
| `User`, `UserSource` | 폴더가 들어 있는 프로필과 `ProfilePath`입니다. 프로필 밖에 있는 사본에서는 비어 있습니다. |
| `TabID` | 파일 이름에서 얻은 탭의 GUID입니다. |
| `TabType` | `File`(파일에서 열었거나 파일로 저장한 탭) 또는 `Untitled`입니다. 탭 파일이 없는 상태 파일에서는 비어 있습니다. |
| `TabStatus` | `Saved`(저장되지 않은 변경 사항이 없는 파일 탭), `Modified`(저장되지 않은 변경 사항이 있는 파일 탭), `Unsaved`(텍스트가 있는 제목 없는 탭) 또는 `Empty`(텍스트가 없는 제목 없는 탭)입니다. 파일이 메모장의 저장 안 됨 플래그 전에 잘려 있으면 비어 있습니다. |
| `FilePath` | `File` 탭의 파일로, 메모장이 기록한 그대로입니다. |
| `FileModified` | 메모장이 파일을 읽거나 저장했을 때의 파일 마지막 쓰기 시간(UTC)입니다. 위의 주의 사항을 참조하십시오. |
| `SavedFileSize` | 메모장이 파일을 읽거나 저장했을 때의 파일 크기(바이트)입니다. 메모장이 크기와 시간을 보관하지 않았으면 비어 있습니다. |
| `FileSHA256` | 파일의 SHA-256으로, 2024년 버전에 있습니다. 최근 버전은 보관하지 않습니다. |
| `Encoding` | `ANSI`, `UTF-16LE`, `UTF-16BE`, `UTF-8 with BOM` 또는 `UTF-8`입니다. |
| `LineEndings` | 메모장이 파일에 대해 기록한 `CRLF`, `CR` 또는 `LF`입니다. |
| `Text` | 저장되지 않은 편집을 재생하고 줄 바꿈을 LF로 나타낸 탭의 텍스트입니다. 텍스트가 없는 저장된 파일 탭에서는 비어 있습니다. |
| `UnsavedChunks` | 텍스트 뒤에 있는 편집 청크의 수로, 메모장이 마지막으로 닫힌 이후의 편집입니다. |
| `DeletedText` | 편집 청크가 제거한 텍스트입니다. 연속된 삭제마다 항목이 하나씩이며, 최대 65,536자입니다. |
| `SelectionStart`, `SelectionEnd` | 선택 영역 또는 커서 위치로, UTF-16 코드 단위입니다. |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | 탭의 자동 줄 바꿈, 오른쪽에서 왼쪽 읽기 순서, Unicode 제어 문자 설정입니다. |
| `Formatting` | `Unformatted`, `Markdown` 또는 `Markdown syntax`로, Markdown을 지원하는 버전에 있습니다. |
| `Options` | 설정 뒤에 있는 옵션 바이트를 저장된 그대로 16진수로 나타냅니다. |
| `WindowID` | 창의 GUID입니다. Tab 행에서는 현재 사본에 그 탭이 나열된 창입니다. |
| `TabPosition`, `IsActiveTab` | 그 창에서 탭의 위치(1부터 시작)와 활성 탭이었는지 여부입니다. |
| `TabCount`, `TabOrder` | Window 행에서, 창에 나열된 탭의 수와 그 ID의 순서입니다. |
| `ActiveTabID`, `ActiveTabPosition` | 활성 탭과 그 위치(1부터 시작)입니다. |
| `MissingTabFiles` | 창에 나열되어 있지만 함께 읽은 `TabState` 폴더에 탭 파일이 없는 탭입니다. 오래된 사본이 기록된 뒤에 닫힌 탭이 그 예입니다. |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | 창의 위치와 크기(픽셀)를 저장된 그대로 나타냅니다. 최대화된 창은 -8 같은 음수 값에서 시작할 수 있습니다. |
| `Sequence` | 상태 파일 또는 WindowState 사본의 시퀀스 번호입니다. 가장 큰 것이 가장 새로운 것입니다. |
| `IsCurrent` | 이 WindowState 사본이 탭의 위치를 정하는 데 사용된 사본인지 여부입니다. |
| `SlackBytes` | WindowState 사본의 체크섬 뒤에 있는 바이트 수입니다. 메모장은 파일을 줄이지 않으므로 이전 탭 목록의 일부가 남아 있을 수 있습니다. Juntei는 그 수를 세기만 하고 디코딩하지는 않습니다. |
| `SourceFile` | 탭 파일, 상태 파일 또는 WindowState 사본으로, 입력 디렉터리 기준의 상대 경로입니다. |
| `StateFile` | 선택 영역과 설정을 표시하는 상태 파일입니다. 그 값을 탭 파일에서 가져온 경우에는 비어 있습니다. |
| `Problems` | 실패한 CRC32 검사, 잘린 파일과 편집 청크, 범위를 벗어난 값, 다른 버전의 탭 파일에 속하는 상태 파일, 창에 나열되어 있지만 파일이 없는 탭입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 있습니다. 개수, 위치, 창 값은 숫자, 설정은 `true` 또는 `false`, `DeletedText`, `TabOrder`, `MissingTabFiles`, `Problems`는 목록이며, 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `FileAndFolderOpening/NotepadTabs.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. `super-timeline`은 각 탭의 `FileModified`로 `Notepad tab stored file modification` 이벤트를 하나씩 만들며, `FilePath`를 경로로 넣고 사용자를 함께 넣습니다. 탭 파일 자체가 기록된 시간은 이 명령이 아니라 `$MFT`([`parse-ntfs mft`](mft.md))에서 얻습니다.

## 조사 전략 { #investigation-strategy }

1. 요약을 읽으십시오. 저장되지 않은 텍스트가 있는 탭과 각 텍스트의 앞부분이 사용자별로 나열됩니다.
2. `Unsaved` 및 `Modified` 탭의 `Text`를 읽은 다음, `DeletedText`에서 메모장이 마지막으로 닫힌 이후 제거된 내용을 확인하십시오.
3. `FilePath`를 사용자가 메모장에서 열어 둔 파일 목록으로 사용하고 [Jump Lists](jump-lists.md), [LNK 바로 가기](lnk.md), [RecentDocs](recentdocs.md), `$MFT`와 비교하십시오. `FileModified`는 파일 자체의 시간과 비교하십시오.
4. 최근에 닫힌 탭은 오래된 WindowState 사본과 `MissingTabFiles`에서 찾고, 삭제된 `TabState` 파일과 메모장이 파일을 기록한 시간은 `$MFT`와 USN 저널에서 찾으십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 실습용 VM의 Windows 11(빌드 26300)에서 메모장 11.2609가 기록한 파일을 사용하며, 메모장이 실행 중일 때와 닫힌 뒤에 각각 복사했습니다. 모든 인코딩과 CRLF 및 LF 줄 끝 형식의 파일 탭(저장한 것과 변경한 뒤 저장하지 않은 것), Backspace와 Delete 편집 및 일본어 한 줄이 있는 제목 없는 탭, 저장하지 않고 닫은 탭, Markdown 탭, 두 번째 창이 포함됩니다. 공개 테스트 파일은 메모장 11.2504(ogmini의 Notepad-State-Library), 오른쪽에서 왼쪽으로 쓰는 아랍어 텍스트가 있는 2024년 버전, Markdown을 지원하는 빌드 26200(AbdulRhman Alfaifi의 notepad_parser)을 다룹니다. 나머지는 합성 파일과 손상된 파일로 다룹니다. 별도의 Python 판독기와 notepad_parser는 같은 값을 냅니다. [파서 검증](../resources/validation.md#notepad-tabs)을 참조하십시오.

## 추가 정보 { #further-details }

- [ogmini의 Notepad-State-Library](https://github.com/ogmini/Notepad-State-Library) 및 [Windows 메모장에 관한 블로그 글](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/) 및 [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) 및 [LNK 바로 가기](lnk.md): 사용자가 연 파일의 다른 흔적
- [$MFT](mft.md): 탭 파일 자체의 시간과 삭제된 탭 파일
