# YARA 검사 { #yara-scan }

이식 가능한 Rust 엔진으로 수집한 파일을 검사합니다. Windows, macOS, Linux를 지원합니다. 파일은 데이터로만 읽으며 실행하지 않습니다. 이 명령은 자동 아티팩트 파싱과 별개입니다.

## 규칙 선택 { #choose-rules }

기본값인 Core는 정확도와 성능을 우선합니다. Extended는 헌팅 범위를 넓힙니다. Full은 가장 폭넓은 패키지이지만 오탐이 더 많을 수 있습니다.

```bash
juntei yara-scan -d evidence/ -o yara-core/
juntei yara-scan -d evidence/ --ruleset extended -o yara-extended/
juntei yara-scan -d evidence/ --ruleset full -o yara-full/ -t jsonl
juntei yara-scan -d evidence/ --rules local-rules/ -o yara-offline/
```

`--rules <FILE_OR_DIRECTORY>`: 로컬 UTF-8 규칙 파일이나 디렉터리를 사용하며 다운로드하지 않습니다. 디렉터리는 재귀적으로 검색합니다. include는 선택한 규칙 디렉터리 안으로 제한되며, 한 번만 확장되고 의존 순서를 유지합니다. 잘못되었거나 지원하지 않는 규칙은 조용히 제외하지 않고 컴파일을 중단합니다.

## 제한과 범위 { #limits-and-scope }

복구한 격리 페이로드를 포함한 모든 일반 파일이 대상입니다. 심볼릭 링크와 특수 파일은 건너뜁니다. 압축 파일이나 디스크 이미지는 풀지 않으며 실시간 메모리는 검사하지 않습니다. 변하지 않는 추출 파일을 사용하고, 증거 밖에 새 출력 디렉터리를 지정하십시오.

- `-T, --threads <N>`: 병렬 검사 수. 기본값은 CPU 수이며 최대 8입니다.
- `--timeout <SECONDS>`: 파일별 평가 제한 시간(초). 기본값은 60입니다.
- `--max-file-mib <MIB>`: 선택적 파일 크기 상한(MiB). 기본값은 무제한입니다. 별도로 지정하지 않으면 MFT에도 적용됩니다. 명시한 상한을 넘는 파일은 건너뛴 것으로 보고됩니다.
- `--rules-release YYYYMMDD`: Forge 릴리스 날짜 또는 latest(기본값). 재현할 수 있도록 다운로드한 원본과 해시를 저장합니다.

## 결과 { #results }

- `YaraDetections.csv` / `YaraDetections.jsonl`: 규칙과 파일의 일치 결과. 상대 경로, 증거의 컴퓨터 이름, 해시, 메타데이터, 제한된 수의 일치 오프셋을 포함합니다. 일치한 바이트 자체는 내보내지 않습니다.
- `YaraFiles.csv` / `YaraFiles.jsonl`: 건너뛰기, 읽기 오류, 시간 초과, 부분 결과를 포함한 파일별 검사 범위.
- `Summary.json`: 완료 상태, 설정, 개수, 엔진 버전, 원본 해시.
- `Rules.yar`: 다운로드한 원본 규칙 또는 로컬 규칙을 확장한 스냅샷.
- `CompilationWarnings.txt` / `CompilationError.txt`: 컴파일 경고 또는 컴파일 실패 시 오류.

종료 코드 0은 완료, 3은 불완전한 검사 범위, 2는 설정 또는 출력 실패, 130은 취소를 뜻합니다. 일치는 헌팅 단서이며 침해의 증명이 아닙니다. 일치하는 것이 없어도 안전하다는 증명은 아닙니다. 규칙 제목과 아티팩트 맥락을 검토하십시오. 격리 데이터는 먼저 디코딩해야 그 페이로드를 식별할 수 있습니다.

## MFT 일치와 복구 { #mft-recovery }

MFT는 기본 크기 제한 없이 하나씩 두 단계로 처리합니다. 먼저 원시 바이트를 다른 파일처럼 메모리에 매핑해 검사하고, 그다음 모든 FILE 레코드를 파일에서 한 레코드씩 읽어 각 상주 DATA 스트림을 독립된 파일로 검사합니다. 이 단계는 원시 검사 결과와 관계없이 수행됩니다. 스트림 자체가 일치할 때만 복구합니다. 비상주 내용은 바이트가 MFT에 없으므로 내보내지 않고 개수만 셉니다. 손상된 레코드는 보고되며, 검사 범위가 불완전한 것으로 표시됩니다.

`--max-file-mib <MIB>` → `--max-mft-mib <MIB>` · `--max-mft-recoveries <N>`

복구는 기본적으로 실행당 1000개 스트림으로 제한됩니다. 한도 도달, 손상된 레코드, 시간 초과는 결과에 표시됩니다. 저장되는 이름에는 격리 확장자가 붙으며, 증거의 디렉터리 구조는 재현하지 않습니다.

`YaraMFTResults.csv` / `YaraMFTResults.jsonl` · `RecoveredMFT/` · `.quarantined`

## 추가 정보 { #further-details }

- [엔진: Boreal](https://github.com/vthib/boreal)
- [규칙 패키지: YARA Forge](https://github.com/YARAHQ/yara-forge)
- [상세 사용법 및 필드 참조(영어)](https://github.com/Yamato-Security/juntei/blob/main/docs/yara-scan.md)
- [상세 사용법 및 필드 참조(일본어)](https://github.com/Yamato-Security/juntei/blob/main/docs/yara-scan.ja.md)
