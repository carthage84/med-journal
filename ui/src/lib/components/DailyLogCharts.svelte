<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import type { DailyLogEntry } from '../types';

  interface Props {
    logs: DailyLogEntry[];
  }

  let { logs }: Props = $props();

  const adherence = $derived.by(() => {
    const recent = logs.slice(0, 30);
    if (recent.length === 0) return null;
    const taken = recent.filter((l) => l.meds_taken).length;
    const pct = Math.round((taken / recent.length) * 100);
    return { taken, total: recent.length, pct };
  });

  const sleepSeries = $derived(
    logs
      .filter((l) => l.sleep_hours !== null)
      .slice(0, 14)
      .reverse(),
  );

  const maxHours = $derived(
    Math.min(
      24,
      Math.max(10, Math.ceil(Math.max(...sleepSeries.map((l) => l.sleep_hours ?? 0), 8))),
    ),
  );

  const W = 340;
  const H = 128;
  const PAD_L = 26;
  const PAD_R = 10;
  const PAD_T = 14;
  const PAD_B = 22;
  const PLOT_W = W - PAD_L - PAD_R;
  const PLOT_H = H - PAD_T - PAD_B;

  function yAt(hours: number): number {
    return PAD_T + ((maxHours - hours) / maxHours) * PLOT_H;
  }
</script>

{#if adherence}
  <div class="card stack">
    <div class="stack-sm">
      <div class="row-between">
        <h3 class="section-title">{t('chart.adherence_title')}</h3>
        <strong class="num">
          {t('chart.adherence_summary', {
            taken: adherence.taken,
            total: adherence.total,
            pct: adherence.pct,
          })}
        </strong>
      </div>
      <div class="bar-track" aria-hidden="true">
        <div
          class="bar-fill"
          class:fill-ok={adherence.pct >= 90}
          class:fill-warn={adherence.pct >= 75 && adherence.pct < 90}
          class:fill-danger={adherence.pct < 75}
          style={`width: ${adherence.pct}%`}
        ></div>
      </div>
    </div>

    {#if sleepSeries.length >= 2}
      <div class="stack-sm sleep-block">
        <div class="row-between">
          <h3 class="section-title">{t('chart.sleep_title', { count: sleepSeries.length })}</h3>
          <div class="legend">
            <span class="dot ok"></span><span>{t('chart.sleep_legend_normal')}</span>
            <span class="dot warn"></span><span>{t('chart.sleep_legend_short')}</span>
            <span class="dot danger"></span><span>{t('chart.sleep_legend_missed')}</span>
          </div>
        </div>

        <svg viewBox={`0 0 ${W} ${H}`} class="chart-svg" role="img" aria-label={t('chart.sleep_aria')}>
          <!-- 7h reference line -->
          <line
            x1={PAD_L}
            x2={W - PAD_R}
            y1={yAt(7)}
            y2={yAt(7)}
            stroke="var(--brand)"
            stroke-dasharray="4 4"
            stroke-opacity="0.7"
            stroke-width="1"
          />
          <text x={PAD_L - 4} y={yAt(7) + 3} text-anchor="end" class="axis-label">7h</text>
          <text x={PAD_L - 4} y={PAD_T + 4} text-anchor="end" class="axis-label">{maxHours}h</text>

          {#each sleepSeries as log, i}
            {@const hrs = log.sleep_hours ?? 0}
            {@const slotW = PLOT_W / sleepSeries.length}
            {@const barW = Math.min(18, slotW * 0.66)}
            {@const bh = Math.max(2, (hrs / maxHours) * PLOT_H)}
            {@const bx = PAD_L + i * slotW + (slotW - barW) / 2}
            {@const by = PAD_T + (PLOT_H - bh)}
            {@const fill = !log.meds_taken
              ? 'var(--danger)'
              : hrs < 6
                ? 'var(--warn)'
                : 'var(--brand)'}
            <rect x={bx} y={by} width={barW} height={bh} rx="2.5" fill={fill} />
          {/each}

          <text x={PAD_L} y={H - 5} class="axis-label">{sleepSeries[0].date.slice(5, 10)}</text>
          <text x={W - PAD_R} y={H - 5} text-anchor="end" class="axis-label">
            {sleepSeries[sleepSeries.length - 1].date.slice(5, 10)}
          </text>
        </svg>

        <p class="muted" style="font-size: 0.78rem">{t('chart.sleep_note')}</p>
      </div>
    {/if}
  </div>
{/if}

<style>
  .num {
    font-variant-numeric: tabular-nums;
    font-size: 0.9rem;
  }

  .bar-track {
    height: 11px;
    border-radius: 999px;
    background: var(--surface-alt);
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    border-radius: 999px;
  }

  .fill-ok {
    background: var(--ok);
  }

  .fill-warn {
    background: var(--warn);
  }

  .fill-danger {
    background: var(--danger);
  }

  .sleep-block {
    padding-top: 0.65rem;
    border-top: 1px solid var(--border);
  }

  .chart-svg {
    width: 100%;
    height: auto;
    display: block;
  }

  .axis-label {
    fill: var(--text-muted);
    font-size: 9px;
    font-variant-numeric: tabular-nums;
  }

  .legend {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    flex-wrap: wrap;
    font-size: 0.76rem;
    color: var(--text-muted);
  }

  .dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    display: inline-block;
  }

  .dot.ok {
    background: var(--brand);
  }

  .dot.warn {
    background: var(--warn);
  }

  .dot.danger {
    background: var(--danger);
  }
</style>
