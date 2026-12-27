# 初めての調査 { #first-investigation }

この手順では、オフラインで取得したトリアージ収集データを `evidence/` に受け取ったことを前提としています。

## 1. 元の証拠を保全する { #1-preserve-the-source }

検証済みのコピーで作業します。ハッシュ、収集日時、タイムゾーン、ホスト、ボリューム、収集ツールを記録してください。Juntei は証拠を読み取るだけですが、常駐ストリームや隔離データの抽出などのオプションは新しい出力ファイルを作成します。これらの出力先は、別の分析用ディレクトリにしてください。

## 2. 手元にあるものを確認する { #2-inventory-what-you-have }

[証拠の収集](collection.md) に記載されているパスを探します。一部のアーティファクトがないのは普通のことです。収集データにレジストリ ハイブが含まれているからといって、トランザクション ログも含まれているとは考えないでください。

## 3. まず概要を表示する { #3-run-summaries-first }

多くのコマンドは、出力ファイルを指定しないと簡潔な概要を表示します。

```bash
juntei parse-file prefetch -d evidence/
juntei parse-registry shimcache -d evidence/
juntei parse-file defender-history -d evidence/
juntei parse-file defender-logs -d evidence/
juntei parse-file defender-quarantine -d evidence/
```

レコードを信頼する前に、破損、ダーティなデータベース、未適用のログに関する警告を確認してください。

複数のコンピューターから集めた収集データに含まれる、対応しているすべてのアーティファクトを一度に解析するには、次のコマンドを使います。

```bash
juntei auto-parse -d evidence/ -o analysis/
```

ホストの検出、並列処理、出力の構成、SIEM に取り込むための統合 JSONL については、[収集データの自動解析](../commands/auto-parse.md) を参照してください。

## 4. 構造化された出力を保存する { #4-save-structured-output }

```bash
mkdir -p analysis
juntei parse-file prefetch -d evidence/ -T -o analysis/prefetch.csv
juntei parse-ntfs mft -d evidence/ -o analysis/mft
juntei parse-ntfs usn-journal -d evidence/ -o analysis/usn
juntei parse-registry services -d evidence/ -o analysis/services.jsonl -t jsonl
```

スクリプトでの処理や入れ子になった値には JSONL を、スプレッドシートやタイムライン ビューアーには CSV を使うことをお勧めします。

## 5. 信頼できる識別子を起点にピボットする { #5-pivot-from-a-reliable-identifier }

ファイル名、完全なパス、SHA-1/SHA-256、ユーザー SID、MFT のエントリ/シーケンス番号、タスクの GUID、サービス名、タイムスタンプの範囲などを起点にします。大文字と小文字の正規化は、Windows が大文字と小文字を区別せずに扱うフィールドに限って行ってください。

```bash
juntei parse-file prefetch -d evidence/ -t jsonl \
  | jq 'select(.ExecutableName? | ascii_downcase == "suspicious.exe")'
```

## 6. 証拠を関連付ける { #6-correlate }

[アーティファクトを横断する調査](../resources/workflows.md) を活用してください。実践的な順序は次のとおりです。

1. Prefetch で、実行と最近の実行時刻を確認します。
2. `$MFT` と USN ジャーナルで、作成、パス、名前の変更、削除を確認します。
3. Amcache と ShimCache で、過去に存在したことやメタデータを確認します。
4. LNK、Jump Lists、RecentDocs、SRUM で、ユーザーやアプリケーションの状況を確認します。
5. レジストリのサービスと TaskCache で、永続化を確認します。
6. Defender の検出履歴と隔離データで、検出、削除、入手元、ハッシュを確認します。

## 7. 再現できるように記録する { #7-document-reproducibility }

元の証拠のパスとハッシュ、Juntei のバージョン、実行した正確なコマンド、出力のハッシュ、システムのタイムゾーン、その後に行ったフィルタリングを記録してください。証拠から生成した出力を、記録を残さずに編集することは絶対に避けてください。
