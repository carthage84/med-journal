export type Arm = 'left' | 'right';
export type Posture = 'sitting' | 'lying' | 'standing';
export type DayPeriod = 'morning' | 'afternoon' | 'evening' | 'night';
export type MedicationRelation = 'before_meds' | 'after_meds' | 'not_applicable';

export type BpCategory =
  | 'hypotension'
  | 'optimal'
  | 'normal'
  | 'high_normal'
  | 'hypertension_grade1'
  | 'hypertension_grade2'
  | 'hypertension_grade3';

export interface BloodPressureEntry {
  id: string;
  measured_at: string;
  systolic: number;
  diastolic: number;
  pulse: number | null;
  systolic_2: number | null;
  diastolic_2: number | null;
  pulse_2: number | null;
  avg_systolic: number;
  avg_diastolic: number;
  avg_pulse: number | null;
  category: BpCategory;
  day_period: DayPeriod;
  arm: Arm;
  posture: Posture;
  medication_relation: MedicationRelation;
  arrhythmia_detected: boolean;
  symptoms: string[];
  notes: string;
}

export interface NewBloodPressureEntry {
  measured_at: string;
  systolic: number;
  diastolic: number;
  pulse: number | null;
  systolic_2: number | null;
  diastolic_2: number | null;
  pulse_2: number | null;
  day_period: DayPeriod;
  arm: Arm;
  posture: Posture;
  medication_relation: MedicationRelation;
  arrhythmia_detected: boolean;
  symptoms: string[];
  notes: string;
}

export type ConsciousnessState = 'preserved' | 'impaired' | 'lost' | 'unknown';
export type Reporter = 'patient' | 'witness' | 'both';

export interface SeizureEntry {
  id: string;
  occurred_at: string;
  duration_seconds: number | null;
  used_stopwatch: boolean;
  consciousness: ConsciousnessState;
  seizure_types: string[];
  aura_present: boolean;
  aura_symptoms: string[];
  triggers: string[];
  post_ictal_symptoms: string[];
  recovery_minutes: number | null;
  injury_occurred: boolean;
  injury_details: string;
  rescue_med_given: boolean;
  rescue_med_details: string;
  emergency_called: boolean;
  reporter: Reporter;
  notes: string;
}

export interface NewSeizureEntry {
  occurred_at: string;
  duration_seconds: number | null;
  used_stopwatch: boolean;
  consciousness: ConsciousnessState;
  seizure_types: string[];
  aura_present: boolean;
  aura_symptoms: string[];
  triggers: string[];
  post_ictal_symptoms: string[];
  recovery_minutes: number | null;
  injury_occurred: boolean;
  injury_details: string;
  rescue_med_given: boolean;
  rescue_med_details: string;
  emergency_called: boolean;
  reporter: Reporter;
  notes: string;
}

export type SleepQuality = 'poor' | 'fair' | 'good' | 'very_good';
export type CyclePhase = 'none' | 'menstruation' | 'follicular' | 'ovulation' | 'luteal';

export interface DailyLogEntry {
  date: string;
  meds_taken: boolean;
  missed_meds_note: string;
  sleep_hours: number | null;
  sleep_quality: SleepQuality | null;
  stress_level: number | null;
  side_effects: string[];
  cycle_phase: CyclePhase | null;
  notes: string;
}

export type MedicationCategory = 'blood_pressure' | 'epilepsy' | 'rescue' | 'other';

export interface Medication {
  id: string;
  name: string;
  dosage: string;
  schedule: string;
  category: MedicationCategory;
  active: boolean;
  started_at: string | null;
  changed_at: string | null;
  notes: string;
}

export interface NewMedication {
  name: string;
  dosage: string;
  schedule: string;
  category: MedicationCategory;
  active: boolean;
  started_at: string | null;
  changed_at: string | null;
  notes: string;
}

export type ThemePreference = 'system' | 'light' | 'dark';

export interface AppSettings {
  theme: ThemePreference;
  default_arm: Arm;
  default_posture: Posture;
  show_cycle_tracking: boolean;
  patient_label: string;
  diagnosis_note: string;
}

export interface DateRangeFilter {
  from?: string | null;
  to?: string | null;
}

export interface BpStats {
  count: number;
  avg_systolic: number | null;
  avg_diastolic: number | null;
  avg_pulse: number | null;
  min_systolic: number | null;
  max_systolic: number | null;
  morning_avg_systolic: number | null;
  morning_avg_diastolic: number | null;
  evening_avg_systolic: number | null;
  evening_avg_diastolic: number | null;
  elevated_home_count: number;
  arrhythmia_count: number;
}

export interface TriggerCount {
  name: string;
  count: number;
}

export interface SeizureStats {
  total_count: number;
  last_30_days_count: number;
  days_since_last: number | null;
  avg_duration_seconds: number | null;
  top_triggers: TriggerCount[];
}

export interface DashboardSummary {
  bp_7d: BpStats;
  bp_30d: BpStats;
  latest_bp: BloodPressureEntry | null;
  seizure_stats: SeizureStats;
  latest_seizure: SeizureEntry | null;
  today_log: DailyLogEntry | null;
  active_medications_count: number;
}

export interface ExportOptions {
  from: string | null;
  to: string | null;
  include_blood_pressure: boolean;
  include_seizures: boolean;
  include_daily_logs: boolean;
  include_medications: boolean;
}

export interface ExportFileResult {
  saved_path: string;
  filename: string;
  mime_type: string;
  size_bytes: number;
}

export interface ImportSummary {
  blood_pressure_imported: number;
  seizures_imported: number;
  daily_logs_imported: number;
  medications_imported: number;
  settings_restored: boolean;
}

export interface StopwatchCapture {
  occurredAt: string;
  durationSeconds: number;
}

export const BP_SYMPTOM_PRESETS = [
  'ból głowy',
  'zawroty głowy',
  'kołatanie serca',
  'szum w uszach',
  'stres',
  'kawa',
  'wysiłek',
  'pominięta dawka',
] as const;

export const SEIZURE_TYPE_PRESETS = [
  'toniczno-kloniczny (uogólniony)',
  'ogniskowy ruchowy',
  'sztywność (toniczny)',
  'zwiotczenie (atoniczny)',
  'mioklonie (szarpnięcia)',
  'nieświadomość („zawieszenie”)',
  'automatyzmy',
  'sinica / ślinotok',
  'przygryzienie języka',
  'nietrzymanie moczu',
] as const;

export const AURA_PRESETS = [
  'uczucie w żołądku',
  'nagły lęk',
  'zaburzenia wzroku',
  'zaburzenia słuchu/zapachu',
  'mrowienie',
  'déjà vu',
] as const;

export const TRIGGER_PRESETS = [
  'niedobór snu',
  'pominięta dawka leku',
  'silny stres',
  'gorączka / infekcja',
  'alkohol',
  'migające światło',
  'wysiłek fizyczny',
  'głód / odwodnienie',
  'cykl menstruacyjny',
] as const;

export const POST_ICTAL_PRESETS = [
  'senność',
  'splątanie',
  'ból głowy',
  'trudności z mową',
  'osłabienie kończyny (Todda)',
  'ból mięśni',
  'nudności',
] as const;

export const SIDE_EFFECT_PRESETS = [
  'senność w dzień',
  'zawroty głowy',
  'zaburzenia równowagi',
  'podwójne widzenie',
  'drażliwość',
  'obniżony nastrój',
  'problemy z koncentracją',
  'ból głowy',
] as const;
