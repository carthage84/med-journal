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

function pad2(n: number): string {
  return String(n).padStart(2, '0');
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
  return time.slice(0, 8) || iso;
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

export function formatDateTime(iso: string): string {
  if (!iso) return '—';
  const [date, time = ''] = iso.split('T');
  const [y, m, d] = date.split('-');
  const hm = time.slice(0, 5);
  if (!d || !m || !y) return iso;
  if (getActiveLocale() === 'pl') {
    return `${d}.${m}.${y} ${hm}`.trim();
  }
  return `${y}-${m}-${d} ${hm}`.trim();
}

export function formatDate(iso: string): string {
  const [y, m, d] = iso.split('-');
  if (!d || !m || !y) return iso;
  return getActiveLocale() === 'pl' ? `${d}.${m}.${y}` : `${y}-${m}-${d}`;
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
