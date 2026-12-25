"""The page of the Factur-X and ZUGFeRD invoice, in French."""
from einvoice import layout

TITLE = "Factur-X and ZUGFeRD invoice"

WORDS = {
    "invoice": "Facture", "vat_id": "TVA", "legal_id": "SIREN", "bill_to": "Facturé à",
    "issued": "Date d’émission", "delivered": "Date de livraison", "due": "Échéance",
    "reference": "Votre référence", "order": "Bon de commande",
    "item": "Désignation", "qty": "Qté", "price": "Prix unitaire HT", "amount": "Montant HT",
    "net": "Total HT", "vat": "TVA", "total": "Net à payer", "pay": "Règlement par virement", "quote": "référence",
    "note": "Facture électronique Factur-X, profil EN 16931 : ses données sont jointes à ce PDF dans le fichier "
            "factur-x.xml.",
}


def build():
    return layout(TITLE, WORDS, "fr", "%d/%m/%Y", mentions=True)
