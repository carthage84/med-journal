<script lang="ts">
  import type { BloodPressureEntry } from '../types';

  interface Props {
    entries: BloodPressureEntry[];
  }

  let { entries }: Props = $props();

  const chartData = $derived([...entries].slice(0, 20).reverse());

  const W = 340;
  const H = 150;
  const PAD_L = 34;
  const PAD_R = 12;
  const PAD_T = 14;
  const PAD_B = 22;
  const PLOT_W = W - PAD_L - PAD_R;
  const PLOT_H = H - PAD_T - PAD_B;

  const bounds = $derived.by(() => {
    if (chartData.length === 0) return { minY: 50, maxY: 160 };
    let min = 60;
    let max = 145;
    for (const e of chartData) {
      if (e.avg_diastolic < min) min = e.avg_diastolic;
      if (e.avg_systolic > max) max = e.avg_systolic;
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
    const span = Math.max(10, bounds.maxY - bounds.minY);
    return PAD_T + ((bounds.maxY - val) / span) * PLOT_H;
  }

  const sysPoints = $derived(
    chartData.map((e, i) => `${xAt(i, chartData.length).toFixed(1)},${yAt(e.avg_systolic).toFixed(1)}`).join(' '),
  );
  const diaPoints = $derived(
    chartData.map((e, i) => `${xAt(i, chartData.length).toFixed(1)},${yAt(e.avg_diastolic).toFixed(1)}`).join(' '),
  );
</script>

{#if chartData.length >= 2}
  <div class="card stack-sm">
    <div class="row-between">
      <h3 class="section-title">Trend (ostatnie {chartData.length} pomiarów)</h3>
      <div class="legend">
        <span class="dot sys"></span><span>SYS</span>
        <span class="dot dia"></span><span>DIA</span>
      </div>
    </div>
    <svg
      viewBox={`0 0 ${W} ${H}`}
      class="bp-svg"
      role="img"
      aria-label="Wykres trendu ciśnienia skurczowego i rozkurczowego"
    >
      <!-- HBPM reference lines: 135 and 85 mmHg -->
      <line
        x1={PAD_L}
        x2={W - PAD_R}
        y1={yAt(135)}
        y2={yAt(135)}
        stroke="var(--danger)"
        stroke-dasharray="4 4"
        stroke-opacity="0.55"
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
        stroke-opacity="0.55"
        stroke-width="1"
      />
      <text x={PAD_L - 4} y={yAt(85) + 3} text-anchor="end" class="axis-label">85</text>

      <polyline fill="none" stroke="var(--brand)" stroke-width="2.2" points={sysPoints} />
      <polyline fill="none" stroke="var(--info)" stroke-width="2.2" points={diaPoints} />

      {#each chartData as e, i}
        <circle cx={xAt(i, chartData.length)} cy={yAt(e.avg_systolic)} r="3" fill="var(--brand)" />
        <circle cx={xAt(i, chartData.length)} cy={yAt(e.avg_diastolic)} r="3" fill="var(--info)" />
      {/each}

      <text x={PAD_L} y={H - 5} class="axis-label">
        {chartData[0].measured_at.slice(5, 10)}
      </text>
      <text x={W - PAD_R} y={H - 5} text-anchor="end" class="axis-label">
        {chartData[chartData.length - 1].measured_at.slice(5, 10)}
      </text>
    </svg>
    <p class="muted" style="font-size: 0.78rem">
      Przerywane linie oznaczają próg nadciśnienia w pomiarach domowych (135 / 85 mmHg wg PTNT/ESC).
    </p>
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
</style>
