<script lang="ts">
  import { api } from '../api';
  import { cyclePhaseLabel, formatDate, sleepQualityLabel, todayIso } from '../format';
  import { t, tagLabel } from '../i18n/index.svelte';
  import {
    SIDE_EFFECT_KEYS,
    type AppSettings,
    type CyclePhase,
    type DailyLogEntry,
    type SleepQuality,
  } from '../types';
  import DailyLogCharts from './DailyLogCharts.svelte';
  import DateTimePicker from './DateTimePicker.svelte';

  interface Props {
    logs: DailyLogEntry[];
    settings: AppSettings;
    onChanged: (message: string) => Promise<void>;
  }

  let { logs, settings, onChanged }: Props = $props();

  let selectedDate = $state(todayIso());
  let medsTaken = $state(true);
  let missedMedsNote = $state('');
  let sleepHours = $state('');
  let sleepQuality = $state<SleepQuality | ''>('');
  let stressLevel = $state<number | null>(null);
  let sideEffects = $state<string[]>([]);
  let cyclePhase = $state<CyclePhase>('none');
  let notes = $state('');
  let saving = $state(false);
  let errorMsg = $state('');

  let formEl = $state<HTMLFormElement | null>(null);
  let formHeadingEl = $state<HTMLHeadingElement | null>(null);
  let scrollSeq = 0;

  const existingLog = $derived(logs.find((l) => l.date === selectedDate) ?? null);
  const isEditingExisting = $derived(existingLog !== null);

  function loadDateIntoForm(date: string) {
    const existing = logs.find((l) => l.date === date);
    if (existing) {
      medsTaken = existing.meds_taken;
      missedMedsNote = existing.missed_meds_note;
      sleepHours = existing.sleep_hours !== null ? String(existing.sleep_hours) : '';
      sleepQuality = existing.sleep_quality ?? '';
      stressLevel = existing.stress_level;
      sideEffects = [...existing.side_effects];
      cyclePhase = existing.cycle_phase ?? 'none';
      notes = existing.notes;
    } else {
      medsTaken = true;
      missedMedsNote = '';
      sleepHours = '';
      sleepQuality = '';
      stressLevel = null;
      sideEffects = [];
      cyclePhase = 'none';
      notes = '';
    }
    errorMsg = '';
  }

  $effect(() => {
    loadDateIntoForm(selectedDate);
  });

  async function startEditLog(date: string) {
    selectedDate = date;
    const seq = ++scrollSeq;
    if (!formEl) return;
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    await formEl.scrollIntoView({
      behavior: reducedMotion ? 'auto' : 'smooth',
      block: 'start',
    });
    if (seq !== scrollSeq) return;
    formHeadingEl?.focus({ preventScroll: true });
  }

  function toggleSideEffect(effect: string) {
    sideEffects = sideEffects.includes(effect)
      ? sideEffects.filter((e) => e !== effect)
      : [...sideEffects, effect];
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    errorMsg = '';
    const parsedSleep = sleepHours.trim()
      ? Number.parseFloat(sleepHours.replace(',', '.'))
      : null;
    if (parsedSleep !== null && (Number.isNaN(parsedSleep) || parsedSleep < 0 || parsedSleep > 24)) {
      errorMsg = t('daily.err_sleep');
      return;
    }

    saving = true;
    try {
      await api.upsertDailyLog({
        date: selectedDate,
        meds_taken: medsTaken,
        missed_meds_note: medsTaken ? '' : missedMedsNote,
        sleep_hours: parsedSleep,
        sleep_quality: sleepQuality === '' ? null : sleepQuality,
        stress_level: stressLevel,
        side_effects: sideEffects,
        cycle_phase: settings.show_cycle_tracking ? cyclePhase : null,
        notes,
      });
      await onChanged(t('daily.saved_notice', { date: formatDate(selectedDate) }));
    } catch (err) {
      errorMsg = String(err);
    } finally {
      saving = false;
    }
  }
</script>

<div class="stack">
  <form
    bind:this={formEl}
    class="card stack"
    class:card-editing={isEditingExisting}
    onsubmit={handleSubmit}
    aria-labelledby="daily-form-heading"
  >
    <div class="row-between">
      <div class="row">
        <h2
          bind:this={formHeadingEl}
          tabindex="-1"
          id="daily-form-heading"
          class="section-title"
        >
          {isEditingExisting ? t('daily.edit_title') : t('daily.form_title')}
        </h2>
        {#if isEditingExisting}
          <span class="badge badge-warn">
            {t('daily.editing_badge', { date: formatDate(selectedDate) })}
          </span>
        {/if}
      </div>
      {#if selectedDate !== todayIso()}
        <button
          type="button"
          class="btn btn-ghost"
          onclick={() => (selectedDate = todayIso())}
        >
          {t('daily.back_to_today')}
        </button>
      {:else if !isEditingExisting}
        <span class="muted">{t('daily.subtitle')}</span>
      {/if}
    </div>

    <div class="field">
      <label for="dl-date">{t('daily.date')}</label>
      <DateTimePicker
        id="dl-date"
        mode="date"
        value={selectedDate}
        required
        onChange={(next) => (selectedDate = next)}
      />
    </div>

    <label class="check-row">
      <input type="checkbox" bind:checked={medsTaken} />
      <span>{t('daily.meds_taken_check')}</span>
    </label>

    {#if !medsTaken}
      <div class="field">
        <label for="dl-missed">{t('daily.missed_label')}</label>
        <input
          id="dl-missed"
          type="text"
          placeholder={t('daily.missed_placeholder')}
          bind:value={missedMedsNote}
        />
      </div>
    {/if}

    <div class="grid-2">
      <div class="field">
        <label for="dl-sleep-h">{t('daily.sleep_hours')}</label>
        <input
          id="dl-sleep-h"
          type="text"
          inputmode="decimal"
          placeholder={t('daily.sleep_hours_placeholder')}
          bind:value={sleepHours}
        />
      </div>
      <div class="field">
        <label for="dl-sleep-q">{t('daily.sleep_quality')}</label>
        <select id="dl-sleep-q" bind:value={sleepQuality}>
          <option value="">{t('daily.sleep_unset')}</option>
          <option value="poor">{t('daily.sleep.poor')}</option>
          <option value="fair">{t('daily.sleep.fair')}</option>
          <option value="good">{t('daily.sleep.good')}</option>
          <option value="very_good">{t('daily.sleep.very_good')}</option>
        </select>
      </div>
    </div>

    <fieldset>
      <legend>{t('daily.stress_legend')}</legend>
      <div class="chip-group">
        {#each [1, 2, 3, 4, 5] as lvl}
          <button
            type="button"
            class="chip"
            aria-pressed={stressLevel === lvl}
            onclick={() => (stressLevel = stressLevel === lvl ? null : lvl)}
          >
            {lvl}
          </button>
        {/each}
      </div>
    </fieldset>

    <fieldset>
      <legend>{t('daily.side_effects_legend')}</legend>
      <div class="chip-group">
        {#each SIDE_EFFECT_KEYS as effectKey}
          <button
            type="button"
            class="chip"
            aria-pressed={sideEffects.includes(effectKey)}
            onclick={() => toggleSideEffect(effectKey)}
          >
            {tagLabel('side_effect', effectKey)}
          </button>
        {/each}
      </div>
    </fieldset>

    {#if settings.show_cycle_tracking}
      <div class="field">
        <label for="dl-cycle">{t('daily.cycle_label')}</label>
        <select id="dl-cycle" bind:value={cyclePhase}>
          <option value="none">{t('daily.cycle.none')}</option>
          <option value="menstruation">{t('daily.cycle.menstruation')}</option>
          <option value="follicular">{t('daily.cycle.follicular')}</option>
          <option value="ovulation">{t('daily.cycle.ovulation')}</option>
          <option value="luteal">{t('daily.cycle.luteal')}</option>
        </select>
      </div>
    {/if}

    <div class="field">
      <label for="dl-notes">{t('daily.notes')}</label>
      <textarea id="dl-notes" placeholder={t('daily.notes_placeholder')} bind:value={notes}></textarea>
    </div>

    {#if errorMsg}
      <p class="error-text" role="alert">{errorMsg}</p>
    {/if}

    <button type="submit" class="btn btn-primary btn-block" disabled={saving}>
      {saving ? t('daily.saving') : isEditingExisting ? t('daily.update_btn') : t('daily.save_btn')}
    </button>
  </form>

  <DailyLogCharts {logs} />

  <section class="stack-sm" aria-label={t('daily.history_aria')}>
    <h2 class="section-title">{t('daily.history_title', { count: logs.length })}</h2>
    {#if logs.length === 0}
      <div class="card">
        <p class="muted">{t('daily.history_empty')}</p>
      </div>
    {:else}
      {#each logs.slice(0, 14) as log (log.date)}
        <article class="card stack-sm" class:history-editing={log.date === selectedDate}>
          <div class="row-between">
            <div class="row">
              <strong>{formatDate(log.date)}</strong>
              {#if log.date === selectedDate}
                <span class="badge badge-warn">{t('daily.editing_now')}</span>
              {/if}
            </div>
            <button
              type="button"
              class="btn btn-ghost"
              onclick={() => void startEditLog(log.date)}
            >
              {t('daily.edit')}
            </button>
          </div>
          <div class="row">
            <span class={`badge ${log.meds_taken ? 'badge-ok' : 'badge-danger'}`}>
              {log.meds_taken ? t('dashboard.meds_taken') : t('dashboard.meds_missed')}
            </span>
            {#if log.sleep_hours !== null || log.sleep_quality}
              <span class="badge badge-neutral">
                {t('daily.sleep_short', {
                  value: `${log.sleep_hours !== null ? `${log.sleep_hours} h` : ''}${log.sleep_quality ? ` (${sleepQualityLabel(log.sleep_quality)})` : ''}`.trim(),
                })}
              </span>
            {/if}
            {#if log.stress_level !== null}
              <span class="badge badge-neutral">
                {t('daily.stress_short', { level: log.stress_level })}
              </span>
            {/if}
            {#if log.cycle_phase && log.cycle_phase !== 'none'}
              <span class="badge badge-info">{cyclePhaseLabel(log.cycle_phase)}</span>
            {/if}
          </div>
          {#if log.side_effects.length > 0}
            <p class="muted">
              {t('daily.side_effects_prefix', {
                list: log.side_effects.map((s) => tagLabel('side_effect', s)).join(', '),
              })}
            </p>
          {/if}
          {#if log.notes}
            <p class="muted">{log.notes}</p>
          {/if}
        </article>
      {/each}
    {/if}
  </section>
</div>

<style>
  .history-editing {
    border-color: var(--edit-border);
  }
</style>
