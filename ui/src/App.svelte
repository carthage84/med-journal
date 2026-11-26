<script lang="ts">
  import { onMount } from 'svelte';
  import { api, isTauriRuntime } from './lib/api';
  import {
    getLanguagePreference,
    setLanguagePreference,
    t,
  } from './lib/i18n/index.svelte';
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
    SeizureEntry,
    StopwatchCapture,
  } from './lib/types';
  import BottomNav, { type TabId } from './lib/components/BottomNav.svelte';
  import DashboardView from './lib/components/DashboardView.svelte';
  import BloodPressureView from './lib/components/BloodPressureView.svelte';
  import SeizureView from './lib/components/SeizureView.svelte';
  import DailyLogView from './lib/components/DailyLogView.svelte';
  import ExportSettingsView from './lib/components/ExportSettingsView.svelte';

  let activeTab = $state<TabId>('dashboard');
  let loading = $state(true);
  let loadError = $state('');
  let statusNotice = $state('');
  let statusTimer: number | undefined;

  let systemIsDark = $state(false);
  let settings = $state<AppSettings>({
    theme: getStoredThemePreference(),
    language: getLanguagePreference(),
    default_arm: 'left',
    default_posture: 'sitting',
    show_cycle_tracking: true,
    patient_label: '',
    diagnosis_note: '',
  });
  let summary = $state<DashboardSummary | null>(null);
  let bpEntries = $state<BloodPressureEntry[]>([]);
  let seizureEntries = $state<SeizureEntry[]>([]);
  let dailyLogs = $state<DailyLogEntry[]>([]);
  let medications = $state<Medication[]>([]);
  let pendingStopwatch = $state<StopwatchCapture | null>(null);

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
    }, 4000);
  }

  async function refreshAll() {
    if (!isTauriRuntime()) {
      loadError = t('app.tauri_required');
      loading = false;
      return;
    }
    try {
      const [s, sum, bp, sz, dl, meds] = await Promise.all([
        api.getSettings(),
        api.getDashboardSummary(),
        api.listBloodPressure(),
        api.listSeizures(),
        api.listDailyLogs(),
        api.listMedications(false),
      ]);
      settings = s;
      applyThemePreference(s.theme);
      const resolvedLocale = setLanguagePreference(s.language);
      await api.setActiveLocale(resolvedLocale);
      summary = sum;
      bpEntries = bp;
      seizureEntries = sz;
      dailyLogs = dl;
      medications = meds;
      loadError = '';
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

  async function handleSettingsSaved(next: AppSettings) {
    const resolvedLocale = setLanguagePreference(next.language);
    const saved = await api.saveSettings(next, resolvedLocale);
    settings = saved;
    applyThemePreference(saved.theme);
    showNotice(t('settings.saved_notice'));
  }

  function handleStopwatchComplete(capture: StopwatchCapture) {
    pendingStopwatch = capture;
    activeTab = 'seizures';
    showNotice(t('seizure.stopwatch_notice'));
  }

  onMount(() => {
    const unsubSystem = subscribeSystemColorScheme((isDark) => {
      systemIsDark = isDark;
    });
    const unsubStorage = subscribeStorageThemeSync((pref) => {
      settings = { ...settings, theme: pref };
    });
    void refreshAll();
    return () => {
      unsubSystem();
      unsubStorage();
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
        onNavigate={(tab) => (activeTab = tab)}
        onStopwatchComplete={handleStopwatchComplete}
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
        {systemIsDark}
        onSettingsSaved={handleSettingsSaved}
        onDataChanged={handleDataChanged}
      />
    {/if}
  </main>

  <BottomNav {activeTab} onSelect={(tab) => (activeTab = tab)} />
</div>

<style>
  .app-shell {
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
    gap: 0.85rem;
    align-content: start;
  }

  .status-banner {
    background: var(--brand-soft);
    border: 1px solid var(--brand);
    color: var(--text);
    padding: 0.65rem 0.85rem;
    border-radius: var(--radius-sm);
    font-size: 0.9rem;
    font-weight: 600;
  }
</style>
