import {
  Importance,
  Schedule,
  Visibility,
  cancelAll,
  createChannel,
  isPermissionGranted,
  onAction,
  registerActionTypes,
  requestPermission,
  sendNotification,
} from '@tauri-apps/plugin-notification';
import { isTauriRuntime } from './api';
import { t } from './i18n/index.svelte';
import type { Medication, ScheduledDoseItem } from './types';

const CHANNEL_ID = 'med-reminders';
const ACTION_TYPE_ID = 'med-dose';
const NOTIFIED_SLOTS_KEY = 'med-journal-notified-slots';

export function compute12hPair(firstTime: string): [string, string] {
  const [hStr = '08', mStr = '00'] = firstTime.split(':');
  const h = Number.parseInt(hStr, 10);
  const m = Number.parseInt(mStr, 10);
  const safeH = Number.isNaN(h) ? 8 : Math.min(23, Math.max(0, h));
  const safeM = Number.isNaN(m) ? 0 : Math.min(59, Math.max(0, m));
  const secondH = (safeH + 12) % 24;
  const pad = (n: number) => String(n).padStart(2, '0');
  const pair: [string, string] = [`${pad(safeH)}:${pad(safeM)}`, `${pad(secondH)}:${pad(safeM)}`];
  return pair[0] <= pair[1] ? pair : [pair[1], pair[0]];
}

export function is12hPair(times: string[]): boolean {
  if (times.length !== 2) return false;
  const expected = compute12hPair(times[0]);
  return expected[0] === times[0] && expected[1] === times[1];
}

export function minutesSinceScheduled(scheduledHHMM: string, nowHHMM: string): number {
  const toMin = (hhmm: string) => {
    const [h, m] = hhmm.split(':').map((n) => Number.parseInt(n, 10));
    return (Number.isNaN(h) ? 0 : h) * 60 + (Number.isNaN(m) ? 0 : m);
  };
  return toMin(nowHHMM) - toMin(scheduledHHMM);
}

export function isMobilePlatform(): boolean {
  if (typeof navigator === 'undefined') return false;
  return /android|iphone|ipad|ipod/i.test(navigator.userAgent);
}

function deterministicId(key: string): number {
  let hash = 0;
  for (let i = 0; i < key.length; i++) {
    hash = (hash * 31 + key.charCodeAt(i)) | 0;
  }
  return Math.abs(hash % 2_000_000_000) + 1;
}

export async function checkNotificationPermission(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  try {
    return await isPermissionGranted();
  } catch {
    return false;
  }
}

export async function ensureNotificationPermission(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  try {
    const granted = await isPermissionGranted();
    if (granted) return true;
    const res = await requestPermission();
    return res === 'granted';
  } catch {
    return false;
  }
}

export interface NotificationActionPayload {
  medicationId: string;
  scheduledTime: string | null;
  scheduledDate: string | null;
}

export async function initNotificationListeners(
  onActionTriggered: (action: 'take_now' | 'skip', payload: NotificationActionPayload) => void,
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};

  try {
    if (isMobilePlatform()) {
      await createChannel({
        id: CHANNEL_ID,
        name: t('reminder.notif_channel_name'),
        description: t('reminder.notif_channel_desc'),
        importance: Importance.High,
        visibility: Visibility.Private,
        vibration: true,
        lights: true,
      });
    }
  } catch {
    // Channels are Android-only; ignore on desktop.
  }

  try {
    await registerActionTypes([
      {
        id: ACTION_TYPE_ID,
        actions: [
          { id: 'take_now', title: t('reminder.take_now'), foreground: true },
          { id: 'skip', title: t('reminder.skip'), destructive: true },
        ],
      },
    ]);
  } catch {
    // Ignore if platform does not support action registration.
  }

  try {
    const listener = await onAction((event) => {
      const extra = event.notification?.extra as Record<string, unknown> | undefined;
      const medicationId = typeof extra?.medicationId === 'string' ? extra.medicationId : null;
      if (!medicationId) return;
      const scheduledTime =
        typeof extra?.scheduledTime === 'string' ? extra.scheduledTime : null;
      const scheduledDate =
        typeof extra?.scheduledDate === 'string' ? extra.scheduledDate : null;

      if (event.actionId === 'take_now' || event.actionId === 'skip') {
        onActionTriggered(event.actionId, { medicationId, scheduledTime, scheduledDate });
      }
    });
    return () => {
      void listener.unregister();
    };
  } catch {
    return () => {};
  }
}

function utcEpochDay(year: number, monthZeroBased: number, day: number): number {
  return Math.floor(Date.UTC(year, monthZeroBased, day) / 86_400_000);
}

function parseIsoDateParts(iso: string | null | undefined): [number, number, number] | null {
  if (!iso) return null;
  const parts = iso.trim().split('-');
  if (parts.length !== 3) return null;
  const y = Number.parseInt(parts[0], 10);
  const m = Number.parseInt(parts[1], 10);
  const d = Number.parseInt(parts[2], 10);
  if (Number.isNaN(y) || Number.isNaN(m) || Number.isNaN(d)) return null;
  if (m < 1 || m > 12 || d < 1 || d > 31) return null;
  return [y, m, d];
}

function upcomingEveryNDaysDates(
  hour: number,
  minute: number,
  intervalDays: number,
  anchorIso: string | null,
  count: number,
): Date[] {
  const interval = Math.max(2, Math.floor(intervalDays || 2));
  const now = new Date();
  const candidate = new Date(now.getFullYear(), now.getMonth(), now.getDate(), hour, minute, 0, 0);
  if (candidate.getTime() <= now.getTime() + 1500) {
    candidate.setDate(candidate.getDate() + 1);
  }

  const anchorParts = parseIsoDateParts(anchorIso);
  if (anchorParts) {
    const [ay, am, ad] = anchorParts;
    const anchorDay = utcEpochDay(ay, am - 1, ad);
    const candDay = utcEpochDay(candidate.getFullYear(), candidate.getMonth(), candidate.getDate());
    if (anchorDay > candDay) {
      candidate.setFullYear(ay, am - 1, ad);
      candidate.setHours(hour, minute, 0, 0);
    } else {
      const rem = (candDay - anchorDay) % interval;
      if (rem !== 0) {
        candidate.setDate(candidate.getDate() + (interval - rem));
      }
    }
  }

  const results: Date[] = [];
  for (let i = 0; i < count; i++) {
    const dt = new Date(candidate.getTime());
    dt.setDate(candidate.getDate() + i * interval);
    dt.setHours(hour, minute, 0, 0);
    results.push(dt);
  }
  return results;
}

/**
 * Sync recurring local notifications on mobile (Android/iOS) respecting each medication's frequency.
 * Desktop ignores Schedule and delivers immediately, so mobile-only scheduling avoids spam.
 */
export async function syncMobileReminderSchedules(medications: Medication[]): Promise<void> {
  if (!isTauriRuntime() || !isMobilePlatform()) return;
  try {
    const granted = await isPermissionGranted();
    if (!granted) return;

    await cancelAll();

    for (const med of medications) {
      if (!med.active || !med.reminder_enabled) continue;
      const freq = med.reminder_frequency ?? 'daily';
      for (const time of med.reminder_times) {
        const [hStr, mStr] = time.split(':');
        const hour = Number.parseInt(hStr, 10);
        const minute = Number.parseInt(mStr, 10);
        if (Number.isNaN(hour) || Number.isNaN(minute)) continue;

        const common = {
          channelId: CHANNEL_ID,
          actionTypeId: ACTION_TYPE_ID,
          title: t('reminder.notif_title', { name: med.name }),
          body: t('reminder.notif_body', { dosage: med.dosage, time }),
          autoCancel: true,
          extra: {
            medicationId: med.id,
            scheduledTime: time,
          },
        };

        if (freq === 'weekdays' && med.reminder_weekdays.length > 0) {
          for (const isoDay of med.reminder_weekdays) {
            if (isoDay < 1 || isoDay > 7) continue;
            // ISO 1=Mon..7=Sun -> Tauri ScheduleInterval.weekday 1=Sun..7=Sat
            const tauriWeekday = (isoDay % 7) + 1;
            sendNotification({
              ...common,
              id: deterministicId(`${med.id}|${time}|w${isoDay}`),
              schedule: Schedule.interval({ weekday: tauriWeekday, hour, minute }, true),
            });
          }
        } else if (freq === 'every_n_days') {
          const anchor = med.reminder_start_date ?? med.started_at;
          const upcoming = upcomingEveryNDaysDates(
            hour,
            minute,
            med.reminder_interval_days,
            anchor,
            8,
          );
          upcoming.forEach((dt, idx) => {
            sendNotification({
              ...common,
              id: deterministicId(`${med.id}|${time}|n${idx}`),
              schedule: Schedule.at(dt, false, true),
            });
          });
        } else {
          sendNotification({
            ...common,
            id: deterministicId(`${med.id}|${time}`),
            schedule: Schedule.interval({ hour, minute }, true),
          });
        }
      }
    }
  } catch {
    // Gracefully skip if notification backend unavailable.
  }
}

function getNotifiedSlotSet(): Set<string> {
  try {
    const raw = localStorage.getItem(NOTIFIED_SLOTS_KEY);
    if (!raw) return new Set();
    const parsed = JSON.parse(raw);
    if (Array.isArray(parsed)) return new Set(parsed.filter((x) => typeof x === 'string'));
  } catch {
    // ignore
  }
  return new Set();
}

function markSlotNotified(slotKey: string) {
  try {
    const set = getNotifiedSlotSet();
    set.add(slotKey);
    // Keep only recent entries (last 64)
    const trimmed = [...set].slice(-64);
    localStorage.setItem(NOTIFIED_SLOTS_KEY, JSON.stringify(trimmed));
  } catch {
    // ignore
  }
}

/**
 * Fire a native OS notification once per due slot when running in foreground/desktop.
 */
export async function fireDueNotificationsOnce(dueDoses: ScheduledDoseItem[]): Promise<void> {
  if (!isTauriRuntime() || dueDoses.length === 0) return;
  try {
    const granted = await isPermissionGranted();
    if (!granted) return;
    const seen = getNotifiedSlotSet();

    for (const dose of dueDoses) {
      const slotKey = `${dose.medication_id}|${dose.scheduled_date}|${dose.scheduled_time}`;
      if (seen.has(slotKey)) continue;

      sendNotification({
        id: deterministicId(slotKey),
        channelId: isMobilePlatform() ? CHANNEL_ID : undefined,
        actionTypeId: ACTION_TYPE_ID,
        title: t('reminder.notif_title', { name: dose.medication_name }),
        body: t('reminder.notif_body', { dosage: dose.dosage, time: dose.scheduled_time }),
        autoCancel: true,
        extra: {
          medicationId: dose.medication_id,
          scheduledDate: dose.scheduled_date,
          scheduledTime: dose.scheduled_time,
        },
      });
      markSlotNotified(slotKey);
    }
  } catch {
    // ignore
  }
}
