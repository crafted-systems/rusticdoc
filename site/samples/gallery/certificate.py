"""A course certificate on a landscape page, with a seal and a QR code that leads to its record."""
from kit import CENTER, INK, SERIF, SOFT, Grid, cell, document, gap, page_border, para

TITLE = "Certificate"
GOLD = "A8894A"


def build():
    doc = document(TITLE, font=SERIF, size=12, landscape=True, margins=(1.9, 3.2, 1.6, 3.2))
    page_border(doc, color=GOLD, weight=18, kind="double", space=22)

    # The seal is an SVG in the data. It stays a vector drawing in the PDF.
    para(doc, '{{ issuer.seal | image(width=58, alt=issuer.name ~ " seal") }}', align=CENTER, before=6)
    para(doc, "{{ issuer.name | upper }}", size=12, bold=True, color=GOLD, align=CENTER, before=8)
    para(doc, "Certificate of Completion", size=36, align=CENTER, before=12)
    para(doc, "This certifies that", size=13, italic=True, color=SOFT, align=CENTER, before=16)
    # The name the person goes by, when the record has one.
    para(doc, "{{ recipient.preferred_name or recipient.name }}", size=30, bold=True, align=CENTER, before=6)
    para(doc, "has completed the course", size=13, italic=True, color=SOFT, align=CENTER, before=8)
    para(doc, "{{ course.name }}", size=19, bold=True, align=CENTER, before=6)
    # The length is an ISO 8601 duration, the weeks are counted between two
    # dates, and the day is spelled out as certificates do.
    para(doc, '{{ course.length | duration("hours") | int }} hours of instruction at {{ course.level | lower }} '
              'level over {{ completed | date_diff(started, "weeks") }} weeks, completed on the '
              '{{ completed | date("%d") | int | words(ordinal=true) }} day of {{ completed | date("%B %Y") }}.',
         align=CENTER, before=10)
    # The mark is the mean of the modules, and it decides the wording.
    para(doc, '{% set mark = course.modules | avg(attribute="score") | round | int %}'
              "Assessed in {{ course.modules | length | words }} modules: "
              "{% for module in course.modules %}{{ module.name }}"
              '{{ "." if loop.last else " and " if loop.revindex == 2 else ", " }}{% endfor %} '
              "Overall mark {{ mark }}%"
              "{% if mark >= 85 %}, with distinction{% elif mark >= 70 %}, with merit{% endif %}; "
              'module marks from {{ course.modules | map(attribute="score") | min }}% to '
              '{{ course.modules | map(attribute="score") | max }}%.',
         size=10.5, color=SOFT, align=CENTER, before=6)

    gap(doc, 14)
    foot = Grid(doc, (7.4, 0.7, 7.1, 0.7, 7.4))
    # The code takes the seal in its middle and the page's colours.
    foot.row([None, None,
              cell('{{ verify_url | barcode("qr", size=78, style="rounded", eye="rounded", color="#3A3222", '
                   'logo=issuer.seal, alt="Check this certificate") }}', align=CENTER), None, None],
             valign="bottom", pad=(0, 4))
    line = dict(top=(6, INK), inset=False, align=CENTER, bold=True, valign="top", pad=(5, 0))
    one, _, middle, _, two = foot.row([
        cell("{{ signatories[0].name }}", **line), None,
        cell("Certificate {{ certificate_id }}", align=CENTER, size=10, color=SOFT, valign="top", pad=(5, 0)), None,
        cell("{{ signatories[-1].name }}", **line)])
    para(one, "{{ signatories[0].title }}", size=10, color=SOFT, align=CENTER)
    para(two, "{{ signatories[-1].title }}", size=10, color=SOFT, align=CENTER)
    para(middle, "Scan to check it with {{ issuer.name }}", size=9, color=SOFT, align=CENTER)
    return doc
