#!/usr/bin/env python3
"""Checks that the gallery's templates, between them, use every part of the
template language a Word document can use and the parts only a workbook or a
text template has, and writes the table of which template shows what into the
gallery's index page.

    coverage.py <gallery folder> <invoice template> <index page>

Each entry of FEATURES is something a template can do, the place in the docs
that explains it, and how to recognise it: a pattern its tags match, or a name
that `shape` gives for where a block's tags sit. A feature no template uses
fails the run, so a template can't lose one unnoticed.
"""
import importlib
import re
import sys
import zipfile
from pathlib import Path
from lxml import etree  # python-docx brings lxml

sys.path.insert(0, str(Path(__file__).parent))
from build import NAMES, PAGES, WORKBOOKS  # noqa: E402

# The files read are the ones build.py has just written. Entities and the
# network stay off all the same.
PARSER = etree.XMLParser(resolve_entities=False, no_network=True, load_dtd=False)

W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
S = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
TAG = re.compile(r"\{\{.*?\}\}|\{%.*?%\}|\{#.*?#\}", re.S)
BLOCK = re.compile(r"\{%-?\s*(for|if|elif|else|endfor|endif)\b(.*?)%\}", re.S)
HEADING = "## Find a template by what it uses"

SYNTAX, CONDITIONS, OFFICE = "/docs/templates/syntax/", "/docs/templates/conditions/", "/docs/templates/office/"
FILTERS, CALC, RICH = "/docs/templates/filters/", "/docs/templates/calculations/", "/docs/templates/rich-content/"
WORDS = "/docs/templates/translations/"

FEATURES = {
    "Values": [
        ("A position in a list: `items[0]`, `items[-1]`", SYNTAX + "#expressions", r"\w\[-?\d+\]"),
        ("Part of a list or of text: `[:3]`, `[:-1]`", SYNTAX + "#expressions", r"\[:-?\d+\]"),
        ("Text joined with `~`", SYNTAX + "#expressions", r" ~ "),
        ("One of two values: `a if … else b`", CONDITIONS + "#inline-conditions", r"\{\{[^%]*?\bif\b[^%]*?\belse\b"),
        ("The first value that is true: `a or b`", CONDITIONS + "#inline-conditions", r"\{\{ [\w.]+ or [\w.]+ \}\}"),
        ("A code turned into a label: `{…}[code]`", CONDITIONS + "#choose-between-several-cases", r'"\}\['),
        ("A comment: `{# … #}`", SYNTAX + "#tags", r"\{#"),
        ("A named value: `{% set %}`", CALC + "#store-values-with-set-and-namespace", r"\{% set \w+ = "),
        ("A value carried out of a loop: `namespace`", CALC + "#store-values-with-set-and-namespace", r"namespace\("),
        ("A macro from a partial: `{% import %}`", SYNTAX + "#use-other-templates", r"\{% import "),
        ("Python-style methods: `.split()`", FILTERS + "#methods", r"\.(split|get|upper|lower|strip)\("),
        ("An object made in the template: `dict()`", FILTERS + "#functions", r"\bdict\("),
    ],
    "Missing values": [
        ("A stand-in for a missing value: `default`", SYNTAX + "#missing-values-are-errors", r"\| default\("),
        ("A stand-in for an empty one too: `default(…, true)`", SYNTAX + "#null-isnt-missing",
         r"\| default\([^)]*, true\)"),
        ("`is defined`", CONDITIONS + "#tests", r"\bis defined\b"),
        ("`is empty`, `is not empty`", CONDITIONS + "#empty", r"\bis (not )?empty\b"),
    ],
    "Loops": [
        ("A table row for each item", OFFICE + "#table-rows", "for:row"),
        ("Two rows for each item", OFFICE + "#table-rows", "for:rows"),
        ("Paragraphs for each item", OFFICE + "#paragraphs", "for:paragraphs"),
        ("A table for each item", OFFICE + "#a-loop-around-a-table", "for:table"),
        ("Items in one line of text", OFFICE + "#text-in-one-paragraph", "for:inline"),
        ("A loop inside a loop", OFFICE + "#else-and-elif", "for:nested"),
        ("Only the items that pass a test: `for … if`", SYNTAX + "#loops", r"\{% for [^%]*? if "),
        ("Words for an empty list: `{% else %}`", SYNTAX + "#loops", "for:else"),
        ("The names and values of an object: `| items`", SYNTAX + "#loops", r"\| items\b"),
        ("A run of numbers: `range()`", FILTERS + "#functions", r"\brange\("),
        ("`loop.index`", SYNTAX + "#loops", r"loop\.index\b"),
        ("`loop.first`, `loop.last`", SYNTAX + "#loops", r"loop\.(first|last)\b"),
        ("`loop.length`, `loop.revindex`", SYNTAX + "#loops", r"loop\.(length|revindex)\b"),
        ("The item before: `loop.previtem`", CALC + "#running-totals", r"loop\.previtem\b"),
        ("A heading when a group starts: `loop.changed`", SYNTAX + "#loops", r"loop\.changed\("),
        ("Values in turn: `loop.cycle`", SYNTAX + "#loops", r"loop\.cycle\("),
    ],
    "Conditions": [
        ("Text kept or left out", CONDITIONS + "#blocks", "if:inline"),
        ("A table row kept or removed", CONDITIONS + "#conditions-in-office-templates", "if:row"),
        ("Paragraphs kept or removed", CONDITIONS + "#conditions-in-office-templates", "if:paragraphs"),
        ("A table kept or removed with the text around it", OFFICE + "#a-loop-around-a-table", "if:table"),
        ("Several cases: `{% elif %}`", CONDITIONS + "#choose-between-several-cases", "if:elif"),
        ("`and`, `or`, `not`", CONDITIONS + "#combine-conditions", r"\{% (el)?if [^%]*?\b(and|or|not)\b"),
        ("A chained comparison: `0 < days <= 30`", CONDITIONS + "#combine-conditions", r"\d+ <=? [\w.]+ <=? \d+"),
        ("Membership: `in`, `not in`", CONDITIONS + "#membership", r'" (not )?in [\w.]+'),
        ("Tests: `is startingwith`, `is divisibleby`", CONDITIONS + "#tests", r"\bis (startingwith|divisibleby)\("),
        ('`drop("row")`', OFFICE + "#remove-an-element", r'drop\("row"'),
        ('`drop("paragraph")`', OFFICE + "#remove-an-element", r'drop\("paragraph"'),
        ('`drop("column")`', OFFICE + "#columns", r'drop\("column"'),
        ('`drop("table")`', OFFICE + "#remove-an-element", r'drop\("table"'),
    ],
    "Money, numbers, dates and words": [
        ("`currency` with a code", FILTERS + "#currency", r"\| currency\("),
        ("`currency` from the template's settings", FILTERS + "#currency", r"\| currency(?!\()"),
        ("`number`", FILTERS + "#number", r"\| number\("),
        ("`date` with a format", FILTERS + "#date", r"\| date\("),
        ("A time printed in another zone: `timezone`", FILTERS + "#time-zones", r"\{% settings[^%]*timezone="),
        ("A number in words: `words`", FILTERS + "#words", r"\| words(?!\()"),
        ("An amount in words: `words(currency=…)`", FILTERS + "#words", r"\| words\(currency="),
        ("An ordinal in words: `words(ordinal=true)`", FILTERS + "#words", r"\| words\(ordinal=true\)"),
    ],
    "Languages and settings": [
        ("`{% settings %}` in the template", WORDS + "#settings-in-the-template", r"\{% settings "),
        ("Settings in document properties", WORDS + "#settings-in-document-properties", "properties"),
        ("A translated label: `t`", FILTERS + "#t", r"\| t\b"),
        ("A plural: `t(count=…)`", WORDS + "#plurals-and-values-in-a-translation", r"\| t\(count="),
        ("A value inside a translation: `t(name=…)`", WORDS + "#plurals-and-values-in-a-translation",
         r"\| t\((?!count=)\w+="),
    ],
    "Text": [
        ("`upper`, `lower`", FILTERS + "#text", r"\| (upper|lower)\b"),
        ("`title`, `capitalize`", FILTERS + "#text", r"\| (title|capitalize)\b"),
        ("`trim`", FILTERS + "#text", r"\| trim\b"),
        ("`replace`", FILTERS + "#text", r"\| replace\("),
        ("`truncate`", FILTERS + "#truncate", r"\| truncate\("),
        ("`unaccent`", FILTERS + "#unaccent", r"\| unaccent\b"),
        ("`pad_left`", FILTERS + "#pad_left-and-pad_right", r"\| pad_left\("),
        ("`join`", FILTERS + "#lists", r"\| join\("),
    ],
    "Lists and totals": [
        ("`length`", FILTERS + "#lists", r"\| length\b"),
        ("`sum(attribute=…)`", CALC + "#totals-averages-minimum-and-maximum", r"\| sum\(attribute="),
        ("`avg`", FILTERS + "#avg", r"\| avg\b"),
        ("`min`, `max`", CALC + "#totals-averages-minimum-and-maximum", r"\| (min|max)\b"),
        ("`first`, `last`", FILTERS + "#lists", r"\| (first|last)\b"),
        ("`map(attribute=…)`", FILTERS + "#lists-of-objects", r"\| map\(attribute="),
        ("`selectattr`, `rejectattr`", CALC + "#counts", r"\| (select|reject)attr\("),
        ("`sort`", CALC + "#sorting", r"\| sort\b"),
        ("`unique`", FILTERS + "#lists", r"\| unique\b"),
        ("`groupby`", CALC + "#filtered-and-per-group-totals", r"\| groupby\("),
        ("An item looked up in another list", CALC + "#lookups-and-joins-between-lists",
         r'selectattr\("\w+", "eq", [\w.]+\) \| first'),
    ],
    "Calculations": [
        ("`+`, `-`, `*`, `/`", CALC + "#arithmetic", r"[\w)] [*/] [\w(]"),
        ("Whole division and the remainder: `//`, `%`", CALC + "#arithmetic", r"[\w)] (//|%) \d"),
        ("A power: `**`", CALC + "#arithmetic", r" \*\* "),
        ("`round`", CALC + "#rounding", r"\| round\b"),
        ("`ceil`, `floor`", FILTERS + "#ceil-and-floor", r"\| (ceil|floor)\b"),
        ("`abs`", CALC + "#rounding", r"\| abs\b"),
        ("`int`", FILTERS + "#numbers-and-conversion", r"\| int\b"),
    ],
    "Dates": [
        ("`date_add`, `date_sub`", CALC + "#dates", r"\| date_(add|sub)\("),
        ("`start_of`, `end_of`", FILTERS + "#date-helpers", r"\| (start|end)_of\("),
        ("`date_diff`", CALC + "#dates", r"\| date_diff\("),
        ("`duration`", CALC + "#durations", r"\| duration\b"),
    ],
    "Pictures, codes and rich content": [
        ("A picture from the data: `image`", RICH + "#image", r"\| image\b"),
        ("A QR code", RICH + "#barcode", r'barcode\("qr"'),
        ("A QR code with a style, a logo or a label", RICH + "#qr-code-styles", r'barcode\("qr"[^}]*(style|logo|label)='),
        ("A Code 128 barcode", RICH + "#barcode", r'barcode\("code128"'),
        ("A payment QR code: `qrdata`", FILTERS + "#qrdata", r"\| qrdata\("),
        ("A link", RICH + "#link", r"\| link\b"),
        ("Coloured text: `color`", RICH + "#color", r'\| color\("#'),
        ("A shaded row: `color(…, scope=\"row\")`", RICH + "#color", r'scope="row"'),
        ("Formatted text from HTML: `html`", RICH + "#html", r"\| html\b"),
        ("A chart", RICH + "#chart", r"\| chart\("),
        ("A page break", RICH + "#pagebreak", r"\| pagebreak\b"),
        ("Alt text for a picture or a code", RICH + "#alt-text", r"\balt="),
        ("Tags in the page footer", OFFICE + "#docx", "footer"),
    ],
    "Workbooks and text templates": [
        ("A row for each item in a sheet", OFFICE + "#xlsx", "sheet:rows"),
        ("A column for each item: `{% col for %}`", OFFICE + "#repeating-columns", r"\{% col for "),
        ("A sheet for each item: `{% sheet for %}`", OFFICE + "#repeating-a-sheet", r"\{% sheet for "),
        ("A formula whose range grows with the rows", OFFICE + "#xlsx", "sheet:formula"),
        ("A real date in a cell: `excel_date`", FILTERS + "#excel_date", r"\| excel_date\b"),
        ("A macro written in the template: `{% macro %}`", SYNTAX + "#tags", r"\{%-? macro "),
        ("`{% break %}`, `{% continue %}`", SYNTAX + "#loops", r"\{%-? (break|continue) "),
        ("Space trimmed around a tag: `{%- … -%}`", SYNTAX + "#whitespace", r"\{%-|-%\}"),
    ],
}


def text_of(paragraph):
    return "".join(node.text or "" for node in paragraph.iter(W + "t"))


def shape(xml):
    """Where the tags of each `for` and `if` sit in a document part, as names
    like `for:row` and `if:paragraphs`."""
    root = etree.fromstring(xml, PARSER)
    body = root.find(W + "body")
    top = {}       # paragraph -> its place among the body's children
    row, table = {}, {}
    tables = set()
    for place, child in enumerate(body):
        if child.tag == W + "tbl":
            tables.add(place)
        for paragraph in child.iter(W + "p"):
            top[paragraph] = place
    for tbl in body.iter(W + "tbl"):
        for tr in tbl.findall(W + "tr"):
            for paragraph in tr.iter(W + "p"):
                row[paragraph], table[paragraph] = tr, tbl   # the innermost one wins: it comes last
    found, open_blocks = set(), []
    for paragraph in body.iter(W + "p"):
        for tag in BLOCK.finditer(text_of(paragraph)):
            word = tag.group(1)
            if word in ("for", "if"):
                if word == "for" and any(kind == "for" for kind, _ in open_blocks):
                    found.add("for:nested")
                open_blocks.append((word, paragraph))
            elif word == "elif":
                found.add("if:elif")
            elif word == "else":
                if open_blocks[-1][0] == "for":
                    found.add("for:else")
            else:
                kind, start = open_blocks.pop()
                if start is paragraph:
                    where = "inline"
                elif row.get(start) is not None and row.get(start) is row.get(paragraph):
                    where = "row"
                elif table.get(start) is not None and table.get(start) is table.get(paragraph):
                    where = "rows"
                elif any(top[start] < place < top[paragraph] for place in tables):
                    where = "table"
                else:
                    where = "paragraphs"
                found.add(f"{kind}:{where}")
    return found


def read(template, partials=()):
    """A template's tags as one text, and the names `shape` and the package give it."""
    names, text = set(), []
    with zipfile.ZipFile(template) as package:
        for part in package.namelist():
            if not re.fullmatch(r"word/(document|header\d*|footer\d*)\.xml", part):
                continue
            xml = package.read(part)
            words = "\n".join(text_of(p) for p in etree.fromstring(xml, PARSER).iter(W + "p"))
            tags = TAG.findall(words)
            text += tags
            if part == "word/document.xml":
                names |= shape(xml)
            elif part.startswith("word/footer") and tags:
                names.add("footer")
        if "docProps/custom.xml" in package.namelist():
            custom = package.read("docProps/custom.xml").decode()
            if re.search(r'name="(lang|currency|timezone|tz|t\.[^"]+)"', custom):
                names.add("properties")
    for partial in partials:
        text += TAG.findall(partial.read_text())
    return "\n".join(text), names


def read_workbook(template):
    """A workbook's tags as one text, with `sheet:rows` and `sheet:formula` when it has them."""
    names, words = set(), []
    with zipfile.ZipFile(template) as package:
        for part in package.namelist():
            if part == "xl/workbook.xml":
                words += [sheet.get("name") for sheet in etree.fromstring(package.read(part), PARSER).iter(S + "sheet")]
            elif re.fullmatch(r"xl/(sharedStrings|worksheets/sheet\d+)\.xml", part):
                root = etree.fromstring(package.read(part), PARSER)
                words += [node.text or "" for node in root.iter(S + "t")]
                if root.find(f".//{S}f") is not None:
                    names.add("sheet:formula")
    text = "\n".join(TAG.findall("\n".join(words)))
    if re.search(r"\{% for ", text):
        names.add("sheet:rows")
    return text, names


def main(folder, invoice, page):
    folder, page = Path(folder), Path(page)
    titles = {"invoice": "Invoice"}
    templates = {"invoice": read(invoice)}
    for name in NAMES:
        titles[name] = importlib.import_module(name.replace("-", "_")).TITLE
        # What travels with a Word template: its partials, and the XML template of an e-invoice.
        beside = sorted(folder.glob(f"{name}.*.txt")) + sorted(folder.glob(f"{name}.xml"))
        templates[name] = read(folder / f"{name}.docx", beside)
    for name in WORKBOOKS:
        module = importlib.import_module(name.replace("-", "_"))
        titles[name] = module.TITLE
        templates[name] = read_workbook(folder / module.FILE)
    for name, title in PAGES.items():
        titles[name] = title
        templates[name] = "\n".join(TAG.findall((folder / f"{name}.html").read_text())), set()

    lines, unused = [], []
    for group, features in FEATURES.items():
        lines += ["", f"### {group}", "", "| What | Where to see it |", "|---|---|"]
        for label, link, test in features:
            users = [name for name, (text, names) in templates.items()
                     if (test in names if re.fullmatch(r"[a-z]+(:[a-z]+)?", test) else re.search(test, text, re.S))]
            if not users:
                unused.append(label)
            where = ", ".join(f"[{titles[name]}](/docs/gallery/{name}/)" for name in users)
            lines.append(f"| [{label.replace('|', chr(92) + '|')}]({link}) | {where} |")
    if unused:
        sys.exit("no gallery template uses: " + "; ".join(unused))

    text = page.read_text()
    start = text.index(HEADING)
    # The section runs to the next heading of its own level. Its opening
    # words, up to the first table's heading, are kept as they are.
    following = re.search(r"\n## ", text[start + len(HEADING):])
    end = start + len(HEADING) + following.start() if following else len(text)
    first = text.find("\n###", start, end)
    intro_end = first if first != -1 else end
    new = text[:intro_end].rstrip("\n") + "\n" + "\n".join(lines) + "\n" + text[end:]
    if new != text:
        page.write_text(new)
        print(f"{page.name}: table of features rewritten")
    count = sum(len(features) for features in FEATURES.values())
    print(f"{count} features, each used by at least one of {len(templates)} templates")


if __name__ == "__main__":
    main(*sys.argv[1:4])
