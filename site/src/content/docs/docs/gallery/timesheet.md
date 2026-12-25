---
title: Timesheet template in Excel
seoTitle: "Excel timesheet template: a workbook in, a workbook out"
description: A weekly timesheet as an Excel template. The result is an Excel workbook too, with a row for each person, a column for each day, a sheet for each person and formulas that still work.
sidebar:
  order: 18
  label: Timesheet (Excel)
---

A week of hours for a client, from a design studio in England. The template is an Excel workbook and so is the result: with no `steps`, a template comes back filled in its own format. Whoever receives it can sort it, add to it and check the sums, because the totals are formulas and the dates are real dates.

The first sheet has a row for each person and a column for each day. After it comes one sheet for each person, named after them, with their entries for the week.

![The first sheet of a timesheet: four people with their rate, hours and amount, and a column of hours for each of five days](../../../../assets/gallery/timesheet.png)

The picture is the first sheet printed to PDF. The result itself is the workbook.

## Download

- [timesheet.xlsx](/samples/gallery/timesheet.xlsx), the Excel template
- [timesheet.json](/samples/gallery/timesheet.json), the data that fills it
- [timesheet.filled.xlsx](/samples/gallery/timesheet.filled.xlsx), the workbook rusticdoc makes of them
- [timesheet.pdf](/samples/gallery/timesheet.pdf), the same workbook as a PDF, a page for each sheet

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/timesheet.xlsx
curl -O https://rusticdoc.com/samples/gallery/timesheet.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@timesheet.xlsx -F "data=<timesheet.json" \
  -o week-47.xlsx
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@timesheet.xlsx -F "data=<timesheet.json" \
  http://localhost:9027/v1/render -D headers.txt -o week-47.xlsx
grep -i "^content-type" headers.txt
unzip -p week-47.xlsx xl/workbook.xml | grep -o '<sheet [^>]*name="[^"]*"' | grep -o 'name="[^"]*"'
```

The answer's type is that of an Excel workbook, and the last line lists its sheets:

```text
name="Week"
name="Priya Nair"
name="Tomasz Zielinski"
name="Amara Okafor"
name="Leo Hartmann"
```

Add `-F steps=convert` for a PDF of the same workbook.

## What the template uses

These are the contents of cells, copied from the template. A tag fills the cell it is in, and a loop's opening and closing tags sit in the first and last cell of what it repeats.

```text wrap
{% for person in people %}{{ person.name }}    …    {% endfor %}
```

The loop opens in column A and closes in a cell at the end of the same row, so the [row repeats](/docs/templates/office/#xlsx) once for each person. Rows below it move down.

```text wrap
{% col for day in days %}{{ day | date("%a %d") }}{% endcol %}
```

One cell in the heading row, repeated to the right [for each day](/docs/templates/office/#repeating-columns): `Mon 16`, `Tue 17` and so on. Send seven days and the sheet has seven columns.

```text wrap
{% col for day in days %}{{ person.entries | selectattr("day", "eq", day) | sum(attribute="hours") }}{% endcol %}
```

The cell under it, in the row that repeats. For each day it adds up the person's entries of that day, so the row loop and the column loop together make the grid. A person can have two entries on one day or none.

```text wrap
=SUM(F6:F6)
```

The hours of the week, as a formula over the one day cell the template has. When the column repeats, the range grows with it, and the result holds `=SUM(F6:J6)`. The total under the rows grows the same way, from `=SUM(D6:D6)` to `=SUM(D6:D9)`.

```text wrap
{{ person.rate }}
```

A cell that holds one tag and nothing else becomes a number when the value is one. The amount beside it is `=C6*D6`, and the cell's own number format prints it as `2,006.00`.

```text wrap
{{ week_start | excel_date }}
```

[`excel_date`](/docs/templates/filters/#excel_date) turns the date into the number a spreadsheet stores, and the cell's date format shows it as `16 November 2026`. Without the filter the cell would hold text, which doesn't sort or filter as a date.

```text wrap
{% sheet for person in people %}{{ person.name }}
```

In cell A1 of the second sheet. The [whole sheet is copied](/docs/templates/office/#repeating-a-sheet) for each person. The sheet's name in the template is `{{ person.name }}`, so each copy is named after its person.

```text wrap
{% for entry in person.entries | sort(attribute="day") %}{{ entry.day | excel_date }}
```

On each person's sheet, a row for each entry in date order, with its own `=SUM(C5:C5)` under the hours.

```text wrap
{% if note is not empty %}{{ note }}{% endif %}
```

A note under the table, when the data has one.

## Make it yours

- Open the template in Excel or LibreOffice Calc and change fonts, colours, widths and number formats as in any workbook. The filled cells keep the format of the cell that held the tag.
- A day with no hours is an empty cell because of the cell's number format, `0.0;-0.0;`, whose third part says what a zero shows. The value is still `0`, so the sums work.
- A column loop adds cells, not column widths. The template sets the width of seven day columns, so a full week fits.
- Excel works the formulas out when it opens the workbook. A program that reads the file without calculating sees the formulas, not their results.
- [XLSX templates](/docs/templates/office/#xlsx) lists what tags can do in a workbook, and [Excel reports](/docs/use-cases/excel-reports/) has more examples.
