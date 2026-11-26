<script lang="ts">
  import { t, tagLabel } from '../i18n/index.svelte';
  import type { SeizureEntry } from '../types';

  interface Props {
    entries: SeizureEntry[];
  }

  let { entries }: Props = $props();

  const monthlyData = $derived.by(() => {
    const map = new Map<string, number>();
    for (const e of entries) {
      const ym = e.occurred_at.slice(0, 7);
      if (ym.length === 7) {
        map.set(ym, (map.get(ym) ?? 0) + 1);
      }
    }
    return [...map.entries()]
      .sort(([a], [b]) => a.localeCompare(b))
      .slice(-8)
      .map(([ym, count]) => ({ ym, label: ym.slice(2), count }));
  });

  const topTriggers = $derived.by(() => {
    const map = new Map<string, number>();
    for (const e of entries) {
      for (const tr of e.triggers) {
        const key = tr.trim();
        if (key) map.set(key, (map.get(key) ?? 0) + 1);
      }
    }
    return [...map.entries()]
      .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
      .slice(0, 5)
      .map(([key, count]) => ({ key, count }));
  });

  const maxMonthCount = $derived(Math.max(1, ...monthlyData.map((d) => d.count)));
  const maxTriggerCount = $derived(Math.max(1, ...topTriggers.map((d) => d.count)));

  const W = 340;
  const H = 128;
  const PAD_X = 16;
  const PAD_T = 20;
  const PAD_B = 22;
  const PLOT_W = W - PAD_X * 2;
  const PLOT_H = H - PAD_T - PAD_B;
</script>

{#if entries.length > 0}
  <div class="card stack">
    <div class="stack-sm">
      <h3 class="section-title">{t('chart.seizure_monthly_title')}</h3>
      <svg
        viewBox={`0 0 ${W} ${H}`}
        class="chart-svg"
        role="img"
        aria-label={t('chart.seizure_monthly_aria')}
      >
        <line
          x1={PAD_X}
          x2={W - PAD_X}
          y1={PAD_T + PLOT_H}
          y2={PAD_T + PLOT_H}
          stroke="var(--border)"
          stroke-width="1"
        />
        {#each monthlyData as item, i}
          {@const slotW = PLOT_W / monthlyData.length}
          {@const barW = Math.min(28, slotW * 0.62)}
          {@const bh = Math.max(4, (item.count / maxMonthCount) * PLOT_H)}
          {@const bx = PAD_X + i * slotW + (slotW - barW) / 2}
          {@const by = PAD_T + (PLOT_H - bh)}
          <rect x={bx} y={by} width={barW} height={bh} rx="3" fill="var(--danger)" />
          <text
            x={bx + barW / 2}
            y={by - 4}
            text-anchor="middle"
            class="val-label"
          >
            {item.count}
          </text>
          <text
            x={bx + barW / 2}
            y={H - 6}
            text-anchor="middle"
            class="axis-label"
          >
            {item.label}
          </text>
        {/each}
      </svg>
    </div>

    <div class="stack-sm triggers-block">
      <h3 class="section-title">{t('chart.seizure_triggers_title')}</h3>
      {#if topTriggers.length === 0}
        <p class="muted">{t('chart.seizure_triggers_empty')}</p>
      {:else}
        <div class="stack-sm">
          {#each topTriggers as item}
            <div class="trigger-row">
              <span class="trigger-name">{tagLabel('trigger', item.key)}</span>
              <div class="bar-track">
                <div
                  class="bar-fill"
                  style={`width: ${Math.max(10, (item.count / maxTriggerCount) * 100)}%`}
                ></div>
              </div>
              <strong class="trigger-count">{item.count}×</strong>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .chart-svg {
    width: 100%;
    height: auto;
    display: block;
  }

  .val-label {
    fill: var(--danger);
    font-size: 10px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .axis-label {
    fill: var(--text-muted);
    font-size: 9px;
    font-variant-numeric: tabular-nums;
  }

  .triggers-block {
    padding-top: 0.65rem;
    border-top: 1px solid var(--border);
  }

  .trigger-row {
    display: grid;
    grid-template-columns: minmax(0, 8.5rem) 1fr auto;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.85rem;
  }

  .trigger-name {
    overflow-wrap: break-word;
  }

  .bar-track {
    height: 10px;
    border-radius: 999px;
    background: var(--surface-alt);
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    border-radius: 999px;
    background: var(--warn);
  }

  .trigger-count {
    font-variant-numeric: tabular-nums;
    color: var(--warn);
  }
</style>
