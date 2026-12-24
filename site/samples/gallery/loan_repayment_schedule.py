"""A loan repayment schedule: the loan's terms, and each instalment split into principal and interest."""
from kit import CENTER, INK, RIGHT, RULE, WASH, Grid, cell, document, gap, pairs, para, rule

TITLE = "Loan repayment schedule"


def build():
    doc = document(TITLE)

    head = Grid(doc, (8.6, 8.0))
    left, right = head.row(["{{ lender.name }}", cell("Repayment schedule", align=RIGHT)], style="Title",
                           valign="top", pad=(0, 0))
    para(left, "{{ lender.address }}", style="Label", before=3)
    para(left, "{{ lender.phone }} · {{ lender.email }}", style="Label")
    para(right, "Loan {{ loan.number }}", bold=True, align=RIGHT, before=3)
    para(right, 'Issued {{ issued | date("%d %B %Y") }}', style="Label", align=RIGHT)

    rule(doc, color=INK, weight=8, before=12, after=12)

    who = Grid(doc, (7.6, 0.6, 8.4))
    one, _, two = who.row([None, None, None], valign="top", pad=(0, 0), inset=False)
    para(one, "Borrower", style="Label")
    para(one, "{{ borrower.name }}", bold=True, size=11)
    para(one, "Member {{ borrower.member_number }}")
    para(one, "{{ borrower.phone }}")
    para(one, "{{ loan.product }}", before=6)
    para(one, "Guaranteed by {{ loan.guarantors | join(\" and \") }}", style="Small")
    pairs(two, (
        ("Amount borrowed", "{{ loan.principal | currency(currency) }}"),
        ("Interest", "{{ loan.rate_percent }}% a year, reducing balance"),
        # Whole years are counted with // and the months left over with %.
        ("Term", "{% set months = schedule | length %}{{ months }} monthly instalments"
                 '{% if months is divisibleby(12) %}, {{ months // 12 }} {{ "year" if months == 12 else "years" }}'
                 "{% elif months > 12 %}, {{ months // 12 }} years and {{ months % 12 }} months{% endif %}"),
        # The instalment follows from the amount, the rate and the term.
        ("Instalment", [("{% set rate = loan.rate_percent / 100 / 12 %}{% set growth = (1 + rate) ** months %}"
                         "{{ (loan.principal * rate * growth / (growth - 1)) | round(2) | currency(currency) }}",
                         dict(bold=True))]),
        ("Paid out on", '{{ loan.disbursed | date("%d %B %Y") }}'),
        ("Last instalment", '{{ schedule[-1].due | date("%d %B %Y") }}'),
    ), (3.2, 5.2))

    gap(doc, 12)
    table = Grid(doc, (1.0, 2.8, 2.8, 2.5, 2.5, 2.2, 2.8), flush=False)
    ends = (None, None, RIGHT, RIGHT, RIGHT, RIGHT, RIGHT)
    table.row(["No.", "Due", "Opening balance", "Instalment", "Principal", "Interest", "Closing balance"],
              size=8.5, bold=True, align=ends, fill=WASH, pad=(5, 5), header=True)
    # Every second row is tinted: the fill comes from a pair of colours taken in turn.
    table.row(['{% for row in schedule %}{{ row.no | color(background=loop.cycle("#ffffff", "#f3f5f8"), '
               'scope="row") }}', '{{ row.due | date("%d %b %Y") }}',
               "{{ row.opening | number(2) }}", cell("{{ row.instalment | number(2) }}", bold=True),
               "{{ row.principal | number(2) }}", "{{ row.interest | number(2) }}",
               "{{ row.closing | number(2) }}{% endfor %}"],
              size=9.5, align=ends, bottom=(2, RULE), pad=(3, 3))
    table.row([cell("Total", span=3), '{{ schedule | sum(attribute="instalment") | number(2) }}',
               '{{ schedule | sum(attribute="principal") | number(2) }}',
               '{{ schedule | sum(attribute="interest") | number(2) }}', ""],
              size=9.5, bold=True, align=ends, top=(8, INK), pad=(5, 5))

    gap(doc, 10)
    para(doc, 'You repay {{ schedule | sum(attribute="instalment") | currency(currency) }} in all, of which '
              '{{ schedule | sum(attribute="interest") | currency(currency) }} is interest, or '
              '{{ (schedule | sum(attribute="interest") / loan.principal * 100) | round(1) }}% of what you borrowed. '
              "Interest is charged each month on the balance still owed, so it falls from "
              '{{ (schedule | first).interest | number(2) }} in the first month to '
              '{{ (schedule | last).interest | number(2) }} in the last, '
              '{{ schedule | avg(attribute="interest") | round(2) | number(2) }} a month on average.')
    # A chart Word can restyle, drawn from the same rows as the table.
    para(doc, '{{ schedule | chart(type="column", x="no", y=["principal", "interest"], width=470, height=120) }}',
         before=8)
    para(doc, "Each instalment, split into the principal it repays and the interest it carries.", style="Label",
         align=CENTER, before=2)

    para(doc, "How to pay", style="Heading 2", before=6)
    para(doc, "Pay each instalment by M-PESA to Paybill {{ payment.paybill }}, with loan number {{ loan.number }} "
              "as the account, or by standing order from your salary account. An instalment more than "
              "{{ late.grace_days }} days late carries a penalty of {{ late.penalty_percent }}% of that instalment.")

    gap(doc, 6)
    para(doc, "Prepared by {{ officer.name }}, {{ officer.title }}. This schedule assumes every instalment is "
              "paid on its due date. Ask for a new one after any early or late payment.", style="Label")
    return doc
