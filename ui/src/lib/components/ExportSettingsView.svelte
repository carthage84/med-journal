<script lang="ts">
  import { onDestroy } from 'svelte';
  import { api } from '../api';
  import {
    isNativeAlarmSupported,
    pickNativeJsonFile,
    pickSystemAlarmSound,
    previewSystemAlarmSound,
    saveExportedFile,
    shareExportedFile,
    stopSystemPreviewSound,
  } from '../alarmPlugin';
  import {
    BUILTIN_ALARM_TONES,
    normalizeBuiltinTone,
    previewAlarmTone,
    stopAlarmTone,
  } from '../alarmSound';
  import { daysAgoIso, formatBytes, todayIso } from '../format';
  import { detectSystemLocale, t } from '../i18n/index.svelte';
  import type {
    AppSettings,
    Arm,
    ExportFileResult,
    LanguagePreference,
    Medication,
    MedicationIntake,
    Posture,
    ScheduledDoseItem,
    ThemePreference,
  } from '../types';
  import DateTimePicker from './DateTimePicker.svelte';
  import MedicationsView from './MedicationsView.svelte';

  interface Props {
    settings: AppSettings;
    medications: Medication[];
    todaySchedule: ScheduledDoseItem[];
    intakes: MedicationIntake[];
    nowHHMM: string;
    systemIsDark: boolean;
    onSettingsSaved: (next: AppSettings) => Promise<void>;
    onTakeNow: (dose: ScheduledDoseItem) => Promise<void>;
    onSkip: (dose: ScheduledDoseItem) => Promise<void>;
    onUndoIntake: (intakeId: string) => Promise<void>;
    onDataChanged: (message: string) => Promise<void>;
  }

  let {
    settings,
    medications,
    todaySchedule,
    intakes,
    nowHHMM,
    systemIsDark,
    onSettingsSaved,
    onTakeNow,
    onSkip,
    onUndoIntake,
    onDataChanged,
  }: Props = $props();

  type SubTab = 'export' | 'meds' | 'settings';
  const SUBTAB_KEY = 'med-journal-more-subtab';
  function loadInitialSubTab(): SubTab {
    try {
      const v = sessionStorage.getItem(SUBTAB_KEY);
      if (v === 'export' || v === 'meds' || v === 'settings') return v;
    } catch {
      // ignore
    }
    return 'export';
  }
  let subTab = $state<SubTab>(loadInitialSubTab());
  $effect(() => {
    try {
      sessionStorage.setItem(SUBTAB_KEY, subTab);
    } catch {
      // ignore
    }
  });

  // Export options state
  let rangePreset = $state<'7d' | '30d' | '90d' | 'all' | 'custom'>('30d');
  let fromDate = $state(daysAgoIso(29));
  let toDate = $state(todayIso());
  let includeBp = $state(true);
  let includeSeizures = $state(true);
  let includeDaily = $state(true);
  let includeMeds = $state(true);
  let busy = $state(false);
  let lastExport = $state<ExportFileResult | null>(null);
  let lastSavedDisplayName = $state('');
  let exportError = $state('');
  let restoreSettingsOnImport = $state(false);
  let fileInputEl: HTMLInputElement | undefined = $state();

  const ANDROID_EXPORT_ACTION_KEY = 'med-journal-android-export-action';
  type AndroidExportAction = 'save' | 'share';
  function loadAndroidExportAction(): AndroidExportAction {
    try {
      const v = localStorage.getItem(ANDROID_EXPORT_ACTION_KEY);
      if (v === 'save' || v === 'share') return v;
    } catch {
      // ignore
    }
    return 'save';
  }
  let androidExportAction = $state<AndroidExportAction>(loadAndroidExportAction());
  $effect(() => {
    try {
      localStorage.setItem(ANDROID_EXPORT_ACTION_KEY, androidExportAction);
    } catch {
      // ignore
    }
  });

  // Settings form state (synced via $effect below)
  let theme = $state<ThemePreference>('system');
  let language = $state<LanguagePreference>('system');
  let defaultArm = $state<Arm>('left');
  let defaultPosture = $state<Posture>('sitting');
  let showCycleTracking = $state(true);
  let patientLabel = $state('');
  let diagnosisNote = $state('');
  let alarmMode = $state(true);
  let alarmSoundUri = $state('');
  let alarmSoundName = $state('');
  let alarmSnoozeMinutes = $state(10);
  let alarmVibrate = $state(true);
  let nativeAlarmSupported = $state(false);
  let testingSound = $state(false);
  let alarmError = $state('');
  let settingsDirty = $state(false);
  let testSoundTimer: number | undefined;

  const systemLangName = $derived(t(`lang.name.${detectSystemLocale()}`));
  const selectedBuiltinTone = $derived(normalizeBuiltinTone(alarmSoundUri));

  $effect(() => {
    void isNativeAlarmSupported().then((ok) => {
      nativeAlarmSupported = ok;
    });
  });

  $effect(() => {
    // Only sync from backend settings when user doesn't have unsaved local edits
    // (prevents Android focus refresh after Ringtone Picker from clobbering picked sound).
    const s = settings;
    if (settingsDirty) return;
    theme = s.theme;
    language = s.language;
    defaultArm = s.default_arm;
    defaultPosture = s.default_posture;
    showCycleTracking = s.show_cycle_tracking;
    patientLabel = s.patient_label;
    diagnosisNote = s.diagnosis_note;
    alarmMode = s.alarm_mode;
    alarmSoundUri = s.alarm_sound_uri;
    alarmSoundName = s.alarm_sound_name;
    alarmSnoozeMinutes = s.alarm_snooze_minutes;
    alarmVibrate = s.alarm_vibrate;
  });

  onDestroy(() => {
    if (testSoundTimer) window.clearTimeout(testSoundTimer);
    stopAlarmTone();
    void stopSystemPreviewSound();
  });

  async function handlePickSystemSound() {
    alarmError = '';
    try {
      const picked = await pickSystemAlarmSound(alarmSoundUri, t('alarm.picker_title'));
      if (picked) {
        alarmSoundUri = picked.uri;
        alarmSoundName = picked.title;
        settingsDirty = true;
        // Persist immediately so the chosen ringtone is synced to AlarmManager
        // and survives any dev-mode WebView reload after returning from the picker.
        await onSettingsSaved({
          theme,
          language,
          default_arm: defaultArm,
          default_posture: defaultPosture,
          show_cycle_tracking: showCycleTracking,
          patient_label: patientLabel,
          diagnosis_note: diagnosisNote,
          alarm_mode: alarmMode,
          alarm_sound_uri: alarmSoundUri,
          alarm_sound_name: alarmSoundName,
          alarm_snooze_minutes: alarmSnoozeMinutes,
          alarm_vibrate: alarmVibrate,
        });
        settingsDirty = false;
      }
    } catch (err) {
      alarmError = String(err);
    }
  }

  async function handleToggleTestSound() {
    alarmError = '';
    if (testSoundTimer) {
      window.clearTimeout(testSoundTimer);
      testSoundTimer = undefined;
    }
    if (testingSound) {
      testingSound = false;
      stopAlarmTone();
      await stopSystemPreviewSound();
      return;
    }
    testingSound = true;
    if (nativeAlarmSupported) {
      try {
        await previewSystemAlarmSound(alarmSoundUri);
        testSoundTimer = window.setTimeout(() => {
          testingSound = false;
          testSoundTimer = undefined;
        }, 3500);
      } catch (err) {
        testingSound = false;
        alarmError = String(err);
      }
    } else {
      previewAlarmTone(selectedBuiltinTone, () => {
        testingSound = false;
      });
    }
  }

  function applyPreset(preset: typeof rangePreset) {
    rangePreset = preset;
    if (preset === '7d') {
      fromDate = daysAgoIso(6);
      toDate = todayIso();
    } else if (preset === '30d') {
      fromDate = daysAgoIso(29);
      toDate = todayIso();
    } else if (preset === '90d') {
      fromDate = daysAgoIso(89);
      toDate = todayIso();
    } else if (preset === 'all') {
      fromDate = '';
      toDate = '';
    }
  }

  function currentExportOptions() {
    return {
      from: rangePreset === 'all' ? null : fromDate || null,
      to: rangePreset === 'all' ? null : toDate || null,
      include_blood_pressure: includeBp,
      include_seizures: includeSeizures,
      include_daily_logs: includeDaily,
      include_medications: includeMeds,
    };
  }

  async function handleSaveToDevice(res: ExportFileResult) {
    exportError = '';
    try {
      const saved = await saveExportedFile(res.saved_path, res.filename, res.mime_type);
      if (saved) {
        lastSavedDisplayName = saved.displayName;
        await onDataChanged(t('export.saved_device_notice', { filename: saved.displayName }));
      }
    } catch (err) {
      exportError = String(err);
    }
  }

  async function handleShareFile(res: ExportFileResult) {
    exportError = '';
    try {
      await shareExportedFile(res.saved_path, res.mime_type, t('export.share_chooser_title'));
    } catch (err) {
      exportError = String(err);
    }
  }

  async function runExport(action: () => Promise<ExportFileResult | null>, labelKey: string) {
    exportError = '';
    lastSavedDisplayName = '';
    busy = true;
    try {
      const res = await action();
      if (res) {
        lastExport = res;
        if (nativeAlarmSupported) {
          if (androidExportAction === 'save') {
            await handleSaveToDevice(res);
          } else {
            await handleShareFile(res);
          }
        } else {
          await onDataChanged(t('export.notice', { label: t(labelKey), filename: res.filename }));
        }
      }
    } catch (err) {
      exportError = String(err);
    } finally {
      busy = false;
    }
  }

  async function handleImportDialog() {
    exportError = '';
    busy = true;
    try {
      if (nativeAlarmSupported) {
        const picked = await pickNativeJsonFile();
        if (picked) {
          const summary = await api.importJsonText(picked.content, restoreSettingsOnImport);
          await onDataChanged(
            t('import.notice', {
              bp: summary.blood_pressure_imported,
              sz: summary.seizures_imported,
              dl: summary.daily_logs_imported,
              meds: summary.medications_imported,
            }),
          );
        }
        return;
      }

      const summary = await api.importJsonFromDialog(restoreSettingsOnImport);
      if (summary) {
        await onDataChanged(
          t('import.notice', {
            bp: summary.blood_pressure_imported,
            sz: summary.seizures_imported,
            dl: summary.daily_logs_imported,
            meds: summary.medications_imported,
          }),
        );
      }
    } catch {
      fileInputEl?.click();
    } finally {
      busy = false;
    }
  }

  async function handleFileInput(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    exportError = '';
    busy = true;
    try {
      const text = await file.text();
      const summary = await api.importJsonText(text, restoreSettingsOnImport);
      await onDataChanged(
        t('import.notice', {
          bp: summary.blood_pressure_imported,
          sz: summary.seizures_imported,
          dl: summary.daily_logs_imported,
          meds: summary.medications_imported,
        }),
      );
    } catch (err) {
      exportError = String(err);
    } finally {
      busy = false;
    }
  }

  async function handleSaveSettings(e: SubmitEvent) {
    e.preventDefault();
    if (testSoundTimer) {
      window.clearTimeout(testSoundTimer);
      testSoundTimer = undefined;
    }
    stopAlarmTone();
    await stopSystemPreviewSound();
    testingSound = false;
    alarmError = '';
    settingsDirty = false;
    await onSettingsSaved({
      theme,
      language,
      default_arm: defaultArm,
      default_posture: defaultPosture,
      show_cycle_tracking: showCycleTracking,
      patient_label: patientLabel,
      diagnosis_note: diagnosisNote,
      alarm_mode: alarmMode,
      alarm_sound_uri: alarmSoundUri,
      alarm_sound_name: alarmSoundName,
      alarm_snooze_minutes: alarmSnoozeMinutes,
      alarm_vibrate: alarmVibrate,
    });
  }
</script>

<div class="stack">
  <div class="subtabs" role="tablist" aria-label={t('more.subtabs_aria')}>
    <button
      type="button"
      role="tab"
      aria-selected={subTab === 'export'}
      class="subtab"
      class:active={subTab === 'export'}
      onclick={() => (subTab = 'export')}
    >
      {t('more.tab_export')}
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={subTab === 'meds'}
      class="subtab"
      class:active={subTab === 'meds'}
      onclick={() => (subTab = 'meds')}
    >
      {t('more.tab_meds', { count: medications.filter((m) => m.active).length })}
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={subTab === 'settings'}
      class="subtab"
      class:active={subTab === 'settings'}
      onclick={() => (subTab = 'settings')}
    >
      {t('more.tab_settings')}
    </button>
  </div>

  {#if subTab === 'export'}
    <section class="card stack" aria-label={t('export.aria')}>
      <div>
        <h2 class="section-title">{t('export.title')}</h2>
        <p class="muted">{t('export.privacy_note')}</p>
      </div>

      <fieldset>
        <legend>{t('export.range_legend')}</legend>
        <div class="chip-group">
          <button type="button" class="chip" aria-pressed={rangePreset === '7d'} onclick={() => applyPreset('7d')}>
            {t('export.preset_7d')}
          </button>
          <button type="button" class="chip" aria-pressed={rangePreset === '30d'} onclick={() => applyPreset('30d')}>
            {t('export.preset_30d')}
          </button>
          <button type="button" class="chip" aria-pressed={rangePreset === '90d'} onclick={() => applyPreset('90d')}>
            {t('export.preset_90d')}
          </button>
          <button type="button" class="chip" aria-pressed={rangePreset === 'all'} onclick={() => applyPreset('all')}>
            {t('export.preset_all')}
          </button>
          <button type="button" class="chip" aria-pressed={rangePreset === 'custom'} onclick={() => applyPreset('custom')}>
            {t('export.preset_custom')}
          </button>
        </div>

        {#if rangePreset === 'custom'}
          <div class="grid-2" style="margin-top: 0.65rem">
            <div class="field">
              <label for="exp-from">{t('export.from')}</label>
              <DateTimePicker
                id="exp-from"
                mode="date"
                value={fromDate}
                onChange={(next) => (fromDate = next)}
              />
            </div>
            <div class="field">
              <label for="exp-to">{t('export.to')}</label>
              <DateTimePicker
                id="exp-to"
                mode="date"
                value={toDate}
                onChange={(next) => (toDate = next)}
              />
            </div>
          </div>
        {/if}
      </fieldset>

      <fieldset class="stack-sm">
        <legend>{t('export.sections_legend')}</legend>
        <label class="check-row">
          <input type="checkbox" bind:checked={includeBp} />
          <span>{t('export.inc_bp')}</span>
        </label>
        <label class="check-row">
          <input type="checkbox" bind:checked={includeSeizures} />
          <span>{t('export.inc_seizures')}</span>
        </label>
        <label class="check-row">
          <input type="checkbox" bind:checked={includeDaily} />
          <span>{t('export.inc_daily')}</span>
        </label>
        <label class="check-row">
          <input type="checkbox" bind:checked={includeMeds} />
          <span>{t('export.inc_meds')}</span>
        </label>
      </fieldset>

      {#if nativeAlarmSupported}
        <fieldset>
          <legend>{t('export.android_action_legend')}</legend>
          <div class="radio-group">
            <label class="radio-pill">
              <input
                type="radio"
                name="android_export_action"
                value="save"
                bind:group={androidExportAction}
              />
              <span>{t('export.android_action_save')}</span>
            </label>
            <label class="radio-pill">
              <input
                type="radio"
                name="android_export_action"
                value="share"
                bind:group={androidExportAction}
              />
              <span>{t('export.android_action_share')}</span>
            </label>
          </div>
        </fieldset>
      {/if}

      <div class="stack-sm">
        <button
          type="button"
          class="btn btn-primary btn-block"
          disabled={busy}
          onclick={() => runExport(() => api.exportPdf(currentExportOptions()), 'export.label_pdf')}
        >
          {t('export.btn_pdf')}
        </button>

        <div class="grid-2">
          <button
            type="button"
            class="btn"
            disabled={busy}
            onclick={() =>
              runExport(
                () =>
                  api.exportCsv('blood_pressure', {
                    from: rangePreset === 'all' ? null : fromDate || null,
                    to: rangePreset === 'all' ? null : toDate || null,
                  }),
                'export.label_csv_bp',
              )}
          >
            {t('export.btn_csv_bp')}
          </button>
          <button
            type="button"
            class="btn"
            disabled={busy}
            onclick={() =>
              runExport(
                () =>
                  api.exportCsv('seizures', {
                    from: rangePreset === 'all' ? null : fromDate || null,
                    to: rangePreset === 'all' ? null : toDate || null,
                  }),
                'export.label_csv_seizures',
              )}
          >
            {t('export.btn_csv_seizures')}
          </button>
          <button
            type="button"
            class="btn"
            disabled={busy}
            onclick={() =>
              runExport(
                () =>
                  api.exportCsv('daily_logs', {
                    from: rangePreset === 'all' ? null : fromDate || null,
                    to: rangePreset === 'all' ? null : toDate || null,
                  }),
                'export.label_csv_daily',
              )}
          >
            {t('export.btn_csv_daily')}
          </button>
          <button
            type="button"
            class="btn"
            disabled={busy}
            onclick={() =>
              runExport(
                () =>
                  api.exportCsv('medication_intakes', {
                    from: rangePreset === 'all' ? null : fromDate || null,
                    to: rangePreset === 'all' ? null : toDate || null,
                  }),
                'export.label_csv_intakes',
              )}
          >
            {t('export.btn_csv_intakes')}
          </button>
        </div>

        <button
          type="button"
          class="btn btn-block"
          disabled={busy}
          onclick={() => runExport(() => api.exportJson(currentExportOptions()), 'export.label_json')}
        >
          {t('export.btn_json')}
        </button>
      </div>

      {#if lastExport}
        <div class="export-result stack-sm" role="status">
          <div>
            <strong>
              {t('export.saved_file', {
                filename: lastSavedDisplayName || lastExport.filename,
              })}
            </strong>
            ({formatBytes(lastExport.size_bytes)})
          </div>
          {#if nativeAlarmSupported}
            <div class="row">
              <button
                type="button"
                class="btn btn-primary"
                onclick={() => lastExport && void handleSaveToDevice(lastExport)}
              >
                {t('export.btn_save_device')}
              </button>
              <button
                type="button"
                class="btn"
                onclick={() => lastExport && void handleShareFile(lastExport)}
              >
                {t('export.btn_share_file')}
              </button>
            </div>
          {:else}
            <div class="muted path-code">{lastExport.saved_path}</div>
          {/if}
        </div>
      {/if}

      {#if exportError}
        <p class="error-text" role="alert">{exportError}</p>
      {/if}
    </section>

    <section class="card stack-sm" aria-label={t('import.aria')}>
      <h2 class="section-title">{t('import.title')}</h2>
      <p class="muted">{t('import.desc')}</p>
      <label class="check-row">
        <input type="checkbox" bind:checked={restoreSettingsOnImport} />
        <span>{t('import.restore_settings')}</span>
      </label>
      <input
        bind:this={fileInputEl}
        type="file"
        accept=".json,application/json"
        hidden
        onchange={handleFileInput}
      />
      <button type="button" class="btn btn-block" disabled={busy} onclick={handleImportDialog}>
        {t('import.btn')}
      </button>
    </section>
  {:else if subTab === 'meds'}
    <MedicationsView
      {medications}
      {todaySchedule}
      {intakes}
      {nowHHMM}
      {onTakeNow}
      {onSkip}
      {onUndoIntake}
      onChanged={onDataChanged}
    />
  {:else}
    <form
      class="card stack"
      onsubmit={handleSaveSettings}
      oninput={() => (settingsDirty = true)}
      onchange={() => (settingsDirty = true)}
      aria-labelledby="settings-heading"
    >
      <h2 id="settings-heading" class="section-title">{t('settings.title')}</h2>

      <fieldset>
        <legend>{t('settings.language_legend')}</legend>
        <div class="radio-group">
          <label class="radio-pill">
            <input type="radio" name="language" value="system" bind:group={language} />
            <span>{t('settings.language_system', { lang: systemLangName })}</span>
          </label>
          <label class="radio-pill">
            <input type="radio" name="language" value="pl" bind:group={language} />
            <span>{t('lang.name.pl')}</span>
          </label>
          <label class="radio-pill">
            <input type="radio" name="language" value="en" bind:group={language} />
            <span>{t('lang.name.en')}</span>
          </label>
        </div>
      </fieldset>

      <fieldset>
        <legend>{t('settings.theme_legend')}</legend>
        <div class="radio-group">
          <label class="radio-pill">
            <input type="radio" name="theme" value="system" bind:group={theme} />
            <span>
              {t('settings.theme_system', {
                mode: systemIsDark ? t('settings.theme_mode_dark') : t('settings.theme_mode_light'),
              })}
            </span>
          </label>
          <label class="radio-pill">
            <input type="radio" name="theme" value="light" bind:group={theme} />
            <span>{t('settings.theme_light')}</span>
          </label>
          <label class="radio-pill">
            <input type="radio" name="theme" value="dark" bind:group={theme} />
            <span>{t('settings.theme_dark')}</span>
          </label>
        </div>
      </fieldset>

      <div class="grid-2">
        <div class="field">
          <label for="set-arm">{t('settings.default_arm')}</label>
          <select id="set-arm" bind:value={defaultArm}>
            <option value="left">{t('bp.arm.left')}</option>
            <option value="right">{t('bp.arm.right')}</option>
          </select>
        </div>
        <div class="field">
          <label for="set-posture">{t('settings.default_posture')}</label>
          <select id="set-posture" bind:value={defaultPosture}>
            <option value="sitting">{t('bp.posture.sitting')}</option>
            <option value="lying">{t('bp.posture.lying')}</option>
            <option value="standing">{t('bp.posture.standing')}</option>
          </select>
        </div>
      </div>

      <label class="check-row">
        <input type="checkbox" bind:checked={showCycleTracking} />
        <span>{t('settings.show_cycle')}</span>
      </label>

      <fieldset class="stack-sm">
        <legend>{t('alarm.settings_legend')}</legend>

        <label class="check-row">
          <input type="checkbox" bind:checked={alarmMode} />
          <span>{t('alarm.mode_toggle')}</span>
        </label>

        {#if alarmMode}
          <div class="stack-sm">
            <strong style="font-size: 0.88rem">{t('alarm.sound_label')}</strong>

            {#if nativeAlarmSupported}
              <div class="row-between sound-row">
                <span>{alarmSoundName || t('alarm.sound_default')}</span>
                <div class="row">
                  <button type="button" class="btn" onclick={handlePickSystemSound}>
                    {t('alarm.pick_system_btn')}
                  </button>
                  <button type="button" class="btn" onclick={handleToggleTestSound}>
                    {testingSound ? t('alarm.stop_test_btn') : t('alarm.test_sound_btn')}
                  </button>
                </div>
              </div>
            {:else}
              <div class="radio-group">
                {#each BUILTIN_ALARM_TONES as toneId}
                  <label class="radio-pill">
                    <input
                      type="radio"
                      name="alarm_tone"
                      value={toneId}
                      checked={selectedBuiltinTone === toneId}
                      onchange={() => {
                        alarmSoundUri = toneId;
                        alarmSoundName = t(`alarm.tone.${toneId}`);
                      }}
                    />
                    <span>{t(`alarm.tone.${toneId}`)}</span>
                  </label>
                {/each}
              </div>
              <div class="row">
                <button type="button" class="btn" onclick={handleToggleTestSound}>
                  {testingSound ? t('alarm.stop_test_btn') : t('alarm.test_sound_btn')}
                </button>
              </div>
              <p class="muted" style="font-size: 0.8rem">{t('alarm.desktop_sound_hint')}</p>
            {/if}
            {#if alarmError}
              <p class="error-text" role="alert">{alarmError}</p>
            {/if}
          </div>

          <div class="stack-sm">
            <strong style="font-size: 0.88rem">{t('alarm.snooze_label')}</strong>
            <div class="radio-group">
              {#each [5, 10, 15] as mins}
                <label class="radio-pill">
                  <input
                    type="radio"
                    name="alarm_snooze"
                    value={mins}
                    bind:group={alarmSnoozeMinutes}
                  />
                  <span>{t('alarm.snooze_min', { mins })}</span>
                </label>
              {/each}
            </div>
          </div>

          <label class="check-row">
            <input type="checkbox" bind:checked={alarmVibrate} />
            <span>{t('alarm.vibrate_toggle')}</span>
          </label>
        {/if}
      </fieldset>

      <fieldset class="stack-sm">
        <legend>{t('settings.pdf_header_legend')}</legend>
        <div class="field">
          <label for="set-patient">{t('settings.patient_label')}</label>
          <input
            id="set-patient"
            type="text"
            placeholder={t('settings.patient_placeholder')}
            bind:value={patientLabel}
          />
        </div>
        <div class="field">
          <label for="set-diag">{t('settings.diagnosis_note')}</label>
          <textarea
            id="set-diag"
            placeholder={t('settings.diagnosis_placeholder')}
            bind:value={diagnosisNote}
          ></textarea>
        </div>
      </fieldset>

      <button type="submit" class="btn btn-primary btn-block">{t('settings.save_btn')}</button>
    </form>
  {/if}
</div>

<style>
  .subtabs {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 0.4rem;
    background: var(--surface-alt);
    padding: 0.3rem;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
  }

  .subtab {
    border: 0;
    background: transparent;
    color: var(--text-muted);
    font-weight: 600;
    font-size: 0.88rem;
    border-radius: 6px;
    padding: 0.45rem 0.5rem;
    cursor: pointer;
  }

  .subtab.active {
    background: var(--surface);
    color: var(--brand);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.08);
  }

  .export-result {
    background: var(--ok-soft);
    color: var(--text);
    border: 1px solid var(--ok);
    border-radius: var(--radius-sm);
    padding: 0.65rem 0.75rem;
    font-size: 0.86rem;
    overflow-wrap: anywhere;
    min-inline-size: 0;
  }

  .path-code {
    overflow-wrap: anywhere;
    font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
    font-size: 0.78rem;
    margin-top: 0.25rem;
  }
</style>
