"""A monthly payslip in Kenya shillings: earnings, statutory deductions and net pay."""
from kit import INK, RIGHT, RULE, WASH, Grid, cell, document, gap, pairs, para, rule

TITLE = "Payslip"


def lines(container, heading, loop, total, total_tag):
    """Names and amounts from one list, with their sum under them."""
    grid = Grid(container, (5.0, 3.0))
    ends = (None, RIGHT)
    grid.row([heading, "Amount"], style="Label", align=ends, bottom=(8, INK), pad=(4, 4))
    # A line may carry a detail, and one without it prints its name alone.
    grid.row(["{% for line in " + loop + " %}{{ line.name }}"
              "{% if line.detail is defined %}, {{ line.detail }}{% endif %}", "{{ pay.money(line.amount) }}{% endfor %}"],
             align=ends, bottom=(2, RULE), pad=(4.5, 4.5))
    if total:
        grid.row([total, total_tag], bold=True, align=ends, pad=(6, 4))
    return grid


def build():
    doc = document(TITLE)

    head = Grid(doc, (9.6, 7.0))
    left, right = head.row(["{{ employer.name }}", cell("Payslip", align=RIGHT)], style="Title", valign="top",
                           pad=(0, 0))
    para(left, "{{ employer.address }}", style="Label", before=3)
    # Every amount on the page is printed by one macro, which lives in a
    # partial sent with the request: payslip.money.txt.
    para(left, '{% import "payslip.money.txt" as pay %}KRA PIN {{ employer.kra_pin }}', style="Label")
    para(right, '{{ period | date("%B %Y") }}', bold=True, align=RIGHT, before=3)
    # The first and last day of the month come from any date in it.
    para(right, '{{ period | start_of("month") | date("%d") }} to {{ period | end_of("month") | date("%d %B") }}, '
                'paid on {{ pay_date | date("%d %B %Y") }}', style="Label", align=RIGHT)

    rule(doc, color=INK, weight=8, before=12, after=12)

    who = Grid(doc, (8.0, 0.6, 8.0))
    one, _, two = who.row([None, None, None], valign="top", pad=(0, 0), inset=False)
    pairs(one, (
        ("Employee", "{{ employee.name }}"),
        ("Employee no.", "{{ employee.number }}"),
        ("Job title", "{{ employee.title }}"),
        ("Department", "{{ employee.department }}"),
    ), (2.6, 5.4))
    pairs(two, (
        ("KRA PIN", "{{ employee.kra_pin }}"),
        ("NSSF no.", "{{ employee.nssf_no }}"),
        ("SHIF no.", "{{ employee.shif_no }}"),
        ("Paid to", "{{ employee.bank }}, account {{ employee.account }}"),
    ), (2.6, 5.4))

    gap(doc, 18)
    money = Grid(doc, (8.0, 0.6, 8.0))
    earned, _, taken = money.row([None, None, None], valign="top", pad=(0, 0), inset=False)
    lines(earned, "Earnings", "earnings", "Gross pay", '{{ pay.money(earnings | sum(attribute="amount")) }}')
    held = lines(taken, "Deductions", "deductions", "Total deductions",
                 '{{ pay.money(deductions | sum(attribute="amount")) }}')
    # The same list, split by a flag on each line.
    held.row([cell('Statutory {{ pay.money(deductions | selectattr("statutory") | sum(attribute="amount")) }}, '
                   'your own {{ pay.money(deductions | rejectattr("statutory") | sum(attribute="amount")) }}',
                   span=2)], style="Label", pad=(0, 0))

    gap(doc, 14)
    net = Grid(doc, (8.6, 8.0), flush=False)
    net.row(['{% set gross = earnings | sum(attribute="amount") %}'
             '{% set net = gross - deductions | sum(attribute="amount") %}Net pay',
             cell("{{ net | currency(currency) }}", align=RIGHT, size=14)],
            size=12, bold=True, fill=WASH, top=(8, INK), pad=(10, 10))
    para(doc, '{{ net | words(currency="DOLLAR") | replace("dollar", "shilling") | capitalize }}. '
              'You take home {{ (net / gross * 100) | round(1) }}% of your gross pay.', style="Label", before=5)

    gap(doc, 20)
    more = Grid(doc, (8.0, 0.6, 8.0))
    paid, _, year = more.row([None, None, None], valign="top", pad=(0, 0), inset=False)
    # These come as an object, and the loop walks its names and amounts.
    ends = (None, RIGHT)
    theirs = Grid(paid, (5.0, 3.0))
    theirs.row(["Paid by your employer", "Amount"], style="Label", align=ends, bottom=(8, INK), pad=(4, 4))
    theirs.row(["{% for name, amount in employer_contributions | items %}{{ name }}",
                "{{ pay.money(amount) }}{% endfor %}"], align=ends, bottom=(2, RULE), pad=(4.5, 4.5))
    to_date = Grid(year, (5.0, 3.0))
    to_date.row(['Year to date, {{ period | date("%Y") }}', "Amount"], style="Label", align=ends, bottom=(8, INK),
                pad=(4, 4))
    for label, key in (("Gross pay", "gross"), ("PAYE", "paye"), ("Net pay", "net")):
        to_date.row([label, "{{ pay.money(year_to_date." + key + ") }}"], align=ends, bottom=(2, RULE),
                    pad=(4.5, 4.5))

    gap(doc, 18)
    para(doc, "You have {{ leave_balance_days | number(1) }} days of annual leave left, "
              "{{ leave_balance_days | floor }} of them whole days. This payslip was produced "
              "by the payroll system and needs no signature. Send questions to {{ employer.payroll_email }}.",
         style="Label")
    return doc
