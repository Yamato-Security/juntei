# Copyright (C) 2026 Shirofune Security Co., Ltd.
#
# Unless explicitly acquired and licensed from Licensor under another license, the contents of this
# file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent versions as
# allowed by the RPL, and You may not copy or use this file in either source code or executable
# form, except in compliance with the terms and conditions of the RPL.
#
# All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT WARRANTY
# OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH WARRANTIES,
# INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
# PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language governing rights
# and limitations under the RPL.

"""Validate literal examples, link destinations and heading anchors in the translated documentation."""
from collections import Counter
from pathlib import Path
import re
import sys

import markdown

DOCS = Path(__file__).resolve().parents[1] / "docs"
LOCALES = (
    "ja", "zh-TW", "ko", "de", "tr", "fr", "es", "pt-BR",
    "uk", "hi", "id", "my", "th", "ar",
)
LOCALE_SUFFIX = re.compile(r"\.([a-z]{2}(?:-[A-Z]{2})?)\.md$")


def literals(text):
    fences, prose, current = [], [], []
    delimiter = None
    for line in text.splitlines(keepends=True):
        marker = re.match(r"\s*(`{3,}|~{3,})", line)
        if delimiter is not None:
            current.append(line)
            if marker and marker[1][0] == delimiter[0] and len(marker[1]) >= len(delimiter):
                fences.append("".join(current))
                current, delimiter = [], None
        elif marker:
            current, delimiter = [line], marker[1]
        else:
            prose.append(line)
    if delimiter is not None:
        raise ValueError("Unclosed code fence")
    prose = "".join(prose)
    inline = Counter(
        re.sub(r"\s*\n\s*", " ", match[2])
        for match in re.finditer(r"(`+)((?:(?!\1)[\s\S])*?)\1", prose)
    )
    inline.update(re.findall(r"<code>(.*?)</code>", prose, flags=re.S))
    links = Counter(re.findall(r"\]\(([^()\n]*(?:\([^()\n]*\)[^()\n]*)*)\)", prose))
    return fences, inline, links


# The same block-level extensions as mkdocs.yml, so code fences, admonitions and tabs hide their
# contents from the heading list exactly as they do on the site.
HEADING_EXTENSIONS = [
    "abbr", "admonition", "attr_list", "def_list", "footnotes", "md_in_html", "tables", "toc",
    "pymdownx.details", "pymdownx.superfences", "pymdownx.tabbed",
]


def headings(text):
    """(level, id) of every heading in document order, as the site's table of contents builds them.

    English headings get their IDs from the heading text; translated headings must carry the same
    IDs explicitly (`## 見出し { #english-id }`) so links to `page.md#english-id` keep working.
    """
    md = markdown.Markdown(extensions=HEADING_EXTENSIONS)
    md.convert(text)
    flat = []

    def walk(tokens):
        for token in tokens:
            flat.append((token["level"], token["id"]))
            walk(token["children"])

    walk(md.toc_tokens)
    return flat


def check_inventory(failures):
    """One inventory row per family. Two parsers share the Windows Search row."""
    counts = {}
    parsers = Counter()
    inventory = DOCS.parent / "artifact-inventory.md"
    for n, row in enumerate(inventory.read_text().splitlines(), 1):
        cells = [cell.strip() for cell in row.strip("|").split("|")]
        if len(cells) != 3:
            failures.append(f"{inventory.name}:{n}: expected command, count and artifact names")
            continue
        command, count, entries = cells
        labels = re.findall(r'`([^`]+)`', entries)
        links = re.findall(r'\[`([^`]+)`\]\(\.\./([^)]+)\)', command)
        if not labels or len(labels) != len(set(labels)) or str(len(labels)) != count:
            failures.append(f"{inventory.name}:{n}: check the artifact names and count")
        if len({path for _, path in links}) != 1:
            failures.append(f"{inventory.name}:{n}: expected one guide per family")
            continue
        parsers.update(cmd for cmd, _ in links)
        url = links[0][1].replace(".md", "/")
        if url in counts:
            failures.append(f"{inventory.name}:{n}: repeated family {url}")
        counts[url] = len(labels)

    totals = sorted([len(counts), sum(counts.values())])
    commands = (DOCS / "commands/index.md").read_text()
    listed = Counter(re.findall(r'^\| `(parse-[\w-]+ [\w-]+)`', commands, re.M))
    # The top-level commands have a section of their own, which starts with the command.
    listed.update(re.findall(r'^`juntei (gpo-analysis|parse-dpapi) ', commands, re.M))
    if parsers != listed:
        failures.append(f"Inventory commands: missing {listed - parsers}, extra {parsers - listed}")

    for filename, lang in (("README.md", ""), ("README-Japanese.md", "ja/")):
        source = (DOCS.parents[1] / filename).read_text()
        base = re.escape("https://yamato-security.github.io/juntei/" + lang)
        rows = re.findall(r"^\| \*\*\[.+?\]\(" + base + r"([^)]+)\)\*\* .* \| (\d+) \|$", source, re.M)
        if len(rows) != len(counts) or {k: int(v) for k, v in rows} != counts:
            failures.append(f"{filename}: family links or counts differ from {inventory.name}")
        bold = re.findall(r"\*\*(.*?)\*\*", source)
        if not any(sorted(map(int, re.findall(r"\d+", text))) == totals for text in bold):
            failures.append(f"{filename}: check the artifact and family totals")

    for suffix in [""] + [f".{locale}" for locale in LOCALES]:
        overview = DOCS / f"overview/supported-evidence{suffix}.md"
        source = overview.read_text()
        if source.count('--8<-- "artifact-inventory.md"') != 1:
            failures.append(f"{overview.name}: missing or repeated inventory")
        title = re.search(r"^## (.+?) \{ #individual-artifacts \}$", source, re.M)
        if not title or sorted(map(int, re.findall(r"\d+", title[1]))) != totals:
            failures.append(f"{overview.name}: check the inventory heading totals")
        table = Counter(re.findall(r'`((?:parse-[\w-]+ [\w-]+|gpo-analysis|parse-dpapi))`', source))
        if table != parsers:
            failures.append(f"{overview.name}: missing {parsers - table}, extra {table - parsers}")
        for page in ("index", "overview/supported-evidence", "commands/auto-parse", "artifacts/index"):
            path = DOCS / f"{page}{suffix}.md"
            label = re.search(r"^\[\*\*(.+?)\*\*\]\([^)]*#individual-artifacts\)", path.read_text(), re.M)
            if not label or sorted(map(int, re.findall(r"\d+", label[1]))) != totals:
                failures.append(f"{path.relative_to(DOCS)}: check the artifact and family totals")
    print(f"Inventory: {len(counts)} families, {sum(counts.values())} individual artifacts")


def main():
    sources = sorted(p for p in DOCS.rglob("*.md") if not LOCALE_SUFFIX.search(p.name))
    failures, coverage = [], Counter()
    check_inventory(failures)
    for source in sources:
        reference = literals(source.read_text())
        reference_headings = headings(source.read_text())
        for locale in LOCALES:
            path = source.with_name(f"{source.stem}.{locale}.md")
            if not path.exists():
                # Every published language translates every page; an English fallback would
                # silently mix languages on the site.
                failures.append(f"{path.relative_to(DOCS)}: missing translation")
                continue
            coverage[locale] += 1
            actual = literals(path.read_text())
            for index, label in enumerate(("code blocks", "inline literals", "link targets")):
                if actual[index] != reference[index]:
                    failures.append(f"{path.relative_to(DOCS)}: changed {label}")
                    if index > 0:
                        failures.append(f"  missing: {dict(reference[index] - actual[index])}")
                        failures.append(f"  extra: {dict(actual[index] - reference[index])}")
            actual_headings = headings(path.read_text())
            if actual_headings != reference_headings:
                failures.append(f"{path.relative_to(DOCS)}: heading levels or anchor IDs differ")
                for index, (want, got) in enumerate(zip(reference_headings, actual_headings)):
                    if want != got:
                        failures.append(f"  heading {index + 1}: expected {want}, found {got}")
                        break
                else:
                    failures.append(
                        f"  expected {len(reference_headings)} headings, found {len(actual_headings)}"
                    )
            if re.search(r"(?:XQZ\d+ZQX|ZXQSEPARATEQXZ)", path.read_text()):
                failures.append(f"{path.relative_to(DOCS)}: unresolved translation marker")
    print(f"English pages: {len(sources)}")
    for locale in LOCALES:
        print(f"{locale}: {coverage[locale]} translated pages")
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print("Commands, inline literals, link destinations, and heading anchors match the English sources.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
