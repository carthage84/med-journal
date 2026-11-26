<script lang="ts">
  import { api } from '../api';
  import { cyclePhaseLabel, formatDatePl, sleepQualityLabel, todayIso } from '../format';
  import {
    SIDE_EFFECT_PRESETS,
    type AppSettings,
    type CyclePhase,
    type DailyLogEntry,
    type SleepQuality,
  } from '../types';

  interface Props {
    logs: DailyLogEntry[];
    settings: AppSettings;
    onChanged: (message: string) => Promise<void>;
  }

  let { logs, settings, onChanged }: Props = $props();

  let selectedDate = $state(todayIso());
  let medsTaken = $state(true);
  let missedMedsNote = $state('');
  let sleepHours = $state('');
  let sleepQuality = $state<SleepQuality | ''>('');
  let stressLevel = $state<number | null>(null);
  let sideEffects = $state<string[]>([]);
  let cyclePhase = $state<CyclePhase>('none');
  let notes = $state('');
  let saving = $state(false);
  let errorMsg = $state('');

  function loadDateIntoForm(date: string) {
    const existing = logs.find((l) => l.date === date);
    if (existing) {
      medsTaken = existing.meds_taken;
      missedMedsNote = existing.missed_meds_note;
      sleepHours = existing.sleep_hours !== null ? String(existing.sleep_hours) : '';
      sleepQuality = existing.sleep_quality ?? '';
      stressLevel = existing.stress_level;
      sideEffects = [...existing.side_effects];
      cyclePhase = existing.cycle_phase ?? 'none';
      notes = existing.notes;
    } else {
      medsTaken = true;
      missedMedsNote = '';
      sleepHours = '';
      sleepQuality = '';
      stressLevel = null;
      sideEffects = [];
      cyclePhase = 'none';
      notes = '';
    }
    errorMsg = '';
  }

  $effect(() => {
    loadDateIntoForm(selectedDate);
  });

  function toggleSideEffect(effect: string) {
    sideEffects = sideEffects.includes(effect)
      ? sideEffects.filter((e) => e !== effect)
      : [...sideEffects, effect];
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    errorMsg = '';
    const parsedSleep = sleepHours.trim()
      ? Number.parseFloat(sleepHours.replace(',', '.'))
      : null;
    if (parsedSleep !== null && (Number.isNaN(parsedSleep) || parsedSleep < 0 || parsedSleep > 24)) {
      errorMsg = 'Podaj liczbę godzin snu z zakresu 0–24.';
      return;
    }

    saving = true;
    try {
      await api.upsertDailyLog({
        date: selectedDate,
        meds_taken: medsTaken,
        missed_meds_note: medsTaken ? '' : missedMedsNote,
        sleep_hours: parsedSleep,
        sleep_quality: sleepQuality === '' ? null : sleepQuality,
        stress_level: stressLevel,
        side_effects: sideEffects,
        cycle_phase: settings.show_cycle_tracking ? cyclePhase : null,
        notes,
      });
      await onChanged(`Zapisano dziennik na dzień ${formatDatePl(selectedDate)}.`);
    } catch (err) {
      errorMsg = String(err);
    } finally {
      saving = false;
    }
  }
</script>

<div class="stack">
  <form class="card stack" onsubmit={handleSubmit} aria-labelledby="daily-form-heading">
    <div class="row-between">
      <h2 id="daily-form-heading" class="section-title">Dziennik codzienny</h2>
      <span class="muted">Leki · Sen · Skutki uboczne</span>
    </div>

    <div class="field">
      <label for="dl-date">Data wpisu</label>
      <input id="dl-date" type="date" bind:value={selectedDate} required />
    </div>

    <label class="check-row">
      <input type="checkbox" bind:checked={medsTaken} />
      <span>Wszystkie zaplanowane leki zostały przyjęte o czasie</span>
    </label>

    {#if !medsTaken}
      <div class="field">
        <label for="dl-missed">Którą dawkę pominięto lub opóźniono?</label>
        <input
          id="dl-missed"
          type="text"
          placeholder="np. wieczorna dawka opóźniona o 2 h"
          bind:value={missedMedsNote}
        />
      </div>
    {/if}

    <div class="grid-2">
      <div class="field">
        <label for="dl-sleep-h">Sen (godziny)</label>
        <input
          id="dl-sleep-h"
          type="text"
          inputmode="decimal"
          placeholder="np. 7.5"
          bind:value={sleepHours}
        />
      </div>
      <div class="field">
        <label for="dl-sleep-q">Jakość snu</label>
        <select id="dl-sleep-q" bind:value={sleepQuality}>
          <option value="">Nie podano</option>
          <option value="poor">Zła</option>
          <option value="fair">Średnia</option>
          <option value="good">Dobra</option>
          <option value="very_good">Bardzo dobra</option>
        </select>
      </div>
    </div>

    <fieldset>
      <legend>Poziom stresu (1 = niski, 5 = bardzo wysoki)</legend>
      <div class="chip-group">
        {#each [1, 2, 3, 4, 5] as lvl}
          <button
            type="button"
            class="chip"
            aria-pressed={stressLevel === lvl}
            onclick={() => (stressLevel = stressLevel === lvl ? null : lvl)}
          >
            {lvl}
          </button>
        {/each}
      </div>
    </fieldset>

    <fieldset>
      <legend>Działania niepożądane leków / samopoczucie</legend>
      <div class="chip-group">
        {#each SIDE_EFFECT_PRESETS as effect}
          <button
            type="button"
            class="chip"
            aria-pressed={sideEffects.includes(effect)}
            onclick={() => toggleSideEffect(effect)}
          >
            {effect}
          </button>
        {/each}
      </div>
    </fieldset>

    {#if settings.show_cycle_tracking}
      <div class="field">
        <label for="dl-cycle">Faza cyklu menstruacyjnego (opcjonalnie)</label>
        <select id="dl-cycle" bind:value={cyclePhase}>
          <option value="none">Nie dotyczy / nie zaznaczono</option>
          <option value="menstruation">Miesiączka</option>
          <option value="follicular">Faza folikularna</option>
          <option value="ovulation">Owulacja</option>
          <option value="luteal">Faza lutealna</option>
        </select>
      </div>
    {/if}

    <div class="field">
      <label for="dl-notes">Notatka dnia</label>
      <textarea
        id="dl-notes"
        placeholder="Infekcja, gorączka, podróż, zmiana rytmu dnia..."
        bind:value={notes}
      ></textarea>
    </div>

    {#if errorMsg}
      <p class="error-text" role="alert">{errorMsg}</p>
    {/if}

    <button type="submit" class="btn btn-primary btn-block" disabled={saving}>
      {saving ? 'Zapisywanie…' : 'Zapisz wpis dzienny'}
    </button>
  </form>

  <section class="stack-sm" aria-label="Ostatnie wpisy dzienne">
    <h2 class="section-title">Ostatnie wpisy ({logs.length})</h2>
    {#if logs.length === 0}
      <div class="card">
        <p class="muted">Brak zapisanych dni.</p>
      </div>
    {:else}
      {#each logs.slice(0, 14) as log (log.date)}
        <article class="card stack-sm">
          <div class="row-between">
            <strong>{formatDatePl(log.date)}</strong>
            <button
              type="button"
              class="btn btn-ghost"
              onclick={() => (selectedDate = log.date)}
            >
              Edytuj
            </button>
          </div>
          <div class="row">
            <span class={`badge ${log.meds_taken ? 'badge-ok' : 'badge-danger'}`}>
              {log.meds_taken ? 'Leki przyjęte' : 'Pominięte leki'}
            </span>
            {#if log.sleep_hours !== null || log.sleep_quality}
              <span class="badge badge-neutral">
                Sen: {log.sleep_hours !== null ? `${log.sleep_hours} h` : ''}
                {log.sleep_quality ? ` (${sleepQualityLabel(log.sleep_quality)})` : ''}
              </span>
            {/if}
            {#if log.stress_level !== null}
              <span class="badge badge-neutral">Stres {log.stress_level}/5</span>
            {/if}
            {#if log.cycle_phase && log.cycle_phase !== 'none'}
              <span class="badge badge-info">{cyclePhaseLabel(log.cycle_phase)}</span>
            {/if}
          </div>
          {#if log.side_effects.length > 0}
            <p class="muted">Skutki uboczne: {log.side_effects.join(', ')}</p>
          {/if}
          {#if log.notes}
            <p class="muted">{log.notes}</p>
          {/if}
        </article>
      {/each}
    {/if}
  </section>
</div>
