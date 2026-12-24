"""A quotation for services in euros, with a discount and VAT worked out in the template."""
from kit import INK, RIGHT, RULE, SOFT, Grid, cell, document, gap, pairs, para, rule, sign_here

TITLE = "Quotation"


def build():
    doc = document(TITLE)

    head = Grid(doc, (9.6, 7.0))
    left, right = head.row(["{{ seller.name }}", cell("Quotation", align=RIGHT)], style="Title", valign="top", pad=(0, 0))
    para(left, "{{ seller.address }}", style="Label", before=3)
    para(left, "{{ seller.email }} · VAT {{ seller.vat_id }}", style="Label")
    para(right, "{{ number }}", bold=True, align=RIGHT, before=3)
    # The settings tag sets the language and currency for the whole file, and
    # sits in a line that has other text so it leaves no empty paragraph.
    para(right, '{% settings lang="en-ie" currency="EUR" %}Issued {{ issued | date("%d %B %Y") }}',
         style="Label", align=RIGHT)

    rule(doc, color=INK, weight=8, before=12, after=14)

    meta = Grid(doc, (9.6, 7.0))
    to, facts = meta.row([None, None], valign="top", pad=(0, 0), inset=False)
    para(to, "Prepared for", style="Label")
    para(to, "{{ customer.name }}", bold=True, size=11)
    para(to, "{{ customer.contact }}")
    para(to, "{{ customer.address }}")
    pairs(facts, (
        ("Project", "{{ project }}"),
        ("Prepared by", "{{ prepared_by }}"),
        ("Valid until", '{{ issued | date_add(valid_days) | date("%d %B %Y") }}'),
    ), (2.6, 4.4))

    gap(doc, 12)
    # The scope arrives as HTML, from a rich text field, and becomes real
    # paragraphs and a list in the body's own font.
    para(doc, "{{ scope | html }}")

    gap(doc, 12)
    items = Grid(doc, (0.8, 7.6, 1.3, 1.5, 2.6, 2.8))
    ends = (None, None, RIGHT, None, RIGHT, RIGHT)
    items.row(["No.", "Description", "Qty", "Unit", "Unit price", "Amount"], style="Label", align=ends,
              bottom=(8, INK), pad=(4, 4))
    # Two rows repeat together. The first is a heading, and it is dropped
    # unless the line starts a new section. Optional lines are left for the
    # table below.
    items.row([cell('{% for item in items | rejectattr("optional") %}'
                    '{% if not loop.changed(item.section) %}{{ drop("row") }}{% endif %}{{ item.section | upper }}',
                    span=6, size=8, bold=True, color=SOFT)], pad=(6, 1))
    line = items.row(["{{ loop.index }}", cell("{{ item.name }}", bold=True), "{{ item.qty }}",
                      '{{ item.unit if item.qty == 1 else item.unit ~ "s" }}', "{{ item.price | currency }}",
                      "{{ (item.qty * item.price) | currency }}{% endfor %}"],
                     align=ends, bottom=(2, RULE), valign="top", pad=(4, 4))
    para(line[1], "{{ item.detail }}", style="Label", before=1)

    # The sum is worked out where it is printed: a namespace carries it out of the loop.
    items.row([cell("{% set ns = namespace(net=0) %}{% for i in items if not i.optional %}"
                    "{% set ns.net = ns.net + i.qty * i.price %}{% endfor %}Subtotal", span=5, align=RIGHT),
               "{{ ns.net | currency }}"], align=ends, pad=(6, 1))
    # With the tags in the row's first and last cells, the whole row goes when there is no discount.
    items.row([cell("{% if discount_percent %}Discount {{ discount_percent }}%", span=5, align=RIGHT),
               "{{ (0 - ns.net * discount_percent / 100) | currency }}{% endif %}"], align=ends, pad=(1, 1))
    items.row([cell("{% set net = ns.net * (100 - discount_percent) / 100 %}VAT {{ vat_percent }}%", span=5, align=RIGHT),
               "{{ (net * vat_percent / 100) | currency }}"], align=ends, pad=(1, 4))
    items.row([cell(None, span=3), cell("Total", span=2, size=12, bold=True, top=(8, INK)),
               cell("{{ (net * (100 + vat_percent) / 100) | currency }}", size=12, bold=True, top=(8, INK))],
              align=ends, pad=(4, 4))

    # A block that opens before a table and closes after it keeps or removes
    # the table with its heading.
    para(doc, '{% if items | selectattr("optional") | list %}Options', style="Heading 2", before=4)
    options = Grid(doc, (8.4, 1.3, 1.5, 2.6, 2.8))
    choice = options.row(['{% for item in items | selectattr("optional") %}{{ item.name }}', "{{ item.qty }}",
                          '{{ item.unit if item.qty == 1 else item.unit ~ "s" }}', "{{ item.price | currency }}",
                          "{{ (item.qty * item.price) | currency }}{% endfor %}"],
                         align=(None, RIGHT, None, RIGHT, RIGHT), bottom=(2, RULE), valign="top", pad=(5, 5))
    para(choice[0], "{{ item.detail }}", style="Label", before=1)
    para(doc, "Options are not in the total above. Tell us which ones to add.{% endif %}", style="Label", before=4)

    gap(doc, 6)
    para(doc, "Terms", style="Heading 2")
    terms = Grid(doc, (0.5, 16.1))
    terms.row(["{% for term in terms %}•", "{{ term }}{% endfor %}"], pad=(1.5, 1.5), valign="top")

    gap(doc, 10)
    para(doc, ["To accept this quotation, sign and return it, or ", '{{ accept_url | link("accept it online") }}',
               ". Work starts once we have your acceptance."], color=SOFT)
    sign_here(doc, ("Name and title, for {{ customer.name }}", "Signature", "Date"), (6.6, 0.6, 5.4, 0.6, 3.4), space=26)
    return doc
