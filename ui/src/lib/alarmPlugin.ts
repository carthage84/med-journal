import { invoke } from '@tauri-apps/api/core';
import { isTauriRuntime } from './api';
import { t } from './i18n/index.svelte';
import type { AlarmSoundInfo, AppSettings, Medication, PendingAlarmAction } from './types';

function deterministicAlarmId(medId: string, time: string): number {
  const key = `${medId}|${time}`;
  let hash = 0;
  for (let i = 0; i < key.length; i++) {
    hash = (hash * 31 + key.charCodeAt(i)) | 0;
  }
  return Math.abs(hash % 400_000) + 1;
}

export async function isNativeAlarmSupported(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  try {
    return await invoke<boolean>('plugin:med-alarm|is_native_alarm_supported');
  } catch {
    return false;
  }
}

export async function pickSystemAlarmSound(
  currentUri: string,
  pickerTitle: string,
): Promise<AlarmSoundInfo | null> {
  if (!isTauriRuntime()) return null;
  return invoke<AlarmSoundInfo | null>('plugin:med-alarm|pick_alarm_sound', {
    currentUri: currentUri || null,
    pickerTitle,
  });
}

export async function previewSystemAlarmSound(
  soundUri: string,
  options?: { looping?: boolean; vibrate?: boolean },
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('plugin:med-alarm|preview_alarm_sound', {
    soundUri: soundUri || null,
    looping: options?.looping ?? false,
    vibrate: options?.vibrate ?? false,
  });
}

export async function stopSystemPreviewSound(): Promise<void> {
  if (!isTauriRuntime()) return;
  try {
    await invoke('plugin:med-alarm|stop_preview_sound');
  } catch {
    // ignore
  }
}

export async function syncNativeAlarmClock(
  medications: Medication[],
  settings: AppSettings,
): Promise<void> {
  if (!isTauriRuntime()) return;
  const supported = await isNativeAlarmSupported();
  if (!supported) return;

  const alarms = settings.alarm_mode
    ? medications
        .filter((m) => m.active && m.reminder_enabled)
        .flatMap((m) =>
          m.reminder_times
            .map((time) => {
              const [hStr, mStr] = time.split(':');
              const hour = Number.parseInt(hStr, 10);
              const minute = Number.parseInt(mStr, 10);
              if (Number.isNaN(hour) || Number.isNaN(minute)) return null;
              return {
                id: deterministicAlarmId(m.id, time),
                medicationId: m.id,
                medicationName: m.name,
                dosage: m.dosage,
                scheduledTime: time,
                hour,
                minute,
                frequency: m.reminder_frequency ?? 'daily',
                weekdays: m.reminder_weekdays ?? [],
                intervalDays: m.reminder_interval_days ?? 2,
                startDate: m.reminder_start_date ?? m.started_at ?? '',
                soundUri: settings.alarm_sound_uri,
                vibrate: settings.alarm_vibrate,
                snoozeMinutes: settings.alarm_snooze_minutes,
                labelTitle: t('alarm.overlay_title'),
                labelTake: t('reminder.take_now'),
                labelSnooze: t('alarm.snooze_btn', { mins: settings.alarm_snooze_minutes }),
                labelDismiss: t('alarm.dismiss_btn'),
              };
            })
            .filter((x): x is NonNullable<typeof x> => x !== null),
        )
    : [];

  try {
    await invoke('plugin:med-alarm|sync_native_alarms', { alarms });
  } catch {
    // ignore if unavailable
  }
}

export async function stopRingingNativeAlarm(): Promise<void> {
  if (!isTauriRuntime()) return;
  try {
    await invoke('plugin:med-alarm|stop_ringing_alarm');
  } catch {
    // ignore
  }
}

export async function snoozeRingingNativeAlarm(minutes: number): Promise<void> {
  if (!isTauriRuntime()) return;
  try {
    await invoke('plugin:med-alarm|snooze_ringing_alarm', { minutes });
  } catch {
    // ignore
  }
}

export async function takePendingNativeAlarmActions(): Promise<PendingAlarmAction[]> {
  if (!isTauriRuntime()) return [];
  try {
    return await invoke<PendingAlarmAction[]>('plugin:med-alarm|take_pending_alarm_actions');
  } catch {
    return [];
  }
}

export interface SavedDocumentInfo {
  uri: string;
  displayName: string;
}

export interface PickedTextFile {
  displayName: string;
  content: string;
}

export interface SystemDateFormatInfo {
  localeTag: string;
  datePattern: string;
  dateOrder: string;
  dateSeparator: string;
  is24Hour: boolean;
  firstDayOfWeek: number;
}

export async function getSystemDateFormat(): Promise<SystemDateFormatInfo | null> {
  if (!isTauriRuntime()) return null;
  try {
    return await invoke<SystemDateFormatInfo | null>('plugin:med-alarm|get_system_date_format');
  } catch {
    return null;
  }
}

export async function shareExportedFile(
  filePath: string,
  mimeType: string,
  title?: string,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('plugin:med-alarm|share_exported_file', {
    filePath,
    mimeType,
    title: title ?? null,
  });
}

export async function saveExportedFile(
  sourcePath: string,
  filename: string,
  mimeType: string,
): Promise<SavedDocumentInfo | null> {
  if (!isTauriRuntime()) return null;
  return invoke<SavedDocumentInfo | null>('plugin:med-alarm|save_exported_file', {
    sourcePath,
    filename,
    mimeType,
  });
}

export async function pickNativeJsonFile(): Promise<PickedTextFile | null> {
  if (!isTauriRuntime()) return null;
  return invoke<PickedTextFile | null>('plugin:med-alarm|pick_json_file');
}
