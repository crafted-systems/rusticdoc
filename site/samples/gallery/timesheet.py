"""A weekly timesheet as an Excel workbook: a summary with a column for each
day, and a sheet for each person. The result is a workbook too, with its
formulas, so the reader can go on working in it."""
import io
import re
import zipfile
from datetime import datetime

from openpyxl import Workbook
from openpyxl.styles import Alignment, Border, Font, PatternFill, Side
from openpyxl.writer.theme import theme_xml

TITLE = "Timesheet"
FILE = "timesheet.xlsx"

FACE = "Liberation Sans"
INK, SOFT, RULE, WASH = "142033", "556070", "C5CCD6", "F3F5F8"
HOURS, MONEY, DAY = "0.0", "#,##0.00", "ddd d mmm"
# A day with no hours stays empty: the third part of a format is what a zero shows.
HOURS_OR_NOTHING = "0.0;-0.0;"


def font(size=10, bold=False, color=INK):
    return Font(name=FACE, size=size, bold=bold, color=color)


def put(sheet, ref, value, *, size=10, bold=False, color=INK, align=None, fmt=None, fill=None, line=None):
    cell = sheet[ref]
    cell.value = value
    cell.font = font(size, bold, color)
    if align:
        cell.alignment = Alignment(horizontal=align, vertical="center")
    if fmt:
        cell.number_format = fmt
    if fill:
        cell.fill = PatternFill("solid", start_color=fill)
    if line:
        cell.border = Border(**{line: Side(style="thin", color=INK if line == "bottom" else RULE)})
    return cell


def summary(sheet):
    sheet.title = "Week"
    widths = {"A": 24, "B": 20, "C": 10, "D": 10, "E": 13}
    for column in "FGHIJKL":            # room for a week of days: a column loop doesn't widen columns
        widths[column] = 11
    for column, width in widths.items():
        sheet.column_dimensions[column].width = width

    put(sheet, "A1", "{{ company }}", size=14, bold=True)
    put(sheet, "A2", 'Timesheet for {{ client }}, week {{ week_start | date("%V") }}', color=SOFT)
    put(sheet, "A3", "Week starting", color=SOFT)
    # A cell that holds one tag becomes a number, and the cell's format shows it as a date.
    put(sheet, "B3", "{{ week_start | excel_date }}", fmt="d mmmm yyyy", align="left")

    head = dict(size=9, bold=True, color=SOFT, line="bottom")
    put(sheet, "A5", "Name", **head)
    put(sheet, "B5", "Role", **head)
    put(sheet, "C5", "Rate", align="right", **head)
    put(sheet, "D5", "Hours", align="right", **head)
    put(sheet, "E5", "Amount", align="right", **head)
    # One cell, repeated to the right for each day.
    put(sheet, "F5", '{% col for day in days %}{{ day | date("%a %d") }}{% endcol %}', align="right", **head)

    put(sheet, "A6", "{% for person in people %}{{ person.name }}")
    put(sheet, "B6", "{{ person.role }}", color=SOFT)
    put(sheet, "C6", "{{ person.rate }}", fmt=MONEY)
    # The sum covers one day here, and every day once the column has repeated.
    put(sheet, "D6", "=SUM(F6:F6)", fmt=HOURS)
    put(sheet, "E6", "=C6*D6", fmt=MONEY)
    put(sheet, "F6", '{% col for day in days %}{{ person.entries | selectattr("day", "eq", day) '
                     '| sum(attribute="hours") }}{% endcol %}', fmt=HOURS_OR_NOTHING)
    put(sheet, "M6", "{% endfor %}")

    for column in "ABC":
        put(sheet, f"{column}7", "Total" if column == "A" else None, bold=True, line="top")
    put(sheet, "D7", "=SUM(D6:D6)", bold=True, fmt=HOURS, line="top")
    put(sheet, "E7", "=SUM(E6:E6)", bold=True, fmt=MONEY, line="top")
    put(sheet, "A9", "{% if note is not empty %}{{ note }}{% endif %}", size=9, color=SOFT)

    sheet.freeze_panes = "A6"
    sheet.page_setup.orientation = "landscape"
    sheet.page_setup.paperSize = sheet.PAPERSIZE_A4
    sheet.page_setup.fitToWidth, sheet.page_setup.fitToHeight = 1, 0
    sheet.sheet_properties.pageSetUpPr.fitToPage = True
    sheet.print_options.horizontalCentered = True


def person(sheet):
    # The sheet is copied for each person, and each copy takes the person's name.
    sheet.title = "{{ person.name }}"
    for column, width in {"A": 14, "B": 26, "C": 9, "D": 46}.items():
        sheet.column_dimensions[column].width = width
    put(sheet, "A1", "{% sheet for person in people %}{{ person.name }}", size=14, bold=True)
    put(sheet, "A2", "{{ person.role }}, {{ currency }} {{ person.rate }} an hour", color=SOFT)

    head = dict(size=9, bold=True, color=SOFT, line="bottom")
    put(sheet, "A4", "Day", **head)
    put(sheet, "B4", "Project", **head)
    put(sheet, "C4", "Hours", align="right", **head)
    put(sheet, "D4", "Work done", **head)
    put(sheet, "A5", '{% for entry in person.entries | sort(attribute="day") %}{{ entry.day | excel_date }}',
        fmt=DAY, align="left")
    put(sheet, "B5", "{{ entry.project }}")
    put(sheet, "C5", "{{ entry.hours }}", fmt=HOURS)
    put(sheet, "D5", "{{ entry.note }}", color=SOFT)
    put(sheet, "E5", "{% endfor %}")
    put(sheet, "A6", "Total", bold=True, line="top")
    put(sheet, "B6", None, line="top")
    put(sheet, "C6", "=SUM(C5:C5)", bold=True, fmt=HOURS, line="top")
    put(sheet, "D6", None, line="top")
    sheet.freeze_panes = "A5"
    sheet.page_setup.paperSize = sheet.PAPERSIZE_A4
    sheet.page_setup.fitToWidth, sheet.page_setup.fitToHeight = 1, 0
    sheet.sheet_properties.pageSetUpPr.fitToPage = True


def write(path):
    """Writes the workbook with fixed times, so building it twice gives the same bytes."""
    book = Workbook()
    book._named_styles["Normal"].font = font()
    # The theme names the fonts Excel offers first. One the service has keeps validation quiet.
    book.loaded_theme = theme_xml.replace("Calibri", FACE).replace("Cambria", FACE)
    summary(book.active)
    person(book.create_sheet())
    stamp = datetime(2026, 1, 1)
    book.properties.creator = "rusticdoc gallery"
    book.properties.created = book.properties.modified = stamp
    raw = io.BytesIO()
    book.save(raw)
    with zipfile.ZipFile(raw) as src, zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as dst:
        for item in src.infolist():
            body = src.read(item.filename)
            if item.filename == "xl/styles.xml":
                # The first font is the workbook's default, which openpyxl always writes as Calibri.
                body = body.replace(b'<name val="Calibri"/><family val="2"/><color theme="1"/><sz val="11"/>'
                                    b'<scheme val="minor"/>',
                                    f'<name val="{FACE}"/><family val="2"/><color theme="1"/><sz val="10"/>'.encode())
            if item.filename == "docProps/core.xml":
                # openpyxl stamps the time of saving, whatever the properties say.
                body = re.sub(rb"(<dcterms:modified[^>]*>)[^<]+", rb"\g<1>2026-01-01T00:00:00Z", body)
            entry = zipfile.ZipInfo(item.filename, date_time=(2026, 1, 1, 0, 0, 0))
            entry.compress_type = zipfile.ZIP_DEFLATED
            entry.external_attr = 0o644 << 16
            dst.writestr(entry, body)
