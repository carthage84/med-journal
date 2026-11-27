<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { compute12hPair, is12hPair } from '../reminders';

  interface Props {
    times: string[];
    idPrefix: string;
    onChange: (nextTimes: string[]) => void;
  }

  let { times, idPrefix, onChange }: Props = $props();

  let mode = $state<'every12h' | 'custom'>('every12h');
  let firstDoseTime = $state('08:00');
  let customTimeInput = $state('14:00');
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

  function selectMode(nextMode: 'every12h' | 'custom') {
    mode = nextMode;
    if (nextMode === 'every12h') {
      const base = times[0] ?? firstDoseTime;
      firstDoseTime = base;
      onChange([...compute12hPair(base)]);
    }
  }

  function handleFirstDoseInput(val: string) {
    if (!val) return;
    firstDoseTime = val;
    onChange([...compute12hPair(val)]);
  }

  function addCustomTime() {
    if (!customTimeInput || times.includes(customTimeInput)) return;
    onChange([...times, customTimeInput].sort());
  }

  function removeTime(time: string) {
    onChange(times.filter((item) => item !== time));
  }
</script>

<div class="stack-sm">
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
  .preview-12h {
    background: var(--surface-alt);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.55rem 0.7rem;
  }

  .field-label {
    font-size: 0.88rem;
    font-weight: 600;
  }

  .custom-add-row {
    display: flex;
    align-items: stretch;
    gap: 0.5rem;
  }

  .custom-add-row input {
    flex: 1 1 auto;
  }

  .custom-add-row button {
    flex: 0 0 auto;
    white-space: nowrap;
  }
</style>
