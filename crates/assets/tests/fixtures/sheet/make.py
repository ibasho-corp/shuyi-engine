"""Makes the workbook fixtures beside this file (ticket 3852), from nothing.

`items.*` holds the shop of `tests/it/tables.rs` (its formula cell caches
500), `rows.*` the golden table's two rows. Run: python make.py
"""

import pathlib
import zipfile

HERE = pathlib.Path(__file__).parent
ODS_MIME = "application/vnd.oasis.opendocument.spreadsheet"
MAIN = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
PACKAGE = "http://schemas.openxmlformats.org/package/2006/relationships"


class Formula:
    def __init__(self, text, cached):
        self.text, self.cached = text, cached


ITEMS = [
    ["name", "price", "rare", "slot", "note"],
    ["sword", 30, False, "Hand", None],
    ["crown", Formula("B2*16+20", 500), True, "Head", "the king's"],
]
ROWS = [["row"], [1], [2]]


def save(name, parts):
    with zipfile.ZipFile(HERE / name, "w") as z:
        for path, text in parts:
            info = zipfile.ZipInfo(path, (1980, 1, 1, 0, 0, 0))
            stored = path == "mimetype"
            info.compress_type = zipfile.ZIP_STORED if stored else zipfile.ZIP_DEFLATED
            z.writestr(info, text)


def esc(text):
    return text.replace("&", "&amp;").replace("<", "&lt;").replace('"', "&quot;")


def xlsx(name, rows):
    strings = []

    def cell(ref, value):
        if value is None:
            return ""
        if isinstance(value, Formula):
            return f'<c r="{ref}"><f>{value.text}</f><v>{value.cached}</v></c>'
        if isinstance(value, bool):
            return f'<c r="{ref}" t="b"><v>{int(value)}</v></c>'
        if isinstance(value, str):
            strings.append(value)
            return f'<c r="{ref}" t="s"><v>{len(strings) - 1}</v></c>'
        return f'<c r="{ref}"><v>{value}</v></c>'

    data = "".join(
        f'<row r="{r}">'
        + "".join(cell(f"{chr(65 + c)}{r}", v) for c, v in enumerate(row))
        + "</row>"
        for r, row in enumerate(rows, 1)
    )
    sheet = f'<worksheet xmlns="{MAIN}"><sheetData>{data}</sheetData></worksheet>'
    shared = "".join(f"<si><t>{esc(s)}</t></si>" for s in strings)
    save(
        name,
        [
            (
                "_rels/.rels",
                f'<Relationships xmlns="{PACKAGE}"><Relationship Id="rId1" '
                f'Type="{REL}/officeDocument" Target="xl/workbook.xml"/></Relationships>',
            ),
            (
                "xl/workbook.xml",
                f'<workbook xmlns="{MAIN}" xmlns:r="{REL}"><sheets>'
                '<sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>',
            ),
            (
                "xl/_rels/workbook.xml.rels",
                f'<Relationships xmlns="{PACKAGE}">'
                f'<Relationship Id="rId1" Type="{REL}/worksheet" Target="worksheets/sheet1.xml"/>'
                f'<Relationship Id="rId2" Type="{REL}/sharedStrings" Target="sharedStrings.xml"/>'
                "</Relationships>",
            ),
            ("xl/sharedStrings.xml", f'<sst xmlns="{MAIN}">{shared}</sst>'),
            ("xl/worksheets/sheet1.xml", sheet),
        ],
    )


def ods(name, rows):
    def cell(value):
        if value is None:
            return "<table:table-cell/>"
        if isinstance(value, Formula):
            return (
                f'<table:table-cell table:formula="of:={value.text}" office:value-type="float" '
                f'office:value="{value.cached}"><text:p>{value.cached}</text:p></table:table-cell>'
            )
        if isinstance(value, bool):
            word = "true" if value else "false"
            return (
                f'<table:table-cell office:value-type="boolean" office:boolean-value="{word}">'
                f"<text:p>{word.upper()}</text:p></table:table-cell>"
            )
        if isinstance(value, str):
            return f'<table:table-cell office:value-type="string"><text:p>{esc(value)}</text:p></table:table-cell>'
        return f'<table:table-cell office:value-type="float" office:value="{value}"><text:p>{value}</text:p></table:table-cell>'

    # The trailing repeats are what LibreOffice writes to fill its grid.
    data = "".join(
        "<table:table-row>"
        + "".join(cell(v) for v in row)
        + '<table:table-cell table:number-columns-repeated="16379"/></table:table-row>'
        for row in rows
    )
    data += (
        '<table:table-row table:number-rows-repeated="1048573">'
        '<table:table-cell table:number-columns-repeated="16384"/></table:table-row>'
    )
    ns = "urn:oasis:names:tc:opendocument:xmlns"
    content = (
        f'<office:document-content xmlns:office="{ns}:office:1.0" xmlns:table="{ns}:table:1.0" '
        f'xmlns:text="{ns}:text:1.0"><office:body><office:spreadsheet>'
        f'<table:table table:name="Sheet1">{data}</table:table>'
        "</office:spreadsheet></office:body></office:document-content>"
    )
    manifest = (
        f'<manifest:manifest xmlns:manifest="{ns}:manifest:1.0">'
        f'<manifest:file-entry manifest:full-path="/" manifest:media-type="{ODS_MIME}"/>'
        "</manifest:manifest>"
    )
    save(
        name,
        [("mimetype", ODS_MIME), ("META-INF/manifest.xml", manifest), ("content.xml", content)],
    )


xlsx("items.xlsx", ITEMS)
ods("items.ods", ITEMS)
xlsx("rows.xlsx", ROWS)
ods("rows.ods", ROWS)
