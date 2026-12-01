<script lang="ts">
  import {
    daysAgoIso,
    formatDate,
    formatDateTime,
    formatHourLabel,
    getDeviceFirstDayOfWeek,
    nowLocalInput,
    pad2,
    parseIsoDate,
    parseIsoDateTime,
    todayIso,
  } from '../format';
  import { getActiveLocale, t } from '../i18n/index.svelte';

  interface Props {
    id: string;
    value: string;
    mode?: 'date' | 'datetime';
    required?: boolean;
    placeholder?: string;
    onChange: (nextIso: string) => void;
  }

  let { id, value, mode = 'date', required = false, placeholder, onChange }: Props = $props();

  let dialogEl: HTMLDialogElement | undefined = $state();
  let open = $state(false);

  // All calendar state uses strictly 1-indexed months (1..12) to prevent off-by-one bugs.
  let viewYear = $state(2026);
  let viewMonth = $state(1); // 1..12
  let draftYear = $state(2026);
  let draftMonth = $state(1); // 1..12
  let draftDay = $state(1); // 1..31
  let draftHour = $state(8); // 0..23
  let draftMinute = $state(0); // 0..59

  const HOURS = Array.from({ length: 24 }, (_, i) => i);
  const MINUTES = Array.from({ length: 60 }, (_, i) => i);
  const MONTHS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] as const;

  const firstDayOfWeek = $derived(getDeviceFirstDayOfWeek()); // 1=Mon..7=Sun

  const todayParts = $derived.by(() => {
    const p = parseIsoDate(todayIso());
    return p ?? { year: 2026, month: 1, day: 1 };
  });

  const displayValue = $derived.by(() => {
    if (!value) {
      return placeholder ?? (mode === 'datetime' ? t('picker.select_datetime') : t('picker.select_date'));
    }
    return mode === 'datetime' ? formatDateTime(value) : formatDate(value);
  });

  const draftIso = $derived(
    mode === 'datetime'
      ? `${draftYear}-${pad2(draftMonth)}-${pad2(draftDay)}T${pad2(draftHour)}:${pad2(draftMinute)}`
      : `${draftYear}-${pad2(draftMonth)}-${pad2(draftDay)}`,
  );

  const monthNames = $derived.by(() => {
    const lang = getActiveLocale();
    const fmt = new Intl.DateTimeFormat(lang, { month: 'long' });
    return MONTHS.map((m) => {
      const label = fmt.format(new Date(Date.UTC(2026, m - 1, 15)));
      return label.charAt(0).toUpperCase() + label.slice(1);
    });
  });

  const weekdayHeaders = $derived.by(() => {
    const ordered: number[] = [];
    for (let i = 0; i < 7; i++) {
      ordered.push(((firstDayOfWeek - 1 + i) % 7) + 1);
    }
    return ordered.map((isoDay) => t(`reminder.weekday.${isoDay}`));
  });

  const yearOptions = $derived.by(() => {
    const base = todayParts.year;
    const minY = Math.min(base - 20, viewYear - 2);
    const maxY = Math.max(base + 5, viewYear + 2);
    const out: number[] = [];
    for (let y = maxY; y >= minY; y--) {
      out.push(y);
    }
    return out;
  });

  function daysInMonth(year: number, month1Based: number): number {
    return new Date(Date.UTC(year, month1Based, 0)).getUTCDate();
  }

  function firstIsoWeekdayOfMonth(year: number, month1Based: number): number {
    const jsDow = new Date(Date.UTC(year, month1Based - 1, 1)).getUTCDay();
    return jsDow === 0 ? 7 : jsDow;
  }

  const calendarCells = $derived.by(() => {
    const totalDays = daysInMonth(viewYear, viewMonth);
    const firstIso = firstIsoWeekdayOfMonth(viewYear, viewMonth);
    const leadingBlanks = (firstIso - firstDayOfWeek + 7) % 7;
    const cells: Array<number | null> = [];
    for (let i = 0; i < leadingBlanks; i++) cells.push(null);
    for (let d = 1; d <= totalDays; d++) cells.push(d);
    return cells;
  });

  function syncDraftFromValue() {
    if (mode === 'datetime') {
      const parsed = parseIsoDateTime(value) ?? parseIsoDateTime(nowLocalInput());
      if (parsed) {
        viewYear = parsed.year;
        viewMonth = parsed.month;
        draftYear = parsed.year;
        draftMonth = parsed.month;
        draftDay = parsed.day;
        draftHour = parsed.hour;
        draftMinute = parsed.minute;
      }
    } else {
      const parsed = parseIsoDate(value) ?? parseIsoDate(todayIso());
      if (parsed) {
        viewYear = parsed.year;
        viewMonth = parsed.month;
        draftYear = parsed.year;
        draftMonth = parsed.month;
        draftDay = parsed.day;
      }
    }
  }

  function openPicker() {
    syncDraftFromValue();
    open = true;
    if (dialogEl && !dialogEl.open) {
      dialogEl.showModal();
    }
  }

  function closePicker() {
    open = false;
    if (dialogEl?.open) {
      dialogEl.close();
    }
  }

  function handleDialogClose() {
    open = false;
  }

  function handleBackdropClick(e: MouseEvent) {
    if (e.target === dialogEl) {
      closePicker();
    }
  }

  function prevMonth() {
    if (viewMonth === 1) {
      viewMonth = 12;
      viewYear -= 1;
    } else {
      viewMonth -= 1;
    }
  }

  function nextMonth() {
    if (viewMonth === 12) {
      viewMonth = 1;
      viewYear += 1;
    } else {
      viewMonth += 1;
    }
  }

  function selectDay(day: number) {
    draftYear = viewYear;
    draftMonth = viewMonth;
    draftDay = day;
    if (mode === 'date') {
      onChange(`${draftYear}-${pad2(draftMonth)}-${pad2(draftDay)}`);
      closePicker();
    }
  }

  function applyQuickDate(isoDate: string) {
    const p = parseIsoDate(isoDate);
    if (!p) return;
    viewYear = p.year;
    viewMonth = p.month;
    draftYear = p.year;
    draftMonth = p.month;
    draftDay = p.day;
    if (mode === 'date') {
      onChange(isoDate);
      closePicker();
    }
  }

  function applyNow() {
    const p = parseIsoDateTime(nowLocalInput());
    if (!p) return;
    viewYear = p.year;
    viewMonth = p.month;
    draftYear = p.year;
    draftMonth = p.month;
    draftDay = p.day;
    draftHour = p.hour;
    draftMinute = p.minute;
  }

  function confirmSelection() {
    onChange(draftIso);
    closePicker();
  }

  function clearSelection() {
    onChange('');
    closePicker();
  }
</script>

<button
  type="button"
  {id}
  class="dt-trigger"
  class:dt-empty={!value}
  aria-haspopup="dialog"
  aria-expanded={open}
  onclick={openPicker}
>
  <span class="dt-trigger-text">{displayValue}</span>
  <svg
    class="dt-icon"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="2"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <rect x="3" y="4" width="18" height="18" rx="2" />
    <path d="M16 2v4M8 2v4M3 10h18" />
  </svg>
</button>

<dialog
  bind:this={dialogEl}
  class="dt-dialog"
  aria-label={mode === 'datetime' ? t('picker.select_datetime') : t('picker.select_date')}
  onclose={handleDialogClose}
  onclick={handleBackdropClick}
>
  <div class="dt-body stack-sm">
    <div class="dt-nav">
      <button
        type="button"
        class="btn dt-nav-btn"
        aria-label={t('picker.prev_month')}
        onclick={prevMonth}
      >
        ‹
      </button>

      <div class="dt-month-year">
        <select
          class="dt-select"
          aria-label={t('picker.month_aria')}
          value={viewMonth}
          onchange={(e) => (viewMonth = Number.parseInt(e.currentTarget.value, 10))}
        >
          {#each MONTHS as m, idx}
            <option value={m}>{monthNames[idx]}</option>
          {/each}
        </select>
        <select
          class="dt-select dt-year-select"
          aria-label={t('picker.year_aria')}
          value={viewYear}
          onchange={(e) => (viewYear = Number.parseInt(e.currentTarget.value, 10))}
        >
          {#each yearOptions as y}
            <option value={y}>{y}</option>
          {/each}
        </select>
      </div>

      <button
        type="button"
        class="btn dt-nav-btn"
        aria-label={t('picker.next_month')}
        onclick={nextMonth}
      >
        ›
      </button>
    </div>

    <div class="dt-quick row">
      <button type="button" class="chip dt-quick-chip" onclick={() => applyQuickDate(todayIso())}>
        {t('picker.today')}
      </button>
      <button
        type="button"
        class="chip dt-quick-chip"
        onclick={() => applyQuickDate(daysAgoIso(1))}
      >
        {t('picker.yesterday')}
      </button>
      {#if mode === 'datetime'}
        <button type="button" class="chip dt-quick-chip" onclick={applyNow}>
          {t('picker.now')}
        </button>
      {/if}
    </div>

    <div class="dt-grid" role="grid">
      {#each weekdayHeaders as wd}
        <div class="dt-weekday" aria-hidden="true">{wd}</div>
      {/each}

      {#each calendarCells as day}
        {#if day === null}
          <span class="dt-blank" aria-hidden="true"></span>
        {:else}
          {@const isSelected =
            viewYear === draftYear && viewMonth === draftMonth && day === draftDay}
          {@const isToday =
            viewYear === todayParts.year && viewMonth === todayParts.month && day === todayParts.day}
          <button
            type="button"
            class="dt-day"
            class:selected={isSelected}
            class:today={isToday}
            aria-pressed={isSelected}
            onclick={() => selectDay(day)}
          >
            {day}
          </button>
        {/if}
      {/each}
    </div>

    {#if mode === 'datetime'}
      <div class="dt-time-box stack-sm">
        <div class="row-between">
          <span class="dt-time-label">{t('picker.time_label')}</span>
          <span class="badge badge-info">{formatDateTime(draftIso)}</span>
        </div>
        <div class="dt-time-selects">
          <select
            class="dt-select"
            aria-label={t('picker.hour_aria')}
            value={draftHour}
            onchange={(e) => (draftHour = Number.parseInt(e.currentTarget.value, 10))}
          >
            {#each HOURS as h}
              <option value={h}>{formatHourLabel(h)}</option>
            {/each}
          </select>
          <span class="dt-colon" aria-hidden="true">:</span>
          <select
            class="dt-select"
            aria-label={t('picker.minute_aria')}
            value={draftMinute}
            onchange={(e) => (draftMinute = Number.parseInt(e.currentTarget.value, 10))}
          >
            {#each MINUTES as m}
              <option value={m}>{pad2(m)}</option>
            {/each}
          </select>
        </div>
      </div>
    {/if}

    <div class="dt-actions">
      {#if !required && value}
        <button type="button" class="btn btn-ghost" onclick={clearSelection}>
          {t('picker.clear')}
        </button>
      {/if}
      <div class="dt-actions-right">
        <button type="button" class="btn" onclick={closePicker}>
          {t('dialog.cancel')}
        </button>
        {#if mode === 'datetime'}
          <button type="button" class="btn btn-primary" onclick={confirmSelection}>
            {t('picker.confirm')}
          </button>
        {/if}
      </div>
    </div>
  </div>
</dialog>

<style>
  .dt-trigger {
    width: 100%;
    min-inline-size: 0;
    max-inline-size: 100%;
    min-block-size: 48px;
    padding: 0.6rem 0.75rem;
    border: 1.5px solid var(--input-border);
    border-radius: var(--radius-sm);
    background-color: var(--surface);
    color: var(--text);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    text-align: left;
    cursor: pointer;
    touch-action: manipulation;
  }

  :global(.card-editing) .dt-trigger {
    background-color: var(--edit-field);
  }

  @media (pointer: coarse) {
    .dt-trigger {
      min-block-size: 52px;
    }
  }

  .dt-trigger.dt-empty {
    color: var(--text-muted);
  }

  .dt-trigger-text {
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .dt-icon {
    inline-size: 1.15rem;
    block-size: 1.15rem;
    flex-shrink: 0;
    color: var(--text-muted);
  }

  .dt-dialog {
    padding: 0.9rem;
    max-inline-size: min(94vw, 390px);
  }

  .dt-nav {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 0.35rem;
  }

  .dt-nav-btn {
    padding: 0.35rem 0.7rem;
    min-block-size: 40px;
    font-size: 1.2rem;
    line-height: 1;
  }

  .dt-month-year {
    display: grid;
    grid-template-columns: minmax(0, 1.35fr) minmax(0, 0.9fr);
    gap: 0.35rem;
    min-inline-size: 0;
  }

  .dt-select {
    min-block-size: 40px;
    padding: 0.35rem 1.85rem 0.35rem 0.55rem;
    font-size: 0.9rem;
    background-position: right 0.45rem center;
    background-size: 0.95rem 0.95rem;
  }

  .dt-quick {
    gap: 0.35rem;
  }

  .dt-quick-chip {
    min-block-size: 32px;
    padding: 0.25rem 0.65rem;
    font-size: 0.82rem;
  }

  .dt-grid {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 0.22rem;
  }

  .dt-weekday {
    text-align: center;
    font-size: 0.76rem;
    font-weight: 700;
    color: var(--text-muted);
    padding: 0.2rem 0;
  }

  .dt-blank {
    display: block;
  }

  .dt-day {
    display: flex;
    align-items: center;
    justify-content: center;
    min-inline-size: 0;
    min-block-size: 38px;
    padding: 0.2rem;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text);
    font-size: 0.9rem;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    touch-action: manipulation;
  }

  .dt-day.today {
    border-color: var(--brand);
    color: var(--brand);
    font-weight: 700;
  }

  .dt-day.selected {
    background: var(--brand);
    border-color: var(--brand);
    color: var(--brand-contrast);
    font-weight: 700;
  }

  .dt-time-box {
    background: var(--surface-alt);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.6rem 0.7rem;
  }

  .dt-time-label {
    font-size: 0.86rem;
    font-weight: 600;
  }

  .dt-time-selects {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
    align-items: center;
    gap: 0.4rem;
  }

  .dt-colon {
    font-weight: 700;
    color: var(--text-muted);
  }

  .dt-actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    margin-top: 0.15rem;
  }

  .dt-actions-right {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-inline-start: auto;
  }
</style>
