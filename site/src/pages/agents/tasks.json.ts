import spec from '../../../.cache/openapi.json';
import { CLOUD_API, CLOUD_MCP } from '../../site';
import { SITE } from '../../seo';

// Publish only illustrative multipart inputs. Planners never receive files,
// credentials or endpoints supplied by a visitor.
const examples = [
  ['render', 'Generate an invoice PDF from a Word template', 'start/quickstart',
    { template: 'invoice.docx', data: '{"customer":{"name":"Ada"}}', steps: 'convert' }],
  ['convert', 'Convert a finished document to PDF', 'guides/convert', { files: 'report.docx' }],
  ['fields', 'List the fields on a PDF form', 'templates/pdf-templates/#list-the-fields', { files: 'form.pdf' }],
  ['fill', 'Fill a PDF using the field names returned by fields', 'templates/pdf-templates/#fill-a-form',
    { files: 'form.pdf', data: '{"name":"Ada"}' }],
  ['validate', 'Check a template against sample data', 'templates/validate',
    { template: 'invoice.docx', data: '{"customer":{"name":"Ada"}}' }],
  ['batch', 'Create one letter per customer in a ZIP', 'templates/batch',
    { template: 'letter.docx', data: '{"customers":[{"name":"Ada"},{"name":"Sam"}]}', splitBy: 'customers' }],
] as const;

export const GET = () => {
  const tasks = examples.map(([topic, title, guide, fields]) => {
    const route = Object.entries(spec.paths).find(([, methods]) =>
      'post' in methods && methods.post.operationId === topic);
    if (!route) throw new Error('Missing POST operation ' + topic);
    return {
      topic, title, method: 'POST', path: route[0], encoding: 'multipart/form-data',
      exampleFields: fields,
      source: SITE + '/docs/' + guide + (guide.includes('#') ? '' : '/'),
      reference: SITE + '/docs/reference/api/operations/' + topic + '/',
    };
  });
  return Response.json({
    tool: 'plan_rusticdoc_request',
    instruction: 'Choose a rusticdoc document operation and get its HTTP request format and sample fields. This planner accepts only a topic. It never sends documents or runs requests.',
    openapi: SITE + '/openapi.json',
    cloud: { origin: CLOUD_API, authentication: 'Use a test key as a Bearer token in your application.', guide: SITE + '/docs/cloud/api-keys/' },
    selfHosted: { guide: SITE + '/docs/start/install/', authentication: SITE + '/docs/guides/authentication/' },
    mcp: { endpoint: CLOUD_MCP, transport: 'Streamable HTTP', plans: ['Free', 'Starter', 'Pro', 'Scale'], guide: SITE + '/docs/mcp/' },
    tasks,
  });
};
