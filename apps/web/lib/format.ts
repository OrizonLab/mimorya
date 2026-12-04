/** Display formats (French locale), and the dollars a cost field writes. */

/** A dollar in the millionths of a dollar costs are stored in. */
const MICROS_PER_DOLLAR = 1_000_000;

/** Estimated cost, stored in millionths of a dollar. */
export function formatCost(micros: number): string {
  return `${(micros / MICROS_PER_DOLLAR).toLocaleString('fr-FR', { style: 'currency', currency: 'USD', minimumFractionDigits: 3 })}`;
}

/** A cost in dollars, as a form's field writes it (`2.5`). */
export function dollarsOf(micros: number): string {
  return String(micros / MICROS_PER_DOLLAR);
}

/**
 * The millionths of a dollar a field's dollars stand for (`2.50` and `2.5`
 * alike); `NaN` for an empty field, which stands for no amount.
 */
export function microsOf(dollars: string): number {
  if (dollars.trim() === '') return NaN;
  return Math.round(Number(dollars) * MICROS_PER_DOLLAR);
}

/** The platform's time zone (`core/src/time_zone.rs`): a monthly budget
 * starts at midnight on the first, there (ADR-207). */
export const PLATFORM_TIME_ZONE = 'Europe/Paris';

/** Date and time, in `timeZone` when given (a scheduled task's), else the reader's. */
export function formatDate(value: string | null | undefined, timeZone?: string): string {
  if (!value) return '—';
  return new Date(value).toLocaleString('fr-FR', {
    dateStyle: 'short',
    timeStyle: 'short',
    timeZone,
  });
}

/** A price in USD per million tokens, to the millionth: a price read to
 * fewer digits than it is counted at would say another (ADR-243). */
const PER_MTOK = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 6 });

export function formatPerMtok(dollars: number): string {
  return PER_MTOK.format(dollars);
}

export function formatNumber(value: number): string {
  return value.toLocaleString('fr-FR');
}

export function formatTime(value: string): string {
  return new Date(value).toLocaleTimeString('fr-FR');
}

/** A size in bytes, as people read it: « 820 o », « 12,4 Ko », « 3,1 Mo ». */
export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} o`;
  const kilo = bytes / 1024;
  if (kilo < 1024) return `${formatNumber(Math.round(kilo * 10) / 10)} Ko`;
  return `${formatNumber(Math.round((kilo / 1024) * 10) / 10)} Mo`;
}

/**
 * An OAuth authorization's state, as the administration and « Mon compte »
 * say it (ADR-171, ADR-174): when it was given, until when its token
 * lasts, whether it is renewed, and its last renewal. Never its tokens.
 */
export function authorizationSummary(authorization: {
  authorizedAt: string;
  expiresAt: string | null;
  renewable: boolean;
  renewedAt: string | null;
}): string {
  return [
    `Autorisé le ${formatDate(authorization.authorizedAt)}`,
    authorization.expiresAt
      ? `jeton valable jusqu’au ${formatDate(authorization.expiresAt)}`
      : 'jeton sans échéance',
    authorization.renewable ? 'renouvelé avant son échéance' : null,
    authorization.renewedAt
      ? `dernier renouvellement le ${formatDate(authorization.renewedAt)}`
      : null,
  ]
    .filter(Boolean)
    .join(' · ');
}

/** A duration in minutes, as said: « 15 min », « 1 h », « 1 h 30 min ». */
export function formatMinutes(minutes: number): string {
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (hours === 0) return `${rest} min`;
  return rest === 0 ? `${hours} h` : `${hours} h ${rest} min`;
}

/** Minutes as hours to the tenth, as the « Bilan » tells them: « 2,1 h ». */
export function formatHours(minutes: number): string {
  return `${(minutes / 60).toLocaleString('fr-FR', { maximumFractionDigits: 1 })} h`;
}

/** Whole euros: « 1 250 € ». */
export function formatEuros(euros: number): string {
  return euros.toLocaleString('fr-FR', {
    style: 'currency',
    currency: 'EUR',
    maximumFractionDigits: 0,
  });
}

/** `part` of `whole`, as a whole percentage: « 40 % »; none of nothing. */
export function formatShare(part: number, whole: number): string | null {
  if (whole <= 0) return null;
  return `${Math.round((part / whole) * 100).toLocaleString('fr-FR')} %`;
}

/** A calendar day `YYYY-MM-DD`, as written: « 4 déc. 2026 ». */
export function formatDay(day: string): string {
  return new Date(`${day}T00:00:00Z`).toLocaleDateString('fr-FR', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    timeZone: 'UTC',
  });
}
