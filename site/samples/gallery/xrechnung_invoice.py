"""The page of the XRechnung invoice, in German, for the copy that goes inside a PDF."""
from einvoice import layout

TITLE = "XRechnung invoice"

WORDS = {
    "invoice": "Rechnung", "vat_id": "USt-IdNr.", "bill_to": "Rechnungsempfänger",
    "issued": "Rechnungsdatum", "delivered": "Leistungsdatum", "due": "Fällig am",
    "reference": "Leitweg-ID", "order": "Bestellnummer",
    "item": "Bezeichnung", "qty": "Menge", "price": "Einzelpreis netto", "amount": "Betrag netto",
    "net": "Nettobetrag", "vat": "Umsatzsteuer", "total": "Rechnungsbetrag", "pay": "Zahlung per Überweisung",
    "quote": "Verwendungszweck",
    "note": "Elektronische Rechnung nach XRechnung 3.0: Die Rechnungsdaten liegen diesem PDF als xrechnung.xml bei. "
            "Maßgeblich ist die XML-Datei.",
}


def build():
    return layout(TITLE, WORDS, "de", "%d.%m.%Y")
