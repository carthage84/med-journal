import { invoke } from '@tauri-apps/api/core';
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
import { getActiveLocale, t } from './i18n/index.svelte';
import type {
  AppSettings,
  BloodPressureEntry,
  DailyLogEntry,
  DashboardSummary,
  DateRangeFilter,
  ExportFileResult,
  ExportOptions,
  ImportSummary,
  Locale,
  Medication,
  MedicationIntake,
  NewBloodPressureEntry,
  NewMedication,
  NewMedicationIntake,
  NewSeizureEntry,
  ScheduledDoseItem,
  SeizureEntry,
} from './types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime()) {
    throw new Error(t('app.tauri_required'));
  }
  return invoke<T>(cmd, args);
}

export const api = {
  // Dashboard & Settings
  getDashboardSummary: () => call<DashboardSummary>('get_dashboard_summary'),
  getSettings: () => call<AppSettings>('get_settings'),
  saveSettings: (settings: AppSettings, resolvedLocale: Locale) =>
    call<AppSettings>('save_settings', { settings, resolvedLocale }),
  setActiveLocale: (locale: Locale) => call<void>('set_active_locale', { locale }),

  // Blood pressure
  listBloodPressure: (filter?: DateRangeFilter) =>
    call<BloodPressureEntry[]>('list_blood_pressure', { filter: filter ?? null }),
  createBloodPressure: (entry: NewBloodPressureEntry) =>
    call<BloodPressureEntry>('create_blood_pressure', { entry }),
  updateBloodPressure: (id: string, entry: NewBloodPressureEntry) =>
    call<BloodPressureEntry>('update_blood_pressure', { id, entry }),
  deleteBloodPressure: (id: string) => call<void>('delete_blood_pressure', { id }),

  // Seizures
  listSeizures: (filter?: DateRangeFilter) =>
    call<SeizureEntry[]>('list_seizures', { filter: filter ?? null }),
  createSeizure: (entry: NewSeizureEntry) => call<SeizureEntry>('create_seizure', { entry }),
  updateSeizure: (id: string, entry: NewSeizureEntry) =>
    call<SeizureEntry>('update_seizure', { id, entry }),
  deleteSeizure: (id: string) => call<void>('delete_seizure', { id }),

  // Daily logs
  getDailyLog: (date: string) => call<DailyLogEntry | null>('get_daily_log', { date }),
  listDailyLogs: (filter?: DateRangeFilter) =>
    call<DailyLogEntry[]>('list_daily_logs', { filter: filter ?? null }),
  upsertDailyLog: (entry: DailyLogEntry) => call<DailyLogEntry>('upsert_daily_log', { entry }),
  deleteDailyLog: (date: string) => call<void>('delete_daily_log', { date }),

  // Medications & Dose Intakes
  listMedications: (activeOnly = false) =>
    call<Medication[]>('list_medications', { activeOnly }),
  createMedication: (medication: NewMedication) =>
    call<Medication>('create_medication', { medication }),
  updateMedication: (id: string, medication: NewMedication) =>
    call<Medication>('update_medication', { id, medication }),
  deleteMedication: (id: string) => call<void>('delete_medication', { id }),
  getDailyDoseSchedule: (date?: string) =>
    call<ScheduledDoseItem[]>('get_daily_dose_schedule', { date: date ?? null }),
  recordMedicationIntake: (intake: NewMedicationIntake) =>
    call<MedicationIntake>('record_medication_intake', { intake }),
  listMedicationIntakes: (filter?: DateRangeFilter) =>
    call<MedicationIntake[]>('list_medication_intakes', { filter: filter ?? null }),
  deleteMedicationIntake: (id: string) => call<void>('delete_medication_intake', { id }),

  // Exports & Backup Import
  async exportPdf(options: ExportOptions): Promise<ExportFileResult | null> {
    const locale = getActiveLocale();
    const slug = buildDateRangeSlug(options.from, options.to);
    const targetPath = await trySaveDialog(
      `med-journal-report_${slug}.pdf`,
      t('export.filter_pdf'),
      ['pdf'],
    );
    if (targetPath === 'cancelled') return null;
    return call<ExportFileResult>('export_pdf_report', {
      options: { ...options, locale },
      locale,
      targetPath,
    });
  },

  async exportCsv(
    dataset: 'blood_pressure' | 'seizures' | 'daily_logs' | 'medication_intakes',
    filter?: DateRangeFilter,
  ): Promise<ExportFileResult | null> {
    const locale = getActiveLocale();
    const slug = buildDateRangeSlug(filter?.from, filter?.to);
    const prefix =
      dataset === 'blood_pressure'
        ? 'blood-pressure'
        : dataset === 'seizures'
          ? 'seizures'
          : dataset === 'medication_intakes'
            ? 'medication-intakes'
            : 'daily-log';
    const defaultName = `med-journal-${prefix}_${slug}.csv`;
    const targetPath = await trySaveDialog(defaultName, t('export.filter_csv'), ['csv']);
    if (targetPath === 'cancelled') return null;
    return call<ExportFileResult>('export_csv_dataset', {
      dataset,
      filter: filter ?? null,
      locale,
      targetPath,
    });
  },

  async exportJson(options: ExportOptions): Promise<ExportFileResult | null> {
    const stamp = buildNowTimestampSlug();
    const targetPath = await trySaveDialog(
      `med-journal-backup_${stamp}.json`,
      t('export.filter_json'),
      ['json'],
    );
    if (targetPath === 'cancelled') return null;
    return call<ExportFileResult>('export_json_backup', { options, targetPath });
  },

  async importJsonFromDialog(restoreSettings: boolean): Promise<ImportSummary | null> {
    const selected = await openDialog({
      multiple: false,
      filters: [{ name: t('export.filter_json'), extensions: ['json'] }],
    });
    if (!selected || typeof selected !== 'string') return null;
    return call<ImportSummary>('import_json_backup_file', {
      path: selected,
      restoreSettings,
    });
  },

  importJsonText: (content: string, restoreSettings: boolean) =>
    call<ImportSummary>('import_json_backup_text', { content, restoreSettings }),
};

function pad2(n: number): string {
  return String(n).padStart(2, '0');
}

function buildTodayDateSlug(): string {
  const d = new Date();
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

function buildNowTimestampSlug(): string {
  const d = new Date();
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}_${pad2(d.getHours())}-${pad2(d.getMinutes())}`;
}

function buildDateRangeSlug(from?: string | null, to?: string | null): string {
  const f = from?.trim() || '';
  const tVal = to?.trim() || '';
  if (f && tVal) return `${f}_${tVal}`;
  if (f) return `from-${f}`;
  if (tVal) return `until-${tVal}`;
  return `all_${buildTodayDateSlug()}`;
}

async function trySaveDialog(
  defaultPath: string,
  filterName: string,
  extensions: string[],
): Promise<string | null | 'cancelled'> {
  // On Android/iOS, always write to the app exports cache directory first;
  // native Android SAF Save-As and Share Sheet then copy/share via ContentResolver / FileProvider.
  if (typeof navigator !== 'undefined' && /android|iphone|ipad|ipod/i.test(navigator.userAgent)) {
    return null;
  }
  try {
    const chosen = await saveDialog({
      defaultPath,
      filters: [{ name: filterName, extensions }],
    });
    if (chosen === null) return 'cancelled';
    return chosen;
  } catch {
    return null;
  }
}
