// The docs as plain Markdown for language models, at /llms.txt (an index) and
// /llms-full.txt (every page), as https://llmstxt.org/ describes. Pages come in
// sidebar order, and site links become absolute so they work out of context.
import { getCollection, type CollectionEntry } from 'astro:content';
import { VERSION } from './site';

export const SITE = 'https://rusticdoc.com';

// The sidebar's sections, in its order.
const SECTIONS: Array<[string, string]> = [
  ['start', 'Start here'],
  ['cloud', 'rusticdoc Cloud'],
  ['operate', 'Self-host'],
  ['use-cases', 'Use cases'],
  ['gallery', 'Template gallery'],
  ['templates', 'Write templates'],
  ['guides', 'Use the API'],
  ['ai', 'Use with AI'],
  ['reference', 'Reference'],
  ['compare', 'Compare'],
  ['project', 'Project'],
];

export const SUMMARY = `rusticdoc is a document service written in Rust, at version ${VERSION}: an open-source engine you run yourself, and rusticdoc Cloud, which runs the same engine for you. It keeps document layout out of application code: templates are ordinary files made in Word, Excel, PowerPoint, an HTML editor or a PDF form tool. It fills Office (.docx, .xlsx, .pptx, .odt, .ods, .odp), text, HTML and PDF form templates from JSON, converts the result with LibreOffice or Fagus, and finishes it with PDF operations, in one multipart HTTP request or from the \`rusticdoc\` CLI.`;

export const DETAILS = `Things to know before writing templates or calls:

- Templates use a Jinja-style syntax evaluated by minijinja: \`{{ customer.name }}\`, \`{% for %}\`, \`{% if %}\` and filters. It is not Carbone's \`{d.field}\` or docxtemplater's \`{#items}\` syntax.
- A missing value stops the render with an error instead of printing nothing. \`POST /v1/templates/validate\` lists every problem in a template against sample data.
- \`image\` takes base64 or a data URL and never fetches a URL. HTML is laid out by Fagus with no browser, no JavaScript and no network.
- Calls go either to the reader's own deployment, usually on port 9027, with an \`X-Api-Key\` header when credentials are configured, or to rusticdoc Cloud at https://api.rusticdoc.com with an organisation's API key (\`rd_test_…\` or \`rd_live_…\`) as \`Authorization: Bearer\`. Both serve the same \`/v1\` paths, fields and errors.
- rusticdoc Cloud is also an MCP server at https://mcp.rusticdoc.com/mcp, on its Pro and Scale plans: https://rusticdoc.com/docs/mcp/
- For a Markdown copy of a guide, append \`index.md\` to its address, e.g. https://rusticdoc.com/docs/start/quickstart/index.md. For the generated HTTP API reference, use https://rusticdoc.com/openapi.json.
- [Document request examples](https://rusticdoc.com/agents/tasks.json) include the endpoint, multipart fields and guide for six operations. Use the read-only browser tool \`plan_rusticdoc_request\` with a listed topic for a request plan. Keep files and credentials out of planner inputs.
- [API catalogue](https://rusticdoc.com/.well-known/api-catalog) and [agent skill downloads with checksums](https://rusticdoc.com/.well-known/agent-skills/index.json).
- Agent skills for writing templates, calling the API and using rusticdoc Cloud are in the repository's \`skills/\` folder: https://github.com/crafted-systems/rusticdoc/tree/main/skills`;

type Page = CollectionEntry<'docs'>;

export async function pages(): Promise<Array<[string, Page[]]>> {
  // Pages one folder down, plus three that sit higher: the cloud's overview at
  // docs/cloud, the gallery's list of templates at docs/gallery, and the MCP
  // page at docs/mcp, which the cloud's OAuth metadata names as its documentation.
  const all = await getCollection('docs', (p) => (p.id.startsWith('docs/') && p.id.split('/').length === 3) || p.id === 'docs/cloud' || p.id === 'docs/gallery' || p.id === 'docs/mcp');
  const section = (p: Page) => (p.id === 'docs/mcp' ? 'ai' : p.id.split('/')[1]);
  const order = (p: Page) => p.data.sidebar?.order ?? Number.MAX_SAFE_INTEGER;
  return SECTIONS.map(([dir, label]) => [
    label,
    all
      .filter((p) => section(p) === dir)
      .sort((a, b) => order(a) - order(b) || a.data.title.localeCompare(b.data.title)),
  ]);
}

export const url = (p: Page) => `${SITE}/${p.id}/`;

// Ids of the pages written in Markdown, which pages/docs/[...slug]/index.md.ts
// serves as Markdown. Pages the OpenAPI plugin generates aren't among them.
let markdownIds: Promise<Set<string>> | undefined;
export function hasMarkdown(id: string): Promise<boolean> {
  markdownIds ??= getCollection('docs').then((all) => new Set(all.map((p) => p.id)));
  return markdownIds.then((ids) => ids.has(id));
}

// A page's Markdown with absolute links and without the code fence options only
// the site reads.
export function markdown(p: Page): string {
  return (p.body ?? '')
    // MDX pages: imports dropped, a tab's label as a heading, card links as list items.
    .replace(/^import .*;\n+/gm, '')
    .replace(/^<\/?Tabs[^>]*>\n?/gm, '')
    .replace(/^<TabItem label="([^"]+)">$/gm, '### $1')
    .replace(/^<\/TabItem>$/gm, '')
    .replace(/^\s*<LinkCard title="([^"]+)" description="([^"]+)" href="([^"]+)" \/>$/gm, '- [$1]($3): $2')
    .replace(/^<\/?CardGrid>\n?/gm, '')
    // The gallery: a card as a list item, and a picture of a page left out,
    // since one kept in src/assets has no address until the site is built.
    .replace(/^\s*<GalleryCard title="([^"]+)" description="([^"]+)" href="([^"]+)" image=\{\w+\} \/>$/gm, '- [$1]($3): $2')
    .replace(/^<\/?GalleryGrid>\n?/gm, '')
    .replace(/^!\[[^\]]*\]\(\.\.\/[^)]*\)\n+/gm, '')
    .replace(/^([ \t]*```[a-z]*)[ \t].*$/gm, '$1')
    // Starlight asides, :::note[Title] … :::, as block quotes.
    .replace(/^:::(\w+)(?:\[(.*?)\])?\n([\s\S]*?)\n:::$/gm, (_, kind: string, label: string | undefined, body: string) => {
      const heading = label ?? kind[0].toUpperCase() + kind.slice(1);
      return `> **${heading}**\n>\n${body.split('\n').map((l) => (l ? `> ${l}` : '>')).join('\n')}`;
    })
    .replace(/\]\((\/[^)\s]*)\)/g, (_, target) => `](${SITE}${target})`)
    .trim();
}

export function text(body: string): Response {
  return new Response(body, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
}
