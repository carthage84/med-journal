<script lang="ts">
  import { api } from '../api';
  import {
    consciousnessLabel,
    formatDateTime,
    formatDuration,
    nowLocalInput,
    reporterLabel,
  } from '../format';
  import { t, tagLabel } from '../i18n/index.svelte';
  import {
    AURA_KEYS,
    POST_ICTAL_KEYS,
    SEIZURE_TYPE_KEYS,
    TRIGGER_KEYS,
    type ConsciousnessState,
    type Reporter,
    type SeizureEntry,
    type StopwatchCapture,
  } from '../types';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import DateTimePicker from './DateTimePicker.svelte';
  import SeizureCharts from './SeizureCharts.svelte';
  import SeizureTimer from './SeizureTimer.svelte';

  interface Props {
    entries: SeizureEntry[];
    pendingStopwatch: StopwatchCapture | null;
    onConsumeStopwatch: () => void;
    onChanged: (message: string) => Promise<void>;
  }

  let { entries, pendingStopwatch, onConsumeStopwatch, onChanged }: Props = $props();

  let occurredAt = $state(nowLocalInput());
  let durationMin = $state('');
  let durationSec = $state('');
  let usedStopwatch = $state(false);
  let consciousness = $state<ConsciousnessState>('unknown');
  let seizureTypes = $state<string[]>([]);
  let auraPresent = $state(false);
  let auraSymptoms = $state<string[]>([]);
  let triggers = $state<string[]>([]);
  let postIctal = $state<string[]>([]);
  let recoveryMinutes = $state('');
  let injuryOccurred = $state(false);
  let injuryDetails = $state('');
  let rescueMedGiven = $state(false);
  let rescueMedDetails = $state('');
  let emergencyCalled = $state(false);
  let reporter = $state<Reporter>('patient');
  let notes = $state('');

  let saving = $state(false);
  let errorMsg = $state('');
  let deleteTarget = $state<SeizureEntry | null>(null);

  function applyStopwatch(capture: StopwatchCapture) {
    occurredAt = capture.occurredAt;
    const mins = Math.floor(capture.durationSeconds / 60);
    const secs = capture.durationSeconds % 60;
    durationMin = mins > 0 ? String(mins) : '';
    durationSec = String(secs);
    usedStopwatch = true;
    reporter = 'witness';
  }

  $effect(() => {
    if (pendingStopwatch) {
      applyStopwatch(pendingStopwatch);
      onConsumeStopwatch();
    }
  });

  function toggleItem(list: string[], value: string): string[] {
    return list.includes(value) ? list.filter((v) => v !== value) : [...list, value];
  }

  function resetForm() {
    occurredAt = nowLocalInput();
    durationMin = '';
    durationSec = '';
    usedStopwatch = false;
    consciousness = 'unknown';
    seizureTypes = [];
    auraPresent = false;
    auraSymptoms = [];
    triggers = [];
    postIctal = [];
    recoveryMinutes = '';
    injuryOccurred = false;
    injuryDetails = '';
    rescueMedGiven = false;
    rescueMedDetails = '';
    emergencyCalled = false;
    reporter = 'patient';
    notes = '';
    errorMsg = '';
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    errorMsg = '';

    const m = durationMin.trim() ? Number.parseInt(durationMin, 10) : 0;
    const s = durationSec.trim() ? Number.parseInt(durationSec, 10) : 0;
    if (Number.isNaN(m) || Number.isNaN(s) || m < 0 || s < 0) {
      errorMsg = t('seizure.err_duration');
      return;
    }
    const totalSeconds = durationMin.trim() || durationSec.trim() ? m * 60 + s : null;
    const recMins = recoveryMinutes.trim() ? Number.parseInt(recoveryMinutes, 10) : null;

    saving = true;
    try {
      await api.createSeizure({
        occurred_at: occurredAt,
        duration_seconds: totalSeconds,
        used_stopwatch: usedStopwatch,
        consciousness,
        seizure_types: seizureTypes,
        aura_present: auraPresent || auraSymptoms.length > 0,
        aura_symptoms: auraSymptoms,
        triggers,
        post_ictal_symptoms: postIctal,
        recovery_minutes: recMins !== null && !Number.isNaN(recMins) ? recMins : null,
        injury_occurred: injuryOccurred || injuryDetails.trim().length > 0,
        injury_details: injuryDetails,
        rescue_med_given: rescueMedGiven || rescueMedDetails.trim().length > 0,
        rescue_med_details: rescueMedDetails,
        emergency_called: emergencyCalled,
        reporter,
        notes,
      });
      resetForm();
      await onChanged(t('seizure.saved_notice'));
    } catch (err) {
      errorMsg = String(err);
    } finally {
      saving = false;
    }
  }

  async function confirmDelete() {
    if (!deleteTarget) return;
    const id = deleteTarget.id;
    deleteTarget = null;
    await api.deleteSeizure(id);
    await onChanged(t('seizure.deleted_notice'));
  }
</script>

<div class="stack">
  <SeizureTimer onFinish={applyStopwatch} />

  <form class="card stack" onsubmit={handleSubmit} aria-labelledby="sz-form-heading">
    <div class="row-between">
      <h2 id="sz-form-heading" class="section-title">{t('seizure.form_title')}</h2>
      {#if usedStopwatch}
        <span class="badge badge-info">{t('seizure.stopwatch_badge')}</span>
      {/if}
    </div>

    <div class="field">
      <label for="sz-dt">{t('seizure.occurred_at')}</label>
      <DateTimePicker
        id="sz-dt"
        mode="datetime"
        value={occurredAt}
        required
        onChange={(next) => (occurredAt = next)}
      />
    </div>

    <div class="grid-2">
      <div class="field">
        <label for="sz-min">{t('seizure.duration_min')}</label>
        <input
          id="sz-min"
          type="text"
          inputmode="numeric"
          pattern="[0-9]*"
          placeholder="0"
          bind:value={durationMin}
        />
      </div>
      <div class="field">
        <label for="sz-sec">{t('seizure.duration_sec')}</label>
        <input
          id="sz-sec"
          type="text"
          inputmode="numeric"
          pattern="[0-9]*"
          placeholder="45"
          bind:value={durationSec}
        />
      </div>
    </div>

    <fieldset>
      <legend>{t('seizure.consciousness_legend')}</legend>
      <div class="radio-group">
        <label class="radio-pill">
          <input type="radio" name="consciousness" value="preserved" bind:group={consciousness} />
          <span>{t('seizure.consciousness.preserved')}</span>
        </label>
        <label class="radio-pill">
          <input type="radio" name="consciousness" value="impaired" bind:group={consciousness} />
          <span>{t('seizure.consciousness.impaired')}</span>
        </label>
        <label class="radio-pill">
          <input type="radio" name="consciousness" value="lost" bind:group={consciousness} />
          <span>{t('seizure.consciousness.lost')}</span>
        </label>
        <label class="radio-pill">
          <input type="radio" name="consciousness" value="unknown" bind:group={consciousness} />
          <span>{t('seizure.consciousness.unknown')}</span>
        </label>
      </div>
    </fieldset>

    <fieldset class="stack-sm">
      <legend>{t('seizure.types_legend')}</legend>
      <p class="muted" style="font-size: 0.82rem">{t('seizure.types_hint')}</p>
      <div class="symptom-grid">
        {#each SEIZURE_TYPE_KEYS as itemKey}
          <button
            type="button"
            class="symptom-card"
            aria-pressed={seizureTypes.includes(itemKey)}
            onclick={() => (seizureTypes = toggleItem(seizureTypes, itemKey))}
          >
            <span class="symptom-title">{tagLabel('seizure', itemKey)}</span>
            <span class="symptom-desc">{t(`tag_desc.seizure.${itemKey}`)}</span>
          </button>
        {/each}
      </div>

      <details class="panel">
        <summary>{t('seizure.legend_summary')}</summary>
        <ul class="legend-list">
          {#each SEIZURE_TYPE_KEYS as itemKey}
            <li>
              <strong>{tagLabel('seizure', itemKey)}:</strong>
              {t(`tag_desc.seizure.${itemKey}`)}
            </li>
          {/each}
        </ul>
      </details>
    </fieldset>

    <details class="panel">
      <summary>{t('seizure.aura_triggers_summary')}</summary>
      <div class="stack">
        <label class="check-row">
          <input type="checkbox" bind:checked={auraPresent} />
          <span>{t('seizure.aura_check')}</span>
        </label>

        <fieldset>
          <legend>{t('seizure.aura_legend')}</legend>
          <div class="chip-group">
            {#each AURA_KEYS as itemKey}
              <button
                type="button"
                class="chip"
                aria-pressed={auraSymptoms.includes(itemKey)}
                onclick={() => {
                  auraSymptoms = toggleItem(auraSymptoms, itemKey);
                  if (auraSymptoms.length > 0) auraPresent = true;
                }}
              >
                {tagLabel('aura', itemKey)}
              </button>
            {/each}
          </div>
        </fieldset>

        <fieldset>
          <legend>{t('seizure.triggers_legend')}</legend>
          <div class="chip-group">
            {#each TRIGGER_KEYS as itemKey}
              <button
                type="button"
                class="chip"
                aria-pressed={triggers.includes(itemKey)}
                onclick={() => (triggers = toggleItem(triggers, itemKey))}
              >
                {tagLabel('trigger', itemKey)}
              </button>
            {/each}
          </div>
        </fieldset>
      </div>
    </details>

    <details class="panel">
      <summary>{t('seizure.post_safety_summary')}</summary>
      <div class="stack">
        <fieldset>
          <legend>{t('seizure.post_ictal_legend')}</legend>
          <div class="chip-group">
            {#each POST_ICTAL_KEYS as itemKey}
              <button
                type="button"
                class="chip"
                aria-pressed={postIctal.includes(itemKey)}
                onclick={() => (postIctal = toggleItem(postIctal, itemKey))}
              >
                {tagLabel('post_ictal', itemKey)}
              </button>
            {/each}
          </div>
        </fieldset>

        <div class="field">
          <label for="sz-rec">{t('seizure.recovery_min')}</label>
          <input
            id="sz-rec"
            type="text"
            inputmode="numeric"
            pattern="[0-9]*"
            placeholder={t('seizure.recovery_placeholder')}
            bind:value={recoveryMinutes}
          />
        </div>

        <label class="check-row">
          <input type="checkbox" bind:checked={injuryOccurred} />
          <span>{t('seizure.injury_check')}</span>
        </label>
        {#if injuryOccurred}
          <div class="field">
            <label for="sz-injury">{t('seizure.injury_details')}</label>
            <input
              id="sz-injury"
              type="text"
              placeholder={t('seizure.injury_placeholder')}
              bind:value={injuryDetails}
            />
          </div>
        {/if}

        <label class="check-row">
          <input type="checkbox" bind:checked={rescueMedGiven} />
          <span>{t('seizure.rescue_check')}</span>
        </label>
        {#if rescueMedGiven}
          <div class="field">
            <label for="sz-rescue">{t('seizure.rescue_details')}</label>
            <input
              id="sz-rescue"
              type="text"
              placeholder={t('seizure.rescue_placeholder')}
              bind:value={rescueMedDetails}
            />
          </div>
        {/if}

        <label class="check-row">
          <input type="checkbox" bind:checked={emergencyCalled} />
          <span>{t('seizure.emergency_check')}</span>
        </label>

        <fieldset>
          <legend>{t('seizure.reporter_legend')}</legend>
          <div class="radio-group">
            <label class="radio-pill">
              <input type="radio" name="reporter" value="patient" bind:group={reporter} />
              <span>{t('seizure.reporter.patient')}</span>
            </label>
            <label class="radio-pill">
              <input type="radio" name="reporter" value="witness" bind:group={reporter} />
              <span>{t('seizure.reporter.witness')}</span>
            </label>
            <label class="radio-pill">
              <input type="radio" name="reporter" value="both" bind:group={reporter} />
              <span>{t('seizure.reporter.both')}</span>
            </label>
          </div>
        </fieldset>

        <div class="field">
          <label for="sz-notes">{t('seizure.notes')}</label>
          <textarea
            id="sz-notes"
            placeholder={t('seizure.notes_placeholder')}
            bind:value={notes}
          ></textarea>
        </div>
      </div>
    </details>

    {#if errorMsg}
      <p class="error-text" role="alert">{errorMsg}</p>
    {/if}

    <button type="submit" class="btn btn-primary btn-block" disabled={saving}>
      {saving ? t('seizure.saving') : t('seizure.save_btn')}
    </button>
  </form>

  <SeizureCharts {entries} />

  <section class="stack-sm" aria-label={t('seizure.history_aria')}>
    <h2 class="section-title">{t('seizure.history_title', { count: entries.length })}</h2>
    {#if entries.length === 0}
      <div class="card">
        <p class="muted">{t('seizure.history_empty')}</p>
      </div>
    {:else}
      {#each entries as entry (entry.id)}
        <article class="card stack-sm">
          <div class="row-between">
            <strong>{formatDateTime(entry.occurred_at)}</strong>
            <div class="row">
              <span class="badge badge-danger">{formatDuration(entry.duration_seconds)}</span>
              {#if entry.used_stopwatch}
                <span class="badge badge-info">{t('seizure.stopwatch_short')}</span>
              {/if}
            </div>
          </div>

          <div class="row-between muted">
            <span>
              {t('seizure.meta_row', {
                consciousness: consciousnessLabel(entry.consciousness),
                reporter: reporterLabel(entry.reporter),
              })}
            </span>
            <button
              type="button"
              class="btn btn-ghost"
              onclick={() => (deleteTarget = entry)}
              aria-label={t('seizure.delete_aria', { date: formatDateTime(entry.occurred_at) })}
            >
              {t('dialog.delete')}
            </button>
          </div>

          {#if entry.seizure_types.length > 0}
            <div class="row">
              {#each entry.seizure_types as st}
                <span class="badge badge-neutral">{tagLabel('seizure', st)}</span>
              {/each}
            </div>
          {/if}

          {#if entry.aura_present}
            <p class="muted">
              <strong>{t('seizure.aura_label')}</strong>
              {entry.aura_symptoms.length > 0
                ? entry.aura_symptoms.map((a) => tagLabel('aura', a)).join(', ')
                : t('seizure.aura_present')}
            </p>
          {/if}

          {#if entry.triggers.length > 0}
            <p class="muted">
              <strong>{t('seizure.triggers_label')}</strong>
              {entry.triggers.map((tr) => tagLabel('trigger', tr)).join(', ')}
            </p>
          {/if}

          {#if entry.post_ictal_symptoms.length > 0 || entry.recovery_minutes !== null}
            <p class="muted">
              <strong>{t('seizure.post_ictal_label')}</strong>
              {[
                entry.post_ictal_symptoms.map((p) => tagLabel('post_ictal', p)).join(', '),
                entry.recovery_minutes !== null
                  ? t('seizure.recovery_short', { mins: entry.recovery_minutes })
                  : '',
              ]
                .filter(Boolean)
                .join(' · ')}
            </p>
          {/if}

          {#if entry.injury_occurred || entry.rescue_med_given || entry.emergency_called}
            <div class="row">
              {#if entry.injury_occurred}
                <span class="badge badge-warn">
                  {t('seizure.injury_badge')}{entry.injury_details ? `: ${entry.injury_details}` : ''}
                </span>
              {/if}
              {#if entry.rescue_med_given}
                <span class="badge badge-warn">
                  {t('seizure.rescue_badge')}{entry.rescue_med_details ? `: ${entry.rescue_med_details}` : ''}
                </span>
              {/if}
              {#if entry.emergency_called}
                <span class="badge badge-danger">{t('seizure.emergency_badge')}</span>
              {/if}
            </div>
          {/if}

          {#if entry.notes}
            <p class="muted">{entry.notes}</p>
          {/if}
        </article>
      {/each}
    {/if}
  </section>
</div>

<ConfirmDialog
  open={deleteTarget !== null}
  title={t('seizure.delete_title')}
  message={deleteTarget
    ? t('seizure.delete_message', { date: formatDateTime(deleteTarget.occurred_at) })
    : ''}
  onConfirm={confirmDelete}
  onCancel={() => (deleteTarget = null)}
/>

<style>
  .symptom-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 0.45rem;
  }

  .symptom-card {
    display: grid;
    gap: 0.15rem;
    text-align: left;
    align-content: start;
    padding: 0.5rem 0.65rem;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: var(--surface-alt);
    color: var(--text);
    cursor: pointer;
    touch-action: manipulation;
  }

  .symptom-card[aria-pressed='true'] {
    background: var(--brand-soft);
    border-color: var(--brand);
  }

  .symptom-title {
    font-size: 0.86rem;
    font-weight: 700;
    line-height: 1.25;
  }

  .symptom-card[aria-pressed='true'] .symptom-title {
    color: var(--brand);
  }

  .symptom-desc {
    font-size: 0.74rem;
    color: var(--text-muted);
    line-height: 1.25;
  }

  .legend-list {
    margin: 0;
    padding-inline-start: 1.1rem;
    display: grid;
    gap: 0.35rem;
    font-size: 0.82rem;
    color: var(--text-muted);
  }
</style>
