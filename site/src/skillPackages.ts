import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { lstatSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { zipSync, type Zippable } from 'fflate';

export const names = ['rusticdoc-api', 'rusticdoc-cloud', 'rusticdoc-templates'];

// The release .skill files have a wrapper folder. Discovery archives instead
// need SKILL.md at the root. Only include tracked files in public skill paths.
export function skillPackage(name: string) {
  if (!names.includes(name)) throw new Error('Unknown skill');
  const cwd = resolve('../skills', name);
  const files = execFileSync('git', ['ls-files', '-z', '--', 'SKILL.md', 'references', 'scripts', 'examples'], { cwd })
    .toString().split('\0').filter(Boolean);
  const contents: Zippable = {};
  for (const file of files) {
    const path = resolve(cwd, file);
    const stat = lstatSync(path);
    if (!/^(SKILL\.md|(scripts|references|examples)\/[\w-]+\.[\w-]+)$/.test(file)
      || !stat.isFile()) throw new Error('Unexpected skill file ' + file);
    const mode = stat.mode & 0o111 ? 0o100755 : 0o100644;
    contents[file] = [readFileSync(path), { os: 3, attrs: mode << 16 }];
  }
  const header = readFileSync(resolve(cwd, 'SKILL.md'), 'utf8').match(/^---\nname: (.+)\ndescription: (.+)\n/);
  if (!files.includes('SKILL.md') || !header || header[1] !== name) throw new Error('Invalid skill ' + name);
  // The index and downloads build independently. A fixed ZIP timestamp
  // gives both the same bytes even on different machines.
  const bytes = zipSync(contents, { mtime: new Date(2000, 0, 1) });
  const digest = 'sha256:' + createHash('sha256').update(bytes).digest('hex');
  const entry = { name, description: header[2], type: 'archive', url: '/agents/' + name + '.zip', digest };
  return { bytes, entry };
}
