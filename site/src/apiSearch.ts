// astro.config.mjs prepares this same OpenAPI document for Starlight.
import spec from '../.cache/openapi.json';

const base = '/docs/reference/api/';
type Metadata = { title: string; description: string };
export const apiPages = new Map<string, Metadata>([
  [base, {
    title: 'HTTP API reference',
    description: 'Look up rusticdoc endpoints, request fields and responses for document generation, conversion and PDF tools. Examples cover curl, Node.js, Python and Go.',
  }],
]);

// Include the inputs people need to choose between similar operations.
const answers: Record<string, string> = {
  render: 'Fill a template from JSON. Send a file or a stored template ID and use steps=convert to get a PDF.',
  convert: 'Upload finished documents in the files field to convert them to PDF. No template data is needed.',
  batch: 'Render one file per record in a JSON array. Set splitBy to the array path and download the files as a ZIP.',
  fields: 'Read the names, types, page numbers and current values of the form fields in a PDF.',
  fill: 'Fill a PDF form with JSON keyed by field name. You can flatten the result to keep the values on the page.',
  validate: 'Check a template against sample JSON for syntax errors and missing values before generating a document.',
  getJob: 'Check the status of a background job. The Retry-After header tells you when to check again.',
  getJobResult: 'Download a completed background job’s output using the job ID.',
  health: 'Check whether the rusticdoc service is running. The readiness endpoint checks whether it can take work.',
  ready: 'Check whether a replica is ready to process documents, including whether its stored fonts and assets are up to date.',
  version: 'Find the versions and paths of the document engines in this deployment.',
  metrics: 'Read the service metrics in Prometheus text format.',
  previewDraft: 'Render a single page of an uploaded template as a PNG with sample data, without saving the template.',
  previewTemplate: 'Preview a page of a stored template as a PNG using sample data.',
  draftVariables: 'List the JSON fields an uploaded template reads, including fields inside loops.',
  templateVariables: 'List the JSON paths and arrays a stored template reads so you can prepare the input data.',
  reload: 'Rescan the font directories and restart idle LibreOffice workers to pick up font changes.',
  split: 'Split a PDF by page range or at regular intervals. Multiple files come back in a ZIP.',
  metadata_write: 'Update selected PDF metadata fields and keep the other values.',
  xml_validate: 'Check an invoice against EN 16931 using the validator configured on your rusticdoc server.',
};

for (const [path, methods] of Object.entries(spec.paths)) {
  for (const [method, operation] of Object.entries(methods)) {
    const { operationId, summary, description } = operation;
    const request = `${method.toUpperCase()} ${path}`;
    const firstSentence = description.replace(/\s+/g, ' ').replaceAll('`', '').split(/(?<=\.) /)[0];
    const answer = answers[operationId] ?? firstSentence;
    apiPages.set(`${base}operations/${operationId.toLowerCase()}/`, {
      title: `${summary} · ${request}`,
      description: `${request} — ${answer}`,
    });
  }
}

const groups: Record<string, string> = {
  render: 'Fill one document from JSON, create a batch of files or validate a template against sample data.',
  convert: 'Convert Office files and HTML to PDF and choose which processing steps to apply to the result.',
  pdf: 'Find the rusticdoc API calls for merging, splitting, rotating and signing PDFs or editing bookmarks and metadata.',
  'pdf-forms': 'List fields in an existing PDF and fill them from JSON. You can also flatten the completed form.',
  templates: 'Store, preview and retrieve templates by ID. Use an alias to change the template an application uses.',
  jobs: 'Track an asynchronous document request by job ID and download the result when processing finishes.',
  fonts: 'Find out which fonts the document engine can use, upload a font or reload a mounted font directory.',
  assets: 'Manage the images and stylesheets that rusticdoc templates use. List, upload, download or delete assets by name.',
  service: 'Check service health, readiness and engine versions or read the metrics for a running rusticdoc instance.',
};

for (const tag of spec.tags) {
  const slug = tag.name.toLowerCase().replaceAll(' ', '-');
  apiPages.set(`${base}operations/tags/${slug}/`, {
    title: `${tag.name} · HTTP API`,
    description: groups[slug] ?? tag.description,
  });
}
