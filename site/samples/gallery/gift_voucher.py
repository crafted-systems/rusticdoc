"""A gift voucher on a landscape A5 page, set in two fonts that come with the request."""
from kit import CENTER, RIGHT, SOFT, Grid, cell, document, gap, page_border, para, rule

TITLE = "Gift voucher"
# Neither family is in the service's image. gift-voucher.fonts.zip holds both,
# and goes with the request as its font library.
DISPLAY = "DM Serif Display"
TEXT = "Titillium Web"
GREEN = "1F4D3A"
CLAY = "B4553E"


def build():
    doc = document(TITLE, font=TEXT, size=10.5, page="A5", landscape=True, margins=(1.5, 1.9, 1.2, 1.9))
    page_border(doc, color=GREEN, weight=12, kind="double", space=18)

    head = Grid(doc, (11.2, 6.0))
    head.row([cell("{{ shop.name }}", font=DISPLAY, size=20, color=GREEN),
              cell("GIFT VOUCHER", align=RIGHT, bold=True, size=9, color=CLAY)], valign="bottom", pad=(0, 0))
    rule(doc, color=GREEN, weight=6, before=5, after=0)

    para(doc, "A gift for", style="Label", align=CENTER, before=14)
    para(doc, "{{ recipient.name }}", font=DISPLAY, size=26, align=CENTER, before=2)
    para(doc, "{{ currency }} {{ value | number(0) }}", font=DISPLAY, size=44, color=CLAY, align=CENTER, before=4)
    # The message is optional. Without one, its paragraph goes with it.
    para(doc, '{% if message is not empty %}“{{ message }}”{% else %}{{ drop("paragraph") }}{% endif %}',
         font=DISPLAY, italic=True, size=13, color=GREEN, align=CENTER, before=6)
    para(doc, "With best wishes from {{ from }}", align=CENTER, before=6)

    gap(doc, 12)
    foot = Grid(doc, (4.6, 4.2, 5.4, 3.0))
    label = dict(style="Label")
    code, issued, until, qr = foot.row([None, None, None, None], valign="bottom", pad=(0, 0))
    para(code, "Voucher code", **label)
    # Twelve characters, printed in fours so they are easy to read out.
    para(code, "{{ code[:4] }} {{ code[4:8] }} {{ code[8:] }}", bold=True, size=12)
    para(issued, "Issued", **label)
    para(issued, '{{ issued | date("%d %B %Y") }}', bold=True, size=12)
    para(until, "Valid until", **label)
    para(until, '{{ issued | date_add(valid_months, "months") | date("%d %B %Y") }}', bold=True, size=12)
    para(qr, '{{ redeem_url | barcode("qr", size=62, color="#1F4D3A", alt="Redeem this voucher online") }}',
         align=RIGHT)

    rule(doc, color=GREEN, weight=4, before=6, after=4)
    para(doc, "Redeem it in the shop at {{ shop.address }}, or scan the code. It can be spent in parts until it "
              "runs out, on books and at the café, and can't be exchanged for cash. {{ shop.phone }} · {{ shop.web }}",
         size=8, color=SOFT, align=CENTER)
    return doc
