<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { minutesSinceScheduled } from '../reminders';
  import type { ScheduledDoseItem } from '../types';

  interface Props {
    dueDoses: ScheduledDoseItem[];
    nowHHMM: string;
    onTakeNow: (dose: ScheduledDoseItem) => Promise<void>;
    onSkip: (dose: ScheduledDoseItem) => Promise<void>;
  }

  let { dueDoses, nowHHMM, onTakeNow, onSkip }: Props = $props();
  let busyKey = $state<string | null>(null);

  async function handleAction(dose: ScheduledDoseItem, fn: (d: ScheduledDoseItem) => Promise<void>) {
    const key = `${dose.medication_id}|${dose.scheduled_time}`;
    busyKey = key;
    try {
      await fn(dose);
    } finally {
      busyKey = null;
    }
  }
</script>

{#if dueDoses.length > 0}
  <section class="alert-card stack-sm" role="alert" aria-live="assertive">
    <div class="row-between">
      <strong class="alert-heading">{t('reminder.alert_title')}</strong>
      <span class="badge badge-danger">{dueDoses.length}</span>
    </div>

    {#each dueDoses as dose (`${dose.medication_id}|${dose.scheduled_time}`)}
      {@const minsLate = minutesSinceScheduled(dose.scheduled_time, nowHHMM)}
      {@const slotKey = `${dose.medication_id}|${dose.scheduled_time}`}
      <div class="dose-row">
        <div class="dose-info">
          <div class="dose-name">
            <span class="time-pill">{dose.scheduled_time}</span>
            <strong>{dose.medication_name}</strong>
            <span>{dose.dosage}</span>
          </div>
          <span class="muted">
            {minsLate > 0 ? t('reminder.overdue_min', { mins: minsLate }) : t('reminder.due_now')}
          </span>
        </div>

        <div class="row">
          <button
            type="button"
            class="btn btn-primary btn-sm"
            disabled={busyKey === slotKey}
            onclick={() => handleAction(dose, onTakeNow)}
          >
            {t('reminder.take_now')}
          </button>
          <button
            type="button"
            class="btn btn-sm"
            disabled={busyKey === slotKey}
            onclick={() => handleAction(dose, onSkip)}
          >
            {t('reminder.skip')}
          </button>
        </div>
      </div>
    {/each}
  </section>
{/if}

<style>
  .alert-card {
    background: var(--warn-soft);
    border: 2px solid var(--warn);
    border-radius: var(--radius);
    padding: 0.85rem;
  }

  .alert-heading {
    color: var(--warn);
    font-size: 0.96rem;
  }

  .dose-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.6rem;
    flex-wrap: wrap;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.6rem 0.7rem;
  }

  .dose-info {
    display: grid;
    gap: 0.15rem;
  }

  .dose-name {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    flex-wrap: wrap;
    font-size: 0.92rem;
  }

  .time-pill {
    font-variant-numeric: tabular-nums;
    font-weight: 800;
    color: var(--danger);
  }

  .btn-sm {
    padding: 0.4rem 0.72rem;
    font-size: 0.85rem;
    min-block-size: 38px;
  }
</style>
