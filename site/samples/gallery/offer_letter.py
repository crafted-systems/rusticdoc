"""A letter offering a job: salary in figures and words, benefits from a list, and a reply date."""
from kit import INK, RIGHT, Grid, cell, document, gap, para, rule, sign_here

TITLE = "Offer letter"


def build():
    doc = document(TITLE, size=10.5, margins=(2.4, 2.6, 2.2, 2.6))

    head = Grid(doc, (9.0, 6.8))
    _, right = head.row([cell("{{ company.name }}", style="Title"), None], valign="top", pad=(0, 0))
    para(right, "{{ company.address }}", style="Label", align=RIGHT)
    para(right, "{{ company.website }}", style="Label", align=RIGHT)
    rule(doc, color=INK, weight=8, before=10, after=16)

    para(doc, '{% settings lang="en-ie" currency="EUR" %}{{ issued | date("%d %B %Y") }}', after=12)
    para(doc, "{{ candidate.name }}")
    para(doc, "{{ candidate.address }}", after=14)
    para(doc, "Offer of employment: {{ position.title }}", bold=True, size=12, after=10)
    # The first name is the first word of the full name.
    para(doc, "Dear {{ candidate.name.split()[0] }},", after=8)

    body = dict(after=7, line=1.2)
    para(doc, "We are pleased to offer you the position of {{ position.title }} in our {{ position.team }} team, "
              "reporting to {{ position.manager }}. Your first day will be "
              '{{ start_date | date("%A %d %B %Y") }}, at our {{ position.location }} office, and you will work '
              "{{ position.hours_per_week }} hours a week.", **body)
    # Only the paragraphs for this kind of contract are kept. Each branch
    # starts in a paragraph of its own, and the last one ends in another.
    para(doc, '{% if contract.kind == "permanent" %}This is a permanent position.', **body)
    para(doc, '{% elif contract.kind == "fixed_term" %}This is a fixed-term contract of {{ contract.months }} '
              'months, which ends on {{ start_date | date_add(contract.months, "month") | date_sub(1) | '
              'date("%d %B %Y") }} unless we agree in writing to extend it.', **body)
    para(doc, "{% else %}This is a casual position with no set hours.", **body)
    para(doc, "Each assignment is agreed with you beforehand, and you are free to turn one down.{% endif %}", **body)
    para(doc, "Your salary will be {{ salary.amount | currency }} a year "
              '({{ salary.amount | words(currency="EUR") }}), paid in arrears as '
              "{% set monthly = (salary.amount / 12) | round(2) %}{{ monthly | currency }} a month."
              "{% if salary.bonus_percent %} You can also earn a yearly bonus of up to {{ salary.bonus_percent }}% "
              "of your salary, which depends on your results and the company's.{% endif %}", **body)
    para(doc, "You will also have:", after=3, line=1.2)
    benefits = Grid(doc, (0.5, 15.3))
    benefits.row(["{% for benefit in benefits %}•", "{{ benefit }}{% endfor %}"], pad=(1.5, 1.5), valign="top")
    gap(doc, 8)
    # A paragraph that takes itself out when there is nothing to say.
    para(doc, "{% if not relocation %}{{ drop(\"paragraph\") }}{% endif %}We will also pay up to "
              "{{ relocation | default(0, true) | currency }} towards the cost of your move to "
              "{{ position.location }}, against receipts.", **body)
    para(doc, "{% if probation_months > 0 and contract.kind != \"casual\" %}Your first {{ probation_months }} "
              "months are a probation period, in which either of us can end the employment with "
              "{{ notice.probation_days }} days' notice. After that, the notice period is {% endif %}"
              "{% if not probation_months or contract.kind == \"casual\" %}The notice period is {% endif %}"
              "{{ notice.days }} days.", **body)
    para(doc, "This offer depends on proof of your right to work in {{ company.country }} and on references we "
              "find satisfactory. Your contract of employment sets out the full terms.", **body)
    para(doc, "To accept, sign below and return this letter by "
              '{{ issued | date_add(reply_days) | date("%A %d %B %Y") }}. We look forward to working with you.',
         **body)

    para(doc, "Yours sincerely,", before=4, after=26)
    para(doc, "{{ signatory.name }}", bold=True)
    para(doc, "{{ signatory.title }}, {{ company.name }}", style="Label")

    rule(doc, before=14, after=10)
    para(doc, "Acceptance", bold=True, after=3)
    para(doc, "I accept this offer of employment on the terms set out above.")
    sign_here(doc, ("{{ candidate.name }}", "Date"), (9.0, 1.0, 5.8), space=26)
    return doc
