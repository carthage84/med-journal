<script lang="ts">
  import {
    bpCategoryLabel,
    bpCategoryTone,
    formatDateTime,
    formatDuration,
    sleepQualityLabel,
  } from '../format';
  import { t } from '../i18n/index.svelte';
  import type {
    BloodPressureEntry,
    DashboardSummary,
    ScheduledDoseItem,
    StopwatchCapture,
  } from '../types';
  import type { TabId } from './BottomNav.svelte';
  import BpChart from './BpChart.svelte';
  import SeizureTimer from './SeizureTimer.svelte';
  import TodayScheduleCard from './TodayScheduleCard.svelte';

  interface Props {
    summary: DashboardSummary | null;
    bpEntries: BloodPressureEntry[];
    todaySchedule: ScheduledDoseItem[];
    nowHHMM: string;
    onNavigate: (tab: TabId) => void;
    onStopwatchComplete: (capture: StopwatchCapture) => void;
    onTakeNow: (dose: ScheduledDoseItem) => Promise<void>;
    onSkip: (dose: ScheduledDoseItem) => Promise<void>;
    onUndoIntake: (intakeId: string) => Promise<void>;
  }

  let {
    summary,
    bpEntries,
    todaySchedule,
    nowHHMM,
    onNavigate,
    onStopwatchComplete,
    onTakeNow,
    onSkip,
    onUndoIntake,
  }: Props = $props();
</script>

<div class="stack">
  {#if todaySchedule.length > 0}
    <TodayScheduleCard
      schedule={todaySchedule}
      {nowHHMM}
      {onTakeNow}
      {onSkip}
      onUndo={onUndoIntake}
    />
  {/if}

  <SeizureTimer onFinish={onStopwatchComplete} />

  <section class="card stack-sm" aria-label={t('dashboard.quick_actions_aria')}>
    <h2 class="section-title">{t('dashboard.quick_entry')}</h2>
    <div class="grid-2">
      <button type="button" class="btn btn-primary" onclick={() => onNavigate('bp')}>
        {t('dashboard.add_bp')}
      </button>
      <button type="button" class="btn btn-danger-soft" onclick={() => onNavigate('seizures')}>
        {t('dashboard.add_seizure')}
      </button>
    </div>
    <button type="button" class="btn btn-block" onclick={() => onNavigate('daily')}>
      {summary?.today_log ? t('dashboard.edit_today_log') : t('dashboard.add_today_log')}
    </button>
  </section>

  {#if summary}
    <section class="card stack-sm" aria-label={t('dashboard.bp_aria')}>
      <div class="row-between">
        <h2 class="section-title">{t('dashboard.bp_title')}</h2>
        <button type="button" class="btn btn-ghost" onclick={() => onNavigate('bp')}>
          {t('dashboard.history')}
        </button>
      </div>

      {#if summary.latest_bp}
        <div class="row-between">
          <div>
            <div class="kpi-value">
              {summary.latest_bp.avg_systolic}/{summary.latest_bp.avg_diastolic}
              <span class="muted">mmHg</span>
              {#if summary.latest_bp.avg_pulse}
                <span class="muted"> · {summary.latest_bp.avg_pulse} {t('bp.unit_hr')}</span>
              {/if}
            </div>
            <p class="muted">
              {t('dashboard.latest', { date: formatDateTime(summary.latest_bp.measured_at) })}
            </p>
          </div>
          <span class={`badge badge-${bpCategoryTone(summary.latest_bp.category)}`}>
            {bpCategoryLabel(summary.latest_bp.category)}
          </span>
        </div>
      {:else}
        <p class="muted">{t('dashboard.no_bp')}</p>
      {/if}

      {#if summary.bp_7d.count > 0}
        <div class="grid-2 summary-grid">
          <div class="stat-box">
            <span class="muted">{t('dashboard.avg_7d', { count: summary.bp_7d.count })}</span>
            <strong>{summary.bp_7d.avg_systolic}/{summary.bp_7d.avg_diastolic} mmHg</strong>
          </div>
          <div class="stat-box">
            <span class="muted">{t('dashboard.morning_evening_7d')}</span>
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

      {#if bpEntries.length >= 2}
        <BpChart entries={bpEntries} compact />
      {/if}
    </section>

    <section class="card stack-sm" aria-label={t('dashboard.seizures_aria')}>
      <div class="row-between">
        <h2 class="section-title">{t('dashboard.seizures_title')}</h2>
        <button type="button" class="btn btn-ghost" onclick={() => onNavigate('seizures')}>
          {t('dashboard.details')}
        </button>
      </div>

      <div class="grid-2 summary-grid">
        <div class="stat-box">
          <span class="muted">{t('dashboard.days_seizure_free')}</span>
          <strong>
            {summary.seizure_stats.days_since_last !== null
              ? `${summary.seizure_stats.days_since_last}`
              : t('dashboard.no_entries')}
          </strong>
        </div>
        <div class="stat-box">
          <span class="muted">{t('dashboard.last_30_days')}</span>
          <strong>{summary.seizure_stats.last_30_days_count}</strong>
        </div>
      </div>

      {#if summary.latest_seizure}
        <p class="muted">
          {t('dashboard.latest_seizure', {
            date: formatDateTime(summary.latest_seizure.occurred_at),
            duration: formatDuration(summary.latest_seizure.duration_seconds),
          })}
        </p>
      {/if}
    </section>

    <section class="card stack-sm" aria-label={t('dashboard.today_aria')}>
      <div class="row-between">
        <h2 class="section-title">{t('dashboard.today_title')}</h2>
        <span class="badge badge-neutral">
          {t('dashboard.active_meds', { count: summary.active_medications_count })}
        </span>
      </div>
      {#if summary.today_log}
        <div class="row">
          <span class={`badge ${summary.today_log.meds_taken ? 'badge-ok' : 'badge-danger'}`}>
            {summary.today_log.meds_taken ? t('dashboard.meds_taken') : t('dashboard.meds_missed')}
          </span>
          {#if summary.today_log.sleep_hours !== null}
            <span class="badge badge-neutral">
              {t('dashboard.sleep_badge', {
                hours: summary.today_log.sleep_hours,
                quality: sleepQualityLabel(summary.today_log.sleep_quality),
              })}
            </span>
          {/if}
          {#if summary.today_log.stress_level !== null}
            <span class="badge badge-neutral">
              {t('dashboard.stress_badge', { level: summary.today_log.stress_level })}
            </span>
          {/if}
        </div>
      {:else}
        <p class="muted">{t('dashboard.no_today_log')}</p>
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
