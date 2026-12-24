"""A payment receipt on A5, paid by M-PESA, card or cash."""
from kit import INK, RIGHT, RULE, SOFT, WASH, Grid, cell, document, gap, para, rule

TITLE = "Receipt"
METHODS = '{"mpesa": "M-PESA", "card": "card", "cash": "cash"}'


def build():
    doc = document(TITLE, page="A5", margins=(1.5, 1.5, 1.4, 1.5))

    head = Grid(doc, (7.0, 4.8))
    left, right = head.row(["{{ seller.name }}", cell("RECEIPT", align=RIGHT, color=SOFT)],
                           size=13, bold=True, valign="top", pad=(0, 0))
    para(left, "{{ seller.address }}", style="Label", before=2)
    para(left, "{{ seller.phone }} · KRA PIN {{ seller.kra_pin }}", style="Label")
    # The number is kept as a number and printed six digits wide.
    para(right, '{{ "RCT-" ~ number | pad_left(6, "0") }}', bold=True, align=RIGHT, before=2)
    # The time is stored in UTC and printed in Nairobi time. The settings tag
    # shares its line with the date, so it leaves no empty paragraph behind.
    para(right, '{% settings timezone="Africa/Nairobi" %}{{ paid_at | date("%d %B %Y, %H:%M") }}',
         style="Label", align=RIGHT)

    rule(doc, color=INK, weight=8, before=8, after=10)
    para(doc, "{# The total is added up as the rows print, so it starts at nothing here. #}"
              "{% set sum = namespace(total=0, pieces=0) %}Received from", style="Label")
    para(doc, "{{ customer.name | upper }}", bold=True)
    para(doc, '{{ customer.phone }} · KRA PIN {{ customer.kra_pin | default("not given") }}', style="Small", after=12)

    items = Grid(doc, (5.6, 1.1, 2.4, 2.7))
    ends = (None, RIGHT, RIGHT, RIGHT)
    items.row(["Item", "Qty", "Price", "Amount"], style="Label", align=ends, bottom=(6, INK))
    items.row(["{% for item in items %}{{ item.name | truncate(38) }}", "{{ item.qty }}",
               "{{ item.price | number(2) }}",
               "{% set sum.total = sum.total + item.qty * item.price %}{% set sum.pieces = sum.pieces + item.qty %}"
               "{{ (item.qty * item.price) | number(2) }}{% endfor %}"], size=9, align=ends, bottom=(2, RULE))
    # Prices include VAT, so the net amount is worked back from the total.
    items.row([cell("{% set net = (sum.total / (1 + vat_percent / 100)) | round(2) %}Subtotal", span=3),
               "{{ net | number(2) }}"], size=9, align=ends, pad=(6, 1))
    items.row([cell("VAT {{ vat_percent }}%", span=3), "{{ (sum.total - net) | number(2) }}"], size=9, align=ends,
              pad=(1, 5))
    items.row([cell("Total paid", span=2), cell("{{ sum.total | currency(currency) }}", span=2, align=RIGHT)],
              size=11, bold=True, align=ends, top=(6, INK), pad=(5, 5))

    gap(doc, 10)
    paid = Grid(doc, (8.6, 3.2), flush=False)
    how, code = paid.row(["Paid by " + "{{ " + METHODS + '[payment.method] | default("other means") }}', None],
                         bold=True, fill=WASH, valign="center", pad=(8, 8))
    para(how, '{% if payment.method == "mpesa" %}Transaction {{ payment.reference }}, till {{ payment.till }}'
              '{% elif payment.method == "card" %}Card ending {{ payment.last4 }}, approval {{ payment.reference }}'
              "{% else %}Received with thanks{% endif %}", style="Small", before=2)
    para(how, '{{ sum.total | words(currency="DOLLAR") | replace("dollar", "shilling") | capitalize }} only.',
         style="Label", before=4)
    para(code, '{{ verify_url | barcode("qr", size=74, alt="Check this receipt online") }}', align=RIGHT)

    gap(doc, 10)
    para(doc, '{{ items | length }} {{ "line" if items | length == 1 else "lines" }}, {{ sum.pieces }} pieces. '
              "Served by {{ served_by }}. Goods can be exchanged within {{ exchange_days }} days with this receipt, "
              'until {{ paid_at | date_add(exchange_days) | date("%d %B %Y") }}.', style="Label")
    para(doc, "Scan the code to check this receipt.", style="Label")
    return doc
