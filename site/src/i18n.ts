// The languages of the marketing pages: the home page, About, the 404 page
// and the menus and footer around them. English is the source and lives at
// the root; each other language has the same pages under its code, as /fr/
// and /fr/about/. The docs and the blog are in English only.
//
// The words are in src/locales/<code>.json, one file per language with the
// same keys. `npm run check:words` fails on a missing key, placeholder or tag.
// A new language also goes in TRANSLATIONS in astro.config.mjs.
import en from './locales/en.json';
import sw from './locales/sw.json';
import fr from './locales/fr.json';
import de from './locales/de.json';
import es from './locales/es.json';

export const LANGUAGES = [
  { code: 'en', name: 'English' },
  { code: 'sw', name: 'Kiswahili' },
  { code: 'fr', name: 'Français' },
  { code: 'de', name: 'Deutsch' },
  { code: 'es', name: 'Español' },
] as const;

export type Lang = (typeof LANGUAGES)[number]['code'];
export type Words = typeof en;

const WORDS: Record<Lang, Words> = { en, sw, fr, de, es };

/** The languages other than English, which are built under their own path. */
export const TRANSLATIONS = LANGUAGES.map((l) => l.code).filter((code) => code !== 'en');

/** Every word of the marketing pages in one language. */
export const words = (lang: Lang): Words => WORDS[lang];

/** The pages that exist in every language, by their English path. */
const TRANSLATED = ['/', '/about/'];

/**
 * A link to a site page in a language: '/about/' becomes '/fr/about/' and
 * '/#formats' becomes '/fr/#formats'. Links to pages that are only in English,
 * such as the docs and the blog, stay as they are.
 */
export function localize(lang: Lang, href: string): string {
  if (lang === 'en' || !href.startsWith('/')) return href;
  const [path] = href.split('#');
  return TRANSLATED.includes(path) ? `/${lang}${href}` : href;
}

/** True when the English page at this path has a version in every language. */
export const isTranslated = (path: string) => TRANSLATED.includes(path);

/**
 * Puts values into a string's `{name}` placeholders. The strings are the
 * site's own, so those holding links are drawn with set:html.
 */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (whole, name: string) => (name in values ? String(values[name]) : whole));
}
