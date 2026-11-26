<script lang="ts">
  import {
    bpCategoryLabel,
    bpCategoryTone,
    formatDateTimePl,
    formatDuration,
    sleepQualityLabel,
  } from '../format';
  import type { DashboardSummary, StopwatchCapture } from '../types';
  import type { TabId } from './BottomNav.svelte';
  import SeizureTimer from './SeizureTimer.svelte';

  interface Props {
    summary: DashboardSummary | null;
    onNavigate: (tab: TabId) => void;
    onStopwatchComplete: (capture: StopwatchCapture) => void;
  }

  let { summary, onNavigate, onStopwatchComplete }: Props = $props();
</script>

<div class="stack">
  <SeizureTimer onFinish={onStopwatchComplete} />

  <section class="card stack-sm" aria-label="Szybkie akcje">
    <h2 class="section-title">Szybki wpis</h2>
    <div class="grid-2">
      <button type="button" class="btn btn-primary" onclick={() => onNavigate('bp')}>
        + Pomiar ciśnienia
      </button>
      <button type="button" class="btn btn-danger-soft" onclick={() => onNavigate('seizures')}>
        + Wpis napadu
      </button>
    </div>
    <button type="button" class="btn btn-block" onclick={() => onNavigate('daily')}>
      {summary?.today_log ? 'Edytuj dzisiejszy wpis dzienny' : '+ Dzisiejszy dziennik (leki, sen)'}
    </button>
  </section>

  {#if summary}
    <section class="card stack-sm" aria-label="Podsumowanie ciśnienia">
      <div class="row-between">
        <h2 class="section-title">Ciśnienie tętnicze</h2>
        <button type="button" class="btn btn-ghost" onclick={() => onNavigate('bp')}>Historia →</button>
      </div>

      {#if summary.latest_bp}
        <div class="row-between">
          <div>
            <div class="kpi-value">
              {summary.latest_bp.avg_systolic}/{summary.latest_bp.avg_diastolic}
              <span class="muted">mmHg</span>
              {#if summary.latest_bp.avg_pulse}
                <span class="muted"> · {summary.latest_bp.avg_pulse} ud./min</span>
              {/if}
            </div>
            <p class="muted">Ostatni: {formatDateTimePl(summary.latest_bp.measured_at)}</p>
          </div>
          <span class={`badge badge-${bpCategoryTone(summary.latest_bp.category)}`}>
            {bpCategoryLabel(summary.latest_bp.category)}
          </span>
        </div>
      {:else}
        <p class="muted">Brak zapisanych pomiarów ciśnienia.</p>
      {/if}

      {#if summary.bp_7d.count > 0}
        <div class="grid-2 summary-grid">
          <div class="stat-box">
            <span class="muted">Średnia 7 dni ({summary.bp_7d.count})</span>
            <strong>{summary.bp_7d.avg_systolic}/{summary.bp_7d.avg_diastolic} mmHg</strong>
          </div>
          <div class="stat-box">
            <span class="muted">Rano / Wieczór (7 dni)</span>
            <strong>
              {summary.bp_7d.morning_avg_systolic
                ? `${summary.bp_7d.morning_avg_systolic}/${summary.bp_7d.morning_avg_diastolic}`
                : '—'}
              /
              {summary.bp_7d.evening_avg_systolic
                ? `${summary.bp_7d.evening_avg_systolic}/${summary.bp_7d.evening_avg_diastolic}`
                : '—'}
            </strong>
          </div>
        </div>
      {/if}
    </section>

    <section class="card stack-sm" aria-label="Podsumowanie napadów">
      <div class="row-between">
        <h2 class="section-title">Dzienniczek napadów</h2>
        <button type="button" class="btn btn-ghost" onclick={() => onNavigate('seizures')}>Szczegóły →</button>
      </div>

      <div class="grid-2 summary-grid">
        <div class="stat-box">
          <span class="muted">Dni bez napadu</span>
          <strong>
            {summary.seizure_stats.days_since_last !== null
              ? `${summary.seizure_stats.days_since_last}`
              : 'Brak wpisów'}
          </strong>
        </div>
        <div class="stat-box">
          <span class="muted">Ostatnie 30 dni</span>
          <strong>{summary.seizure_stats.last_30_days_count}</strong>
        </div>
      </div>

      {#if summary.latest_seizure}
        <p class="muted">
          Ostatni napad: {formatDateTimePl(summary.latest_seizure.occurred_at)} · czas:
          {formatDuration(summary.latest_seizure.duration_seconds)}
        </p>
      {/if}
    </section>

    <section class="card stack-sm" aria-label="Stan dzisiejszy">
      <div class="row-between">
        <h2 class="section-title">Dzisiaj i leki</h2>
        <span class="badge badge-neutral">Aktywne leki: {summary.active_medications_count}</span>
      </div>
      {#if summary.today_log}
        <div class="row">
          <span class={`badge ${summary.today_log.meds_taken ? 'badge-ok' : 'badge-danger'}`}>
            {summary.today_log.meds_taken ? 'Leki przyjęte' : 'Pominięta dawka'}
          </span>
          {#if summary.today_log.sleep_hours !== null}
            <span class="badge badge-neutral">
              Sen: {summary.today_log.sleep_hours} h ({sleepQualityLabel(summary.today_log.sleep_quality)})
            </span>
          {/if}
          {#if summary.today_log.stress_level !== null}
            <span class="badge badge-neutral">Stres: {summary.today_log.stress_level}/5</span>
          {/if}
        </div>
      {:else}
        <p class="muted">Jeszcze nie uzupełniono dzisiejszego wpisu dziennego.</p>
      {/if}
    </section>
  {/if}
</div>

<style>
  .summary-grid {
    margin-top: 0.25rem;
  }

  .stat-box {
    background: var(--surface-alt);
    border-radius: var(--radius-sm);
    padding: 0.6rem 0.7rem;
    display: grid;
    gap: 0.2rem;
    font-variant-numeric: tabular-nums;
  }
</style>
