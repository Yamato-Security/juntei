# Common Output Patterns

## One artifact or a collection

```bash
juntei parse-file prefetch -f 'Prefetch/POWERSHELL.EXE-12345678.pf'
juntei parse-file prefetch -d evidence/
```

`-d` searches recursively for files appropriate to that command. Source-path columns distinguish
hosts and artifacts in combined output.

## Save CSV

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

Some parsers need a directory because they emit multiple CSV tables:

```bash
juntei parse-registry amcache -f Amcache.hve -o amcache-tables
juntei parse-ese srum -f SRUDB.dat -o srum-tables
juntei parse-file jump-lists -d evidence/ -o jump-list-tables
```

## Stream JSONL

```bash
juntei parse-registry services -d evidence/ -t jsonl \
  | jq -c 'select(.ImagePath? | test("temp|public"; "i"))'
```

Messages and progress go to standard error; standard output remains parseable.

## Overwrite intentionally

Juntei refuses to overwrite existing output by default. Confirm the target, preserve any earlier
result that matters, then add `-C` / `--clobber`:

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv --clobber
```

## Quiet and no-color modes

Use `-q` for automation and `-K` when terminal color codes are inappropriate:

```bash
juntei parse-ntfs mft -f '$MFT' -o mft.csv -q -K
```

## Quoting paths { #case-and-paths }

Quote Windows paths containing spaces, `$`, shell metacharacters, or backslashes as needed by your
shell. On Bash-like shells, single quotes prevent `$MFT` and `$J` from becoming variables:

```bash
juntei parse-ntfs mft -f '/evidence/C/$MFT' -o mft.csv
```
