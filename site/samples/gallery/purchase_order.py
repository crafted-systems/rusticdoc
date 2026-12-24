"""A purchase order in pounds, with VAT by rate and its number as a barcode for the goods-in desk."""
from kit import INK, RIGHT, RULE, WASH, Grid, cell, document, gap, pairs, para, rule, sign_here

TITLE = "Purchase order"


def build():
    doc = document(TITLE)

    head = Grid(doc, (9.6, 7.0))
    left, right = head.row(["{{ buyer.name }}", cell("Purchase order", align=RIGHT)], style="Title", valign="top",
                           pad=(0, 0))
    para(left, "{{ buyer.address }}", style="Label", before=3)
    para(left, "Buyer: {{ contact.name }}, {{ contact.email }}", style="Label")
    para(right, "{{ number }}", bold=True, align=RIGHT, before=3)
    para(right, '{% settings lang="en-gb" currency="GBP" %}{{ number | barcode("code128", width=150, height=30) }}',
         align=RIGHT, before=4)

    rule(doc, color=INK, weight=8, before=10, after=14)

    blocks = Grid(doc, (5.2, 0.4, 5.0, 0.4, 5.6))
    supplier, _, deliver, _, facts = blocks.row([None] * 5, valign="top", pad=(0, 0), inset=False)
    para(supplier, "Supplier", style="Label")
    para(supplier, "{{ supplier.name }}", bold=True)
    para(supplier, "{{ supplier.address }}")
    para(supplier, "Attention: {{ supplier.contact }}", style="Small", before=3)
    para(deliver, "Deliver to", style="Label")
    para(deliver, "{{ deliver_to.name }}", bold=True)
    para(deliver, "{{ deliver_to.address }}")
    para(deliver, "{{ deliver_to.instructions }}", style="Small", before=3)
    pairs(facts, (
        ("Order date", '{{ issued | date("%d %B %Y") }}'),
        ("Deliver by", '{{ deliver_by | date("%d %B %Y") }}'),
        ("Payment", "{{ payment_terms }}"),
    ), (2.0, 3.6))

    gap(doc, 18)
    items = Grid(doc, (2.0, 5.2, 2.5, 1.2, 2.2, 1.1, 2.4), flush=False)
    ends = (None, None, None, RIGHT, RIGHT, RIGHT, RIGHT)
    # The totals start at nothing here, above the loops that add to them.
    items.row(["{% set all = namespace(net=0, vat=0) %}Code", "Description", "Cost centre", "Qty", "Unit price",
               "VAT", "Amount"], size=8.5, bold=True,
              align=ends, fill=WASH, pad=(5, 5), header=True)
    # Lines print in the order of their codes. Each names its cost centre by
    # an id, and the name is looked up in the list of cost centres.
    items.row(['{% for item in items | sort(attribute="sku") %}{{ item.sku }}', "{{ item.name }}",
               '{{ (cost_centres | selectattr("id", "eq", item.cost_centre) | first).name }}',
               "{{ item.qty }}", "{{ item.price | currency }}", "{{ item.vat }}%",
               "{{ (item.qty * item.price) | currency }}{% endfor %}"],
              align=ends, bottom=(2, RULE), pad=(5, 5))
    # One row per VAT rate: the lines are grouped by rate, and each group's
    # net amount is added up in a loop of its own inside the row.
    items.row([cell("{% for rate in items | groupby(\"vat\") %}"
                    "{% set group = namespace(net=0) %}{% for i in rate.list %}"
                    "{% set group.net = group.net + i.qty * i.price %}{% endfor %}"
                    "{% set all.net = all.net + group.net %}"
                    "{% set all.vat = all.vat + (group.net * rate.grouper / 100) | round(2) %}"
                    "VAT {{ rate.grouper }}% on {{ group.net | currency }}", span=6, align=RIGHT),
               "{{ (group.net * rate.grouper / 100) | currency }}{% endfor %}"], align=ends, pad=(2, 2))
    items.row([cell("Net amount", span=6, align=RIGHT), "{{ all.net | currency }}"], align=ends, pad=(2, 6))
    items.row([cell(None, span=3), cell("Order total", span=2, size=12, bold=True, top=(8, INK)),
               cell("{{ (all.net + all.vat) | currency }}", span=2, size=12, bold=True, align=RIGHT, top=(8, INK))],
              align=ends, pad=(6, 6))

    gap(doc, 10)
    para(doc, '{{ items | length }} lines, {{ items | sum(attribute="qty") }} units, charged to cost centres '
              '{{ items | map(attribute="cost_centre") | unique | sort | join(", ") }}.', style="Label")
    para(doc, "{% if notes is defined and notes %}Notes", style="Heading 2", before=10)
    para(doc, "{{ notes | trim }}{% endif %}")

    gap(doc, 14)
    para(doc, "Authorised by", style="Heading 2")
    para(doc, '{{ approved_by.name }}, {{ approved_by.title }}, on {{ approved_by.date | date("%d %B %Y") }}')
    # The first branch that is true wins, so the limits are tested from the top.
    para(doc, "{% set total = all.net + all.vat %}{% if total >= limits.director %}"
              "Orders of {{ limits.director | currency }} or more need a director's signature as well."
              "{% elif total >= limits.manager %}"
              "Orders of {{ limits.manager | currency }} or more need a manager's signature."
              "{% else %}Within the buyer's own limit.{% endif %}", style="Label", before=2)
    sign_here(doc, ("Signature", "Supplier's acknowledgement and date"), (7.6, 1.0, 8.0))

    foot = doc.sections[0].footer
    para(foot, "{{ buyer.name }} · Registered in England and Wales, company number {{ buyer.company_no }} · "
               "VAT number {{ buyer.vat_no }}", style="Footer")
    return doc
