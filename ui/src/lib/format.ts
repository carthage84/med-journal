import type {
  BpCategory,
  ConsciousnessState,
  CyclePhase,
  DayPeriod,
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

export function formatDateTimePl(iso: string): string {
  if (!iso) return '—';
  const [date, time = ''] = iso.split('T');
  const [y, m, d] = date.split('-');
  const hm = time.slice(0, 5);
  return d && m && y ? `${d}.${m}.${y} ${hm}`.trim() : iso;
}

export function formatDatePl(iso: string): string {
  const [y, m, d] = iso.split('-');
  return d && m && y ? `${d}.${m}.${y}` : iso;
}

export function formatDuration(seconds: number | null): string {
  if (seconds == null) return 'nieokreślony';
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  if (m === 0) return `${s} s`;
  return `${m} min ${pad2(s)} s`;
}

export function formatClock(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  return `${pad2(m)}:${pad2(s)}`;
}

export function bpCategoryLabel(cat: BpCategory): string {
  switch (cat) {
    case 'hypotension':
      return 'Niedociśnienie';
    case 'optimal':
      return 'Optymalne';
    case 'normal':
      return 'Prawidłowe';
    case 'high_normal':
      return 'Wysokie prawidłowe';
    case 'hypertension_grade1':
      return 'Próg domowy / I st.';
    case 'hypertension_grade2':
      return 'Nadciśnienie II st.';
    case 'hypertension_grade3':
      return 'Nadciśnienie III st.';
  }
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
  switch (p) {
    case 'morning':
      return 'Rano';
    case 'afternoon':
      return 'Popołudnie';
    case 'evening':
      return 'Wieczór';
    case 'night':
      return 'Noc';
  }
}

export function consciousnessLabel(c: ConsciousnessState): string {
  switch (c) {
    case 'preserved':
      return 'Zachowana';
    case 'impaired':
      return 'Zaburzona';
    case 'lost':
      return 'Utrata przytomności';
    case 'unknown':
      return 'Nieznana';
  }
}

export function reporterLabel(r: Reporter): string {
  switch (r) {
    case 'patient':
      return 'Pacjent';
    case 'witness':
      return 'Świadek';
    case 'both':
      return 'Pacjent i świadek';
  }
}

export function sleepQualityLabel(q: SleepQuality | null): string {
  switch (q) {
    case 'poor':
      return 'Zła';
    case 'fair':
      return 'Średnia';
    case 'good':
      return 'Dobra';
    case 'very_good':
      return 'Bardzo dobra';
    default:
      return '—';
  }
}

export function cyclePhaseLabel(p: CyclePhase | null): string {
  switch (p) {
    case 'menstruation':
      return 'Miesiączka';
    case 'follicular':
      return 'Faza folikularna';
    case 'ovulation':
      return 'Owulacja';
    case 'luteal':
      return 'Faza lutealna';
    default:
      return 'Nie dotyczy';
  }
}

export function medCategoryLabel(c: MedicationCategory): string {
  switch (c) {
    case 'blood_pressure':
      return 'Nadciśnienie';
    case 'epilepsy':
      return 'Przeciwpadaczkowy';
    case 'rescue':
      return 'Doraźny (ratunkowy)';
    case 'other':
      return 'Inny';
  }
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}
