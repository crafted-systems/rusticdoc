#!/usr/bin/env python3
"""Writes the gallery's Word and Excel templates: build.py <folder> [name ...]."""
import importlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import save  # noqa: E402

# Word templates: each is a module whose build() returns the document.
NAMES = ["receipt", "quotation", "purchase-order", "delivery-note", "payslip", "customer-statement",
         "certificate", "offer-letter", "tenancy-agreement", "school-fee-statement", "loan-repayment-schedule",
         "gift-voucher", "factur-x-invoice", "xrechnung-invoice", "peppol-invoice"]
# Excel templates: each is a module whose write() saves the workbook.
WORKBOOKS = ["timesheet"]
# HTML templates are written by hand and kept beside the samples: nothing builds them.
PAGES = {"sales-report": "Sales report", "order-confirmation": "Order confirmation email"}

if __name__ == "__main__":
    out = Path(sys.argv[1])
    for name in sys.argv[2:] or NAMES + WORKBOOKS:
        module = importlib.import_module(name.replace("-", "_"))
        if name in WORKBOOKS:
            module.write(out / module.FILE)
        else:
            save(module.build(), out / f"{name}.docx")
