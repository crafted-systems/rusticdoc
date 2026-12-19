import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { lstatSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';

export const names = ['rusticdoc-api', 'rusticdoc-cloud', 'rusticdoc-templates'];

// The release .skill files have a wrapper folder. Discovery archives instead
// need SKILL.md at the root. Only include tracked files in public skill paths.
export function skillPackage(name: string) {
  if (!names.includes(name)) throw new Error('Unknown skill');
  const cwd = resolve('../skills', name);
  const files = execFileSync('git', ['ls-files', '-z', '--', 'SKILL.md', 'references', 'scripts', 'examples'], { cwd })
    .toString().split('\0').filter(Boolean);
  for (const file of files) {
    if (!/^(SKILL\.md|(scripts|references|examples)\/[\w-]+\.[\w-]+)$/.test(file)
      || !lstatSync(resolve(cwd, file)).isFile()) throw new Error('Unexpected skill file ' + file);
  }
  const header = readFileSync(resolve(cwd, 'SKILL.md'), 'utf8').match(/^---\nname: (.+)\ndescription: (.+)\n/);
  if (!files.includes('SKILL.md') || !header || header[1] !== name) throw new Error('Invalid skill ' + name);
  const bytes = execFileSync('zip', ['-qX', '-', ...files], { cwd, maxBuffer: 8 * 1024 * 1024 });
  const digest = 'sha256:' + createHash('sha256').update(bytes).digest('hex');
  const entry = { name, description: header[2], type: 'archive', url: '/agents/' + name + '.zip', digest };
  return { bytes, entry };
}
