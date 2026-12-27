# 一般的な出力パターン { #common-output-patterns }

## 1 つのアーティファクトまたは収集データ { #one-artifact-or-a-collection }

```bash
juntei parse-file prefetch -f 'Prefetch/POWERSHELL.EXE-12345678.pf'
juntei parse-file prefetch -d evidence/
```

`-d` は、そのコマンドが対象とするファイルを再帰的に検索します。まとめて出力した結果では、ソース パスの列でホストとアーティファクトを区別できます。

## CSV に保存する { #save-csv }

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

一部のパーサーは複数の CSV テーブルを出力するため、ディレクトリが必要です。

```bash
juntei parse-registry amcache -f Amcache.hve -o amcache-tables
juntei parse-ese srum -f SRUDB.dat -o srum-tables
juntei parse-file jump-lists -d evidence/ -o jump-list-tables
```

## JSONL をストリーム出力する { #stream-jsonl }

```bash
juntei parse-registry services -d evidence/ -t jsonl \
  | jq -c 'select(.ImagePath? | test("temp|public"; "i"))'
```

メッセージと進行状況は標準エラー出力に送られるため、標準出力はそのまま解析できます。

## 意図的に上書きする { #overwrite-intentionally }

Juntei は、デフォルトでは既存の出力を上書きしません。出力先を確認し、残しておくべき以前の結果を退避してから、`-C` / `--clobber` を追加してください。

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv --clobber
```

## quiet モードと色なしモード { #quiet-and-no-color-modes }

自動化には `-q` を使用し、端末の色コードを出力したくない場合は `-K` を使用します。

```bash
juntei parse-ntfs mft -f '$MFT' -o mft.csv -q -K
```

## パスを引用符で囲む { #case-and-paths }

スペース、`$`、シェルのメタ文字、バックスラッシュを含む Windows パスは、使用するシェルに合わせて引用符で囲んでください。Bash 系のシェルでは、シングル クォートで囲むと `$MFT` や `$J` が変数として展開されません。

```bash
juntei parse-ntfs mft -f '/evidence/C/$MFT' -o mft.csv
```
