"""Five calls with the generated Python client against a running service with
a store: version, template upload, render, metadata write and read. Run by
sdk/check.sh, with the client installed."""
import json
import re
import sys

import rusticdoc

base, template_path, data_path = sys.argv[1:4]

with rusticdoc.ApiClient(rusticdoc.Configuration(host=base)) as client:
    version = rusticdoc.ServiceApi(client).version()
    assert re.fullmatch(r"0\.\d+\.\d+", version.version), version.version

    template = rusticdoc.TemplatesApi(client).upload_template(template=template_path)
    assert template.format == "docx", template.format

    with open(data_path) as f:
        data = json.load(f)
    pdf = rusticdoc.RenderApi(client).render(
        rusticdoc.RenderJson(template_id=template.id, data=data, steps=["convert"])
    )
    assert bytes(pdf[:5]) == b"%PDF-", pdf[:5]

    titled = rusticdoc.PdfApi(client).metadata_write(
        files=("invoice.pdf", bytes(pdf)), metadata=json.dumps({"Title": "Python client"})
    )
    read = rusticdoc.PdfApi(client).metadata_read(files=[("invoice.pdf", bytes(titled))])
    assert read["invoice.pdf"]["Title"] == "Python client", read

print(f"python: ok against {version.version}, {len(pdf)} byte PDF")
