# USN ジャーナル (`$UsnJrnl:$J`) { #usn-journal-usnjrnlj }

## USN ジャーナルとは { #what-the-usn-journal-is }

NTFS は、ファイルとディレクトリの変更を更新シーケンス番号 (USN) 変更ジャーナルに記録します。レコードには、作成、データの追加や上書き、属性やセキュリティの変更、名前の変更、クローズ、削除が記録されます。各レコードには、ファイル参照、親参照、名前、理由、属性、タイムスタンプ、単調に増加する USN が保存されます。

このジャーナルは、攻撃者が短時間に集中して行ったファイル操作を再構成するのに非常に役立ちます。ファイルが削除されている場合は特にそうです。記録されるのは **メタデータや内容が変更されたという事実** であり、変更されたバイトそのものではありません。

<span class="evidence-strength">この証拠から判断できること:</span> NTFS が、そのタイムスタンプに、参照されたファイルについて、記載の変更理由を記録しました。理由フラグは、`CLOSE` レコードまで蓄積されていくことがよくあります。

## 保存場所と収集 { #location-and-collection }

```text
C:\$Extend\$UsnJrnl:$J
```

`$J` は NTFS メタデータの名前付きストリームです。raw 読み取りに対応したフォレンジック ツールで収集してください。USN レコードには完全なパスではなく親のファイル参照が保存されるため、同じボリュームの `$MFT` も収集してください。

## 分析時の注意点 { #analyst-cautions }

- ジャーナルは循環式でサイズに上限があり、古いレコードは上書きされます。
- `FILE_DELETE` は NTFS が削除を処理したことを示します。内容は別の場所から復元できる場合があります。
- `DATA_OVERWRITE` などの理由からは、書き込まれたバイトも、変更したプロセスやユーザーもわかりません。
- 1 つのレコードに複数の理由が組み合わされていることがあります。`CLOSE` は、蓄積された変更の終わりを示すことがよくあります。
- パスは再構成されたものです。親ディレクトリは、その後名前が変更されたり、削除されたり、再利用されたりしている可能性があります。
- ファイル参照のシーケンス番号は重要です。エントリ番号だけでは、別の世代のファイルと結び付けてしまうおそれがあります。
- カービングでは、元のジャーナルの文脈を伴わない有効なレコードが復元されることがあります。報告ではその違いを明記してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-ntfs usn-journal <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find $J files
  -f, --file <FILE>      Parse one $J, or any file with --carve
  -m, --mft <FILE>       Use the matching volume's $MFT for paths
      --carve            Search a disk image/unallocated file for records

Output:
  -o, --output <PATH>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-ntfs usn-journal -f 'C/$Extend/$J' -m 'C/$MFT' -o usn.csv
juntei parse-ntfs usn-journal -d evidence/ -o usn-jsonl -t jsonl
juntei parse-ntfs usn-journal -f unallocated.bin --carve -o carved-usn.csv
```

## CSV 出力フィールド { #csv-output-fields }

| フィールド | 解釈 |
|---|---|
| `Name` | この USN レコードに保存されているファイル名またはディレクトリ名。完全なパスではありません。 |
| `Extension` | 便宜上 `Name` から取り出した拡張子。ファイルの内容の種類を示す信頼できる情報として使わないでください。 |
| `EntryNumber`, `SequenceNumber` | ファイルの NTFS 参照。両方を使ってレコードの世代を識別してください。 |
| `ParentEntryNumber`, `ParentSequenceNumber` | 変更時の親ディレクトリの NTFS 参照。 |
| `ParentPath` | Juntei が時間を考慮して再構成した親パス。不明を示すマーカーは、上位のディレクトリを解決できなかったことを意味します。 |
| `UpdateSequenceNumber` | USN の順序値。安定した並べ替えや、Amcache/MFT との突き合わせに役立ちます。 |
| `UpdateTimestamp` | V2/V3 レコードに保存されたタイムスタンプ。カービングで得たレコードのタイムスタンプも、他のレコードと同じように検証してください。 |
| `UpdateReasons` | 名前付きの変更フラグ 1 つ以上を `|` で結合したもの。組み合わせと `CLOSE` をあわせて解釈してください。 |
| `FileAttributes` | 変更時に記録された NTFS 属性。不明なビットは 16 進数のままです。 |
| `OffsetToData` | 入力内のバイト オフセット。検証や、カービングしたレコードの確認に欠かせません。 |
| `SourceFile` | 入力のジャーナルまたはイメージ。ホストとボリュームを区別します。 |
| `SourceInfo` | 変更がどのような経緯でジャーナルに記録されたかを示すソース フラグ。通常は参考情報であり、行為者の特定には使えません。 |
| `SecurityID` | このレコードの NTFS セキュリティ識別子のインデックス。ユーザーの SID ではありません。 |
| `Version` | USN レコードのバージョン。Juntei は CSV には V2/V3 を書き込みます。JSON には V4 の範囲追跡エクステントも保持されます。 |

JSON/JSONL は 128 ビットの V3 参照を正しく表し、V4 の範囲追跡レコードとそのエクステントも保持します。バージョン固有の低レベルなフィールドが重要な場合に使ってください。

## 調査戦略 { #investigation-strategy }

1. 時刻、名前、拡張子、親パス、ファイル参照で絞り込みます。
2. ジャーナル上の正確な順序を確認するため、時刻だけでなく `UpdateSequenceNumber` でも並べ替えます。
3. 移動や名前変更は、`RENAME_OLD_NAME` と `RENAME_NEW_NAME` を組にして確認します。
4. `$MFT` を使用して、レコードの状態、パス、サイズ、タイムスタンプを検証します。
5. どのプロセスが変更したかは、イベント ログ、EDR、Prefetch、サービスやタスク、Defender と突き合わせて特定します。

## さらに詳しい情報 { #further-details }

- [Microsoft: 変更ジャーナル](https://learn.microsoft.com/en-us/windows/win32/fileio/change-journals)
- [Microsoft: USN_RECORD_V2](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-usn_record_v2)
- [Microsoft: 変更ジャーナルの理由フラグ](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-usn_record_v2#members)
- [ys-ntfs-parser の usn クレート](https://github.com/Yamato-Security/ys-ntfs-parser/tree/main/usn)
- [Sootmark usn](https://github.com/Sootmark/usn)
