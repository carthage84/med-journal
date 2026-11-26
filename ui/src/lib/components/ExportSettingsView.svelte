<script lang="ts">
  import { api } from '../api';
  import { daysAgoIso, formatBytes, todayIso } from '../format';
  import type {
    AppSettings,
    Arm,
    ExportFileResult,
    Medication,
    Posture,
    ThemePreference,
  } from '../types';
  import MedicationsView from './MedicationsView.svelte';

  interface Props {
    settings: AppSettings;
    medications: Medication[];
    systemIsDark: boolean;
    onSettingsSaved: (next: AppSettings) => Promise<void>;
    onDataChanged: (message: string) => Promise<void>;
  }

  let { settings, medications, systemIsDark, onSettingsSaved, onDataChanged }: Props = $props();

  type SubTab = 'export' | 'meds' | 'settings';
  let subTab = $state<SubTab>('export');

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
  let exportError = $state('');
  let restoreSettingsOnImport = $state(false);
  let fileInputEl: HTMLInputElement | undefined = $state();

  // Settings form state (synced via $effect below)
  let theme = $state<ThemePreference>('system');
  let defaultArm = $state<Arm>('left');
  let defaultPosture = $state<Posture>('sitting');
  let showCycleTracking = $state(true);
  let patientLabel = $state('');
  let diagnosisNote = $state('');

  $effect(() => {
    theme = settings.theme;
    defaultArm = settings.default_arm;
    defaultPosture = settings.default_posture;
    showCycleTracking = settings.show_cycle_tracking;
    patientLabel = settings.patient_label;
    diagnosisNote = settings.diagnosis_note;
  });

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

  async function runExport(action: () => Promise<ExportFileResult | null>, label: string) {
    exportError = '';
    busy = true;
    try {
      const res = await action();
      if (res) {
        lastExport = res;
        await onDataChanged(`Wyeksportowano ${label}: ${res.filename}`);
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
      const summary = await api.importJsonFromDialog(restoreSettingsOnImport);
      if (summary) {
        await onDataChanged(
          `Zaimportowano kopię: ciśnienie (${summary.blood_pressure_imported}), napady (${summary.seizures_imported}), dziennik (${summary.daily_logs_imported}), leki (${summary.medications_imported}).`,
        );
      }
    } catch {
      // Fall back to standard HTML file input (works seamlessly on Android WebView).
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
        `Zaimportowano kopię: ciśnienie (${summary.blood_pressure_imported}), napady (${summary.seizures_imported}), dziennik (${summary.daily_logs_imported}), leki (${summary.medications_imported}).`,
      );
    } catch (err) {
      exportError = String(err);
    } finally {
      busy = false;
    }
  }

  async function handleSaveSettings(e: SubmitEvent) {
    e.preventDefault();
    await onSettingsSaved({
      theme,
      default_arm: defaultArm,
      default_posture: defaultPosture,
      show_cycle_tracking: showCycleTracking,
      patient_label: patientLabel,
      diagnosis_note: diagnosisNote,
    });
  }
</script>

<div class="stack">
  <div class="subtabs" role="tablist" aria-label="Sekcje: eksport, leki i ustawienia">
    <button
      type="button"
      role="tab"
      aria-selected={subTab === 'export'}
      class="subtab"
      class:active={subTab === 'export'}
      onclick={() => (subTab = 'export')}
    >
      Eksport
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={subTab === 'meds'}
      class="subtab"
      class:active={subTab === 'meds'}
      onclick={() => (subTab = 'meds')}
    >
      Leki ({medications.filter((m) => m.active).length})
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={subTab === 'settings'}
      class="subtab"
      class:active={subTab === 'settings'}
      onclick={() => (subTab = 'settings')}
    >
      Ustawienia
    </button>
  </div>

  {#if subTab === 'export'}
    <section class="card stack" aria-label="Eksport danych">
      <div>
        <h2 class="section-title">Eksport i przekazanie lekarzowi</h2>
        <p class="muted">
          Wszystkie dane są zapisywane wyłącznie lokalnie na urządzeniu. Sam decydujesz, jaki zakres
          wyeksportujesz i komu go przekażesz.
        </p>
      </div>

      <fieldset>
        <legend>Zakres dat</legend>
        <div class="chip-group">
          <button type="button" class="chip" aria-pressed={rangePreset === '7d'} onclick={() => applyPreset('7d')}>
            7 dni
          </button>
          <button type="button" class="chip" aria-pressed={rangePreset === '30d'} onclick={() => applyPreset('30d')}>
            30 dni
          </button>
          <button type="button" class="chip" aria-pressed={rangePreset === '90d'} onclick={() => applyPreset('90d')}>
            90 dni
          </button>
          <button type="button" class="chip" aria-pressed={rangePreset === 'all'} onclick={() => applyPreset('all')}>
            Wszystko
          </button>
          <button type="button" class="chip" aria-pressed={rangePreset === 'custom'} onclick={() => applyPreset('custom')}>
            Własny
          </button>
        </div>

        {#if rangePreset === 'custom'}
          <div class="grid-2" style="margin-top: 0.65rem">
            <div class="field">
              <label for="exp-from">Od</label>
              <input id="exp-from" type="date" bind:value={fromDate} />
            </div>
            <div class="field">
              <label for="exp-to">Do</label>
              <input id="exp-to" type="date" bind:value={toDate} />
            </div>
          </div>
        {/if}
      </fieldset>

      <fieldset class="stack-sm">
        <legend>Zakres raportu (PDF i JSON)</legend>
        <label class="check-row">
          <input type="checkbox" bind:checked={includeBp} />
          <span>Pomiary ciśnienia tętniczego</span>
        </label>
        <label class="check-row">
          <input type="checkbox" bind:checked={includeSeizures} />
          <span>Dzienniczek napadów padaczkowych</span>
        </label>
        <label class="check-row">
          <input type="checkbox" bind:checked={includeDaily} />
          <span>Dziennik codzienny (leki, sen, skutki uboczne)</span>
        </label>
        <label class="check-row">
          <input type="checkbox" bind:checked={includeMeds} />
          <span>Lista przyjmowanych leków i dawek</span>
        </label>
      </fieldset>

      <div class="stack-sm">
        <button
          type="button"
          class="btn btn-primary btn-block"
          disabled={busy}
          onclick={() => runExport(() => api.exportPdf(currentExportOptions()), 'raport PDF')}
        >
          Eksportuj raport PDF (dla lekarza)
        </button>

        <div class="grid-3">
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
                'CSV ciśnienie',
              )}
          >
            CSV: Ciśnienie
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
                'CSV napady',
              )}
          >
            CSV: Napady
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
                'CSV dziennik',
              )}
          >
            CSV: Dziennik
          </button>
        </div>

        <button
          type="button"
          class="btn btn-block"
          disabled={busy}
          onclick={() => runExport(() => api.exportJson(currentExportOptions()), 'kopię JSON')}
        >
          Eksportuj pełną kopię zapasową (JSON)
        </button>
      </div>

      {#if lastExport}
        <div class="export-result" role="status">
          <strong>Zapisano: {lastExport.filename}</strong> ({formatBytes(lastExport.size_bytes)})
          <div class="muted path-code">{lastExport.saved_path}</div>
        </div>
      {/if}

      {#if exportError}
        <p class="error-text" role="alert">{exportError}</p>
      {/if}
    </section>

    <section class="card stack-sm" aria-label="Import kopii zapasowej">
      <h2 class="section-title">Przywracanie kopii zapasowej (JSON)</h2>
      <p class="muted">
        Pozwala przenieść wpisy z innego telefonu lub z archiwum. Istniejące wpisy o tych samych ID
        zostaną zaktualizowane bez tworzenia duplikatów.
      </p>
      <label class="check-row">
        <input type="checkbox" bind:checked={restoreSettingsOnImport} />
        <span>Przywróć również ustawienia i nagłówek pacjenta</span>
      </label>
      <input
        bind:this={fileInputEl}
        type="file"
        accept=".json,application/json"
        class="visually-hidden"
        onchange={handleFileInput}
      />
      <button type="button" class="btn btn-block" disabled={busy} onclick={handleImportDialog}>
        Wybierz plik kopii JSON…
      </button>
    </section>
  {:else if subTab === 'meds'}
    <MedicationsView {medications} onChanged={onDataChanged} />
  {:else}
    <form class="card stack" onsubmit={handleSaveSettings} aria-labelledby="settings-heading">
      <h2 id="settings-heading" class="section-title">Ustawienia aplikacji</h2>

      <fieldset>
        <legend>Motyw kolorystyczny</legend>
        <div class="radio-group">
          <label class="radio-pill">
            <input type="radio" name="theme" value="system" bind:group={theme} />
            <span>Systemowy (obecnie {systemIsDark ? 'ciemny' : 'jasny'})</span>
          </label>
          <label class="radio-pill">
            <input type="radio" name="theme" value="light" bind:group={theme} />
            <span>Jasny</span>
          </label>
          <label class="radio-pill">
            <input type="radio" name="theme" value="dark" bind:group={theme} />
            <span>Ciemny</span>
          </label>
        </div>
      </fieldset>

      <div class="grid-2">
        <div class="field">
          <label for="set-arm">Domyślne ramię pomiaru</label>
          <select id="set-arm" bind:value={defaultArm}>
            <option value="left">Lewe</option>
            <option value="right">Prawe</option>
          </select>
        </div>
        <div class="field">
          <label for="set-posture">Domyślna pozycja</label>
          <select id="set-posture" bind:value={defaultPosture}>
            <option value="sitting">Siedząca</option>
            <option value="lying">Leżąca</option>
            <option value="standing">Stojąca</option>
          </select>
        </div>
      </div>

      <label class="check-row">
        <input type="checkbox" bind:checked={showCycleTracking} />
        <span>Pokaż pole fazy cyklu menstruacyjnego w dzienniku codziennym</span>
      </label>

      <fieldset class="stack-sm">
        <legend>Opcjonalny nagłówek raportu PDF dla lekarza</legend>
        <div class="field">
          <label for="set-patient">Imię / inicjały pacjenta</label>
          <input
            id="set-patient"
            type="text"
            placeholder="Opcjonalne (zostaw puste dla anonimowego raportu)"
            bind:value={patientLabel}
          />
        </div>
        <div class="field">
          <label for="set-diag">Rozpoznanie / notatka kliniczna</label>
          <textarea
            id="set-diag"
            placeholder="np. Padaczka ogniskowa, nadciśnienie tętnicze"
            bind:value={diagnosisNote}
          ></textarea>
        </div>
      </fieldset>

      <button type="submit" class="btn btn-primary btn-block">Zapisz ustawienia</button>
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
  }

  .path-code {
    overflow-wrap: anywhere;
    font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
    font-size: 0.78rem;
    margin-top: 0.25rem;
  }
</style>
