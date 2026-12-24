"""A school fee statement for one term: what was billed, what was paid and what is still owed."""
from kit import INK, RIGHT, RULE, WASH, Grid, cell, document, gap, pairs, para, rule

TITLE = "School fee statement"
OWED, CLEAR = "#b42318", "#1a7f4b"


def build():
    doc = document(TITLE)

    head = Grid(doc, (9.6, 7.0))
    left, right = head.row(["{{ school.name }}", cell("Fee statement", align=RIGHT)], style="Title", valign="top",
                           pad=(0, 0))
    para(left, "{{ school.address }}", style="Label", before=3)
    para(left, "{{ school.phone }} · {{ school.email }}", style="Label")
    para(right, "{{ statement.term }}", bold=True, align=RIGHT, before=3)
    para(right, '{{ statement.number }} · {{ statement.date | date("%d %B %Y") }}', style="Label", align=RIGHT)

    rule(doc, color=INK, weight=8, before=12, after=12)

    who = Grid(doc, (8.0, 0.6, 8.0))
    one, _, two = who.row([None, None, None], valign="top", pad=(0, 0), inset=False)
    pairs(one, (("Student", "{{ student.name }}"), ("Admission no.", "{{ student.admission_number }}")), (2.6, 5.4))
    pairs(two, (("Class", "{{ student.class }}"), ("Parent or guardian", "{{ student.guardian }}")), (3.2, 4.8))

    gap(doc, 10)
    para(doc, "Fees for the term", style="Heading 2", after=4)
    charges = Grid(doc, (12.8, 3.8), flush=False)
    ends = (None, RIGHT)
    charges.row(["Description", "Amount"], size=8.5, bold=True, align=ends, fill=WASH, pad=(5, 5))
    charges.row(["{% for charge in charges %}{{ charge.name }}", "{{ charge.amount | number(2) }}{% endfor %}"],
                align=ends, bottom=(2, RULE), pad=(4, 4))
    charges.row(["{% if balance_brought_forward %}Balance from last term",
                 "{{ balance_brought_forward | number(2) }}{% endif %}"], align=ends, bottom=(2, RULE),
                pad=(4, 4))
    charges.row(['{% set billed = charges | sum(attribute="amount") + balance_brought_forward %}Total billed',
                 "{{ billed | currency(currency) }}"], bold=True, align=ends, top=(6, INK), pad=(6, 6))

    gap(doc, 6)
    para(doc, "Payments received", style="Heading 2", after=4)
    paid = Grid(doc, (3.2, 3.6, 6.0, 3.8), flush=False)
    ends = (None, None, None, RIGHT)
    # With nothing paid yet, the whole table goes and the line under it says so.
    paid.row(['{% if not payments %}{{ drop("table") }}{% endif %}Date', "Paid by", "Reference", "Amount"], size=8.5,
             bold=True, align=ends, fill=WASH, pad=(5, 5))
    paid.row(['{% for payment in payments %}{{ payment.date | date("%d %b %Y") }}', "{{ payment.method }}",
              "{{ payment.reference }}", "{{ payment.amount | number(2) }}{% endfor %}"],
             align=ends, bottom=(2, RULE), pad=(4, 4))
    paid.row([cell('{% set received = payments | sum(attribute="amount") %}Total paid, '
                   "{{ (received / billed * 100) | round | int }}% of what was billed", span=3),
              "{{ received | currency(currency) }}"], bold=True, align=ends, top=(6, INK), pad=(6, 6))
    para(doc, '{% if payments %}{{ payments | selectattr("method", "eq", "M-PESA") | list | length }} of '
              '{{ payments | length }} payments came by M-PESA, '
              '{{ payments | selectattr("method", "eq", "M-PESA") | sum(attribute="amount") | currency(currency) }} '
              "in all.{% else %}No payment has been received this term.{% endif %}", style="Label", before=3)

    gap(doc, 8)
    due = Grid(doc, (10.6, 6.0), flush=False)
    label, amount = due.row(['{{ "Fees are paid in full" if billed <= received else "Balance due by " ~ '
                             '(due | date("%d %B %Y")) }}', None], size=12, bold=True, fill=WASH, pad=(8, 8))
    para(amount, '{{ (billed - received) | currency(currency) | color("' + OWED + '" if billed > received else "'
                 + CLEAR + '") }}', size=14, bold=True, align=RIGHT)

    # The block opens in the heading and closes in the line under the
    # table, so all three go when nothing is owed.
    para(doc, "{% if billed > received %}Pay in instalments", style="Heading 2", before=10, after=3)
    plan = Grid(doc, (4.4, 8.4, 3.8), flush=False)
    # Each part is rounded up to a whole hundred, and the last one takes what is left.
    plan.row(["{% set part = ((billed - received) / instalments / 100) | ceil * 100 %}"
              "{% for n in range(1, instalments + 1) %}Instalment {{ n }} of {{ loop.length }}",
              'By {{ statement.date | date_add(n - 1, "month") | end_of("month") | date("%A %d %B %Y") }}',
              "{{ (billed - received - part * (loop.length - 1) if loop.last else part) | number(2) }}{% endfor %}"],
             align=(None, None, RIGHT), bottom=(2, RULE), pad=(4, 4))
    para(doc, "Tell the accounts office before the first date if you would like to pay this way.{% endif %}",
         style="Label", before=3)

    gap(doc, 8)
    pay = Grid(doc, (13.4, 3.2))
    how, code = pay.row([None, None], valign="top", pad=(0, 0))
    para(how, "How to pay", style="Heading 2", after=4)
    steps = Grid(how, (2.6, 10.6))
    for label, value in (
        ("M-PESA", "Paybill {{ payment.paybill }}, account number {{ student.admission_number }}"),
        ("Bank", "{{ payment.bank }}, account {{ payment.bank_account }}, in the name of {{ school.name }}"),
    ):
        steps.row([cell(label, bold=True), value], valign="top", pad=(2, 2))
    para(how, "Use the admission number as the reference, so the payment reaches the right account. "
              "The school does not take cash.", style="Label", before=6)
    # The words under the code are part of the picture.
    para(code, '{{ portal_url | barcode("qr", size=78, label="Parents portal", alt="Open the parents portal") }}',
         align=RIGHT)
    return doc
