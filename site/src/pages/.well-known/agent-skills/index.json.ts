import { names, skillPackage } from '../../../skillPackages';

export const GET = () => Response.json({
  $schema: 'https://schemas.agentskills.io/discovery/0.2.0/schema.json',
  skills: names.map((name) => skillPackage(name).entry),
});
