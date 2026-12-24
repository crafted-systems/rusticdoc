import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import sitemap from '@astrojs/sitemap';
import starlightOpenAPI, { createOpenAPISidebarGroup } from 'starlight-openapi';
import { prepareApiSpec } from './scripts/api-spec.mjs';
import { rename, rmdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

// The languages of the marketing pages besides English, as in src/i18n.ts.
const TRANSLATIONS = ['fr', 'de', 'es'];

// The Worker answers a path with no page with the nearest 404.html above it,
// so a missing page under /fr/ gets the French one. Astro writes only the
// English one as 404.html; this moves each language's into place.
const notFoundPages = {
  name: 'not-found-pages',
  hooks: {
    'astro:build:done': async ({ dir }) => {
      for (const lang of TRANSLATIONS) {
        const folder = fileURLToPath(new URL(`${lang}/404/`, dir));
        await rename(`${folder}index.html`, fileURLToPath(new URL(`${lang}/404.html`, dir)));
        await rmdir(folder);
      }
    },
  },
};

// The HTTP API reference is built from the service's OpenAPI description. This
// placeholder marks where its pages go in the sidebar.
const httpApi = createOpenAPISidebarGroup();

export default defineConfig({
  site: 'https://rusticdoc.com',
  trailingSlash: 'always',
  devToolbar: { enabled: false },
  // Moved pages redirect in public/_redirects, not in Astro's `redirects`: on a
  // static build those become 200 pages with a canonical tag, which Google
  // reports as alternates instead of following them as moves.
  // Keep small fonts as files: the site's CSP has no data: in font-src.
  vite: { build: { assetsInlineLimit: 0 } },
  integrations: [
    starlight({
      title: 'rusticdoc',
      description: 'Keep document layout out of your code: fill Office, HTML and PDF templates from JSON, convert them with LibreOffice and finish them with PDF operations. Run the open-source engine in your own container, or use rusticdoc Cloud.',
      logo: { light: './src/assets/logo-light.svg', dark: './src/assets/logo-dark.svg', alt: '' },
      favicon: '/favicon.svg',
      disable404Route: true,
      social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/crafted-systems/rusticdoc' }],
      editLink: { baseUrl: 'https://github.com/crafted-systems/rusticdoc/edit/main/site/' },
      lastUpdated: false,
      // Starlight sets og:title and og:description per page; the share image
      // and the pointers for agents are the same everywhere.
      head: [
        { tag: 'meta', attrs: { property: 'og:image', content: 'https://rusticdoc.com/og.png' } },
        { tag: 'meta', attrs: { property: 'og:image:width', content: '1200' } },
        { tag: 'meta', attrs: { property: 'og:image:height', content: '630' } },
        { tag: 'meta', attrs: { property: 'og:image:alt', content: 'rusticdoc: keep document layout out of your code, fill templates from JSON' } },
        { tag: 'meta', attrs: { name: 'twitter:image', content: 'https://rusticdoc.com/og.png' } },
        { tag: 'link', attrs: { rel: 'api-catalog', type: 'application/linkset+json', href: '/.well-known/api-catalog' } },
        { tag: 'link', attrs: { rel: 'help', type: 'application/json', href: '/.well-known/agent-skills/index.json', title: 'Agent skills' } },
        { tag: 'link', attrs: { rel: 'help', type: 'application/json', href: '/agents/tasks.json', title: 'Document request examples' } },
        { tag: 'link', attrs: { rel: 'alternate', type: 'text/plain', href: '/llms.txt', title: 'Documentation for language models' } },
      ],
      routeMiddleware: './src/routeData.ts',
      components: {
        Header: './src/components/Header.astro',
        ThemeProvider: './src/components/ThemeProvider.astro',
        ThemeSelect: './src/components/ThemeSwitch.astro',
        PageTitle: './src/components/PageTitle.astro',
      },
      customCss: ['./src/styles/fonts.css', './src/styles/tokens.css', './src/styles/docs.css'],
      // Code block settings live in ec.config.mjs: they use functions, which
      // Expressive Code reads only from there.
      expressiveCode: true,
      plugins: [
        starlightOpenAPI([
          {
            base: 'docs/reference/api',
            // The service's description with the site's additions: a base
            // URL and a checked curl example for every operation.
            schema: prepareApiSpec(),
            sidebar: {
              label: 'HTTP API',
              collapsed: true,
              group: httpApi,
              operations: { badges: true, labels: 'summary', sort: 'document' },
            },
          },
        ]),
      ],
      sidebar: [
        { label: 'Start here', items: [{ autogenerate: { directory: 'docs/start' } }] },
        { label: 'rusticdoc Cloud', items: [{ autogenerate: { directory: 'docs/cloud' } }] },
        { label: 'Self-host', items: [{ autogenerate: { directory: 'docs/operate' } }] },
        { label: 'Use cases', items: [{ autogenerate: { directory: 'docs/use-cases' } }] },
        { label: 'Template gallery', collapsed: true, items: [{ autogenerate: { directory: 'docs/gallery' } }] },
        { label: 'Write templates', items: [{ autogenerate: { directory: 'docs/templates' } }] },
        { label: 'Use the API', items: [{ autogenerate: { directory: 'docs/guides' } }] },
        {
          label: 'Use with AI',
          items: [
            { autogenerate: { directory: 'docs/ai' } },
            { slug: 'docs/mcp', badge: { text: 'Cloud', variant: 'note' } },
          ],
        },
        {
          label: 'Reference',
          items: [
            httpApi,
            { slug: 'docs/reference/configuration' },
            { slug: 'docs/reference/cli' },
            { slug: 'docs/reference/errors' },
          ],
        },
        { label: 'Compare', collapsed: true, items: [{ autogenerate: { directory: 'docs/compare' } }] },
        {
          label: 'Project',
          items: [{ autogenerate: { directory: 'docs/project' } }],
        },
      ],
    }),
    // The 404 pages are not pages to find.
    sitemap({ filter: (page) => !page.endsWith('/404/') }),
    notFoundPages,
  ],
});
