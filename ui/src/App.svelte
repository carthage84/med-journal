<script lang="ts">
  import { onMount } from 'svelte';
  import { api, isTauriRuntime } from './lib/api';
  import {
    isNativeAlarmSupported,
    previewSystemAlarmSound,
    snoozeRingingNativeAlarm,
    stopRingingNativeAlarm,
    stopSystemPreviewSound,
    syncNativeAlarmClock,
    takePendingNativeAlarmActions,
  } from './lib/alarmPlugin';
  import { startLoopingAlarmTone, stopAlarmTone } from './lib/alarmSound';
  import {
    formatTimeSeconds,
    nowLocalIsoSeconds,
    nowTimeHHMM,
    todayIso,
  } from './lib/format';
  import { refreshSystemDateFormat } from './lib/systemDateFormat.svelte';
  import {
    getLanguagePreference,
    setLanguagePreference,
    t,
  } from './lib/i18n/index.svelte';
  import {
    fireDueNotificationsOnce,
    initNotificationListeners,
    minutesSinceScheduled,
    syncMobileReminderSchedules,
  } from './lib/reminders';
  import {
    applyThemePreference,
    getStoredThemePreference,
    subscribeStorageThemeSync,
    subscribeSystemColorScheme,
  } from './lib/theme';
  import type {
    AppSettings,
    BloodPressureEntry,
    DailyLogEntry,
    DashboardSummary,
    Medication,
    MedicationIntake,
    ScheduledDoseItem,
    SeizureEntry,
    StopwatchCapture,
  } from './lib/types';
  import AlarmOverlay from './lib/components/AlarmOverlay.svelte';
  import BottomNav, { type TabId } from './lib/components/BottomNav.svelte';
  import DueMedicationAlert from './lib/components/DueMedicationAlert.svelte';
  import DashboardView from './lib/components/DashboardView.svelte';
  import BloodPressureView from './lib/components/BloodPressureView.svelte';
  import SeizureView from './lib/components/SeizureView.svelte';
  import DailyLogView from './lib/components/DailyLogView.svelte';
  import ExportSettingsView from './lib/components/ExportSettingsView.svelte';

  const ACTIVE_TAB_KEY = 'med-journal-active-tab';
  function loadInitialTab(): TabId {
    try {
      const v = sessionStorage.getItem(ACTIVE_TAB_KEY);
      if (v === 'dashboard' || v === 'bp' || v === 'seizures' || v === 'daily' || v === 'more') {
        return v;
      }
    } catch {
      // ignore
    }
    return 'dashboard';
  }

  let activeTab = $state<TabId>(loadInitialTab());
  $effect(() => {
    try {
      sessionStorage.setItem(ACTIVE_TAB_KEY, activeTab);
    } catch {
      // ignore
    }
  });
  let loading = $state(true);
  let loadError = $state('');
  let statusNotice = $state('');
  let statusTimer: number | undefined;

  let systemIsDark = $state(false);
  let nowHHMM = $state(nowTimeHHMM());
  let nowEpochMs = $state(Date.now());
  let settings = $state<AppSettings>({
    theme: getStoredThemePreference(),
    language: getLanguagePreference(),
    default_arm: 'left',
    default_posture: 'sitting',
    show_cycle_tracking: true,
    patient_label: '',
    diagnosis_note: '',
    alarm_mode: true,
    alarm_sound_uri: '',
    alarm_sound_name: '',
    alarm_snooze_minutes: 10,
    alarm_vibrate: true,
  });
  let summary = $state<DashboardSummary | null>(null);
  let bpEntries = $state<BloodPressureEntry[]>([]);
  let seizureEntries = $state<SeizureEntry[]>([]);
  let dailyLogs = $state<DailyLogEntry[]>([]);
  let medications = $state<Medication[]>([]);
  let todaySchedule = $state<ScheduledDoseItem[]>([]);
  let medicationIntakes = $state<MedicationIntake[]>([]);
  let pendingStopwatch = $state<StopwatchCapture | null>(null);

  // In-app snooze timestamps keyed by `${medication_id}|${scheduled_date}|${scheduled_time}`
  let snoozedUntil = $state<Record<string, number>>({});
  let acknowledgedAlarmSlots = $state<Record<string, boolean>>({});
  let nativeAlarmSupported = $state<boolean | null>(null);
  let settingsVersion = 0;
  let ringingSlotKey: string | null = null;

  function slotKey(item: ScheduledDoseItem): string {
    return `${item.medication_id}|${item.scheduled_date}|${item.scheduled_time}`;
  }

  const dueDoses = $derived(
    todaySchedule.filter(
      (item) => !item.intake && minutesSinceScheduled(item.scheduled_time, nowHHMM) >= 0,
    ),
  );

  // Active full-screen alarm dose when alarm_mode is enabled and slot is not snoozed
  const activeAlarmDose = $derived.by(() => {
    if (!settings.alarm_mode) return null;
    for (const dose of dueDoses) {
      const key = slotKey(dose);
      const snoozeExpiry = snoozedUntil[key] ?? 0;
      if (nowEpochMs < snoozeExpiry) continue;
      if (acknowledgedAlarmSlots[key]) continue;
      return dose;
    }
    return null;
  });

  $effect(() => {
    const dose = activeAlarmDose;
    const alarmEnabled = settings.alarm_mode;
    const isNative = nativeAlarmSupported;
    if (dose && alarmEnabled) {
      if (isNative === null) return;
      const key = slotKey(dose);
      if (ringingSlotKey === key) return;
      ringingSlotKey = key;
      if (isNative) {
        stopAlarmTone();
        void previewSystemAlarmSound(settings.alarm_sound_uri, {
          looping: true,
          vibrate: settings.alarm_vibrate,
        });
      } else {
        startLoopingAlarmTone(settings.alarm_sound_uri);
      }
    } else if (ringingSlotKey !== null) {
      ringingSlotKey = null;
      stopAlarmTone();
      if (isNative) {
        void stopSystemPreviewSound();
        void stopRingingNativeAlarm();
      }
    }
  });

  const tabTitleKeys: Record<TabId, string> = {
    dashboard: 'title.dashboard',
    bp: 'title.bp',
    seizures: 'title.seizures',
    daily: 'title.daily',
    more: 'title.more',
  };

  function showNotice(msg: string) {
    statusNotice = msg;
    if (statusTimer) window.clearTimeout(statusTimer);
    statusTimer = window.setTimeout(() => {
      statusNotice = '';
    }, 4500);
  }

  async function drainNativeLockScreenActions(): Promise<number> {
    const pending = await takePendingNativeAlarmActions();
    let count = 0;
    for (const act of pending) {
      if (!act.medicationId) continue;
      try {
        await api.recordMedicationIntake({
          medication_id: act.medicationId,
          scheduled_date: act.scheduledDate || todayIso(),
          scheduled_time: act.scheduledTime || null,
          status: act.status === 'skipped' ? 'skipped' : 'taken',
          taken_at: act.actedAt || nowLocalIsoSeconds(),
          notes: '',
        });
        count += 1;
      } catch {
        // Ignore if medication was deleted
      }
    }
    return count;
  }

  async function syncAllReminderBackends(meds: Medication[], currentSettings: AppSettings) {
    await syncNativeAlarmClock(meds, currentSettings);
    if (!currentSettings.alarm_mode) {
      await syncMobileReminderSchedules(meds);
    }
  }

  async function refreshAll() {
    if (!isTauriRuntime()) {
      loadError = t('app.tauri_required');
      loading = false;
      return;
    }
    try {
      const syncedLockScreen = await drainNativeLockScreenActions();

      nowHHMM = nowTimeHHMM();
      nowEpochMs = Date.now();
      const verAtStart = settingsVersion;
      const [s, sum, bp, sz, dl, meds, sched, intakes] = await Promise.all([
        api.getSettings(),
        api.getDashboardSummary(),
        api.listBloodPressure(),
        api.listSeizures(),
        api.listDailyLogs(),
        api.listMedications(false),
        api.getDailyDoseSchedule(todayIso()),
        api.listMedicationIntakes(),
      ]);
      const activeSettings = verAtStart === settingsVersion ? s : settings;
      if (verAtStart === settingsVersion) {
        settings = s;
        applyThemePreference(s.theme);
        const resolvedLocale = setLanguagePreference(s.language);
        await api.setActiveLocale(resolvedLocale);
      }
      summary = sum;
      bpEntries = bp;
      seizureEntries = sz;
      dailyLogs = dl;
      medications = meds;
      todaySchedule = sched;
      medicationIntakes = intakes;
      loadError = '';

      await syncAllReminderBackends(meds, activeSettings);
      const due = sched.filter(
        (item) => !item.intake && minutesSinceScheduled(item.scheduled_time, nowHHMM) >= 0,
      );
      await fireDueNotificationsOnce(due);

      if (syncedLockScreen > 0) {
        showNotice(t('alarm.lockscreen_synced', { count: syncedLockScreen }));
      }
    } catch (err) {
      loadError = String(err);
    } finally {
      loading = false;
    }
  }

  async function handleDataChanged(message: string) {
    await refreshAll();
    showNotice(message);
  }

  async function handleTakeNow(dose: ScheduledDoseItem) {
    const key = slotKey(dose);
    ringingSlotKey = null;
    acknowledgedAlarmSlots = { ...acknowledgedAlarmSlots, [key]: true };
    stopAlarmTone();
    await stopRingingNativeAlarm();

    const exactNow = nowLocalIsoSeconds();
    await api.recordMedicationIntake({
      medication_id: dose.medication_id,
      scheduled_date: dose.scheduled_date,
      scheduled_time: dose.scheduled_time,
      status: 'taken',
      taken_at: exactNow,
      notes: '',
    });
    await handleDataChanged(
      t('reminder.taken_notice', {
        name: dose.medication_name,
        dosage: dose.dosage,
        time: formatTimeSeconds(exactNow),
      }),
    );
  }

  function handleSnoozeAlarm(dose: ScheduledDoseItem) {
    const key = slotKey(dose);
    const mins = Math.max(1, settings.alarm_snooze_minutes || 10);
    ringingSlotKey = null;
    snoozedUntil = { ...snoozedUntil, [key]: Date.now() + mins * 60_000 };
    stopAlarmTone();
    void snoozeRingingNativeAlarm(mins);
    showNotice(t('alarm.snoozed_notice', { name: dose.medication_name, mins }));
  }

  async function handleSkipDose(dose: ScheduledDoseItem) {
    const key = slotKey(dose);
    ringingSlotKey = null;
    acknowledgedAlarmSlots = { ...acknowledgedAlarmSlots, [key]: true };
    stopAlarmTone();
    await stopRingingNativeAlarm();

    const exactNow = nowLocalIsoSeconds();
    await api.recordMedicationIntake({
      medication_id: dose.medication_id,
      scheduled_date: dose.scheduled_date,
      scheduled_time: dose.scheduled_time,
      status: 'skipped',
      taken_at: exactNow,
      notes: '',
    });
    await handleDataChanged(
      t('reminder.skipped_notice', {
        name: dose.medication_name,
        time: dose.scheduled_time,
      }),
    );
  }

  async function handleUndoIntake(intakeId: string) {
    await api.deleteMedicationIntake(intakeId);
    acknowledgedAlarmSlots = {};
    await handleDataChanged(t('reminder.undone_notice'));
  }

  async function handleSettingsSaved(next: AppSettings) {
    settingsVersion += 1;
    const resolvedLocale = setLanguagePreference(next.language);
    const saved = await api.saveSettings(next, resolvedLocale);
    settings = saved;
    applyThemePreference(saved.theme);
    await syncAllReminderBackends(medications, saved);
    showNotice(t('settings.saved_notice'));
  }

  function handleStopwatchComplete(capture: StopwatchCapture) {
    pendingStopwatch = capture;
    activeTab = 'seizures';
    showNotice(t('seizure.stopwatch_notice'));
  }

  onMount(() => {
    void isNativeAlarmSupported().then((ok) => {
      nativeAlarmSupported = ok;
    });

    const unsubSystem = subscribeSystemColorScheme((isDark) => {
      systemIsDark = isDark;
    });
    const unsubStorage = subscribeStorageThemeSync((pref) => {
      settings = { ...settings, theme: pref };
    });

    const handleFocus = () => {
      void refreshSystemDateFormat();
      void refreshAll();
    };
    const handleVisibility = () => {
      if (document.visibilityState === 'visible') {
        void refreshSystemDateFormat();
      }
    };
    window.addEventListener('focus', handleFocus);
    document.addEventListener('visibilitychange', handleVisibility);

    let unsubNotif: () => void = () => {};
    void initNotificationListeners((action, payload) => {
      stopAlarmTone();
      void stopRingingNativeAlarm();
      const exactNow = nowLocalIsoSeconds();
      void api
        .recordMedicationIntake({
          medication_id: payload.medicationId,
          scheduled_date: payload.scheduledDate ?? todayIso(),
          scheduled_time: payload.scheduledTime,
          status: action === 'take_now' ? 'taken' : 'skipped',
          taken_at: exactNow,
          notes: '',
        })
        .then(() => refreshAll());
    }).then((fn) => {
      unsubNotif = fn;
    });

    const tickId = window.setInterval(() => {
      nowEpochMs = Date.now();
      const nextHHMM = nowTimeHHMM();
      if (nextHHMM !== nowHHMM) {
        nowHHMM = nextHHMM;
        const due = todaySchedule.filter(
          (item) => !item.intake && minutesSinceScheduled(item.scheduled_time, nextHHMM) >= 0,
        );
        void fireDueNotificationsOnce(due);
      }
    }, 15_000);

    void refreshSystemDateFormat();
    void refreshAll();
    return () => {
      stopAlarmTone();
      void stopSystemPreviewSound();
      window.removeEventListener('focus', handleFocus);
      document.removeEventListener('visibilitychange', handleVisibility);
      unsubSystem();
      unsubStorage();
      unsubNotif();
      window.clearInterval(tickId);
    };
  });
</script>

<div class="app-shell">
  <header class="top-bar">
    <div class="top-bar-inner">
      <h1 class="app-title">{t(tabTitleKeys[activeTab])}</h1>
      <span class="offline-pill" title={t('app.offline_tooltip')}>{t('app.offline')}</span>
    </div>
  </header>

  <main class="main-content">
    {#if !loading && !loadError && dueDoses.length > 0}
      <DueMedicationAlert
        {dueDoses}
        {nowHHMM}
        onTakeNow={handleTakeNow}
        onSkip={handleSkipDose}
      />
    {/if}

    {#if statusNotice}
      <div class="status-banner" role="status" aria-live="polite">
        {statusNotice}
      </div>
    {/if}

    {#if loadError}
      <div class="card stack-sm" role="alert">
        <p class="error-text">{loadError}</p>
        {#if isTauriRuntime()}
          <button type="button" class="btn" onclick={() => void refreshAll()}>{t('app.retry')}</button>
        {/if}
      </div>
    {:else if loading}
      <div class="card">
        <p class="muted">{t('app.loading')}</p>
      </div>
    {:else if activeTab === 'dashboard'}
      <DashboardView
        {summary}
        {bpEntries}
        {todaySchedule}
        {nowHHMM}
        onNavigate={(tab) => (activeTab = tab)}
        onStopwatchComplete={handleStopwatchComplete}
        onTakeNow={handleTakeNow}
        onSkip={handleSkipDose}
        onUndoIntake={handleUndoIntake}
      />
    {:else if activeTab === 'bp'}
      <BloodPressureView entries={bpEntries} {settings} onChanged={handleDataChanged} />
    {:else if activeTab === 'seizures'}
      <SeizureView
        entries={seizureEntries}
        {pendingStopwatch}
        onConsumeStopwatch={() => (pendingStopwatch = null)}
        onChanged={handleDataChanged}
      />
    {:else if activeTab === 'daily'}
      <DailyLogView logs={dailyLogs} {settings} onChanged={handleDataChanged} />
    {:else}
      <ExportSettingsView
        {settings}
        {medications}
        {todaySchedule}
        intakes={medicationIntakes}
        {nowHHMM}
        {systemIsDark}
        onSettingsSaved={handleSettingsSaved}
        onTakeNow={handleTakeNow}
        onSkip={handleSkipDose}
        onUndoIntake={handleUndoIntake}
        onDataChanged={handleDataChanged}
      />
    {/if}
  </main>

  <BottomNav {activeTab} onSelect={(tab) => (activeTab = tab)} />
</div>

<AlarmOverlay
  dose={activeAlarmDose}
  {nowHHMM}
  snoozeMinutes={settings.alarm_snooze_minutes}
  onTakeNow={handleTakeNow}
  onSnooze={handleSnoozeAlarm}
  onSkip={handleSkipDose}
/>

<style>
  .app-shell {
    width: 100%;
    max-inline-size: 100%;
    min-block-size: 100dvh;
    display: flex;
    flex-direction: column;
  }

  .top-bar {
    position: sticky;
    top: 0;
    z-index: 15;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
    padding-top: env(safe-area-inset-top, 0px);
    padding-left: env(safe-area-inset-left, 0px);
    padding-right: env(safe-area-inset-right, 0px);
  }

  .top-bar-inner {
    max-inline-size: 680px;
    margin-inline: auto;
    padding: 0.7rem 1rem;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }

  .app-title {
    font-size: 1.15rem;
    font-weight: 800;
    letter-spacing: -0.01em;
  }

  .offline-pill {
    font-size: 0.75rem;
    font-weight: 700;
    padding: 0.18rem 0.55rem;
    border-radius: 999px;
    background: var(--brand-soft);
    color: var(--brand);
  }

  .main-content {
    width: 100%;
    max-inline-size: 680px;
    margin-inline: auto;
    padding: 0.85rem 0.85rem calc(var(--nav-height) + env(safe-area-inset-bottom, 0px) + 1.25rem);
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 0.85rem;
    align-content: start;
    min-inline-size: 0;
  }

  .status-banner {
    background: var(--brand-soft);
    border: 1px solid var(--brand);
    color: var(--text);
    padding: 0.65rem 0.85rem;
    border-radius: var(--radius-sm);
    font-size: 0.9rem;
    font-weight: 600;
    overflow-wrap: anywhere;
    min-inline-size: 0;
  }
</style>
