import type { APIRoute } from 'astro';
import { names, skillPackage } from '../../skillPackages';

export const getStaticPaths = () => names.map((name) => ({ params: { name } }));
export const GET: APIRoute = ({ params }) =>
  new Response(new Uint8Array(skillPackage(params.name!).bytes), { headers: { 'Content-Type': 'application/zip' } });
