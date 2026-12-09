// The rusticdoc Cloud plans, as the pricing and cloud pages show them. A copy
// of PLANS in the cloud's repository (rusticdoc-ui, packages/contract/src/
// plans.ts), where the Worker enforces them: change both together. Prices are
// in cents before tax, in US dollars and, for organisations in Kenya, which pay
// through Paystack, in Kenyan shillings before 16% VAT; a year is ten months.
export type PlanId = 'free' | 'starter' | 'pro' | 'scale';

export interface Plan {
  id: PlanId;
  name: string;
  usd: { month: number; year: number };
  kes: { month: number; year: number };
  documents: number;
  previews: number;
  pagesPerDocument: number;
  /** Millionths of a dollar for each document past the allowance; null stops at it. */
  overageMicroUsd: number | null;
  /** The same in millionths of a shilling. */
  overageMicroKes: number | null;
  seats: number;
  jobs: boolean;
  pipelines: boolean;
  mcp: boolean;
  rendersPerMinute: number;
  rendersAtOnce: number;
  maxPages: number;
  maxRenderSeconds: number;
  maxFileMb: number;
  fonts: number;
  queuedJobs: number;
}

export const PLANS: Plan[] = [
  { id: 'free', name: 'Free', usd: { month: 0, year: 0 }, kes: { month: 0, year: 0 }, documents: 50, previews: 200, pagesPerDocument: 10, overageMicroUsd: null, overageMicroKes: null, seats: 1, jobs: false, pipelines: false, mcp: false, rendersPerMinute: 20, rendersAtOnce: 2, maxPages: 50, maxRenderSeconds: 30, maxFileMb: 25, fonts: 0, queuedJobs: 0 },
  { id: 'starter', name: 'Starter', usd: { month: 1900, year: 19000 }, kes: { month: 200_000, year: 2_000_000 }, documents: 3500, previews: 1000, pagesPerDocument: 20, overageMicroUsd: 8000, overageMicroKes: 800_000, seats: 3, jobs: true, pipelines: false, mcp: false, rendersPerMinute: 60, rendersAtOnce: 4, maxPages: 200, maxRenderSeconds: 60, maxFileMb: 25, fonts: 20, queuedJobs: 500 },
  { id: 'pro', name: 'Pro', usd: { month: 5900, year: 59000 }, kes: { month: 750_000, year: 7_500_000 }, documents: 20000, previews: 5000, pagesPerDocument: 30, overageMicroUsd: 4000, overageMicroKes: 500_000, seats: 10, jobs: true, pipelines: true, mcp: true, rendersPerMinute: 200, rendersAtOnce: 8, maxPages: 500, maxRenderSeconds: 120, maxFileMb: 100, fonts: 50, queuedJobs: 5000 },
  { id: 'scale', name: 'Scale', usd: { month: 9900, year: 99000 }, kes: { month: 1_250_000, year: 12_500_000 }, documents: 75000, previews: 20000, pagesPerDocument: 50, overageMicroUsd: 2000, overageMicroKes: 250_000, seats: 25, jobs: true, pipelines: true, mcp: true, rendersPerMinute: 400, rendersAtOnce: 16, maxPages: 2000, maxRenderSeconds: 300, maxFileMb: 100, fonts: 100, queuedJobs: 25000 },
];

/** Test documents an organisation may make each month on any plan, marked. */
export const TEST_DOCUMENTS = 100;

/** Whole dollars, or dollars and cents when there are cents. */
export function dollars(cents: number): string {
  return cents % 100 === 0 ? `$${(cents / 100).toLocaleString('en-US')}` : `$${(cents / 100).toFixed(2)}`;
}

/** An extra document's price, such as $0.008. */
export function perDocument(micro: number): string {
  return `$${(micro / 1_000_000).toString()}`;
}

/** Whole shillings, such as KES 2,000. */
export function shillings(cents: number): string {
  return `KES ${(cents / 100).toLocaleString('en-US')}`;
}

/** An extra document's price in shillings, such as KES 0.80. */
export function perDocumentKes(micro: number): string {
  return `KES ${(micro / 1_000_000).toFixed(2)}`;
}
