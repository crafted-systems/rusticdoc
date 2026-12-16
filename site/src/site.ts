// Facts the marketing pages share. Change them here at release time.
export const VERSION = '0.10.0';
export const IMAGE = `ghcr.io/crafted-systems/rusticdoc:${VERSION}`;
export const REPO = 'https://github.com/crafted-systems/rusticdoc';

// rusticdoc Cloud. The dashboard is where people sign up and sign in; the API
// and the MCP server answer on their own names. A staging build points the
// dashboard links at staging with PUBLIC_CLOUD_APP_URL, so a reviewer can
// follow them; the docs always name the production addresses.
export const CLOUD_APP = (import.meta.env.PUBLIC_CLOUD_APP_URL ?? 'https://app.rusticdoc.com').replace(/\/$/, '');
export const CLOUD_SIGN_IN = `${CLOUD_APP}/sign-in`;
export const CLOUD_SIGN_UP = `${CLOUD_APP}/sign-up`;
export const CLOUD_API = 'https://api.rusticdoc.com';
export const CLOUD_MCP = 'https://mcp.rusticdoc.com/mcp';
export const SUPPORT_EMAIL = 'support@rusticdoc.com';
