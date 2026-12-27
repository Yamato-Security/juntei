# ブート セクタ (`$Boot`) { #boot-sector-boot }

## `$Boot` とは { #what-boot-is }

`$Boot` は、すべての NTFS ボリュームの MFT エントリ 7 で、ボリュームの先頭 8 KiB にあたります。その最初のセクターである **ボリューム ブート レコード** には、ファイル システムを記述する BIOS パラメーター ブロックがあります。

- セクターとクラスターのサイズ、ボリュームのセクター数、**隠しセクター** (ディスク上でボリュームより前にあるセクター、つまりパーティションの開始位置)
- `$MFT` と `$MFTMirr` の開始位置、FILE レコードと INDX レコードのサイズ
- ボリュームのフォーマット時に設定される 64 ビットの **ボリューム シリアル番号**

最初のセクターの残りと、それに続く 15 セクターには、Windows を読み込む **ブート コード** があります。

シリアル番号の下位 32 ビットは、Windows が `XXXX-XXXX` (`vol`、`dir`) として表示する値であり、[LNK のショートカット](lnk.md)、[Jump Lists](jump-lists.md)、[Prefetch](prefetch.md) が、ファイルのあったボリュームとして記録する値でもあります。`$Boot` を使うと、これらのレコードを収集したホストのボリュームと結び付けられます。

<span class="evidence-strength">この証拠から判断できること:</span> LNK、Jump Lists、Prefetch に記録されたボリューム シリアル番号が `$Boot` の `VolumeSerialNumber` と一致する場合、そのボリューム、または同じシリアル番号を設定された (あるいはコピーによって同じシリアル番号を引き継いだ) 別のボリュームを指しています。シリアル番号は変更でき、ホスト間で一意ではありません。

## 保存場所と収集 { #location-and-collection }

```text
C:\$Boot          (MFT entry 7; the first 8 KiB of the volume)
```

raw 読み取りに対応したフォレンジック ツールで収集するか、ボリューム イメージの最初のセクターを読み取ってください。どちらも同じバイトです。Juntei は NTFS ブート セクターで始まるファイルであれば読み取るため、ボリューム イメージも入力として使えます。ディスク イメージは先頭がパーティション テーブルなので、Juntei にはパーティションのボリュームを渡してください。

## 分析時の注意点 { #analyst-cautions }

- シリアル番号はボリュームをフォーマットすると変わります。シリアル番号が現在のどのボリュームとも一致しない LNK ファイルは、リムーバブル メディア、ネットワーク共有のサーバー、またはその後にフォーマットされたボリュームを指している可能性があります。
- ブート コードは、同じ Windows でフォーマットされたボリュームでは同じです。DFIR Artifact Museum にある Windows 10、11、Server 2012 R2 の `$Boot` ファイルでも同一です。ボリューム ブート レコードのブートキットは、ブート コード、またはブート コードが `$Boot` の残りを見つけるために使う隠しセクター フィールドを書き換えます。結論を出す前に、`BootCodeSHA256`、`JumpInstruction`、`HiddenSectors` を他のホストやパーティション テーブルと比較してください。ブート マネージャーや暗号化ソフトウェアもブート コードを変更することがあります。
- BitLocker で暗号化されたボリュームのイメージは、BitLocker 独自のブート セクター (OEM ID `-FVE-FS-`) で始まります。`-f` で指定すると Juntei はそれを報告し、`Problems` に NTFS ではないことが示されます。NTFS のブート セクターは暗号化されたデータの中にあります。ロック解除されたボリュームから収集した `$Boot` は NTFS のものです。
- `Problems` は、認識できた構造上の不整合と切り詰めを示すもので、Windows でマウントできるかどうかを完全に判定するものではありません。カービングしたセクターやコピーの評価に使い、それだけで攻撃の発見とはみなさないでください。ブート コードのハッシュには、先頭のジャンプ命令、BIOS パラメーター ブロック、終了シグネチャは含まれません。これらのフィールドも確認してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-ntfs boot <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find $Boot files (named $Boot, or starting with an NTFS boot sector)
  -f, --file <FILE>      Parse one $Boot file, or an NTFS volume image (its first sector)

Output:
  -o, --output <FILE>       Save every boot sector
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-ntfs boot -f '$Boot'
juntei parse-ntfs boot -d evidence/ -o boot.csv
juntei parse-ntfs boot -f volume.dd -t json
```

概要には、各ブート セクターのボリューム シリアル番号 (Windows での表示形式と、LNK や Prefetch のフィールドでの表示形式)、サイズ、クラスター サイズ、`$MFT` のクラスターが表示されます。複数のホストを解析した場合はブート コードのハッシュでグループ化されるため、ブート コードが他と異なるボリュームが目立ちます。

## CSV 出力フィールド { #csv-output-fields }

| フィールド | 解釈 |
|---|---|
| `SourcePath` | 入力ファイル。 |
| `VolumeSerialNumber` | 32 ビットのシリアル番号。LNK、Jump Lists、Prefetch の出力と同じ形式です (`180B1E67`)。Windows では `180B-1E67` と表示されます。 |
| `VolumeSerialNumber64` | 64 ビットのシリアル番号全体。 |
| `OEM-ID` | NTFS ボリュームでは `NTFS`。 |
| `BytesPerSector`, `SectorsPerCluster`, `ClusterSize` | ボリュームのジオメトリ。クラスターあたりのセクター数が 128 を超える場合は 2 のべき乗として記録されており、ここではデコードした値になります。有効でない場合は空です。 |
| `TotalSectors`, `VolumeSize` | ボリュームのセクター数とそのバイト数。末尾にあるブート セクターのコピーは含みません。 |
| `HiddenSectors` | ディスク上でボリュームより前にあるセクターの数。つまりパーティションの開始位置です。 |
| `MFT-Cluster`, `MFT-Offset` | `$MFT` の開始位置 (クラスター単位と、ボリューム先頭からのバイト単位)。 |
| `MFT-MirrorCluster`, `MFT-MirrorOffset` | `$MFTMirr` の開始位置。 |
| `FileRecordSize`, `IndexRecordSize` | FILE レコード 1 つのバイト数 (通常は 1,024) と INDX レコード 1 つのバイト数 (通常は 4,096)。 |
| `MediaDescriptor` | ハード ディスクでは `F8`。 |
| `JumpInstruction` | 先頭の 3 バイト (`EB 52 90`)。BIOS パラメーター ブロックを飛び越えてブート コードへ移るジャンプ命令です。 |
| `EndSignature` | 有効なブート セクターの末尾にある `55 AA`。 |
| `BootCodeSHA256` | ブート コードの SHA-256。対象は最初のセクターのバイト 0x54 から 0x1FD までと、8 KiB の残りの部分です。 |
| `Problems` | Windows がマウントしない状態: `NTFS` 以外の OEM ID、`55 AA` がないこと、無効なサイズ、NTFS では 0 のままのはずの FAT フィールドに値があること、ボリュームの末尾より後ろにある `$MFT`。さらに、8 KiB より短いファイル。 |

JSON/JSONL のフィールドと名前は同じで、数値は数値型、不明な値は `null`、`Problems` はリストになります。

## 調査戦略 { #investigation-strategy }

1. 各ホストの `VolumeSerialNumber` を、そのホストの LNK ファイル、Jump Lists、Prefetch ファイルに記録されたボリューム シリアル番号と並べて比べます。収集したどのボリュームとも一致しないものは、別のボリューム (USB ドライブ、共有、その後にフォーマットされたボリューム) です。
2. それ以外のシリアル番号を [USB デバイス](usb.md) の出力で調べます。この出力には、マウントされたリムーバブル ボリュームのボリューム シリアル番号が含まれます。
3. ホスト間で `BootCodeSHA256` と `HiddenSectors` を比較します。異なるブート コードは逆アセンブラーとディスクのパーティション テーブルで調べ、ブート関連のイベント ログ エントリも探します。
4. `MFT-Offset` と `ClusterSize` を使って、ボリューム イメージ内の `$MFT` を見つけます。

## さらに詳しい情報 { #further-details }

- [Microsoft: NTFS の概要](https://learn.microsoft.com/en-us/windows-server/storage/file-server/ntfs-overview)
- [libfsntfs: NTFS フォーマットのドキュメント](https://github.com/libyal/libfsntfs/blob/main/documentation/New%20Technologies%20File%20System%20(NTFS).asciidoc) (ボリューム ヘッダー)
- [The Sleuth Kit: fsstat](https://www.sleuthkit.org/sleuthkit/man/fsstat.html)
- [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (その `boot` クレート)
