"""What the gallery's Word templates are built with.

Each template starts from a small package written here, with a handful of
named styles, so the file a reader downloads holds little besides its own
text: change the Normal style in Word and the whole document follows.
python-docx adds the paragraphs and tables.
"""
import io
import zipfile

from docx import Document
from docx.document import Document as DocumentType
from docx.enum.section import WD_ORIENT
from docx.enum.table import WD_CELL_VERTICAL_ALIGNMENT, WD_TABLE_ALIGNMENT
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.shared import Cm, Pt, RGBColor

LEFT = WD_ALIGN_PARAGRAPH.LEFT
RIGHT = WD_ALIGN_PARAGRAPH.RIGHT
CENTER = WD_ALIGN_PARAGRAPH.CENTER
JUSTIFY = WD_ALIGN_PARAGRAPH.JUSTIFY

INK = "142033"
SOFT = "556070"
RULE = "C5CCD6"
WASH = "F3F5F8"
WHITE = "FFFFFF"

SANS = "Liberation Sans"
SERIF = "Liberation Serif"

PAGES = {"A4": (21.0, 29.7), "A5": (14.8, 21.0)}
W = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
PKG = "http://schemas.openxmlformats.org/package/2006"
DOC = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml"
XML = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'

# The elements that follow w:pBdr in a paragraph's properties and w:pgBorders
# in a section's, so each goes where Word's schema wants it.
AFTER_PBDR = tuple(f"w:{n}" for n in (
    "shd", "tabs", "suppressAutoHyphens", "kinsoku", "wordWrap", "overflowPunct", "topLinePunct",
    "autoSpaceDE", "autoSpaceDN", "bidi", "adjustRightInd", "snapToGrid", "spacing", "ind",
    "contextualSpacing", "mirrorIndents", "suppressOverlap", "jc", "textDirection", "textAlignment",
    "textboxTightWrap", "outlineLvl", "divId", "cnfStyle", "rPr", "sectPr", "pPrChange"))
AFTER_PGBORDERS = tuple(f"w:{n}" for n in (
    "lnNumType", "pgNumType", "cols", "formProt", "vAlign", "noEndnote", "titlePg", "textDirection",
    "bidi", "rtlGutter", "docGrid", "printerSettings", "sectPrChange"))


def _style(kind, style_id, name, body="", based="Normal", flags="<w:qFormat/>"):
    parent = f'<w:basedOn w:val="{based}"/>' if based else ""
    follow = '<w:next w:val="Normal"/>' if kind == "paragraph" and based else ""
    return (f'<w:style w:type="{kind}" w:styleId="{style_id}"><w:name w:val="{name}"/>'
            f"{parent}{follow}{flags}{body}</w:style>")


def _styles(font, size):
    half = int(size * 2)

    def text(points, bold=False, color=None):
        return ("<w:rPr>" + ("<w:b/><w:bCs/>" if bold else "")
                + (f'<w:color w:val="{color}"/>' if color else "")
                + f'<w:sz w:val="{int(points * 2)}"/><w:szCs w:val="{int(points * 2)}"/></w:rPr>')

    hidden = '<w:uiPriority w:val="99"/><w:semiHidden/><w:unhideWhenUsed/>'
    margins = "".join(f'<w:{side} w:w="{w}" w:type="dxa"/>'
                      for side, w in (("top", 0), ("left", 108), ("bottom", 0), ("right", 108)))
    return XML + (
        f'<w:styles xmlns:w="{W}"><w:docDefaults><w:rPrDefault><w:rPr>'
        f'<w:rFonts w:ascii="{font}" w:hAnsi="{font}" w:eastAsia="{font}" w:cs="{font}"/>'
        f'<w:color w:val="{INK}"/><w:sz w:val="{half}"/><w:szCs w:val="{half}"/>'
        '<w:lang w:val="en-GB" w:eastAsia="en-GB" w:bidi="ar-SA"/></w:rPr></w:rPrDefault>'
        '<w:pPrDefault><w:pPr><w:spacing w:after="0" w:line="264" w:lineRule="auto"/></w:pPr></w:pPrDefault>'
        "</w:docDefaults>"
        '<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style>'
        '<w:style w:type="character" w:default="1" w:styleId="DefaultParagraphFont">'
        f'<w:name w:val="Default Paragraph Font"/><w:uiPriority w:val="1"/><w:semiHidden/><w:unhideWhenUsed/></w:style>'
        '<w:style w:type="table" w:default="1" w:styleId="TableNormal"><w:name w:val="Normal Table"/>'
        f'{hidden}<w:tblPr><w:tblInd w:w="0" w:type="dxa"/><w:tblCellMar>{margins}</w:tblCellMar></w:tblPr></w:style>'
        f'<w:style w:type="numbering" w:default="1" w:styleId="NoList"><w:name w:val="No List"/>{hidden}</w:style>'
        + _style("paragraph", "Title", "Title", text(size + 6, bold=True))
        + _style("paragraph", "Heading1", "heading 1",
                 '<w:pPr><w:keepNext/><w:spacing w:before="240" w:after="80"/><w:outlineLvl w:val="0"/></w:pPr>'
                 + text(size + 2, bold=True))
        + _style("paragraph", "Heading2", "heading 2",
                 '<w:pPr><w:keepNext/><w:spacing w:before="160" w:after="40"/><w:outlineLvl w:val="1"/></w:pPr>'
                 + text(size, bold=True))
        + _style("paragraph", "Label", "Label", text(size - 1.5, color=SOFT))
        + _style("paragraph", "Small", "Small", text(size - 1))
        + _style("paragraph", "Header", "header", "", flags='<w:uiPriority w:val="99"/><w:unhideWhenUsed/>')
        + _style("paragraph", "Footer", "footer", text(size - 2, color=SOFT),
                 flags='<w:uiPriority w:val="99"/><w:unhideWhenUsed/>')
        + "</w:styles>")


def _theme(font):
    """The colours and fonts Word offers in its pickers. A chart the service
    draws takes its series colours from the accents, in order."""
    colours = (("dk1", INK), ("lt1", WHITE), ("dk2", SOFT), ("lt2", WASH), ("accent1", "2F5D8A"),
               ("accent2", "C9963B"), ("accent3", "8A94A3"), ("accent4", "3E8E7E"), ("accent5", "7FA7D0"),
               ("accent6", "B4553E"), ("hlink", "1D4ED8"), ("folHlink", "6D28D9"))
    scheme = "".join(f'<a:{name}><a:srgbClr val="{value}"/></a:{name}>' for name, value in colours)
    faces = f'<a:latin typeface="{font}"/><a:ea typeface=""/><a:cs typeface=""/>'
    fill = '<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>'
    line = f'<a:ln w="9525" cap="flat" cmpd="sng" algn="ctr">{fill}<a:prstDash val="solid"/></a:ln>'
    effect = "<a:effectStyle><a:effectLst/></a:effectStyle>"
    return XML + (
        '<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Gallery">'
        f'<a:themeElements><a:clrScheme name="Gallery">{scheme}</a:clrScheme>'
        f'<a:fontScheme name="Gallery"><a:majorFont>{faces}</a:majorFont><a:minorFont>{faces}</a:minorFont>'
        f'</a:fontScheme><a:fmtScheme name="Gallery"><a:fillStyleLst>{fill * 3}</a:fillStyleLst>'
        f"<a:lnStyleLst>{line * 3}</a:lnStyleLst><a:effectStyleLst>{effect * 3}</a:effectStyleLst>"
        f"<a:bgFillStyleLst>{fill * 3}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>")


def _package(font, size, title):
    """An empty document: the parts Word needs and nothing else."""
    def rel(i, kind, target, base=DOC):
        return f'<Relationship Id="rId{i}" Type="{base}/{kind}" Target="{target}"/>'
    parts = {
        "[Content_Types].xml": XML + (
            f'<Types xmlns="{PKG}/content-types">'
            '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
            '<Default Extension="xml" ContentType="application/xml"/>'
            f'<Override PartName="/word/document.xml" ContentType="{TYPE}.document.main+xml"/>'
            f'<Override PartName="/word/styles.xml" ContentType="{TYPE}.styles+xml"/>'
            f'<Override PartName="/word/settings.xml" ContentType="{TYPE}.settings+xml"/>'
            '<Override PartName="/word/theme/theme1.xml" '
            'ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>'
            '<Override PartName="/docProps/core.xml" '
            'ContentType="application/vnd.openxmlformats-package.core-properties+xml"/></Types>'),
        "_rels/.rels": XML + (
            f'<Relationships xmlns="{PKG}/relationships">' + rel(1, "officeDocument", "word/document.xml")
            + rel(2, "metadata/core-properties", "docProps/core.xml", f"{PKG}/relationships") + "</Relationships>"),
        "word/_rels/document.xml.rels": XML + (
            f'<Relationships xmlns="{PKG}/relationships">' + rel(1, "styles", "styles.xml")
            + rel(2, "settings", "settings.xml") + rel(3, "theme", "theme/theme1.xml") + "</Relationships>"),
        "word/document.xml": XML + (
            f'<w:document xmlns:w="{W}" xmlns:r="{R}"><w:body><w:sectPr><w:pgSz w:w="11906" w:h="16838"/>'
            '<w:pgMar w:top="1247" w:right="1247" w:bottom="1134" w:left="1247" w:header="624" w:footer="624" '
            'w:gutter="0"/></w:sectPr></w:body></w:document>'),
        "word/styles.xml": _styles(font, size),
        "word/theme/theme1.xml": _theme(font),
        "word/settings.xml": XML + (
            f'<w:settings xmlns:w="{W}"><w:zoom w:percent="100"/><w:defaultTabStop w:val="720"/>'
            '<w:characterSpacingControl w:val="doNotCompress"/><w:compat><w:compatSetting '
            'w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="15"/>'
            "</w:compat></w:settings>"),
        "docProps/core.xml": XML + (
            f'<cp:coreProperties xmlns:cp="{PKG}/metadata/core-properties" '
            'xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" '
            'xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">'
            f"<dc:title>{title}</dc:title><dc:creator>rusticdoc</dc:creator>"
            '<dcterms:created xsi:type="dcterms:W3CDTF">2026-12-24T00:00:00Z</dcterms:created>'
            '<dcterms:modified xsi:type="dcterms:W3CDTF">2026-12-24T00:00:00Z</dcterms:modified>'
            "</cp:coreProperties>"),
    }
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for name, body in parts.items():
            z.writestr(name, body)
    out.seek(0)
    return out


def document(title, font=SANS, size=10, page="A4", landscape=False, margins=(2.2, 2.2, 2.0, 2.2)):
    """A new document. Margins are top, right, bottom and left, in centimetres."""
    doc = Document(_package(font, size, title))
    section = doc.sections[0]
    width, height = PAGES[page]
    if landscape:
        width, height = height, width
        section.orientation = WD_ORIENT.LANDSCAPE
    section.page_width, section.page_height = Cm(width), Cm(height)
    section.top_margin, section.right_margin, section.bottom_margin, section.left_margin = (Cm(m) for m in margins)
    doc.text_width = width - margins[1] - margins[3]
    return doc


def properties(doc, values):
    """Custom document properties, which Word lists under File > Properties >
    Custom. The service reads `lang`, `currency`, `timezone` and `t.<key>`
    from them, so a template's settings and translations stay off the page."""
    doc.custom_properties = {**getattr(doc, "custom_properties", {}), **values}


def _custom(values):
    escape = str.maketrans({"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;"})
    items = "".join(
        f'<property fmtid="{{D5CDD505-2E9C-101B-9397-08002B2CF9AE}}" pid="{pid}" name="{name.translate(escape)}">'
        f"<vt:lpwstr>{value.translate(escape)}</vt:lpwstr></property>"
        for pid, (name, value) in enumerate(values.items(), 2))
    return XML + ('<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" '
                  'xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes">'
                  f"{items}</Properties>")


def save(doc, path):
    """Writes the file with fixed times, so building it twice gives the same bytes."""
    raw = io.BytesIO()
    doc.save(raw)
    custom = getattr(doc, "custom_properties", None)
    with zipfile.ZipFile(raw) as src, zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as dst:
        def put(name, body):
            entry = zipfile.ZipInfo(name, date_time=(2026, 1, 1, 0, 0, 0))
            entry.compress_type = zipfile.ZIP_DEFLATED
            entry.external_attr = 0o644 << 16
            dst.writestr(entry, body)

        for item in src.infolist():
            body = src.read(item.filename)
            if custom and item.filename == "[Content_Types].xml":
                body = body.replace(b"</Types>", b'<Override PartName="/docProps/custom.xml" ContentType="application/'
                                    b'vnd.openxmlformats-officedocument.custom-properties+xml"/></Types>')
            if custom and item.filename == "_rels/.rels":
                body = body.replace(b"</Relationships>", f'<Relationship Id="rIdCustom" Type="{DOC}/custom-properties" '
                                    'Target="docProps/custom.xml"/></Relationships>'.encode())
            put(item.filename, body)
        if custom:
            put("docProps/custom.xml", _custom(custom))


def _write(par, text, size=None, bold=False, italic=False, color=None, font=None):
    run = par.add_run(text)
    if size:
        run.font.size = Pt(size)
    if bold:
        run.font.bold = True
    if italic:
        run.font.italic = True
    if color:
        run.font.color.rgb = RGBColor.from_string(color)
    if font:
        run.font.name = font
        run._element.rPr.rFonts.set(qn("w:eastAsia"), font)
    return run


def para(container, text="", *, style=None, size=None, bold=False, italic=False, color=None, font=None,
         align=None, before=0, after=0, indent=0, line=None, keep_next=False):
    """Adds a paragraph. `text` is a string, or a list of strings and
    (string, options) pairs for a paragraph with more than one look. A tag has
    to sit inside one of them: the service gives a tag the look of the run it
    starts in.

    A table cell, a header and a footer start with an empty paragraph, which
    the first call fills.
    """
    blank = container.paragraphs[0] if len(container.paragraphs) == 1 else None
    reuse = (blank is not None and not isinstance(container, DocumentType)
             and not blank.runs and not container.tables)
    par = blank if reuse else container.add_paragraph()
    if style:
        par.style = style
    fmt = par.paragraph_format
    if before:
        fmt.space_before = Pt(before)
    if after:
        fmt.space_after = Pt(after)
    if indent:
        fmt.left_indent = Cm(indent)
    if line:
        fmt.line_spacing = line
    if keep_next:
        fmt.keep_with_next = True
    if align is not None:
        par.alignment = align
    look = dict(size=size, bold=bold, italic=italic, color=color, font=font)
    for piece in ([text] if isinstance(text, str) else text):
        if isinstance(piece, str):
            if piece:
                _write(par, piece, **look)
        else:
            _write(par, piece[0], **{**look, **piece[1]})
    return par


def gap(container, points):
    """Empty space of an exact height."""
    par = container.add_paragraph()
    par.paragraph_format.line_spacing = Pt(points)
    return par


def rule(container, color=RULE, weight=6, before=0, after=0):
    """A horizontal line: an empty paragraph with a border under it."""
    par = gap(container, 2)
    fmt = par.paragraph_format
    fmt.space_before, fmt.space_after = Pt(before), Pt(after)
    borders = OxmlElement("w:pBdr")
    borders.append(_edge("bottom", weight, color))
    par._p.get_or_add_pPr().insert_element_before(borders, *AFTER_PBDR)
    return par


def field(par, code, **look):
    """A Word field such as PAGE or NUMPAGES, which Word and LibreOffice fill in."""
    def mark(kind):
        char = OxmlElement("w:fldChar")
        char.set(qn("w:fldCharType"), kind)
        _write(par, "", **look)._r.append(char)

    mark("begin")
    instruction = OxmlElement("w:instrText")
    instruction.set(qn("xml:space"), "preserve")
    instruction.text = f" {code} "
    _write(par, "", **look)._r.append(instruction)
    mark("separate")
    _write(par, "1", **look)
    mark("end")


def page_border(doc, color=INK, weight=12, kind="single", space=24):
    """A border round every page, measured from the page's edge."""
    borders = OxmlElement("w:pgBorders")
    borders.set(qn("w:offsetFrom"), "page")
    for side in ("top", "left", "bottom", "right"):
        edge = _edge(side, weight, color, kind)
        edge.set(qn("w:space"), str(space))
        borders.append(edge)
    doc.sections[0]._sectPr.insert_element_before(borders, *AFTER_PGBORDERS)


def _edge(side, weight, color, kind="single"):
    edge = OxmlElement(f"w:{side}")
    edge.set(qn("w:val"), kind)
    edge.set(qn("w:sz"), str(weight))
    edge.set(qn("w:space"), "0")
    edge.set(qn("w:color"), color)
    return edge


def cell(text="", **options):
    """A cell with its own options, for `Grid.row`: `span` merges it across
    columns, `inset=False` takes the space off its sides, and the rest are the
    options a row takes."""
    return {"text": text, **options}


class Grid:
    """A table with fixed column widths, in centimetres.

    `flush` puts the first column's text on the table's left edge and the last
    column's on its right, so a table with no fill lines up with the text
    around it. Leave it off for a table with filled cells. `full_width` makes
    the table as wide as the text, with the widths as its columns' shares.
    """

    def __init__(self, container, widths, flush=True, full_width=False):
        self.widths = widths
        self.flush = flush
        nested = hasattr(container, "_tc")
        if nested and len(container.paragraphs) == 1 and not container.paragraphs[0].runs and not container.tables:
            # A cell starts with an empty paragraph, which would sit above the table.
            container._tc.remove(container.paragraphs[0]._p)
        try:
            self.table = container.add_table(0, len(widths))
        except TypeError:  # headers and footers want the width
            self.table = container.add_table(0, len(widths), Cm(sum(widths)))
        self.table.autofit = False
        self.table.alignment = WD_TABLE_ALIGNMENT.LEFT
        width = self.table._tbl.tblPr.find(qn("w:tblW"))
        if full_width:
            # As wide as the text whatever its columns add up to, so the others
            # take up the room of a column that `drop("column")` removes.
            width.set(qn("w:w"), "5000")
            width.set(qn("w:type"), "pct")
        else:
            width.set(qn("w:w"), str(Cm(sum(widths)).twips))
            width.set(qn("w:type"), "dxa")
        for col, w in zip(self.table._tbl.tblGrid.findall(qn("w:gridCol")), widths):
            col.set(qn("w:w"), str(Cm(w).twips))
        if nested:
            # Word wants a paragraph after a table in a cell; keep it out of the way.
            container.paragraphs[-1].paragraph_format.line_spacing = Pt(1)

    def row(self, cells, *, align=None, top=None, bottom=None, fill=None, pad=(3, 3), valign="center",
            header=False, height=None, **look):
        """Adds a row and returns its cells.

        `cells` holds a string or a `cell(...)` for each column. `align` is one
        alignment for the row or one per column of the table: a merged cell
        takes its first column's. `top` and `bottom` are
        (weight in eighths of a point, colour) borders, `fill` a colour and
        `pad` the space above and below the text, in points. The rest is the
        look of the text, as in `para`.
        """
        tr = self.table.add_row()
        if header:
            tr._tr.get_or_add_trPr().append(OxmlElement("w:tblHeader"))
        tr._tr.get_or_add_trPr().append(OxmlElement("w:cantSplit"))
        if height:
            tr.height = Cm(height)
        made, col, slots = [], 0, tr.cells
        for spec in cells:
            spec = dict(spec) if isinstance(spec, dict) else {"text": spec}
            span = spec.pop("span", 1)
            text = spec.pop("text", "")
            tc = slots[col] if span == 1 else slots[col].merge(slots[col + span - 1])
            tc.width = Cm(sum(self.widths[col:col + span]))
            own = {**dict(top=top, bottom=bottom, fill=fill, pad=pad, valign=valign), **look, **spec}
            aligned = own.pop("align", align[col] if isinstance(align, (list, tuple)) else align)
            sides = (0 if self.flush and col == 0 else 108, 0 if self.flush and col + span == len(self.widths) else 108)
            if not own.pop("inset", True):
                sides = (0, 0)
            self._dress(tc, own.pop("top"), own.pop("bottom"), own.pop("fill"), own.pop("pad"), sides)
            tc.vertical_alignment = {"top": WD_CELL_VERTICAL_ALIGNMENT.TOP, "center": WD_CELL_VERTICAL_ALIGNMENT.CENTER,
                                     "bottom": WD_CELL_VERTICAL_ALIGNMENT.BOTTOM}[own.pop("valign")]
            if text is not None:
                para(tc, text, align=aligned, **own)
            made.append(tc)
            col += span
        return made

    @staticmethod
    def _dress(tc, top, bottom, fill, pad, sides):
        props = tc._tc.get_or_add_tcPr()
        if top or bottom:
            box = OxmlElement("w:tcBorders")
            for side, edge in (("top", top), ("bottom", bottom)):
                if edge:
                    box.append(_edge(side, *edge))
            props.append(box)
        if fill:
            shade = OxmlElement("w:shd")
            shade.set(qn("w:val"), "clear")
            shade.set(qn("w:color"), "auto")
            shade.set(qn("w:fill"), fill)
            props.append(shade)
        margins = OxmlElement("w:tcMar")
        for side, width in (("top", pad[0] * 20), ("left", sides[0]), ("bottom", pad[1] * 20), ("right", sides[1])):
            el = OxmlElement(f"w:{side}")
            el.set(qn("w:w"), str(int(width)))
            el.set(qn("w:type"), "dxa")
            margins.append(el)
        props.append(margins)


def pairs(container, rows, widths, size=None, pad=(1.5, 1.5)):
    """Labels with their values, one pair to a row."""
    grid = Grid(container, widths)
    for label, value in rows:
        left, right = grid.row([None, None], pad=pad, valign="top")
        para(left, label, style="Label")
        para(right, value, size=size)
    return grid


def sign_here(container, people, widths, space=34):
    """A line to sign on for each person, with what to write under it."""
    grid = Grid(container, widths)
    grid.row([None] * len(widths), pad=(space, 0))
    cells = []
    for i, person in enumerate(people):
        cells.append(cell(person, style="Label", top=(4, INK), pad=(3, 0), inset=False))
        if i < len(people) - 1:
            cells.append(None)
    grid.row(cells, valign="top")
    return grid
