// Five calls with the generated TypeScript client against a running service
// with a store: version, template upload, render, metadata write and read.
// Run by sdk/check.sh, after the client is built.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import client from "../typescript/dist/index.js";

const { Configuration, PdfApi, RenderApi, ServiceApi, TemplatesApi } = client;
const [base, templatePath, dataPath] = process.argv.slice(2);
const config = new Configuration({ basePath: base });

const version = await new ServiceApi(config).version();
assert.match(version.version, /^0\.\d+\.\d+$/);

const template = await new TemplatesApi(config).uploadTemplate({
  template: new File([await readFile(templatePath)], "invoice.docx"),
});
assert.equal(template.format, "docx");

const pdf = await new RenderApi(config).render({
  renderJson: {
    templateId: template.id,
    data: JSON.parse(await readFile(dataPath, "utf8")),
    steps: ["convert"],
  },
});
const bytes = Buffer.from(await pdf.arrayBuffer());
assert.equal(bytes.subarray(0, 5).toString(), "%PDF-");

const titled = await new PdfApi(config).metadataWrite({
  files: new File([bytes], "invoice.pdf"),
  metadata: JSON.stringify({ Title: "TypeScript client" }),
});
const read = await new PdfApi(config).metadataRead({
  files: [new File([await titled.arrayBuffer()], "invoice.pdf")],
});
assert.equal(read["invoice.pdf"].Title, "TypeScript client");

console.log(`typescript: ok against ${version.version}, ${bytes.length} byte PDF`);
