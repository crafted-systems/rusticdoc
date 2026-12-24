"""A residential tenancy agreement for Kenya: parties, key terms, clauses, an inventory and signatures."""
from kit import CENTER, INK, JUSTIFY, RIGHT, RULE, SERIF, WASH, Grid, cell, document, field, gap, para, sign_here

TITLE = "Tenancy agreement"


def party(container, role, key):
    para(container, role, style="Label")
    # Names come in capitals, as an identity card prints them.
    para(container, "{{ " + key + ".name | title }}", bold=True)
    para(container, "ID number {{ " + key + ".id_number }} · KRA PIN {{ " + key + ".kra_pin }}", style="Small")
    para(container, "{{ " + key + ".address }}", style="Small")
    para(container, "{{ " + key + ".phone }}", style="Small")


def build():
    doc = document(TITLE, font=SERIF, size=11, margins=(2.4, 2.5, 2.4, 2.5))

    para(doc, "Residential Tenancy Agreement", size=19, bold=True, align=CENTER)
    para(doc, "{{ premises.unit }}, {{ premises.building }}", align=CENTER, before=3, after=14)
    para(doc, 'This agreement is made on {{ signed_on | date("%d %B %Y") }} between:', after=8)

    people = Grid(doc, (7.7, 0.6, 7.7))
    landlord, _, tenant = people.row([None, None, None], valign="top", pad=(0, 0), inset=False)
    party(landlord, "The Landlord", "landlord")
    party(tenant, "The Tenant", "tenant")

    gap(doc, 12)
    para(doc, "The Landlord lets and the Tenant takes {{ premises.unit }}, {{ premises.building }}, "
              "{{ premises.address }} (the premises), a home of {{ premises.bedrooms }} bedrooms for at most "
              "{{ premises.max_occupants }} people, on these terms.", align=JUSTIFY, after=10)

    terms = Grid(doc, (4.2, 11.8), flush=False)
    rows = (
        ("Term", '{{ term.months }} months, from {{ term.start | date("%d %B %Y") }} to '
                 '{{ term.start | date_add(term.months, "month") | date_sub(1) | date("%d %B %Y") }}'),
        ("Rent", '{{ rent.amount | currency("KES") }} a month '
                 '({{ rent.amount | words(currency="DOLLAR") | replace("dollar", "shilling") }})'),
        ("Rent is due", "In advance, on or before the {{ rent.due_day | words(ordinal=true) }} day of each month"),
        ("Deposit", '{{ deposit | currency("KES") }}, which is {{ (deposit // rent.amount) | words }} months\' '
                    "rent, paid before the Tenant moves in"),
        ("How to pay", "M-PESA Paybill {{ payment.paybill }}, account {{ payment.account }}, or {{ payment.bank }}"),
    )
    for i, (label, value) in enumerate(rows):
        terms.row([cell(label, bold=True, fill=WASH), value], valign="top", pad=(5, 5),
                  top=(4, RULE) if i == 0 else None, bottom=(4, RULE))

    clauses = (
        ("Rent", "The Tenant pays the rent in full, without deduction. Rent that is more than "
                 "{{ rent.grace_days }} days late carries a late fee of {{ rent.late_fee_percent }}% of the amount "
                 "overdue."),
        ("Deposit", "The Landlord holds the deposit against unpaid rent and against damage beyond fair wear and "
                    "tear. The Landlord returns it within {{ deposit_refund_days }} days after the Tenant hands "
                    "back the premises, less any such amounts, with a written account of them."),
        ("Use of the premises", "The Tenant lives in the premises as a private home, keeps them clean and in good "
                                "condition, and does not sublet them or alter them without the Landlord's written "
                                "consent."),
        ("Repairs", "The Landlord keeps the structure, roof, plumbing and wiring in repair. The Tenant reports "
                    "defects promptly and pays for damage that the Tenant or the Tenant's visitors cause."),
        ("Access", "The Landlord may enter to inspect or repair after {{ access_notice_hours }} hours' notice, and "
                   "at any time in an emergency."),
        ("Utilities", '{% if utilities %}The Tenant pays for {{ utilities[:-1] | join(", ") }}'
                      '{{ " and " if utilities | length > 1 else "" }}{{ utilities | last }}.'
                      "{% else %}The rent covers all utilities.{% endif %}"
                      '{% if utilities and "water" not in utilities %} The rent covers water.{% endif %} '
                      "The Landlord pays the land rates and the service charge."),
        ("Ending the tenancy", "Either party may end this agreement with {{ notice_days }} days' written notice. "
                               "The Tenant then hands back the premises and every key in the condition the "
                               "inventory records, fair wear and tear excepted."),
        ("Renewal", "If the Tenant stays on with the Landlord's consent after the term, the tenancy continues "
                    "from month to month on these terms. On renewal the rent may rise by at most "
                    "{{ rent.review_percent }}%."),
        ("Governing law", "The laws of Kenya govern this agreement."),
    )
    for number, (title, text) in enumerate(clauses, 1):
        para(doc, f"{number}. {title}", style="Heading 2")
        para(doc, text, align=JUSTIFY)

    number = len(clauses) + 1
    para(doc, f"{number}. Special conditions", style="Heading 2")
    # This paragraph removes itself when there are conditions to print.
    para(doc, '{% if special_conditions %}{{ drop("paragraph") }}{% endif %}There are none.')
    # The loop opens in one paragraph and closes in the next, so both repeat for each condition.
    para(doc, "{% for condition in special_conditions %}" + f"{number}" + ".{{ loop.index }}  {{ condition.title }}",
         bold=True, before=3, keep_next=True)
    para(doc, "{{ condition.text }}{% endfor %}", align=JUSTIFY)

    para(doc, "Signed", style="Heading 1")
    para(doc, "Each party has read this agreement, with its schedule, and signs it in the presence of a witness.")
    sign_here(doc, ("{{ landlord.name | title }}, Landlord", "{{ tenant.name | title }}, Tenant"), (7.7, 0.6, 7.7),
              space=38)
    sign_here(doc, ("Witness: name, ID number and signature", "Witness: name, ID number and signature"),
              (7.7, 0.6, 7.7), space=34)

    # The schedule starts on a page of its own.
    para(doc, '{{ "" | pagebreak }}Schedule: inventory', style="Heading 1")
    para(doc, "The Landlord hands these over with the premises, in the condition shown: "
              '{{ inventory | sum(attribute="quantity") }} items in {{ inventory | map(attribute="room") | unique '
              "| list | length }} rooms.", after=4)
    # The loop opens in the paragraph above the table and closes in the one
    # below it, so each room gets a heading, a table and a count of its own.
    para(doc, '{% for room in inventory | groupby("room") %}{{ room.grouper }}', style="Heading 2", keep_next=True)
    things = Grid(doc, (8.6, 2.4, 5.0), flush=False)
    ends = (None, RIGHT, None)
    things.row(["Item", "Number", "Condition"], bold=True, size=10, align=ends, fill=WASH, pad=(4, 4), header=True)
    things.row(["{% for thing in room.list %}{{ thing.item }}", "{{ thing.quantity }}",
                "{{ thing.condition }}{% endfor %}"], align=ends, bottom=(2, RULE), pad=(4, 4))
    para(doc, '{{ room.list | sum(attribute="quantity") }} '
              '{{ "item" if room.list | sum(attribute="quantity") == 1 else "items" }} in this room.{% endfor %}',
         style="Label", before=3)
    para(doc, "The Tenant has checked this inventory against the premises.", before=12)
    sign_here(doc, ("Tenant's initials and date", "Landlord's initials and date"), (7.7, 0.6, 7.7), space=30)

    foot = Grid(doc.sections[0].footer, (11.0, 5.0))
    _, pages = foot.row(["Tenancy agreement, {{ premises.unit }}, {{ premises.building }} · Initials: ________",
                         cell("Page ", align=RIGHT)], style="Footer", pad=(0, 0))
    field(pages.paragraphs[0], "PAGE")
    pages.paragraphs[0].add_run(" of ")
    field(pages.paragraphs[0], "NUMPAGES")
    return doc
