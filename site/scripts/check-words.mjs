// Checks that every language of the marketing pages has what English has:
// the same keys and list lengths, and in each string the same {placeholders}
// and HTML tags as the English it translates. src/i18n.ts names the languages.
import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';

const dir = path.join(import.meta.dirname, '../src/locales');
const read = (code) => JSON.parse(readFileSync(path.join(dir, `${code}.json`), 'utf8'));

function flatten(value, prefix = '', out = new Map()) {
  if (typeof value === 'string') out.set(prefix, value);
  else for (const [key, child] of Object.entries(value)) flatten(child, prefix ? `${prefix}.${key}` : key, out);
  return out;
}
const placeholders = (s) => (s.match(/\{\w+\}/g) ?? []).sort().join(' ');
const tags = (s) => (s.match(/<\/?[a-z]+/g) ?? []).sort().join(' ');

const english = flatten(read('en'));
const problems = [];
const codes = readdirSync(dir).filter((f) => f.endsWith('.json')).map((f) => f.slice(0, -5)).filter((c) => c !== 'en');
for (const code of codes) {
  const theirs = flatten(read(code));
  for (const [key, text] of english) {
    const translated = theirs.get(key);
    if (translated === undefined) { problems.push(`${code}: ${key} is missing`); continue; }
    if (!translated.trim()) problems.push(`${code}: ${key} is empty`);
    if (placeholders(translated) !== placeholders(text)) problems.push(`${code}: ${key} has placeholders ${placeholders(translated) || 'none'}, English has ${placeholders(text) || 'none'}`);
    if (tags(translated) !== tags(text)) problems.push(`${code}: ${key} has tags ${tags(translated) || 'none'}, English has ${tags(text) || 'none'}`);
  }
  for (const key of theirs.keys()) if (!english.has(key)) problems.push(`${code}: ${key} is not in English`);
}
if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log(`The words are complete in ${codes.length} languages besides English.`);
