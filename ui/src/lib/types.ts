export type Locale = 'en' | 'pl';
export type LanguagePreference = 'system' | 'en' | 'pl';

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
export type ReminderFrequency = 'daily' | 'weekdays' | 'every_n_days';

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
  reminder_enabled: boolean;
  reminder_times: string[];
  reminder_frequency: ReminderFrequency;
  reminder_weekdays: number[];
  reminder_interval_days: number;
  reminder_start_date: string | null;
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
  reminder_enabled: boolean;
  reminder_times: string[];
  reminder_frequency: ReminderFrequency;
  reminder_weekdays: number[];
  reminder_interval_days: number;
  reminder_start_date: string | null;
}

export type IntakeStatus = 'taken' | 'skipped';

export interface MedicationIntake {
  id: string;
  medication_id: string;
  medication_name: string;
  dosage: string;
  scheduled_date: string;
  scheduled_time: string | null;
  status: IntakeStatus;
  taken_at: string;
  notes: string;
}

export interface NewMedicationIntake {
  medication_id: string;
  scheduled_date: string;
  scheduled_time: string | null;
  status: IntakeStatus;
  taken_at: string;
  notes: string;
}

export interface ScheduledDoseItem {
  medication_id: string;
  medication_name: string;
  dosage: string;
  category: MedicationCategory;
  scheduled_date: string;
  scheduled_time: string;
  intake: MedicationIntake | null;
}

export type ThemePreference = 'system' | 'light' | 'dark';

export interface AppSettings {
  theme: ThemePreference;
  language: LanguagePreference;
  default_arm: Arm;
  default_posture: Posture;
  show_cycle_tracking: boolean;
  patient_label: string;
  diagnosis_note: string;
  alarm_mode: boolean;
  alarm_sound_uri: string;
  alarm_sound_name: string;
  alarm_snooze_minutes: number;
  alarm_vibrate: boolean;
}

export interface AlarmSoundInfo {
  uri: string;
  title: string;
  isSystem: boolean;
}

export interface PendingAlarmAction {
  medicationId: string;
  scheduledDate: string;
  scheduledTime: string;
  status: 'taken' | 'skipped' | string;
  actedAt: string;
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
  locale?: Locale;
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
  medication_intakes_imported: number;
  settings_restored: boolean;
}

export interface StopwatchCapture {
  occurredAt: string;
  durationSeconds: number;
}

export const BP_SYMPTOM_KEYS = [
  'headache',
  'dizziness',
  'palpitations',
  'tinnitus',
  'stress',
  'coffee',
  'exercise',
  'missed_dose',
] as const;

export const SEIZURE_TYPE_KEYS = [
  'tonic_clonic',
  'focal_motor',
  'tonic',
  'atonic',
  'myoclonic',
  'absence',
  'automatisms',
  'cyanosis_salivation',
  'tongue_bite',
  'incontinence',
] as const;

export const AURA_KEYS = [
  'epigastric',
  'sudden_fear',
  'visual',
  'auditory_olfactory',
  'tingling',
  'deja_vu',
] as const;

export const TRIGGER_KEYS = [
  'sleep_deprivation',
  'missed_meds',
  'high_stress',
  'fever_infection',
  'alcohol',
  'flashing_lights',
  'exercise',
  'hunger_dehydration',
  'menstrual_cycle',
] as const;

export const POST_ICTAL_KEYS = [
  'drowsiness',
  'confusion',
  'headache',
  'speech_difficulty',
  'todd_weakness',
  'muscle_pain',
  'nausea',
] as const;

export const SIDE_EFFECT_KEYS = [
  'daytime_drowsiness',
  'dizziness',
  'balance_issues',
  'double_vision',
  'irritability',
  'low_mood',
  'concentration',
  'headache',
] as const;
