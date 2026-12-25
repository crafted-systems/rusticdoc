"""The page the gallery's e-invoices share: the invoice people read.

The data is the same for every one of them, and the XML template beside each
is filled from it too, so the page and the XML can't disagree. Only the words
change: each invoice is in its seller's language.
"""
from docx.shared import Pt

from kit import INK, RIGHT, RULE, SOFT, WASH, Grid, cell, document, gap, para, rule

# The totals the XML templates work out, worked out the same way: each line is
# rounded to cents, the lines are added, and the tax is rounded once.
TOTALS = ("{% set sum = namespace(net=0) %}"
          "{% for item in items %}{% set sum.net = sum.net + (item.qty * item.price) | round(2) %}{% endfor %}"
          "{% set tax = (sum.net * vat_rate / 100) | round(2) %}")


def layout(title, words, lang, day, mentions=False):
    """`words` holds the labels, `lang` decides how numbers and money print,
    and `day` is the date format. `mentions` prints the legal texts the data
    carries, which the XML holds too."""
    doc = document(title, margins=(2.0, 2.2, 1.8, 2.2))

    def date(name):
        return '{{ %s | date("%s") }}' % (name, day)

    head = Grid(doc, (10.0, 6.6))
    left, right = head.row([None, None], valign="top", pad=(0, 0))
    para(left, "{{ seller.name }}", size=14, bold=True)
    para(left, "{{ seller.street }}, {{ seller.postcode }} {{ seller.city }}", style="Label", before=2)
    para(left, words["vat_id"] + " {{ seller.vat_id }}"
         + (" · " + words["legal_id"] + " {{ seller.legal_id }}" if "legal_id" in words else ""), style="Label")
    para(right, words["invoice"].upper(), size=18, color=SOFT, align=RIGHT)
    # The settings tag shares its line with the number, so it leaves no empty paragraph.
    para(right, '{% settings lang="' + lang + '" currency="EUR" %}{{ number }}', bold=True, size=12, align=RIGHT)
    rule(doc, color=INK, weight=8, before=10, after=12)

    meta = Grid(doc, (8.6, 3.6, 4.4))
    who, labels, values = meta.row([None, None, None], valign="top", pad=(0, 0))
    para(who, words["bill_to"], style="Label")
    para(who, "{{ customer.name }}", bold=True, before=1)
    para(who, "{{ customer.street }}")
    para(who, "{{ customer.postcode }} {{ customer.city }}")
    para(who, "{% if customer.vat_id is defined %}" + words["vat_id"]
         + ' {{ customer.vat_id }}{% else %}{{ drop("paragraph") }}{% endif %}', style="Label", before=2)
    for label, value in ((words["issued"], date("issued")), (words["delivered"], date("delivered")),
                         (words["due"], date("due")), (words["reference"], "{{ buyer_reference }}"),
                         (words["order"], "{{ order_reference }}")):
        # One exact line height for both columns, so each label stays beside its value.
        para(labels, label, style="Label", line=Pt(14))
        para(values, value, size=9, align=RIGHT, line=Pt(14))

    gap(doc, 14)
    para(doc, TOTALS, size=1)
    items = Grid(doc, (8.6, 1.6, 3.0, 3.4))
    ends = (None, RIGHT, RIGHT, RIGHT)
    items.row([words["item"], words["qty"], words["price"], words["amount"]], style="Label", align=ends,
              bottom=(6, INK), header=True)
    items.row(["{% for item in items %}{{ item.name }}", "{{ item.qty }}", "{{ item.price | number(2) }}",
               "{{ (item.qty * item.price) | round(2) | number(2) }}{% endfor %}"], size=9.5, align=ends,
              bottom=(2, RULE), pad=(4, 4))
    items.row([cell(words["net"], span=3), "{{ sum.net | number(2) }}"], size=9.5, align=ends, pad=(7, 1))
    items.row([cell(words["vat"] + " {{ vat_rate }} %", span=3), "{{ tax | number(2) }}"], size=9.5, align=ends,
              pad=(1, 6))
    items.row([cell(words["total"], span=2), cell("{{ (sum.net + tax) | currency }}", span=2, align=RIGHT)],
              size=12, bold=True, align=ends, top=(6, INK), pad=(6, 6))

    gap(doc, 14)
    pay = Grid(doc, (16.6,), flush=False)
    (box,) = pay.row([None], fill=WASH, valign="top", pad=(8, 8))
    para(box, words["pay"], bold=True)
    para(box, "{{ payment_terms }}", size=9.5, before=2)
    para(box, "IBAN {{ seller.iban }} · " + words["quote"] + " {{ number }}", size=9.5, before=2)

    gap(doc, 10)
    para(doc, "{{ seller.contact.name }} · {{ seller.contact.phone }} · {{ seller.contact.email }}", style="Label")
    para(doc, words["note"], style="Label", before=3)
    if mentions:
        para(doc, "{% for code, text in mentions | items %}{{ text }} {% endfor %}", style="Label", before=3)
    return doc
