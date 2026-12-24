#!/usr/bin/env python3
"""Writes the gallery's Word templates: build.py <folder> [name ...]."""
import importlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import save  # noqa: E402

NAMES = ["receipt", "quotation", "purchase-order", "delivery-note", "payslip", "customer-statement",
         "certificate", "offer-letter", "tenancy-agreement", "school-fee-statement", "loan-repayment-schedule"]

if __name__ == "__main__":
    out = Path(sys.argv[1])
    for name in sys.argv[2:] or NAMES:
        save(importlib.import_module(name.replace("-", "_")).build(), out / f"{name}.docx")
