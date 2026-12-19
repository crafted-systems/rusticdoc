// Starlight route middleware: what every docs page adds to its <head> for
// search engines and agents.
//   - a fuller <title> and og:title where the page sets `seoTitle`
//   - a link to the page as Markdown, served by pages/docs/[...slug]/index.md.ts
//   - page metadata and breadcrumbs as schema.org JSON-LD
import { defineRouteMiddleware } from '@astrojs/starlight/route-data';
import { SITE, breadcrumbs, graph, organization, software, website } from './seo';
import { hasMarkdown } from './llms';
import { apiPages } from './apiSearch';

export const onRequest = defineRouteMiddleware(async (context) => {
  const route = context.locals.starlightRoute;
  const { entry, head } = route;
  const path = context.url.pathname;

  const api = apiPages.get(path);
  const seoTitle = entry.data.seoTitle ?? api?.title;
  const description = entry.data.description ?? api?.description;
  if (seoTitle) {
    for (const tag of head) {
      if (tag.tag === 'title') tag.content = `${seoTitle} | rusticdoc`;
      if (tag.tag !== 'meta' || !tag.attrs) continue;
      if (tag.attrs.property === 'og:title') tag.attrs.content = seoTitle;
      if (description && (tag.attrs.name === 'description' || tag.attrs.property === 'og:description')) {
        tag.attrs.content = description;
      }
    }
  }

  // Only pages written in Markdown have a Markdown version.
  const isGuide = await hasMarkdown(entry.id);
  if (isGuide) {
    head.push({ tag: 'link', attrs: { rel: 'alternate', type: 'text/markdown', href: `${path}index.md` }, content: '' });
  }

  const trail = [
    { name: 'rusticdoc', url: `${SITE}/` },
    { name: 'Documentation', url: `${SITE}/docs/` },
  ];
  const url = new URL(path, SITE).href;
  const isIndex = path === '/docs/';
  if (!isIndex) trail.push({ name: api?.title ?? entry.data.title, url });
  const crumbs = { ...breadcrumbs(trail), '@id': `${url}#breadcrumbs` };
  const page = {
    '@type': isIndex ? 'CollectionPage' : 'WebPage',
    '@id': `${url}#page`,
    url,
    name: seoTitle ?? entry.data.title,
    description,
    inLanguage: 'en',
    isPartOf: { '@id': website['@id'] },
    publisher: { '@id': organization['@id'] },
    about: { '@id': software['@id'], name: software.name, url: software.url },
    breadcrumb: { '@id': crumbs['@id'] },
    mainEntity: isGuide && !isIndex ? {
      '@type': 'TechArticle',
      '@id': `${url}#guide`,
      headline: entry.data.title,
      description,
      author: { '@id': organization['@id'] },
      mainEntityOfPage: { '@id': `${url}#page` },
      about: { '@id': software['@id'] },
    } : undefined,
  };
  head.push({ tag: 'script', attrs: { type: 'application/ld+json' }, content: graph(organization, website, page, crumbs) });
});
