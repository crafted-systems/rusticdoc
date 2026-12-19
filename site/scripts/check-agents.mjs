import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';

const load = (path) => readFileSync(new URL('../dist' + path, import.meta.url));
const json = (path) => JSON.parse(load(path));
function checkLink(href) {
  const { origin, pathname, hash } = new URL(href);
  assert.equal(origin, 'https://rusticdoc.com');
  const bytes = load(pathname.endsWith('/') ? pathname + 'index.html' : pathname);
  if (hash) assert.ok(bytes.includes('id="' + hash.slice(1) + '"'), href);
}

const { skills } = json('/.well-known/agent-skills/index.json');
assert.deepEqual(skills.map(skill => skill.name).sort(), ['rusticdoc-api', 'rusticdoc-cloud', 'rusticdoc-templates']);
for (const skill of skills) {
  assert.equal(skill.type, 'archive');
  assert.equal(skill.url, '/agents/' + skill.name + '.zip');
  const bytes = load(skill.url);
  assert.equal('sha256:' + createHash('sha256').update(bytes).digest('hex'), skill.digest);
  const archive = new URL('../dist' + skill.url, import.meta.url);
  const source = execFileSync('unzip', ['-p', fileURLToPath(archive), 'SKILL.md'], { encoding: 'utf8' });
  assert.ok(source.startsWith(`---\nname: ${skill.name}\ndescription: ${skill.description}\n`));
}

const { linkset } = json('/.well-known/api-catalog');
const { cloud, mcp, openapi, selfHosted, tasks } = json('/agents/tasks.json');
assert.deepEqual(linkset[0].item.map(item => item.href), [cloud.origin, mcp.endpoint]);
assert.equal(linkset.find(item => item.anchor === cloud.origin)['service-desc'][0].href, openapi);
assert.equal(linkset.find(item => item.anchor === mcp.endpoint)['service-doc'][0].href, mcp.guide);
for (const item of linkset) for (const doc of item['service-doc'] ?? []) checkLink(doc.href);
for (const link of [openapi, cloud.guide, selfHosted.guide, selfHosted.authentication]) checkLink(link);
const spec = json('/openapi.json');
assert.equal(new Set(tasks.map(t => t.topic)).size, 6);
for (const task of tasks) {
  checkLink(task.source);
  checkLink(task.reference);
  const op = spec.paths[task.path][task.method.toLowerCase()];
  assert.equal(task.topic, op.operationId);
  const form = op.requestBody.content[task.encoding].schema.$ref.split('/').at(-1);
  const { properties, required } = spec.components.schemas[form];
  for (const name in task.exampleFields) assert.ok(Object.hasOwn(properties, name), name);
  for (const name of required ?? []) assert.ok(Object.hasOwn(task.exampleFields, name), name);
  if (task.exampleFields.data) {
    const data = JSON.parse(task.exampleFields.data);
    if (task.topic === 'batch') assert.ok(Array.isArray(data[task.exampleFields.splitBy]));
  }
}
console.log(`${skills.length} skill downloads, API catalogue and ${tasks.length} multipart examples checked`);
