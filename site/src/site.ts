// Facts the marketing pages share. Change them here at release time.
export const VERSION = '0.10.0';
export const IMAGE = `ghcr.io/crafted-systems/rusticdoc:${VERSION}`;
export const REPO = 'https://github.com/crafted-systems/rusticdoc';

// rusticdoc Cloud. The dashboard is where people sign up and sign in; the API
// and the MCP server answer on their own names. PUBLIC_CLOUD_APP_URL points the
// dashboard links at another dashboard.
//
// Until production is deployed, the site and the docs name the staging
// addresses: staging.rusticdoc.com, api.staging.rusticdoc.com and
// mcp.staging.rusticdoc.com. At launch, set these back to app., api. and mcp.
// rusticdoc.com and replace the staging names in src/locales, src/llms.ts and
// src/content/docs, then run `npm run skills`.
export const CLOUD_APP = (import.meta.env.PUBLIC_CLOUD_APP_URL ?? 'https://staging.rusticdoc.com').replace(/\/$/, '');
export const CLOUD_SIGN_IN = `${CLOUD_APP}/sign-in`;
export const CLOUD_SIGN_UP = `${CLOUD_APP}/sign-up`;
export const CLOUD_API = 'https://api.staging.rusticdoc.com';
export const CLOUD_MCP = 'https://mcp.staging.rusticdoc.com/mcp';
export const SUPPORT_EMAIL = 'support@rusticdoc.com';
