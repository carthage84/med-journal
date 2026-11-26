<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { minutesSinceScheduled } from '../reminders';
  import type { ScheduledDoseItem } from '../types';

  interface Props {
    dose: ScheduledDoseItem | null;
    nowHHMM: string;
    snoozeMinutes: number;
    onTakeNow: (dose: ScheduledDoseItem) => Promise<void>;
    onSnooze: (dose: ScheduledDoseItem) => void;
    onSkip: (dose: ScheduledDoseItem) => Promise<void>;
  }

  let { dose, nowHHMM, snoozeMinutes, onTakeNow, onSnooze, onSkip }: Props = $props();

  let dialogEl: HTMLDialogElement | undefined = $state();
  let busy = $state(false);

  $effect(() => {
    if (!dialogEl) return;
    if (dose && !dialogEl.open) {
      dialogEl.showModal();
    } else if (!dose && dialogEl.open) {
      dialogEl.close();
    }
  });

  function handleCancel(e: Event) {
    // Prevent accidental Esc dismissal of an active medication alarm; user should choose an action.
    e.preventDefault();
  }

  async function runAction(fn: () => Promise<void> | void) {
    busy = true;
    try {
      await fn();
    } finally {
      busy = false;
    }
  }

  const minsLate = $derived(dose ? minutesSinceScheduled(dose.scheduled_time, nowHHMM) : 0);
</script>

<dialog
  bind:this={dialogEl}
  class="alarm-dialog"
  aria-labelledby="alarm-overlay-title"
  oncancel={handleCancel}
>
  {#if dose}
    <div class="alarm-content">
      <div class="alarm-bell" aria-hidden="true">
        <svg viewBox="0 0 24 24" width="44" height="44" fill="none" stroke="currentColor" stroke-width="2">
          <circle cx="12" cy="13" r="8" />
          <path d="M12 9v4l2.5 2.5" />
          <path d="M5 3 2 6M22 6l-3-3" />
        </svg>
      </div>

      <h1 id="alarm-overlay-title" class="alarm-heading">{t('alarm.overlay_title')}</h1>
      <div class="alarm-time">{dose.scheduled_time}</div>

      <div class="alarm-med">
        <strong>{dose.medication_name}</strong>
        <span>{dose.dosage}</span>
      </div>

      <p class="muted">
        {minsLate > 0 ? t('reminder.overdue_min', { mins: minsLate }) : t('reminder.due_now')}
      </p>

      <div class="alarm-actions">
        <!-- svelte-ignore a11y_autofocus -->
        <button
          type="button"
          class="btn btn-primary btn-block btn-xl"
          disabled={busy}
          autofocus
          onclick={() => runAction(() => onTakeNow(dose))}
        >
          {t('reminder.take_now')}
        </button>

        <button
          type="button"
          class="btn btn-block btn-lg"
          disabled={busy}
          onclick={() => runAction(() => onSnooze(dose))}
        >
          {t('alarm.snooze_btn', { mins: snoozeMinutes })}
        </button>

        <button
          type="button"
          class="btn btn-ghost btn-block"
          disabled={busy}
          onclick={() => runAction(() => onSkip(dose))}
        >
          {t('reminder.skip')}
        </button>
      </div>
    </div>
  {/if}
</dialog>

<style>
  .alarm-dialog:modal {
    border: 2px solid var(--warn);
    max-inline-size: min(94vw, 400px);
    padding: 1.5rem 1.25rem;
  }

  .alarm-dialog::backdrop {
    background: rgb(0 0 0 / 0.78);
  }

  .alarm-content {
    display: grid;
    justify-items: center;
    text-align: center;
    gap: 0.65rem;
  }

  .alarm-bell {
    color: var(--warn);
    animation: alarm-pulse 1.1s ease-in-out infinite;
  }

  @media (prefers-reduced-motion: reduce) {
    .alarm-bell {
      animation: none;
    }
  }

  @keyframes alarm-pulse {
    0%,
    100% {
      transform: scale(1);
    }
    50% {
      transform: scale(1.1);
    }
  }

  .alarm-heading {
    font-size: 1rem;
    font-weight: 700;
    color: var(--warn);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .alarm-time {
    font-size: 2.8rem;
    font-weight: 800;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }

  .alarm-med {
    display: grid;
    gap: 0.15rem;
    font-size: 1.25rem;
    margin-block: 0.25rem;
  }

  .alarm-actions {
    width: 100%;
    display: grid;
    gap: 0.6rem;
    margin-top: 0.65rem;
  }

  .btn-xl {
    min-block-size: 58px;
    font-size: 1.1rem;
  }

  .btn-lg {
    min-block-size: 50px;
    font-size: 1rem;
  }
</style>
