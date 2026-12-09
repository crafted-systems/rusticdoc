// The repository's star count for the top bar, read once per build from
// GitHub's public API. A build that can't reach it, or is rate limited, shows
// no count rather than failing. GITHUB_TOKEN, when the build has one, raises
// the rate limit.
import { REPO } from './site';

/** Below this the count says little, so the top bar shows the word GitHub instead. */
const SHOW_FROM = 100;

let stars: Promise<number | null> | undefined;

export function repoStars(): Promise<number | null> {
  stars ??= (async () => {
    try {
      const token = process.env.GITHUB_TOKEN;
      const res = await fetch(REPO.replace('https://github.com/', 'https://api.github.com/repos/'), {
        headers: { Accept: 'application/vnd.github+json', 'User-Agent': 'rusticdoc-site-build', ...(token ? { Authorization: `Bearer ${token}` } : {}) },
        signal: AbortSignal.timeout(5000),
      });
      if (!res.ok) return null;
      const count = (await res.json()).stargazers_count;
      return typeof count === 'number' && count >= SHOW_FROM ? count : null;
    } catch {
      return null;
    }
  })();
  return stars;
}

/** 1234 as 1.2k, and 987 as it is. */
export function shortCount(n: number): string {
  if (n < 1000) return String(n);
  const k = n / 1000;
  return `${k < 10 ? k.toFixed(1).replace(/\.0$/, '') : Math.round(k)}k`;
}
