<script lang="ts">
  import { bpCategoryLabel, bpCategoryTone, formatDateTime } from '../format';
  import { t } from '../i18n/index.svelte';
  import type { BloodPressureEntry } from '../types';

  interface Props {
    entries: BloodPressureEntry[];
    compact?: boolean;
  }

  let { entries, compact = false }: Props = $props();

  let limit = $state<14 | 30 | 0>(14);
  let showPulse = $state(false);
  let selectedId = $state<string | null>(null);

  const slicedNewestFirst = $derived(
    compact ? entries.slice(0, 14) : limit === 0 ? entries : entries.slice(0, limit),
  );
  const chartData = $derived([...slicedNewestFirst].reverse());

  const selectedEntry = $derived(
    selectedId ? chartData.find((e) => e.id === selectedId) ?? null : null,
  );

  const W = 340;
  const H = $derived(compact ? 112 : 164);
  const PAD_L = 32;
  const PAD_R = 12;
  const PAD_T = 12;
  const PAD_B = 22;
  const PLOT_W = W - PAD_L - PAD_R;
  const plotH = $derived(H - PAD_T - PAD_B);

  const bounds = $derived.by(() => {
    if (chartData.length === 0) return { minY: 50, maxY: 160 };
    let min = 60;
    let max = 145;
    for (const e of chartData) {
      if (e.avg_diastolic < min) min = e.avg_diastolic;
      if (e.avg_systolic > max) max = e.avg_systolic;
      if (showPulse && e.avg_pulse !== null) {
        if (e.avg_pulse < min) min = e.avg_pulse;
        if (e.avg_pulse > max) max = e.avg_pulse;
      }
    }
    return {
      minY: Math.max(40, Math.floor((min - 10) / 10) * 10),
      maxY: Math.min(240, Math.ceil((max + 10) / 10) * 10),
    };
  });

  function xAt(index: number, count: number): number {
    if (count <= 1) return PAD_L + PLOT_W / 2;
    return PAD_L + (index / (count - 1)) * PLOT_W;
  }

  function yAt(val: number): number {
    const span = Math.max(20, bounds.maxY - bounds.minY);
    return PAD_T + ((bounds.maxY - val) / span) * plotH;
  }

  const sysPoints = $derived(
    chartData
      .map((e, i) => `${xAt(i, chartData.length).toFixed(1)},${yAt(e.avg_systolic).toFixed(1)}`)
      .join(' '),
  );
  const diaPoints = $derived(
    chartData
      .map((e, i) => `${xAt(i, chartData.length).toFixed(1)},${yAt(e.avg_diastolic).toFixed(1)}`)
      .join(' '),
  );
  const pulsePoints = $derived(
    chartData
      .map((e, i) =>
        e.avg_pulse !== null
          ? `${xAt(i, chartData.length).toFixed(1)},${yAt(e.avg_pulse).toFixed(1)}`
          : null,
      )
      .filter((p): p is string => p !== null)
      .join(' '),
  );

  const distribution = $derived.by(() => {
    const total = slicedNewestFirst.length;
    if (total === 0) return null;
    let target = 0;
    let highNormal = 0;
    let elevated = 0;
    for (const e of slicedNewestFirst) {
      if (e.category === 'optimal' || e.category === 'normal' || e.category === 'hypotension') {
        target += 1;
      } else if (e.category === 'high_normal') {
        highNormal += 1;
      } else {
        elevated += 1;
      }
    }
    return {
      targetPct: Math.round((target / total) * 100),
      highNormalPct: Math.round((highNormal / total) * 100),
      elevatedPct: Math.round((elevated / total) * 100),
    };
  });

  const periodMeans = $derived.by(() => {
    const morning = slicedNewestFirst.filter((e) => e.day_period === 'morning');
    const evening = slicedNewestFirst.filter((e) => e.day_period === 'evening');
    if (morning.length === 0 || evening.length === 0) return null;
    const mean = (arr: BloodPressureEntry[], pick: (e: BloodPressureEntry) => number) =>
      Math.round(arr.reduce((sum, e) => sum + pick(e), 0) / arr.length);
    return {
      mSys: mean(morning, (e) => e.avg_systolic),
      mDia: mean(morning, (e) => e.avg_diastolic),
      eSys: mean(evening, (e) => e.avg_systolic),
      eDia: mean(evening, (e) => e.avg_diastolic),
    };
  });
</script>

{#if chartData.length >= 2}
  <div class:card={!compact} class="stack-sm">
    {#if !compact}
      <div class="row-between">
        <h3 class="section-title">{t('chart.title', { count: chartData.length })}</h3>
        <div class="legend">
          <span class="dot sys"></span><span>SYS</span>
          <span class="dot dia"></span><span>DIA</span>
          {#if showPulse}
            <span class="dot hr"></span><span>{t('chart.toggle_pulse')}</span>
          {/if}
        </div>
      </div>

      <div class="row-between">
        <div class="chip-group">
          <button type="button" class="chip chip-sm" aria-pressed={limit === 14} onclick={() => (limit = 14)}>
            {t('chart.range_14')}
          </button>
          <button type="button" class="chip chip-sm" aria-pressed={limit === 30} onclick={() => (limit = 30)}>
            {t('chart.range_30')}
          </button>
          <button type="button" class="chip chip-sm" aria-pressed={limit === 0} onclick={() => (limit = 0)}>
            {t('chart.range_all')}
          </button>
        </div>
        <button
          type="button"
          class="chip chip-sm"
          aria-pressed={showPulse}
          onclick={() => (showPulse = !showPulse)}
        >
          {t('chart.toggle_pulse')}
        </button>
      </div>

      {#if selectedEntry}
        <div class="selected-pill row-between" role="status">
          <span>
            <strong>{selectedEntry.avg_systolic}/{selectedEntry.avg_diastolic}</strong> mmHg
            {#if selectedEntry.avg_pulse}
              · {selectedEntry.avg_pulse} {t('bp.unit_hr')}
            {/if}
            · {formatDateTime(selectedEntry.measured_at)}
          </span>
          <span class={`badge badge-${bpCategoryTone(selectedEntry.category)}`}>
            {bpCategoryLabel(selectedEntry.category)}
          </span>
        </div>
      {/if}
    {/if}

    <svg viewBox={`0 0 ${W} ${H}`} class="bp-svg" role="img" aria-label={t('chart.aria')}>
      <!-- Target band below 135 mmHg -->
      {#if 135 <= bounds.maxY && 85 >= bounds.minY}
        <rect
          x={PAD_L}
          y={yAt(135)}
          width={PLOT_W}
          height={Math.max(0, yAt(85) - yAt(135))}
          fill="var(--ok)"
          fill-opacity="0.06"
        />
      {/if}

      <!-- HBPM reference lines: 135 and 85 mmHg -->
      <line
        x1={PAD_L}
        x2={W - PAD_R}
        y1={yAt(135)}
        y2={yAt(135)}
        stroke="var(--danger)"
        stroke-dasharray="4 4"
        stroke-opacity="0.6"
        stroke-width="1"
      />
      <text x={PAD_L - 4} y={yAt(135) + 3} text-anchor="end" class="axis-label">135</text>

      <line
        x1={PAD_L}
        x2={W - PAD_R}
        y1={yAt(85)}
        y2={yAt(85)}
        stroke="var(--warn)"
        stroke-dasharray="4 4"
        stroke-opacity="0.6"
        stroke-width="1"
      />
      <text x={PAD_L - 4} y={yAt(85) + 3} text-anchor="end" class="axis-label">85</text>

      {#if showPulse && !compact && pulsePoints}
        <polyline
          fill="none"
          stroke="var(--pulse)"
          stroke-dasharray="5 3"
          stroke-width="2"
          points={pulsePoints}
        />
      {/if}

      <polyline fill="none" stroke="var(--brand)" stroke-width="2.2" points={sysPoints} />
      <polyline fill="none" stroke="var(--info)" stroke-width="2.2" points={diaPoints} />

      {#each chartData as e, i}
        {@const cx = xAt(i, chartData.length)}
        {@const cySys = yAt(e.avg_systolic)}
        {@const cyDia = yAt(e.avg_diastolic)}
        {@const isSelected = !compact && selectedId === e.id}
        {#if isSelected}
          <line
            x1={cx}
            x2={cx}
            y1={PAD_T}
            y2={H - PAD_B}
            stroke="var(--brand)"
            stroke-opacity="0.3"
            stroke-width="1"
          />
        {/if}
        {#if showPulse && !compact && e.avg_pulse !== null}
          <circle
            cx={cx}
            cy={yAt(e.avg_pulse)}
            r={isSelected ? 4.4 : 2.9}
            fill="var(--pulse)"
          />
        {/if}
        <circle
          cx={cx}
          cy={cySys}
          r={isSelected ? 4.8 : compact ? 2.4 : 3.2}
          fill="var(--brand)"
        />
        <circle
          cx={cx}
          cy={cyDia}
          r={isSelected ? 4.8 : compact ? 2.4 : 3.2}
          fill="var(--info)"
        />
        {#if !compact}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <rect
            x={cx - 10}
            y={PAD_T}
            width="20"
            height={plotH}
            fill="transparent"
            style="cursor: pointer"
            onclick={() => (selectedId = selectedId === e.id ? null : e.id)}
          />
        {/if}
      {/each}

      <text x={PAD_L} y={H - 5} class="axis-label">
        {chartData[0].measured_at.slice(5, 10)}
      </text>
      {#if chartData.length >= 4}
        <text x={PAD_L + PLOT_W / 2} y={H - 5} text-anchor="middle" class="axis-label">
          {chartData[Math.floor(chartData.length / 2)].measured_at.slice(5, 10)}
        </text>
      {/if}
      <text x={W - PAD_R} y={H - 5} text-anchor="end" class="axis-label">
        {chartData[chartData.length - 1].measured_at.slice(5, 10)}
      </text>
    </svg>

    {#if !compact}
      <p class="muted" style="font-size: 0.78rem">
        {t('chart.hbpm_note')} {t('chart.tap_hint')}
      </p>

      {#if distribution}
        <div class="stack-sm dist-block">
          <div class="row-between">
            <strong style="font-size: 0.85rem">{t('chart.dist_title')}</strong>
          </div>
          <div class="dist-bar" aria-hidden="true">
            {#if distribution.targetPct > 0}
              <div class="seg-ok" style={`width: ${distribution.targetPct}%`}></div>
            {/if}
            {#if distribution.highNormalPct > 0}
              <div class="seg-warn" style={`width: ${distribution.highNormalPct}%`}></div>
            {/if}
            {#if distribution.elevatedPct > 0}
              <div class="seg-danger" style={`width: ${distribution.elevatedPct}%`}></div>
            {/if}
          </div>
          <div class="row dist-labels">
            <span class="badge badge-ok">{t('chart.dist_target', { pct: distribution.targetPct })}</span>
            <span class="badge badge-warn">
              {t('chart.dist_high_normal', { pct: distribution.highNormalPct })}
            </span>
            <span class="badge badge-danger">
              {t('chart.dist_elevated', { pct: distribution.elevatedPct })}
            </span>
          </div>
        </div>
      {/if}

      {#if periodMeans}
        <div class="stack-sm dist-block">
          <strong style="font-size: 0.85rem">{t('chart.morning_vs_evening')}</strong>
          <div class="period-row">
            <span class="muted">{t('bp.period.morning')}</span>
            <div class="bar-track">
              <div
                class="bar-fill"
                class:bar-high={periodMeans.mSys >= 135 || periodMeans.mDia >= 85}
                style={`width: ${Math.min(100, (periodMeans.mSys / 200) * 100)}%`}
              ></div>
            </div>
            <strong class="num">{periodMeans.mSys}/{periodMeans.mDia}</strong>
          </div>
          <div class="period-row">
            <span class="muted">{t('bp.period.evening')}</span>
            <div class="bar-track">
              <div
                class="bar-fill"
                class:bar-high={periodMeans.eSys >= 135 || periodMeans.eDia >= 85}
                style={`width: ${Math.min(100, (periodMeans.eSys / 200) * 100)}%`}
              ></div>
            </div>
            <strong class="num">{periodMeans.eSys}/{periodMeans.eDia}</strong>
          </div>
        </div>
      {/if}
    {/if}
  </div>
{/if}

<style>
  .bp-svg {
    width: 100%;
    height: auto;
    display: block;
  }

  .axis-label {
    fill: var(--text-muted);
    font-size: 9.5px;
    font-variant-numeric: tabular-nums;
  }

  .legend {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    font-size: 0.8rem;
    color: var(--text-muted);
  }

  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    display: inline-block;
  }

  .dot.sys {
    background: var(--brand);
  }

  .dot.dia {
    background: var(--info);
  }

  .dot.hr {
    background: var(--pulse);
  }

  .chip-sm {
    min-block-size: 32px;
    padding: 0.25rem 0.6rem;
    font-size: 0.8rem;
  }

  .selected-pill {
    background: var(--surface-alt);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.45rem 0.65rem;
    font-size: 0.84rem;
    font-variant-numeric: tabular-nums;
  }

  .dist-block {
    padding-top: 0.4rem;
    border-top: 1px solid var(--border);
  }

  .dist-bar {
    display: flex;
    height: 10px;
    border-radius: 999px;
    overflow: hidden;
    background: var(--surface-alt);
  }

  .seg-ok {
    background: var(--ok);
  }

  .seg-warn {
    background: var(--warn);
  }

  .seg-danger {
    background: var(--danger);
  }

  .dist-labels {
    gap: 0.35rem;
  }

  .period-row {
    display: grid;
    grid-template-columns: 4.8rem 1fr auto;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.84rem;
  }

  .bar-track {
    height: 10px;
    border-radius: 999px;
    background: var(--surface-alt);
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    background: var(--brand);
    border-radius: 999px;
  }

  .bar-fill.bar-high {
    background: var(--danger);
  }

  .num {
    font-variant-numeric: tabular-nums;
  }
</style>
