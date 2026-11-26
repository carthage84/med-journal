<script lang="ts">
  import { formatClock, nowLocalInput } from '../format';
  import type { StopwatchCapture } from '../types';

  interface Props {
    onFinish: (capture: StopwatchCapture) => void;
  }

  let { onFinish }: Props = $props();

  let running = $state(false);
  let startedAtIso = $state<string | null>(null);
  let startedEpochMs = $state<number | null>(null);
  let elapsedSeconds = $state(0);

  $effect(() => {
    if (!running || startedEpochMs === null) return;
    const id = window.setInterval(() => {
      if (startedEpochMs !== null) {
        elapsedSeconds = Math.max(0, Math.floor((Date.now() - startedEpochMs) / 1000));
      }
    }, 250);
    return () => window.clearInterval(id);
  });

  function startTimer() {
    startedAtIso = nowLocalInput();
    startedEpochMs = Date.now();
    elapsedSeconds = 0;
    running = true;
  }

  function stopAndSave() {
    const finalSecs =
      startedEpochMs !== null
        ? Math.max(1, Math.floor((Date.now() - startedEpochMs) / 1000))
        : Math.max(1, elapsedSeconds);
    const occurredAt = startedAtIso ?? nowLocalInput();
    running = false;
    startedEpochMs = null;
    startedAtIso = null;
    elapsedSeconds = 0;
    onFinish({ occurredAt, durationSeconds: finalSecs });
  }

  function resetTimer() {
    running = false;
    startedEpochMs = null;
    startedAtIso = null;
    elapsedSeconds = 0;
  }
</script>

<section class="card timer-card" class:timer-active={running} aria-label="Stoper napadu padaczkowego">
  <div class="row-between">
    <div>
      <h2 class="section-title">Stoper napadu</h2>
      <p class="muted">
        {#if running}
          Pomiar trwa — zmierzony czas trafi prosto do formularza.
        {:else}
          Jedno kliknięcie dla świadka lub po wystąpieniu aury.
        {/if}
      </p>
    </div>
    <div class="clock" aria-live="off">{formatClock(elapsedSeconds)}</div>
  </div>

  {#if running && elapsedSeconds >= 300}
    <p class="warning-banner" role="alert">
      Napad trwa ponad 5 minut — rozważ podanie leku ratunkowego lub wezwanie pogotowia (112).
    </p>
  {/if}

  <div class="row">
    {#if !running}
      <button type="button" class="btn btn-danger btn-block" onclick={startTimer}>
        Start stopera napadu
      </button>
    {:else}
      <button type="button" class="btn btn-primary" style="flex: 1" onclick={stopAndSave}>
        Zakończ i zapisz napad
      </button>
      <button type="button" class="btn" onclick={resetTimer}>Zeruj</button>
    {/if}
  </div>
</section>

<style>
  .timer-card {
    display: grid;
    gap: 0.7rem;
  }

  .timer-active {
    border-color: var(--danger);
    background: var(--danger-soft);
  }

  .clock {
    font-size: 1.75rem;
    font-weight: 800;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.03em;
  }

  .warning-banner {
    background: var(--danger);
    color: #ffffff;
    padding: 0.55rem 0.75rem;
    border-radius: var(--radius-sm);
    font-size: 0.88rem;
    font-weight: 600;
  }
</style>
