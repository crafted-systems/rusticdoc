"""A delivery note with no prices, printed in German or English from one template."""
from kit import INK, RIGHT, RULE, WASH, Grid, cell, document, gap, pairs, para, properties, rule, sign_here

TITLE = "Delivery note"
SHORT = "#b42318"
SHORT_WASH = "#fef3f2"

# Every label is a key. The texts are custom document properties, under
# File > Properties > Custom in Word: `t.<key>` is the English text and
# `t.<key>.de` the German one. `lang` picks German, and a request's own `lang`
# field wins over it.
TEXTS = {
    "title": ("Delivery note", "Lieferschein"),
    "deliver_to": ("Deliver to", "Lieferadresse"),
    "order": ("Order", "Auftrag"),
    "reference": ("Your reference", "Ihr Zeichen"),
    "dispatched": ("Dispatched", "Versanddatum"),
    "carrier": ("Carrier", "Spediteur"),
    "tracking": ("Tracking", "Sendungsnummer"),
    "route": ("Route", "Leitcode"),
    "packages": ("Packages", "Packstücke"),
    "parcels.one": ("{count} parcel", "{count} Paket"),
    "parcels.other": ("{count} parcels", "{count} Pakete"),
    "weight": ("{kg} kg", "{kg} kg"),
    "track": ("Track this delivery", "Sendung verfolgen"),
    "code": ("Code", "Artikel"),
    "description": ("Description", "Bezeichnung"),
    "lot": ("Lot", "Charge"),
    "ordered": ("Ordered", "Bestellt"),
    "delivered": ("Delivered", "Geliefert"),
    "to_follow": ("To follow", "Rückstand"),
    "units": ("Units", "Stück"),
    "back_order": ("Still to follow, in a second delivery at no extra charge:",
                   "Noch offen, folgt in einer zweiten Lieferung ohne Mehrkosten:"),
    "complete": ("This delivery completes your order.", "Mit dieser Lieferung ist Ihr Auftrag vollständig."),
    "received": ("Received in good condition", "Ware in einwandfreiem Zustand erhalten"),
    "check": ("Check the packages against this note before you sign. Write any damage or shortage beside the item.",
              "Bitte prüfen Sie die Packstücke anhand dieses Lieferscheins, bevor Sie unterschreiben. "
              "Schäden oder Fehlmengen vermerken Sie bitte beim Artikel."),
    "name": ("Name", "Name"),
    "signature": ("Signature", "Unterschrift"),
    "date_time": ("Date and time", "Datum und Uhrzeit"),
}


def t(key, more=""):
    return '{{ "' + key + '" | t' + more + " }}"


def build():
    doc = document(TITLE)
    properties(doc, {"lang": "de"})
    for key, (english, german) in TEXTS.items():
        properties(doc, {f"t.{key}": english, f"t.{key}.de": german})

    head = Grid(doc, (9.6, 7.0))
    left, right = head.row(["{{ sender.name }}", cell(t("title"), align=RIGHT)], style="Title", valign="top",
                           pad=(0, 0))
    para(left, "{{ sender.address }}", style="Label", before=3)
    para(left, "{{ sender.phone }}", style="Label")
    para(right, "{{ number }}", bold=True, align=RIGHT, before=3)
    para(right, '{{ number | barcode("code128", width=160, height=30) }}', align=RIGHT, before=4)

    rule(doc, color=INK, weight=8, before=10, after=14)

    blocks = Grid(doc, (5.6, 0.4, 7.9, 2.7))
    to, _, facts, code = blocks.row([None] * 4, valign="top", pad=(0, 0), inset=False)
    para(to, t("deliver_to"), style="Label")
    para(to, "{{ deliver_to.name }}", bold=True, size=11)
    para(to, "{{ deliver_to.contact }}")
    para(to, "{{ deliver_to.street }}")
    para(to, "{{ deliver_to.postcode }} {{ deliver_to.city }}")
    pairs(facts, (
        (t("order"), "{{ order_number }}"),
        (t("reference"), '{{ customer_reference | default("–", true) }}'),
        # %A and %B print the day and the month in the document's language.
        (t("dispatched"), '{{ dispatched | date("%A, %d %B %Y") }}'),
        (t("carrier"), "{{ carrier }}"),
        (t("tracking"), "{{ tracking_number }}"),
        # A sorting code in plain capitals: BRE for Bremen, MUN for München.
        (t("route"), "{{ (deliver_to.city | unaccent | upper)[:3] }}-{{ deliver_to.postcode }}"),
        (t("packages"), t("parcels", "(count=packages)") + ", " + t("weight", "(kg=weight_kg | number(1))")),
    ), (3.1, 4.8))
    para(code, '{{ tracking_url | barcode("qr", size=72) }}', align=RIGHT)
    para(code, t("track"), style="Label", align=RIGHT, before=2)

    gap(doc, 18)
    items = Grid(doc, (2.6, 6.2, 2.0, 1.9, 1.9, 2.0), flush=False, full_width=True)
    ends = (None, None, None, RIGHT, RIGHT, RIGHT)
    # The lot column goes when no item has a lot number.
    items.row([t("code"), t("description"),
               t("lot") + '{% if items | selectattr("lot") | list | length == 0 %}{{ drop("column") }}{% endif %}',
               t("ordered"), t("delivered"), t("to_follow")], size=8.5, bold=True, align=ends,
              fill=WASH, pad=(5, 5), header=True)
    # A line that came short is printed in red on a tinted row.
    items.row(["{% for item in items %}{{ item.sku }}", "{{ item.name }}", '{{ item.lot | default("", true) }}',
               "{{ item.ordered }}", cell("{{ item.delivered }}", bold=True),
               "{% if item.ordered > item.delivered %}"
               '{{ (item.ordered - item.delivered) | color("' + SHORT + '", background="' + SHORT_WASH + '", scope="row") }}'
               "{% else %}0{% endif %}{% endfor %}"],
              align=ends, bottom=(2, RULE), pad=(5, 5))
    items.row([cell(t("units"), span=2, bold=True), None, '{{ items | sum(attribute="ordered") }}',
               cell('{{ items | sum(attribute="delivered") }}', bold=True),
               '{{ items | sum(attribute="ordered") - items | sum(attribute="delivered") }}'],
              align=ends, top=(6, INK), pad=(6, 6))

    gap(doc, 10)
    # The loop keeps only the lines that came short, and its else covers a full delivery.
    para(doc, "{% for item in items if item.ordered > item.delivered %}"
              "{% if loop.first %}" + t("back_order") + " {% endif %}"
              "{{ item.ordered - item.delivered }} × {{ item.name }}{{ \".\" if loop.last else \"; \" }}"
              "{% else %}" + t("complete") + "{% endfor %}")
    para(doc, "{% if notes is not empty %}{{ notes }}{% endif %}", before=4)

    gap(doc, 22)
    para(doc, t("received"), style="Heading 2")
    para(doc, t("check"), style="Label")
    sign_here(doc, (t("name"), t("signature"), t("date_time")), (5.6, 0.6, 5.6, 0.6, 4.2))
    return doc
