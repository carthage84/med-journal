import { getActiveLocale, t } from './i18n/index.svelte';
import type {
  BpCategory,
  ConsciousnessState,
  CyclePhase,
  DayPeriod,
  Medication,
  MedicationCategory,
  Reporter,
  SleepQuality,
} from './types';

export interface CalendarDateParts {
  year: number;
  month: number; // 1..12
  day: number; // 1..31
}

export interface LocalDateTimeParts extends CalendarDateParts {
  hour: number; // 0..23
  minute: number; // 0..59
  second: number; // 0..59
}

interface TemporalPlainLike {
  toLocaleString(locales?: string | string[], options?: Intl.DateTimeFormatOptions): string;
}

interface TemporalApi {
  PlainDate?: {
    from(parts: { year: number; month: number; day: number }): TemporalPlainLike;
  };
  PlainDateTime?: {
    from(parts: {
      year: number;
      month: number;
      day: number;
      hour: number;
      minute: number;
      second?: number;
    }): TemporalPlainLike;
  };
  PlainTime?: {
    from(parts: { hour: number; minute: number; second?: number }): TemporalPlainLike;
  };
}

function getTemporal(): TemporalApi | undefined {
  return (globalThis as { Temporal?: TemporalApi }).Temporal;
}

const DATE_FMT_OPTIONS: Intl.DateTimeFormatOptions = {
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
};

const DATETIME_FMT_OPTIONS: Intl.DateTimeFormatOptions = {
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
  hour: '2-digit',
  minute: '2-digit',
};

const TIME_SEC_FMT_OPTIONS: Intl.DateTimeFormatOptions = {
  hour: '2-digit',
  minute: '2-digit',
  second: '2-digit',
};

export function pad2(n: number): string {
  return String(n).padStart(2, '0');
}

export function parseIsoDate(iso: string): CalendarDateParts | null {
  if (!iso) return null;
  const [yStr, mStr, dStr] = iso.trim().split('-');
  const year = Number.parseInt(yStr ?? '', 10);
  const month = Number.parseInt(mStr ?? '', 10);
  const day = Number.parseInt(dStr ?? '', 10);
  if (
    Number.isNaN(year) ||
    Number.isNaN(month) ||
    Number.isNaN(day) ||
    month < 1 ||
    month > 12 ||
    day < 1 ||
    day > 31
  ) {
    return null;
  }
  return { year, month, day };
}

export function parseIsoDateTime(iso: string): LocalDateTimeParts | null {
  if (!iso) return null;
  const [datePart, timePart] = iso.trim().split('T');
  const date = parseIsoDate(datePart ?? '');
  if (!date || !timePart) return null;
  const [hStr = '0', minStr = '0', sStr = '0'] = timePart.split(':');
  const hour = Number.parseInt(hStr, 10);
  const minute = Number.parseInt(minStr, 10);
  const second = Number.parseInt(sStr.slice(0, 2), 10);
  if (
    Number.isNaN(hour) ||
    Number.isNaN(minute) ||
    hour < 0 ||
    hour > 23 ||
    minute < 0 ||
    minute > 59
  ) {
    return null;
  }
  return {
    ...date,
    hour,
    minute,
    second: Number.isNaN(second) || second < 0 || second > 59 ? 0 : second,
  };
}

export function nowLocalInput(): string {
  const d = new Date();
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}T${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
}

export function nowLocalIsoSeconds(): string {
  const d = new Date();
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}T${pad2(d.getHours())}:${pad2(d.getMinutes())}:${pad2(d.getSeconds())}`;
}

export function nowTimeHHMM(): string {
  const d = new Date();
  return `${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
}

export function formatTimeSeconds(iso: string): string {
  const time = iso.split('T')[1] ?? '';
  const [hStr, mStr, sStr] = time.split(':');
  const hour = Number.parseInt(hStr ?? '', 10);
  const minute = Number.parseInt(mStr ?? '', 10);
  const second = Number.parseInt((sStr ?? '0').slice(0, 2), 10);
  if (
    Number.isNaN(hour) ||
    Number.isNaN(minute) ||
    hour < 0 ||
    hour > 23 ||
    minute < 0 ||
    minute > 59
  ) {
    return time.slice(0, 8) || iso;
  }
  const safeSec = Number.isNaN(second) || second < 0 || second > 59 ? 0 : second;
  try {
    const temporal = getTemporal();
    if (temporal?.PlainTime) {
      return temporal.PlainTime.from({ hour, minute, second: safeSec }).toLocaleString(
        undefined,
        TIME_SEC_FMT_OPTIONS,
      );
    }
    return new Intl.DateTimeFormat(undefined, TIME_SEC_FMT_OPTIONS).format(
      new Date(2000, 0, 1, hour, minute, safeSec),
    );
  } catch {
    return `${pad2(hour)}:${pad2(minute)}:${pad2(safeSec)}`;
  }
}

export function todayIso(): string {
  const d = new Date();
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

export function daysAgoIso(days: number): string {
  const d = new Date();
  d.setDate(d.getDate() - days);
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

export function suggestDayPeriod(dateTimeStr: string): DayPeriod {
  const hourStr = dateTimeStr.slice(11, 13);
  const hour = Number.parseInt(hourStr, 10);
  if (Number.isNaN(hour)) return 'morning';
  if (hour >= 5 && hour < 12) return 'morning';
  if (hour >= 12 && hour < 17) return 'afternoon';
  if (hour >= 17 && hour < 23) return 'evening';
  return 'night';
}

/**
 * Format an ISO-8601 local timestamp (YYYY-MM-DDTHH:MM[:SS]) using the device's OS regional
 * date & time format (e.g. MM/DD/YYYY 12h on en-US phones, DD.MM.YYYY 24h on pl-PL phones),
 * without UTC/timezone drift.
 */
export function formatDateTime(iso: string): string {
  if (!iso) return '—';
  const parts = parseIsoDateTime(iso);
  if (!parts) {
    const dateOnly = parseIsoDate(iso.split('T')[0] ?? '');
    return dateOnly ? formatDate(iso.split('T')[0] ?? '') : iso;
  }
  try {
    const temporal = getTemporal();
    if (temporal?.PlainDateTime) {
      return temporal.PlainDateTime.from({
        year: parts.year,
        month: parts.month,
        day: parts.day,
        hour: parts.hour,
        minute: parts.minute,
      }).toLocaleString(undefined, DATETIME_FMT_OPTIONS);
    }
    return new Intl.DateTimeFormat(undefined, DATETIME_FMT_OPTIONS).format(
      new Date(parts.year, parts.month - 1, parts.day, parts.hour, parts.minute, 0),
    );
  } catch {
    return `${parts.year}-${pad2(parts.month)}-${pad2(parts.day)} ${pad2(parts.hour)}:${pad2(parts.minute)}`;
  }
}

/**
 * Format an ISO-8601 calendar date (YYYY-MM-DD) using the device's OS regional date format,
 * without UTC/timezone drift.
 */
export function formatDate(iso: string): string {
  const parts = parseIsoDate(iso);
  if (!parts) return iso;
  try {
    const temporal = getTemporal();
    if (temporal?.PlainDate) {
      return temporal.PlainDate.from(parts).toLocaleString(undefined, DATE_FMT_OPTIONS);
    }
    // Use local noon to avoid any historical midnight DST gap edge cases
    return new Intl.DateTimeFormat(undefined, DATE_FMT_OPTIONS).format(
      new Date(parts.year, parts.month - 1, parts.day, 12, 0, 0),
    );
  } catch {
    return getActiveLocale() === 'pl'
      ? `${pad2(parts.day)}.${pad2(parts.month)}.${parts.year}`
      : `${parts.year}-${pad2(parts.month)}-${pad2(parts.day)}`;
  }
}

/**
 * Format a 24h hour (0..23) respecting the device's 12h/24h preference for time picker labels.
 */
export function formatHourLabel(hour: number): string {
  try {
    const resolved = new Intl.DateTimeFormat(undefined, { hour: '2-digit' }).resolvedOptions();
    if (resolved.hour12 || resolved.hourCycle === 'h11' || resolved.hourCycle === 'h12') {
      return new Intl.DateTimeFormat(undefined, { hour: 'numeric' }).format(
        new Date(2000, 0, 1, hour, 0, 0),
      );
    }
  } catch {
    // fall back to 24h zero-padded
  }
  return pad2(hour);
}

/**
 * Returns the ISO weekday (1 = Monday .. 7 = Sunday) that starts the week in the device's OS locale.
 */
export function getDeviceFirstDayOfWeek(): number {
  try {
    const localeTag = Intl.DateTimeFormat().resolvedOptions().locale;
    if (typeof Intl.Locale === 'function' && localeTag) {
      const loc = new Intl.Locale(localeTag) as Intl.Locale & {
        getWeekInfo?: () => { firstDay?: number };
        weekInfo?: { firstDay?: number };
      };
      const firstDay = loc.getWeekInfo?.()?.firstDay ?? loc.weekInfo?.firstDay;
      if (firstDay && firstDay >= 1 && firstDay <= 7) {
        return firstDay;
      }
    }
    const upper = localeTag.toUpperCase();
    if (upper.endsWith('-US') || upper.endsWith('-CA') || upper.endsWith('-JP')) {
      return 7; // Sunday
    }
  } catch {
    // fall back to Monday
  }
  return 1;
}

export function formatDuration(seconds: number | null): string {
  if (seconds == null) return t('duration.unspecified');
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  if (m === 0) return t('duration.sec', { s });
  return t('duration.min_sec', { m, s: pad2(s) });
}

export function formatClock(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  return `${pad2(m)}:${pad2(s)}`;
}

export function bpCategoryLabel(cat: BpCategory): string {
  return t(`bp.category.${cat}`);
}

export function bpCategoryTone(cat: BpCategory): 'ok' | 'warn' | 'danger' | 'info' {
  switch (cat) {
    case 'optimal':
    case 'normal':
      return 'ok';
    case 'high_normal':
      return 'warn';
    case 'hypotension':
      return 'info';
    case 'hypertension_grade1':
    case 'hypertension_grade2':
    case 'hypertension_grade3':
      return 'danger';
  }
}

export function dayPeriodLabel(p: DayPeriod): string {
  return t(`bp.period.${p}`);
}

export function consciousnessLabel(c: ConsciousnessState): string {
  return t(`seizure.consciousness.${c}`);
}

export function reporterLabel(r: Reporter): string {
  return t(`seizure.reporter.${r}`);
}

export function sleepQualityLabel(q: SleepQuality | null): string {
  if (!q) return '—';
  return t(`daily.sleep.${q}`);
}

export function cyclePhaseLabel(p: CyclePhase | null): string {
  if (!p) return t('daily.cycle.none');
  return t(`daily.cycle.${p}`);
}

export function medCategoryLabel(c: MedicationCategory): string {
  return t(`meds.category.${c}`);
}

export function medicationFrequencyLabel(
  med: Pick<
    Medication,
    'reminder_frequency' | 'reminder_weekdays' | 'reminder_interval_days'
  >,
): string {
  switch (med.reminder_frequency) {
    case 'weekdays': {
      const days = [...(med.reminder_weekdays ?? [])]
        .filter((d) => d >= 1 && d <= 7)
        .sort((a, b) => a - b)
        .map((d) => t(`reminder.weekday.${d}`));
      return days.length > 0 ? days.join(', ') : t('reminder.freq.daily');
    }
    case 'every_n_days': {
      const days = Math.max(2, med.reminder_interval_days || 2);
      return t('reminder.freq.every_n_days_short', { days });
    }
    default:
      return t('reminder.freq.daily');
  }
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}
