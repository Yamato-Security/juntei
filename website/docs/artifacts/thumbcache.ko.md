# 썸네일 캐시 { #thumbnail-cache }

## 썸네일 캐시에 기록되는 내용 { #what-the-thumbnail-cache-records }

탐색기는 사진, 동영상, 문서, 폴더 등의 파일을 표시할 때 만든 썸네일을 다시 만들지 않아도 되도록 각 사용자
프로필의 캐시에 저장합니다. 열기 및 다른 이름으로 저장 대화 상자를 비롯해 셸에 썸네일을 요청하는 다른 프로그램도
같은 캐시를 사용합니다. 각 썸네일은 Windows가 만든 이미지(BMP, JPEG 또는 PNG) 그대로 64비트 캐시 ID로 보관됩니다.
Windows Search는 색인하는 모든 파일에 대해 같은 ID(`System.ThumbnailCacheId`)를 저장하므로, 이 ID로 썸네일을
파일의 경로와 연결할 수 있습니다.

썸네일은 파일이 삭제되거나 이동된 뒤에도, 또는 파일이 있던 드라이브가 제거된 뒤에도 캐시가 지워지거나(예:
디스크 정리의 *미리 보기 사진* 옵션) Windows가 캐시를 다시 만들 때까지 캐시에 남습니다. 썸네일은 그것이
만들어졌을 때 파일이 어떤 모습이었는지 보여 줍니다.

| Windows | 형식 버전 | 캐시 파일 |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | Windows Vista와 같음 |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Windows 8의 파일에 `_1600`과 `_wide_alternate`가 추가됨 |
| Windows 10 및 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

숫자는 해당 파일에 들어 있는 썸네일의 최대 크기로, 썸네일의 긴 변은 최대 그 픽셀 수입니다. `sr`, `wide`,
`exif`, `wide_alternate`, `custom_stream`에 무엇이 들어 있는지는 Microsoft가 문서화하지 않았습니다. 모든 버전에는
`thumbcache_idx.db`도 있습니다. 이 인덱스는 캐시 ID마다 각 캐시 파일에서 엔트리가 있는 오프셋을 알려 줍니다.
Windows Vista의 인덱스에는 각 썸네일을 만든 원본 파일의 마지막 수정 시간도 보관됩니다. 같은 폴더의
`iconcache_*.db` 파일에는 썸네일이 아니라 아이콘이 들어 있으며, Juntei는 이 파일을 읽지 않습니다.

<span class="evidence-strength">가장 타당한 결론:</span> 해당 사용자로 실행된 프로그램(보통 탐색기)이 당시 이
내용이었던 파일이나 폴더의 썸네일을 요청했습니다. 캐시에는 그것이 언제였는지가 기록되지 않으며, 대부분의
엔트리에는 파일이 어디에 있었는지도 기록되지 않습니다. 경로는 Windows Search 색인에서 알 수 있습니다.

## 위치와 수집 { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

모든 프로필의 `Explorer` 폴더 전체를 수집하고, 볼륨 섀도 복사본에서도 수집하십시오. 이전 사본에는 현재 파일에
더 이상 없는 썸네일이 들어 있을 수 있습니다. 썸네일을 경로와 연결할 수 있도록 Windows Search 색인(`Windows.edb`,
Windows 11 22H2 이후에서는 `Windows.db`)도 함께 수집하십시오. 사용자가 로그인해 있는 동안에는 탐색기가 이
파일에 기록합니다.

## 분석 시 주의 사항 { #analyst-cautions }

- 캐시에는 시간이 없습니다. 시간이 있는 것은 Windows Vista의 인덱스뿐이며, 그것도 원본 파일의 마지막 수정
  시간(`FileModified`)으로, 썸네일이 만들어진 시간도 표시된 시간도 아닙니다. 캐시 파일이 언제 변경되었는지는 그
  파일의 `$MFT` 레코드와 USN 저널 레코드로 알 수 있습니다.
- 캐시 ID는 이미지가 아니라 파일을 식별합니다. Windows는 한 파일의 모든 썸네일(크기마다 하나씩)에 같은 ID를
  부여합니다. 이미지의 해시가 아닙니다. Windows Search는 색인된 파일에 대해 이 ID를 저장하므로, 색인된 적이 없는
  파일의 썸네일은 이 방법으로 경로와 연결할 수 없습니다.
- `Identifier`는 보통 캐시 ID를 앞자리 0 없이 소문자 16진수로 나타낸 것입니다. 일부 항목에 대해서는 Windows가
  다른 값을 기록합니다. 드라이브(`C:\`), 셸 폴더의 클래스 식별자(`::{645FF040-5081-101B-9F08-00AA002F954E}`는
  휴지통), 또는 볼륨 레이블, 볼륨 일련 번호, 파일의 NTFS 파일 참조 번호를 16진수로 나타내고 `?`로 구분한
  값(`?180b1e67?1000000006353`은 레이블이 없고 일련 번호가 180B-1E67인 볼륨에서 시퀀스 번호가 1인 MFT 엔트리
  0x6353)입니다. Yogesh Khatri는 Windows 8 이후에서는 이동식 드라이브와 네트워크 공유에 있는 파일, 그리고 일부
  삭제된 파일에 대해 파일 이름이나 UNC 경로가 기록될 수도 있다는 사실을 발견했습니다. 이러한 식별자는 Windows
  Search에 아무 정보가 없을 때도 단서가 됩니다.
- `HeaderChecksum`과 `DataChecksum`은 Windows가 기록한 CRC-64 체크섬입니다. `invalid`는 Windows가 기록한 뒤
  엔트리가 손상되었거나 변경되었다는 뜻입니다. 1,024바이트보다 긴 데이터의 경우 Windows의 체크섬은 처음
  1,024바이트와 그 뒤 400바이트마다 4바이트만 계산하므로, `valid`라고 해서 모든 바이트가 변경되지 않았음이
  증명되지는 않습니다. `SHA256`은 이미지 전체를 대상으로 합니다.
- `Width`와 `Height`는 이미지 자체에서 얻은 값이고, Windows 8부터 있는 `StoredWidth`와 `StoredHeight`는
  엔트리의 헤더에 기록된 값입니다. 테스트한 캐시 중 Windows가 기록한 모든 캐시에서 두 값은 같았습니다.
- 인덱스가 엔트리를 가리키지 않으면 `InIndex`는 `false`입니다. 예를 들어 파일에 남아 있는 썸네일의 이전
  사본이거나, 캐시 파일과 다른 시점에 복사된 인덱스인 경우입니다. `Cache`가 없는 행은 캐시 엔트리를 읽지 못한
  인덱스 엔트리입니다. 캐시 파일이 수집되지 않았거나 캐시 파일에 그 썸네일이 더 이상 없는 경우입니다.
- 카빙된 엔트리(`Carved`가 `true`)는 캐시 파일의 여유 공간이나 손상된 부분 뒤에서 발견된 것으로, Windows가 더
  이상 사용하지 않는 썸네일입니다. 테스트한 캐시 중 Windows가 기록한 캐시에는 카빙된 엔트리가 하나도 없었습니다.
- Windows 8.1 이후가 기록하는 `IndexFlags` 값에는 원본 이미지의 크기가 들어 있는 경우가 많지만(900 × 600
  사진이면 `0x0000000000384258`), 항상 그렇지는 않습니다. Juntei는 기록된 그대로 표시합니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로
출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 읽은 캐시 파일과 인덱스, 이미지 데이터가 있는
엔트리와 카빙된 엔트리, 캐시 엔트리가 없는 인덱스 엔트리, 체크섬이 일치하지 않는 엔트리, 사용자별 엔트리가
표시됩니다. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

`-d`를 사용하면 Juntei는 `thumbcache_*.db`라는 이름의 파일을 폴더별로 읽고, 각 폴더의 캐시 파일을 그 폴더의
`thumbcache_idx.db`와 대응시킵니다. 썸네일 캐시의 이름을 가졌지만 썸네일 캐시가 아닌 파일은 요약에 개수를
집계하고 건너뜁니다. `-f`를 사용하면 이름과 관계없이 해당 파일을 읽으며, 캐시 파일은 옆에 `thumbcache_idx.db`가
있으면 그것과 함께 읽습니다.

손상이 있어도 실행은 중단되지 않습니다. Juntei는 첫 엔트리부터 차례로 엔트리를 따라갑니다. 엔트리를 따라갈 수
없는 곳에서는 파일의 나머지 부분에서 헤더 체크섬이 일치하는 엔트리를 찾고, 여유 공간도 같은 방식으로
검색합니다. 중간에 잘린 엔트리, 파일에 실제로 있는 것보다 많은 바이트가 기록된 엔트리, 식별자나 이미지가 엔트리
끝을 넘어가는 엔트리는 읽을 수 있는 부분을 유지하며, `Problems`에 무엇이 잘못되었는지 표시됩니다. 4 GiB보다 큰
캐시 파일, 64 MiB보다 큰 인덱스, Windows 8 시험판의 캐시(버전 26 및 28)는 읽지 않습니다.

### 이미지 { #images }

`--extract`는 이미지 데이터가 있는 캐시 파일마다 `<DIR>/<user>/<cache file>/` 폴더를 만들며, 경로에 사용자가
나타나지 않으면 `<DIR>/<cache file>/` 폴더를 만듭니다. 캐시 파일과 볼륨 섀도 복사본에 있는 그 사본처럼 두 캐시
파일이 같은 폴더를 쓰게 되는 경우, 두 번째 폴더에는 번호가 붙습니다(`thumbcache_256.db_2`). 각 이미지는
Windows가 저장한 그대로 저장되며, 이름은 캐시 파일 이름과 `EntryIndex`로 정해집니다. 예를 들면
`thumbcache_256.db_0007.jpg`이며, 확장명은 이미지 형식에 따라 `.bmp`, `.jpg` 또는 `.png`이고, Juntei가 인식하는
이미지가 아닌 데이터이면 `.bin`입니다. 데이터가 없는 엔트리는 아무것도 저장하지 않습니다. 이미 있는 이미지는
`-C` 없이는 교체되지 않으며, 해당 엔트리의 `Problems`에 그 사실이 기록됩니다. 캐시 파일 자체는 `-C`를 지정해도
절대 교체되지 않습니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `SourceFile` | 캐시 파일(캐시 엔트리가 없는 인덱스 엔트리는 `thumbcache_idx.db`)로, 입력 디렉터리 기준의 상대 경로이며 `-f`에서는 파일 이름입니다. |
| `User` | 파일이 들어 있는 프로필 폴더의 사용자로, 경로에서 얻습니다. |
| `Cache` | 엔트리가 들어 있는 캐시로, 파일 헤더에서 얻습니다. `16`부터 `2560`까지, `sr`, `wide`, `exif`, `wide_alternate` 또는 `custom_stream`이며, 해당 버전에 이름이 없는 유형은 `type 14`처럼 표시됩니다. 인덱스 엔트리에서는 비어 있습니다. |
| `EntryIndex` | 파일 안에서 엔트리의 번호로, 파일 순서대로 0부터 세며 이미지 이름에 쓰이는 번호와 같습니다. |
| `CacheID` | 16자리 16진수로 나타낸 캐시 ID입니다. [썸네일을 파일과 연결하기](#link-a-thumbnail-to-its-file)를 참조하십시오. |
| `Identifier` | 엔트리의 식별자 문자열입니다. 위의 주의 사항을 참조하십시오. |
| `ImageType` | 데이터의 시그니처로 판별한 `BMP`, `JPEG` 또는 `PNG`이며, 판별할 수 없으면 `unknown`입니다. 엔트리에 데이터가 없으면 비어 있습니다. |
| `Width`, `Height` | 이미지 헤더에서 얻은 이미지의 크기(픽셀)입니다. |
| `DataSize` | 엔트리의 헤더에 기록된 이미지 데이터의 크기(바이트)입니다. 썸네일이 없는 엔트리는 0입니다. |
| `SHA256` | 이미지 데이터의 SHA-256입니다. |
| `ImageFile` | `--extract` 사용 시: 저장된 이미지입니다. |
| `FileModified` | Windows Vista: 썸네일을 만든 원본 파일의 마지막 수정 시간으로, 인덱스에서 얻습니다(UTC). |
| `InIndex` | 인덱스가 이 엔트리를 가리키면 `true`, 가리키지 않으면 `false`이며, 캐시 파일 옆에서 같은 버전의 인덱스를 읽지 않았으면 비어 있습니다. |
| `IndexCaches` | 인덱스가 해당 캐시 ID에 대해 지정한 캐시로, `; `로 연결됩니다. |
| `IndexFlags` | 해당 캐시 ID의 인덱스 엔트리 플래그로, 기록된 그대로 16진수로 표시합니다. |
| `HeaderChecksum`, `DataChecksum` | `valid` 또는 `invalid`: 엔트리의 CRC-64 체크섬이 일치하는지 여부입니다. 데이터를 읽을 수 없었으면 `DataChecksum`은 비어 있습니다. |
| `Extension` | Windows Vista: 엔트리에 보관된 파일 확장명입니다. |
| `StoredWidth`, `StoredHeight` | Windows 8 이후: 엔트리의 헤더에 기록된 썸네일의 크기입니다. |
| `FormatVersion`, `WrittenBy` | 형식 버전과 그 형식을 기록하는 Windows 버전으로, `Windows Vista`, `Windows 7`, `Windows 8`, `Windows 8.1` 또는 `Windows 10 or 11`입니다. |
| `Offset` | 캐시 파일에서 엔트리가 시작하는 위치이며, 인덱스 엔트리의 경우 인덱스에서의 위치입니다. |
| `Carved` | 여유 공간이나 손상된 부분 뒤에서 발견된 엔트리이면 `true`입니다. |
| `Problems` | 손상: 중간에 잘린 엔트리, 엔트리 끝을 넘어가는 식별자나 이미지, 엔트리가 가질 수 없는 크기, 저장할 수 없었던 이미지, 캐시 파일에서 같은 캐시 ID를 가진 엔트리가 없는 오프셋을 가리키는 인덱스 엔트리입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 있습니다. 숫자와 부울은 타입이 지정되고, 엔트리에 없는 값은 `null`이며,
`IndexCaches`와 `Problems`는 목록입니다. 마지막 엔트리 뒤에 있는 데이터나, 헤더에 기록된 엔트리 수보다 실제
엔트리가 적은 인덱스처럼 특정 엔트리에 속하지 않는 손상은 실행 메시지에 보고됩니다.

## 썸네일을 파일과 연결하기 { #link-a-thumbnail-to-its-file }

Windows Search 색인은 각 항목의 속성 중 하나로 `System_ThumbnailCacheId`를 보관합니다. CSV 출력에서는
`OtherProperties`에, JSON과 JSONL에서는 `Properties`에 있습니다. `parse-ese windows-search`(`Windows.edb`)와
`parse-sqlite windows-search`(Windows 11 22H2 이후의 `Windows.db`) 모두 이 값을 10진수로 표시하며, 이를 16자리
16진수로 나타내면 `CacheID`가 됩니다. 다음 스크립트는 썸네일이 있는 모든 색인 항목의 경로를 그 썸네일을 보관한
캐시와 함께 출력합니다.

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

캐시 ID가 색인에 없는 썸네일도 볼륨 섀도 복사본에 있는 이전 색인 사본을 사용하거나, `Identifier`를 이용하거나,
눈으로 직접 확인하여 파일과 대응시킬 수 있습니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 엔트리를 `FileExistence/Thumbcache.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에
추가합니다. 이미지는 저장하지 않으므로, 이미지가 필요하면 수집한 폴더에 `parse-file thumbcache --extract`를
실행하십시오. 디스크 이미지에서는 캐시 파일과 인덱스를 복사합니다. `-Z`를 지정하면 Windows Vista의
`FileModified` 시간이 해당 오프셋으로 표시됩니다.

`super-timeline`은 Windows Vista의 `FileModified` 시간마다
`Thumbnail source file last modified (Windows Vista thumbnail index)` 이벤트를 하나씩 만들며, 캐시 ID, 캐시,
이미지 세부 정보를 함께 담습니다. 썸네일을 보관한 캐시마다 행이 하나씩 있으므로, 같은 시간의 이벤트도 캐시마다
하나씩 생깁니다. Windows 7 이후의 캐시에는 시간이 없으므로 `super-timeline`은 이 캐시로 이벤트를 만들지 않습니다.

## 조사 전략 { #investigation-strategy }

1. `--extract`로 이미지를 저장하고 살펴보십시오. 사진, 문서, 폴더 미리 보기, 동영상 프레임에는 이후 삭제된
   내용이 남아 있을 수 있습니다.
2. 위에서 설명한 대로 Windows Search 색인으로 캐시 ID를 경로와 연결하십시오. 연결되지 않는 엔트리는
   `Identifier`를 확인하십시오. 드라이브, 볼륨, 이동식 미디어, 네트워크 경로는 컴퓨터 자체의 디스크 밖에 있는
   파일을 가리킵니다.
3. 사용자 간, 컴퓨터 간, 그리고 다른 곳에서 발견된 이미지와 `SHA256` 값을 비교하십시오. 두 프로필에 동일한
   썸네일이 있으면 두 사용자가 같은 사진을 보았을 가능성이 있습니다.
4. 캐시 파일의 `$MFT` 시간과 USN 저널 레코드, 그리고 볼륨 섀도 복사본에 있는 그 사본을 사용하여 썸네일이
   기록된 시점의 범위를 좁히십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 DFIR Artifact Museum의 공개 Windows 11 캐시와 같은 컴퓨터의 Windows Search 데이터베이스(캐시 ID로
연결되는 항목 7개), 실습용 VM에서 Windows 11 버전 26H2(빌드 26300)가 테스트용으로 만든 이미지에 대해 기록한
캐시(Windows가 썸네일 API와 Windows Search 속성으로 그 캐시 ID를 보고함), 그리고 손상된 파일을 포함한 모든 형식
버전의 합성 캐시를 사용합니다. fox-it의 dissect.thumbcache 테스트 캐시(Windows Vista, 7, 8.1, 10, 11), Greendale
표본의 Windows 7 캐시, DFIR Artifact Museum의 Windows 10 캐시도 읽어서 비교했지만 테스트에는 포함되지 않습니다.
Windows 8이 기록한 캐시(버전 30)는 구할 수 없었으므로, 이 버전은 공개된 레이아웃을 따릅니다.
[파서 검증](../resources/validation.md#thumbnail-caches)을 참조하십시오.

## 추가 정보 { #further-details }

- [Windows Search 색인](windows-search.md): 썸네일이 속한 파일의 경로
- [휴지통](recycle-bin.md), [$MFT](mft.md), [USN 저널](usn-journal.md): 그 파일이 아직 남아 있는지 여부
- [libwtcdb: Windows 탐색기 썸네일 캐시 데이터베이스 형식](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor 아티팩트 익스체인지: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
