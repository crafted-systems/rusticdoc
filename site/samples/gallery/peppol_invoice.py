"""The page of the Peppol invoice, in Dutch: the PDF that travels inside the UBL file."""
from einvoice import layout

TITLE = "Peppol invoice"

WORDS = {
    "invoice": "Factuur", "vat_id": "Btw", "bill_to": "Gefactureerd aan",
    "issued": "Factuurdatum", "delivered": "Leverdatum", "due": "Vervaldatum",
    "reference": "Uw referentie", "order": "Bestelnummer",
    "item": "Omschrijving", "qty": "Aantal", "price": "Eenheidsprijs", "amount": "Bedrag excl. btw",
    "net": "Totaal excl. btw", "vat": "Btw", "total": "Te betalen", "pay": "Betaling per overschrijving",
    "quote": "mededeling",
    "note": "Deze factuur is via Peppol verstuurd als UBL-bestand (Peppol BIS Billing 3.0). Deze pdf zit als "
            "bijlage in dat bestand; het UBL-bestand is de factuur.",
}


def build():
    return layout(TITLE, WORDS, "nl-be", "%d/%m/%Y")
