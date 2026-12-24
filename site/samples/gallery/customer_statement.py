"""A monthly statement of account in euros, with a running balance and a QR code a banking app reads."""
from kit import INK, RIGHT, RULE, WASH, Grid, cell, document, gap, pairs, para, rule

TITLE = "Customer statement"
OVERDUE = "#b42318"


def build():
    doc = document(TITLE)

    head = Grid(doc, (9.6, 7.0))
    left, right = head.row(["{{ seller.name }}", cell("Statement", align=RIGHT)], style="Title", valign="top",
                           pad=(0, 0))
    para(left, "{{ seller.address }}", style="Label", before=3)
    para(left, "{{ seller.email }} · VAT {{ seller.vat_no }}", style="Label")
    para(right, '{{ statement_date | date("%d %B %Y") }}', bold=True, align=RIGHT, before=3)
    para(right, '{% settings lang="en-ie" currency="EUR" %}{{ period.from | date("%d %B") }} to '
                '{{ period.to | date("%d %B %Y") }}', style="Label", align=RIGHT)

    rule(doc, color=INK, weight=8, before=12, after=14)

    blocks = Grid(doc, (9.6, 7.0))
    to, facts = blocks.row([None, None], valign="top", pad=(0, 0), inset=False)
    para(to, "Statement for", style="Label")
    para(to, "{{ customer.name }}", bold=True, size=11)
    para(to, "{{ customer.address }}")
    pairs(facts, (
        ("Account", "{{ customer.account_number }}"),
        ("Terms", "{{ terms_days }} days from invoice"),
        ("Last payment", ['{% set paid = transactions | selectattr("payment") | sort(attribute="date") | last %}'
                          '{{ paid.payment | currency }} on {{ paid.date | date("%d %B") }}']),
        ("Balance due", [('{% set due = opening_balance + transactions | sum(attribute="charge")'
                          ' - transactions | sum(attribute="payment") %}{{ due | currency }}', dict(bold=True))]),
    ), (2.6, 4.4))

    gap(doc, 18)
    lines = Grid(doc, (2.5, 2.3, 4.6, 2.3, 2.4, 2.5), flush=False)
    ends = (None, None, None, RIGHT, RIGHT, RIGHT)
    lines.row(["Date", "Type", "Reference", "Charges", "Payments", "Balance"], size=8.5, bold=True, align=ends,
              fill=WASH, pad=(5, 5), header=True)
    lines.row(['{% set ns = namespace(balance=opening_balance) %}{{ period.from | date("%d %b %Y") }}',
               cell("Balance brought forward", span=4), "{{ opening_balance | currency }}"],
              align=ends, bottom=(2, RULE), pad=(5, 5))
    # Lines print in date order whatever order they arrive in. A date is
    # printed once for the lines that share it, and the kind of line is read
    # from the start of its reference.
    lines.row(['{% for line in transactions | sort(attribute="date") %}'
               '{{ line.date | date("%d %b %Y") if loop.first or line.date != loop.previtem.date else "" }}',
               '{{ "Invoice" if line.reference is startingwith("INV") else '
               '"Credit note" if line.reference is startingwith("CN") else "Payment" }}',
               "{{ line.reference }}", '{{ line.charge | currency if line.charge else "" }}',
               '{{ line.payment | currency if line.payment else "" }}',
               "{% set ns.balance = ns.balance + line.charge - line.payment %}{{ ns.balance | currency }}{% endfor %}"],
              align=ends, bottom=(2, RULE), pad=(5, 5))
    lines.row([cell('{{ "Balance due" if due >= 0 else "In credit" }}', span=3),
               '{{ transactions | sum(attribute="charge") | currency }}',
               '{{ transactions | sum(attribute="payment") | currency }}', "{{ due | abs | currency }}"],
              bold=True, align=ends, top=(8, INK), pad=(7, 7))

    gap(doc, 20)
    foot = Grid(doc, (7.6, 0.8, 8.2))
    aged, _, pay = foot.row([None, None, None], valign="top", pad=(0, 0), inset=False)
    owed = Grid(aged, (4.9, 2.7))
    owed.row(["{% set late = namespace(amount=0) %}Open invoices", "Outstanding"], style="Label",
             align=(None, RIGHT), bottom=(8, INK), pad=(4, 4))
    # Each invoice falls due a number of days after its date. How late it is
    # today decides the words under it and the colour of its amount.
    row = owed.row(["{% for item in open_items %}{% set falls_due = item.date | date_add(terms_days) %}"
                    "{% set days = statement_date | date_diff(falls_due) %}{{ item.reference }}",
                    "{% if days > 0 %}{% set late.amount = late.amount + item.outstanding %}"
                    '{{ item.outstanding | currency | color("' + OVERDUE + '") }}'
                    "{% else %}{{ item.outstanding | currency }}{% endif %}{% endfor %}"],
                   align=(None, RIGHT), bottom=(2, RULE), pad=(4.5, 4.5), valign="top")
    para(row[0], '{% if days <= 0 %}Due {{ falls_due | date("%d %B") }}'
                 '{% elif 0 < days <= 30 %}{{ days }} {{ "day" if days == 1 else "days" }} late'
                 "{% else %}More than 30 days late{% endif %}", style="Label", before=1)
    owed.row([cell("{% if late.amount %}{{ (late.amount / due * 100) | round | int }}% of the balance is past its due "
                   "date.{% else %}Nothing is past its due date.{% endif %}", span=2)], style="Label", pad=(5, 0))

    how = Grid(pay, (3.2, 5.0))
    code, words = how.row([None, None], valign="top", pad=(0, 0))
    # The payment is put together here, so the code always asks for the balance printed above.
    para(code, "{{ dict(name=bank.name, iban=bank.iban, amount=due | round(2), text=customer.account_number)"
               ' | qrdata("epc") | barcode("qr", size=82, alt="Pay this balance by bank transfer") }}')
    para(words, "How to pay", bold=True)
    para(words, "Scan the code with your banking app, or make a transfer to {{ bank.name }}, "
                "IBAN {{ bank.iban }}, with the reference {{ customer.account_number }}.", style="Small", before=3)
    para(words, ["Amounts in red are past their due date. Questions go to ",
                 '{{ ("mailto:" ~ seller.email) | link }}', "."], style="Label", before=6)
    return doc
