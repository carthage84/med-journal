import { invoke } from '@tauri-apps/api/core';
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
import type {
  AppSettings,
  BloodPressureEntry,
  DailyLogEntry,
  DashboardSummary,
  DateRangeFilter,
  ExportFileResult,
  ExportOptions,
  ImportSummary,
  Medication,
  NewBloodPressureEntry,
  NewMedication,
  NewSeizureEntry,
  SeizureEntry,
} from './types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime()) {
    throw new Error('Aplikacja wymaga uruchomienia w środowisku Tauri (desktop lub Android).');
  }
  return invoke<T>(cmd, args);
}

export const api = {
  // Dashboard & Settings
  getDashboardSummary: () => call<DashboardSummary>('get_dashboard_summary'),
  getSettings: () => call<AppSettings>('get_settings'),
  saveSettings: (settings: AppSettings) => call<AppSettings>('save_settings', { settings }),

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

  // Medications
  listMedications: (activeOnly = false) =>
    call<Medication[]>('list_medications', { activeOnly }),
  createMedication: (medication: NewMedication) =>
    call<Medication>('create_medication', { medication }),
  updateMedication: (id: string, medication: NewMedication) =>
    call<Medication>('update_medication', { id, medication }),
  deleteMedication: (id: string) => call<void>('delete_medication', { id }),

  // Exports & Backup Import
  async exportPdf(options: ExportOptions): Promise<ExportFileResult | null> {
    const targetPath = await trySaveDialog('med-journal-raport.pdf', 'Raport PDF', ['pdf']);
    if (targetPath === 'cancelled') return null;
    return call<ExportFileResult>('export_pdf_report', { options, targetPath });
  },

  async exportCsv(
    dataset: 'blood_pressure' | 'seizures' | 'daily_logs',
    filter?: DateRangeFilter,
  ): Promise<ExportFileResult | null> {
    const defaultName =
      dataset === 'blood_pressure'
        ? 'med-journal-cisnienie.csv'
        : dataset === 'seizures'
          ? 'med-journal-napady.csv'
          : 'med-journal-dziennik.csv';
    const targetPath = await trySaveDialog(defaultName, 'Plik CSV', ['csv']);
    if (targetPath === 'cancelled') return null;
    return call<ExportFileResult>('export_csv_dataset', {
      dataset,
      filter: filter ?? null,
      targetPath,
    });
  },

  async exportJson(options: ExportOptions): Promise<ExportFileResult | null> {
    const targetPath = await trySaveDialog('med-journal-kopia.json', 'Kopia JSON', ['json']);
    if (targetPath === 'cancelled') return null;
    return call<ExportFileResult>('export_json_backup', { options, targetPath });
  },

  async importJsonFromDialog(restoreSettings: boolean): Promise<ImportSummary | null> {
    const selected = await openDialog({
      multiple: false,
      filters: [{ name: 'Kopia zapasowa JSON', extensions: ['json'] }],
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

async function trySaveDialog(
  defaultPath: string,
  filterName: string,
  extensions: string[],
): Promise<string | null | 'cancelled'> {
  try {
    const chosen = await saveDialog({
      defaultPath,
      filters: [{ name: filterName, extensions }],
    });
    if (chosen === null) return 'cancelled';
    return chosen;
  } catch {
    // On Android, native save dialog may not be available — fall back to app exports directory.
    return null;
  }
}
