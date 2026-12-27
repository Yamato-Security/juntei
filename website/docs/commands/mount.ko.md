# 디스크 이미지 마운트 { #mounting-disk-images }

`juntei mount`는 실행 중 VHDX / E01 / Ex01 디스크 이미지 내부 파일을 디렉터리에서 읽기 전용으로 제공합니다. Hayabusa와 Juntei 같은 도구로 파일 추출이나 root 권한 없이 스캔할 수 있습니다. FUSE를 사용하며 Linux에서 작동합니다. 리더와 마운트 라이브러리는 [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser)에서 관리합니다.

```bash
mkdir /mnt/host1
juntei mount host1-triage.vhdx /mnt/host1
```

다른 터미널에서 다음을 실행합니다.

```bash
hayabusa dfir-timeline -d /mnt/host1 -o host1-hayabusa.csv
juntei auto-parse -d /mnt/host1 -o host1-juntei
```

마운트를 해제하려면 첫 번째 터미널에서 Ctrl+C를 누르거나 `fusermount3 -u /mnt/host1`를 실행하십시오.

## 마운트에 표시되는 내용 { #what-the-mount-shows }

- 마운트 지점에 NTFS 볼륨 파일이 표시됩니다. 수집된 이미지에는 `C`, `LongFileNames` 같은 디렉터리와 `$MFT` 같은 볼륨 메타데이터가 포함될 수 있습니다. 여러 NTFS 볼륨은 `Volume1`, `Volume2` 등으로 표시됩니다.
- 모든 파일은 읽기 전용이며 마운트 지점의 소유자에게 속합니다. 파일 시간은 NTFS
  `$STANDARD_INFORMATION` 시간입니다.
- 이름은 NTFS에 저장된 그대로 나열되며, 정확히 일치하는 이름으로 조회됩니다. DOS 8.3 이름과 대체 데이터
  스트림은 표시되지 않습니다.
- 로컬 WOF 파일(XPRESS4K, XPRESS8K, XPRESS16K, LZX)은 필요한 부분만 압축을 풉니다. 파일당 1 GiB 제한은 일반 LZNT1 압축 해제에 적용됩니다. EFS 파일과 앱 실행 별칭은 일반 파일로 열 수 없습니다. OneDrive에서 다운로드한 파일은 정상적으로 열리지만, 심볼릭 링크와 온라인 전용 파일에는 로컬 데이터가 없으므로 열 수 없습니다.

## 증거는 변경되지 않음 { #the-evidence-is-not-changed }

이미지는 읽기 전용으로 열리며 마운트는 쓰기를 거부합니다. 정상적으로 닫히지 않은 VHDX의 보류 중인 로그는 메모리에서 적용되고 이미지에 기록되지 않습니다. 일부 DiscUtils 기록기는 NTFS 부트 섹터의 점프 명령과 `55 AA` 서명을 0으로 남깁니다. Juntei는 이러한 볼륨을 그대로 읽습니다.

## 사용법 { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei mount <IMAGE> <MOUNTPOINT> [OPTIONS]

Input:
  <IMAGE>       The disk image (VHDX or E01; a split E01 image from its first segment)
  <MOUNTPOINT>  An existing directory to mount its NTFS volumes at, read-only, until Ctrl+C

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## auto-parse로 이미지를 네이티브로 파싱하기 { #parsing-every-image-with-auto-parse }

`--vhdx`를 지정하면 `auto-parse`는 [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser)로 **Linux, macOS, Windows**에서 VHDX를 네이티브로 읽습니다. OS 마운트, FUSE, 관리자 권한이 필요하지 않습니다.

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

`--image-layout auto`를 사용하면 루트에 `Windows`가 있고 수집 컨테이너 표시가 없는 볼륨을 디렉터리 인덱스 복구에서 디스크로 취급합니다. 논리 수집본, 특히 볼륨 루트에 풀어 놓은 수집본에는 `--image-layout collection`을 사용하십시오. 이 경우 내보낸 인덱스만 읽습니다. 원본 인덱스를 명시적으로 복구하려면 `--image-layout disk`를 사용하십시오. 원본 인덱스의 출처는 `:$INDEX_ALLOCATION:$I30`으로 끝납니다.

파서는 파일 경로가 필요하므로 NTFS 리더가 제공하는 파일 중 파서가 읽는 파일(레지스트리 하이브와 트랜잭션 로그, NTFS 메타데이터 파일, 데이터베이스, Prefetch 파일, 바로 가기, Jump List, Outlook 파일, PSReadLine 기록 파일, 휴지통 인덱스 파일, RDP 비트맵 캐시, 원격 액세스 도구 로그, Defender 탐지 기록 파일, Defender 격리 폴더)을 비공개 임시 디렉터리에 스트리밍 복사합니다. ESE 데이터베이스 옆에 있는 트랜잭션 로그와 체크포인트 파일도 함께 복사되므로, 더티 데이터베이스는 로그를 재생한 상태로 읽힙니다([ESE 로그 재생](ese-recover.md) 참조). 그 밖의 파일은 원래 수정 시각을 가진 빈 자리 표시자가 되므로 디렉터리와 경로는 디스크에서와 같게 보입니다. persistence-hunter는 지속성 항목이 가리키는 실행 파일처럼 필요한 자리 표시자의 내용만 이미지에서 읽습니다. **결과 외에 복사되는 파일을 저장할 공간이 필요합니다.** 버퍼 크기는 제한되며 지원되는 파일시스템에서는 0 영역을 희소 영역으로 기록합니다. 이름, 디렉터리, 하드 링크, 수정 시각을 보존합니다. PowerShell 기록 소스 파일의 수정 시각과 LNK 및 Jump List 소스 파일의 생성·수정·접근 시각은 임시 파일이 아닌 원래 NTFS 메타데이터 스냅샷에서 가져옵니다. 파서 오류를 포함한 정상 종료 시 임시 복사본을 삭제하지만 강제 종료 시 남을 수 있습니다. 원본은 읽기 전용이며 미적용 VHDX 로그는 메모리에서만 반영합니다.

컴퓨터 검색, 호스트별 출력, CSV/JSON/JSONL, `-j`는 일반 증거 디렉터리와 같은 파이프라인을 사용합니다. `manifest.json`의 `Image`는 원본 이미지를, `EvidenceRoot`는 이미지 내부 상대 경로를 식별합니다. 읽을 수 없는 이미지, 볼륨, 파일과 안전하게 표현할 수 없는 파일 이름은 `ImageErrors` 및 `manifest.csv`의 실패 행에 기록됩니다. 읽을 수 있는 결과는 보존하고 불완전한 입력은 종료 코드 1을 반환합니다. 안전하지 않거나 모호한 이름은 몰래 바꾸지 않고 거부하며, 위에서 설명한 디렉터리 인덱스 외에는 대체 데이터 스트림 `Zone.Identifier` 같은 명명된 NTFS 스트림을 추출하지 않습니다. 트리아지 이미지에 일반 파일로 수집된 아티팩트는 사용할 수 있습니다.

다른 프로그램에 파일시스템을 제공하는 별도 `mount` 명령은 Linux FUSE가 필요합니다. `auto-parse --vhdx`는 이를 사용하지 않습니다.

스테이징은 기본적으로 출력 파일시스템의 전용 디렉터리를 사용합니다. `--temp-dir`로 다른 디스크의 기존 디렉터리를 지정할 수 있습니다. 원본 메타데이터는 출력 파일시스템에 별도로 보관하므로 스테이징 디스크가 가득 차도 읽을 수 있는 파일은 파싱할 수 있습니다. 복사본과 결과를 위한 공간을 모두 확보하십시오. 출력 파일시스템 자체가 가득 차면 결과를 저장할 수 없습니다. Ctrl+C는 파서 프로세스를 중지하고 전용 작업 공간을 정리한 뒤 코드 130으로 종료합니다. SIGKILL이나 전원 차단으로는 복사본이 남을 수 있습니다. 이미지 검색 중 접근할 수 없는 하위 디렉터리는 건너뛰지만 입력 루트를 읽지 못하면 오류입니다.

스테이징 디렉터리는 출력 디렉터리 밖에 있어야 합니다. Linux와 macOS에서는 SIGTERM과 SIGHUP도 파서 프로세스를 중지하고 작업 공간을 정리합니다.

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## E01 및 Ex01 디스크 이미지 { #e01-and-ex01-disk-images }

`--e01`은 **Linux, macOS, Windows**에서 물리 EWF1(`.E01`) 및 EWF2(`.Ex01`) 이미지를 네이티브로 읽습니다. FUSE, OS 마운트, 관리자 권한이 필요하지 않습니다. [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser)와 위에서 설명한 동일한 NTFS 파싱 경로를 사용합니다.

분할 이미지는 첫 번째 세그먼트를 지정하십시오. `.E02`를 포함한 모든 관련 파일을 원래 이름으로 같은 디렉터리에 보관하십시오. 전체 디스크(MBR/GPT)와 단일 NTFS 볼륨을 지원합니다. 두 형식이 섞인 디렉터리에는 `--vhdx --e01`을 사용하십시오.

임시 공간과 원본 메타데이터 요구 사항은 동일합니다. E01 이미지는 보통 디스크 전체를 담고 있고 모든 이미지를 파싱 시작 전에 스테이징하지만, 복사하는 것은 파서가 읽는 파일뿐이며 보통 사용 공간의 작은 일부입니다. 이미지는 읽기 전용입니다. 수집 누락과 열기 또는 읽기 중 발견된 손상은 `ImageErrors`와 `manifest.csv`에 기록됩니다. 읽을 수 있는 결과는 보존하고 종료 코드 1을 반환합니다. 접근한 데이터만 검사하며 모든 청크나 전체 미디어 해시를 검증하지는 않습니다. 논리 파일 `.L01`, `.Lx01`은 거부하며 암호 옵션은 없습니다.

별도의 `mount` 명령은 여전히 Linux FUSE가 필요하지만 네이티브 자동 파싱에는 필요하지 않습니다.

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

## OS에 노출되는 마운트의 요구 사항 { #os-visible-mount-requirements }

`juntei mount`는 Linux FUSE 3(`fusermount3`)와 `/dev/fuse` 접근 권한이 필요합니다. Windows와 macOS에서는 위의 네이티브 분석을 사용하십시오.
