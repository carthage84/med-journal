<script lang="ts">
  import { todayIso } from '../format';
  import { t } from '../i18n/index.svelte';
  import { compute12hPair, is12hPair } from '../reminders';
  import type { ReminderFrequency } from '../types';
  import DateTimePicker from './DateTimePicker.svelte';

  export interface ReminderScheduleChange {
    times: string[];
    frequency: ReminderFrequency;
    weekdays: number[];
    intervalDays: number;
    startDate: string;
  }

  interface Props {
    times: string[];
    frequency: ReminderFrequency;
    weekdays: number[];
    intervalDays: number;
    startDate: string;
    idPrefix: string;
    onChange: (next: ReminderScheduleChange) => void;
  }

  let { times, frequency, weekdays, intervalDays, startDate, idPrefix, onChange }: Props =
    $props();

  const ISO_WEEKDAYS = [1, 2, 3, 4, 5, 6, 7] as const;
  const INTERVAL_PRESETS = [2, 3, 7, 14] as const;

  let mode = $state<'every12h' | 'custom'>('every12h');
  let firstDoseTime = $state('08:00');
  let customTimeInput = $state('08:00');
  let initialized = $state(false);

  $effect(() => {
    if (!initialized) {
      if (times.length === 0 || is12hPair(times)) {
        mode = 'every12h';
        firstDoseTime = times[0] ?? '08:00';
      } else {
        mode = 'custom';
        firstDoseTime = times[0] ?? '08:00';
      }
      initialized = true;
    }
  });

  const pair12h = $derived(compute12hPair(firstDoseTime));
  const safeInterval = $derived(Math.max(2, Math.min(365, Math.floor(intervalDays || 2))));

  function emit(patch: Partial<ReminderScheduleChange>) {
    onChange({
      times: patch.times ?? times,
      frequency: patch.frequency ?? frequency,
      weekdays: patch.weekdays ?? weekdays,
      intervalDays: patch.intervalDays ?? intervalDays,
      startDate: patch.startDate ?? startDate,
    });
  }

  function selectFrequency(nextFreq: ReminderFrequency) {
    if (nextFreq === frequency) return;
    let nextTimes = times;
    let nextWeekdays = weekdays;
    let nextInterval = intervalDays;
    let nextStart = startDate;

    if (nextFreq === 'weekdays' && nextWeekdays.length === 0) {
      nextWeekdays = [1, 4];
    }
    if (nextFreq === 'every_n_days') {
      if (!nextInterval || nextInterval < 2) nextInterval = 2;
      if (!nextStart) nextStart = todayIso();
    }

    // Non-daily meds are commonly taken once on scheduled days; offer single custom time by default
    if (nextFreq !== 'daily' && mode === 'every12h' && is12hPair(times)) {
      mode = 'custom';
      nextTimes = [times[0] ?? '08:00'];
    }

    emit({
      frequency: nextFreq,
      times: nextTimes,
      weekdays: nextWeekdays,
      intervalDays: nextInterval,
      startDate: nextStart,
    });
  }

  function toggleWeekday(day: number) {
    const exists = weekdays.includes(day);
    const next = exists
      ? weekdays.filter((d) => d !== day)
      : [...weekdays, day].sort((a, b) => a - b);
    emit({ weekdays: next });
  }

  function handleIntervalInput(raw: string) {
    const parsed = Number.parseInt(raw, 10);
    if (Number.isNaN(parsed)) return;
    emit({ intervalDays: Math.max(2, Math.min(365, parsed)) });
  }

  function selectMode(nextMode: 'every12h' | 'custom') {
    mode = nextMode;
    if (nextMode === 'every12h') {
      const base = times[0] ?? firstDoseTime;
      firstDoseTime = base;
      emit({ times: [...compute12hPair(base)] });
    }
  }

  function handleFirstDoseInput(val: string) {
    if (!val) return;
    firstDoseTime = val;
    emit({ times: [...compute12hPair(val)] });
  }

  function addCustomTime() {
    if (!customTimeInput || times.includes(customTimeInput)) return;
    emit({ times: [...times, customTimeInput].sort() });
  }

  function removeTime(time: string) {
    emit({ times: times.filter((item) => item !== time) });
  }
</script>

<div class="stack-sm">
  <div class="stack-xs">
    <span class="field-label">{t('reminder.freq_legend')}</span>
    <div class="radio-group" role="radiogroup" aria-label={t('reminder.freq_legend')}>
      <label class="radio-pill">
        <input
          type="radio"
          name={`${idPrefix}-freq`}
          value="daily"
          checked={frequency === 'daily'}
          onchange={() => selectFrequency('daily')}
        />
        <span>{t('reminder.freq.daily')}</span>
      </label>
      <label class="radio-pill">
        <input
          type="radio"
          name={`${idPrefix}-freq`}
          value="weekdays"
          checked={frequency === 'weekdays'}
          onchange={() => selectFrequency('weekdays')}
        />
        <span>{t('reminder.freq.weekdays')}</span>
      </label>
      <label class="radio-pill">
        <input
          type="radio"
          name={`${idPrefix}-freq`}
          value="every_n_days"
          checked={frequency === 'every_n_days'}
          onchange={() => selectFrequency('every_n_days')}
        />
        <span>{t('reminder.freq.every_n_days')}</span>
      </label>
    </div>
  </div>

  {#if frequency === 'weekdays'}
    <div class="recurrence-box stack-sm">
      <span class="field-label">{t('reminder.weekdays_label')}</span>
      <div class="weekday-grid" role="group" aria-label={t('reminder.weekdays_label')}>
        {#each ISO_WEEKDAYS as day}
          <button
            type="button"
            class="chip weekday-chip"
            class:active={weekdays.includes(day)}
            aria-pressed={weekdays.includes(day)}
            onclick={() => toggleWeekday(day)}
          >
            {t(`reminder.weekday.${day}`)}
          </button>
        {/each}
      </div>
      {#if weekdays.length === 0}
        <p class="error-text" style="font-size: 0.82rem">{t('reminder.err_weekdays')}</p>
      {/if}
    </div>
  {:else if frequency === 'every_n_days'}
    <div class="recurrence-box stack-sm">
      <div class="chip-group">
        {#each INTERVAL_PRESETS as days}
          <button
            type="button"
            class="chip"
            class:active={intervalDays === days}
            aria-pressed={intervalDays === days}
            onclick={() => emit({ intervalDays: days })}
          >
            {t('reminder.freq.every_n_days_short', { days })}
          </button>
        {/each}
      </div>
      <div class="grid-2">
        <div class="field">
          <label for={`${idPrefix}-interval`}>{t('reminder.interval_days_label')}</label>
          <input
            id={`${idPrefix}-interval`}
            type="number"
            min="2"
            max="365"
            inputmode="numeric"
            value={intervalDays}
            oninput={(e) => handleIntervalInput(e.currentTarget.value)}
          />
        </div>
        <div class="field">
          <label for={`${idPrefix}-start-date`}>{t('reminder.start_date_label')}</label>
          <DateTimePicker
            id={`${idPrefix}-start-date`}
            mode="date"
            value={startDate}
            onChange={(next) => emit({ startDate: next })}
          />
        </div>
      </div>
      <p class="muted" style="font-size: 0.82rem">
        {t('reminder.every_n_days_hint', { days: safeInterval })}
      </p>
    </div>
  {/if}

  <div class="radio-group" role="radiogroup" aria-label={t('reminder.mode_legend')}>
    <label class="radio-pill">
      <input
        type="radio"
        name={`${idPrefix}-mode`}
        value="every12h"
        checked={mode === 'every12h'}
        onchange={() => selectMode('every12h')}
      />
      <span>{t('reminder.mode_12h')}</span>
    </label>
    <label class="radio-pill">
      <input
        type="radio"
        name={`${idPrefix}-mode`}
        value="custom"
        checked={mode === 'custom'}
        onchange={() => selectMode('custom')}
      />
      <span>{t('reminder.mode_custom')}</span>
    </label>
  </div>

  {#if mode === 'every12h'}
    <div class="field">
      <label for={`${idPrefix}-first`}>{t('reminder.first_dose_time')}</label>
      <input
        id={`${idPrefix}-first`}
        type="time"
        value={firstDoseTime}
        oninput={(e) => handleFirstDoseInput(e.currentTarget.value)}
      />
    </div>

    <div class="preview-12h stack-sm">
      <div class="row">
        <span class="badge badge-ok">{pair12h[0]}</span>
        <span class="muted">+ 12 h →</span>
        <span class="badge badge-ok">{pair12h[1]}</span>
      </div>
      <p class="muted" style="font-size: 0.82rem">{t('reminder.every_12h_hint')}</p>
    </div>
  {:else}
    <div class="stack-sm">
      <span class="field-label">{t('reminder.custom_list_label', { count: times.length })}</span>
      {#if times.length === 0}
        <p class="muted" style="font-size: 0.84rem">{t('reminder.times_empty')}</p>
      {:else}
        <div class="chip-group">
          {#each times as time}
            <button
              type="button"
              class="chip active"
              aria-label={t('reminder.remove_time_aria', { time })}
              onclick={() => removeTime(time)}
            >
              {time} ×
            </button>
          {/each}
        </div>
      {/if}
    </div>

    <div class="field">
      <label for={`${idPrefix}-custom`}>{t('reminder.custom_add_label')}</label>
      <div class="custom-add-row">
        <input id={`${idPrefix}-custom`} type="time" bind:value={customTimeInput} />
        <button type="button" class="btn" onclick={addCustomTime}>
          + {t('reminder.add_short')}
        </button>
      </div>
    </div>
  {/if}
</div>

<style>
  .stack-xs {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 0.35rem;
    min-inline-size: 0;
  }

  .recurrence-box,
  .preview-12h {
    background: var(--surface-alt);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.55rem 0.7rem;
    min-inline-size: 0;
  }

  .weekday-grid {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 0.3rem;
    min-inline-size: 0;
  }

  .weekday-chip {
    padding: 0.45rem 0.15rem;
    font-size: 0.82rem;
    justify-content: center;
    text-align: center;
    min-inline-size: 0;
  }

  .field-label {
    font-size: 0.88rem;
    font-weight: 600;
  }

  .custom-add-row {
    display: flex;
    align-items: stretch;
    gap: 0.5rem;
    min-inline-size: 0;
  }

  .custom-add-row input {
    flex: 1 1 auto;
    min-inline-size: 0;
  }

  .custom-add-row button {
    flex: 0 0 auto;
    white-space: nowrap;
  }
</style>
