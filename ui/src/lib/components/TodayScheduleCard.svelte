<script lang="ts">
  import { formatTimeSeconds } from '../format';
  import { t } from '../i18n/index.svelte';
  import { minutesSinceScheduled } from '../reminders';
  import type { ScheduledDoseItem } from '../types';

  interface Props {
    schedule: ScheduledDoseItem[];
    nowHHMM: string;
    onTakeNow: (dose: ScheduledDoseItem) => Promise<void>;
    onSkip: (dose: ScheduledDoseItem) => Promise<void>;
    onUndo: (intakeId: string) => Promise<void>;
  }

  let { schedule, nowHHMM, onTakeNow, onSkip, onUndo }: Props = $props();
  let busyKey = $state<string | null>(null);

  async function run(key: string, fn: () => Promise<void>) {
    busyKey = key;
    try {
      await fn();
    } finally {
      busyKey = null;
    }
  }
</script>

<section class="card stack-sm" aria-label={t('reminder.today_title')}>
  <h2 class="section-title">{t('reminder.today_title')}</h2>

  {#if schedule.length === 0}
    <p class="muted">{t('reminder.today_empty')}</p>
  {:else}
    <div class="stack-sm">
      {#each schedule as item (`${item.medication_id}|${item.scheduled_time}`)}
        {@const key = `${item.medication_id}|${item.scheduled_time}`}
        {@const isDue = !item.intake && minutesSinceScheduled(item.scheduled_time, nowHHMM) >= 0}
        <div class="slot-row" class:slot-due={isDue}>
          <div class="slot-left">
            <div class="slot-head">
              <span class="slot-time">{item.scheduled_time}</span>
              <strong>{item.medication_name}</strong>
              <span class="muted">{item.dosage}</span>
            </div>
            {#if item.intake}
              <span
                class={`badge ${item.intake.status === 'taken' ? 'badge-ok' : 'badge-danger'}`}
              >
                {item.intake.status === 'taken'
                  ? t('reminder.status_taken_at', { time: formatTimeSeconds(item.intake.taken_at) })
                  : t('reminder.status_skipped_at', {
                      time: formatTimeSeconds(item.intake.taken_at),
                    })}
              </span>
            {:else if isDue}
              <span class="badge badge-warn">{t('reminder.due_now')}</span>
            {:else}
              <span class="badge badge-neutral">
                {t('reminder.status_upcoming', { time: item.scheduled_time })}
              </span>
            {/if}
          </div>

          <div class="row">
            {#if item.intake}
              <button
                type="button"
                class="btn btn-ghost"
                disabled={busyKey === key}
                onclick={() => item.intake && run(key, () => onUndo(item.intake!.id))}
              >
                {t('reminder.undo')}
              </button>
            {:else}
              <button
                type="button"
                class={`btn btn-sm ${isDue ? 'btn-primary' : ''}`}
                disabled={busyKey === key}
                onclick={() => run(key, () => onTakeNow(item))}
              >
                {t('reminder.take_now')}
              </button>
              <button
                type="button"
                class="btn btn-ghost"
                disabled={busyKey === key}
                onclick={() => run(key, () => onSkip(item))}
              >
                {t('reminder.skip')}
              </button>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .slot-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.55rem;
    flex-wrap: wrap;
    background: var(--surface-alt);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.55rem 0.7rem;
  }

  .slot-due {
    border-color: var(--warn);
    background: var(--warn-soft);
  }

  .slot-left {
    display: grid;
    gap: 0.25rem;
    justify-items: start;
  }

  .slot-head {
    display: flex;
    align-items: baseline;
    gap: 0.4rem;
    flex-wrap: wrap;
    font-size: 0.92rem;
  }

  .slot-time {
    font-weight: 800;
    font-variant-numeric: tabular-nums;
    color: var(--brand);
  }

  .btn-sm {
    padding: 0.38rem 0.7rem;
    font-size: 0.84rem;
    min-block-size: 38px;
  }
</style>
