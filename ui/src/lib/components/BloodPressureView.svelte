<script lang="ts">
  import { api } from '../api';
  import {
    bpCategoryLabel,
    bpCategoryTone,
    dayPeriodLabel,
    formatDateTimePl,
    nowLocalInput,
    suggestDayPeriod,
  } from '../format';
  import {
    BP_SYMPTOM_PRESETS,
    type AppSettings,
    type Arm,
    type BloodPressureEntry,
    type DayPeriod,
    type MedicationRelation,
    type Posture,
  } from '../types';
  import BpChart from './BpChart.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';

  interface Props {
    entries: BloodPressureEntry[];
    settings: AppSettings;
    onChanged: (message: string) => Promise<void>;
  }

  let { entries, settings, onChanged }: Props = $props();

  let measuredAt = $state(nowLocalInput());
  let systolic = $state('');
  let diastolic = $state('');
  let pulse = $state('');
  let showSecondReading = $state(false);
  let systolic2 = $state('');
  let diastolic2 = $state('');
  let pulse2 = $state('');
  let dayPeriod = $state<DayPeriod>(suggestDayPeriod(nowLocalInput()));
  let arm = $state<Arm>('left');
  let posture = $state<Posture>('sitting');
  let medRelation = $state<MedicationRelation>('before_meds');
  let arrhythmiaDetected = $state(false);
  let symptoms = $state<string[]>([]);
  let notes = $state('');

  let saving = $state(false);
  let errorMsg = $state('');
  let deleteTarget = $state<BloodPressureEntry | null>(null);

  $effect(() => {
    arm = settings.default_arm;
    posture = settings.default_posture;
  });

  const liveAvg = $derived.by(() => {
    const s1 = Number.parseInt(systolic, 10);
    const d1 = Number.parseInt(diastolic, 10);
    const s2 = Number.parseInt(systolic2, 10);
    const d2 = Number.parseInt(diastolic2, 10);
    if (showSecondReading && s1 > 0 && d1 > 0 && s2 > 0 && d2 > 0) {
      return {
        sys: Math.round((s1 + s2) / 2),
        dia: Math.round((d1 + d2) / 2),
      };
    }
    return null;
  });

  function toggleSymptom(sym: string) {
    symptoms = symptoms.includes(sym) ? symptoms.filter((s) => s !== sym) : [...symptoms, sym];
  }

  function handleDateChange(val: string) {
    measuredAt = val;
    dayPeriod = suggestDayPeriod(val);
  }

  function resetForm() {
    const now = nowLocalInput();
    measuredAt = now;
    dayPeriod = suggestDayPeriod(now);
    systolic = '';
    diastolic = '';
    pulse = '';
    showSecondReading = false;
    systolic2 = '';
    diastolic2 = '';
    pulse2 = '';
    arrhythmiaDetected = false;
    symptoms = [];
    notes = '';
    errorMsg = '';
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    errorMsg = '';
    const s1 = Number.parseInt(systolic, 10);
    const d1 = Number.parseInt(diastolic, 10);
    const p1 = pulse.trim() ? Number.parseInt(pulse, 10) : null;

    if (Number.isNaN(s1) || Number.isNaN(d1)) {
      errorMsg = 'Podaj poprawne wartości ciśnienia skurczowego (SYS) i rozkurczowego (DIA).';
      return;
    }

    const s2 = showSecondReading && systolic2.trim() ? Number.parseInt(systolic2, 10) : null;
    const d2 = showSecondReading && diastolic2.trim() ? Number.parseInt(diastolic2, 10) : null;
    const p2 = showSecondReading && pulse2.trim() ? Number.parseInt(pulse2, 10) : null;

    saving = true;
    try {
      await api.createBloodPressure({
        measured_at: measuredAt,
        systolic: s1,
        diastolic: d1,
        pulse: p1,
        systolic_2: s2,
        diastolic_2: d2,
        pulse_2: p2,
        day_period: dayPeriod,
        arm,
        posture,
        medication_relation: medRelation,
        arrhythmia_detected: arrhythmiaDetected,
        symptoms,
        notes,
      });
      resetForm();
      await onChanged('Zapisano pomiar ciśnienia.');
    } catch (err) {
      errorMsg = String(err);
    } finally {
      saving = false;
    }
  }

  async function confirmDelete() {
    if (!deleteTarget) return;
    const id = deleteTarget.id;
    deleteTarget = null;
    await api.deleteBloodPressure(id);
    await onChanged('Usunięto pomiar ciśnienia.');
  }
</script>

<div class="stack">
  <form class="card stack" onsubmit={handleSubmit} aria-labelledby="bp-form-heading">
    <div class="row-between">
      <h2 id="bp-form-heading" class="section-title">Nowy pomiar ciśnienia</h2>
      <span class="muted">PTNT / ESC</span>
    </div>

    <div class="grid-3">
      <div class="field">
        <label for="bp-sys">SYS (górne) *</label>
        <input
          id="bp-sys"
          name="systolic"
          type="text"
          inputmode="numeric"
          pattern="[0-9]+"
          enterkeyhint="next"
          placeholder="120"
          required
          bind:value={systolic}
          oninput={() => (errorMsg = '')}
        />
      </div>
      <div class="field">
        <label for="bp-dia">DIA (dolne) *</label>
        <input
          id="bp-dia"
          name="diastolic"
          type="text"
          inputmode="numeric"
          pattern="[0-9]+"
          enterkeyhint="next"
          placeholder="80"
          required
          bind:value={diastolic}
          oninput={() => (errorMsg = '')}
        />
      </div>
      <div class="field">
        <label for="bp-hr">Puls</label>
        <input
          id="bp-hr"
          name="pulse"
          type="text"
          inputmode="numeric"
          pattern="[0-9]*"
          enterkeyhint="done"
          placeholder="70"
          bind:value={pulse}
        />
      </div>
    </div>

    <label class="check-row">
      <input type="checkbox" bind:checked={showSecondReading} />
      <span>Dodaj 2. pomiar w serii (odstęp 1–2 min, wylicza średnią)</span>
    </label>

    {#if showSecondReading}
      <fieldset class="stack-sm">
        <legend>2. pomiar w serii</legend>
        <div class="grid-3">
          <div class="field">
            <label for="bp-sys2">SYS 2</label>
            <input
              id="bp-sys2"
              type="text"
              inputmode="numeric"
              pattern="[0-9]*"
              placeholder="118"
              bind:value={systolic2}
            />
          </div>
          <div class="field">
            <label for="bp-dia2">DIA 2</label>
            <input
              id="bp-dia2"
              type="text"
              inputmode="numeric"
              pattern="[0-9]*"
              placeholder="78"
              bind:value={diastolic2}
            />
          </div>
          <div class="field">
            <label for="bp-hr2">Puls 2</label>
            <input
              id="bp-hr2"
              type="text"
              inputmode="numeric"
              pattern="[0-9]*"
              placeholder="68"
              bind:value={pulse2}
            />
          </div>
        </div>
        {#if liveAvg}
          <p class="muted">Średnia serii: <strong>{liveAvg.sys}/{liveAvg.dia} mmHg</strong></p>
        {/if}
      </fieldset>
    {/if}

    <div class="grid-2">
      <div class="field">
        <label for="bp-dt">Data i godzina</label>
        <input
          id="bp-dt"
          type="datetime-local"
          value={measuredAt}
          oninput={(e) => handleDateChange(e.currentTarget.value)}
          required
        />
      </div>
      <div class="field">
        <label for="bp-period">Pora dnia</label>
        <select id="bp-period" bind:value={dayPeriod}>
          <option value="morning">Rano</option>
          <option value="afternoon">Popołudnie</option>
          <option value="evening">Wieczór</option>
          <option value="night">Noc</option>
        </select>
      </div>
    </div>

    <details class="panel">
      <summary>Kontekst pomiaru, objawy i notatki</summary>
      <div class="stack">
        <fieldset>
          <legend>Relacja do leków</legend>
          <div class="radio-group">
            <label class="radio-pill">
              <input type="radio" name="med_rel" value="before_meds" bind:group={medRelation} />
              <span>Przed lekami</span>
            </label>
            <label class="radio-pill">
              <input type="radio" name="med_rel" value="after_meds" bind:group={medRelation} />
              <span>Po lekach</span>
            </label>
            <label class="radio-pill">
              <input type="radio" name="med_rel" value="not_applicable" bind:group={medRelation} />
              <span>Nie dotyczy</span>
            </label>
          </div>
        </fieldset>

        <div class="grid-2">
          <div class="field">
            <label for="bp-arm">Ramię</label>
            <select id="bp-arm" bind:value={arm}>
              <option value="left">Lewe</option>
              <option value="right">Prawe</option>
            </select>
          </div>
          <div class="field">
            <label for="bp-posture">Pozycja</label>
            <select id="bp-posture" bind:value={posture}>
              <option value="sitting">Siedząca</option>
              <option value="lying">Leżąca</option>
              <option value="standing">Stojąca</option>
            </select>
          </div>
        </div>

        <label class="check-row">
          <input type="checkbox" bind:checked={arrhythmiaDetected} />
          <span>Aparat wykrył nieregularny puls / arytmię</span>
        </label>

        <fieldset>
          <legend>Objawy / czynniki</legend>
          <div class="chip-group">
            {#each BP_SYMPTOM_PRESETS as sym}
              <button
                type="button"
                class="chip"
                aria-pressed={symptoms.includes(sym)}
                onclick={() => toggleSymptom(sym)}
              >
                {sym}
              </button>
            {/each}
          </div>
        </fieldset>

        <div class="field">
          <label for="bp-notes">Notatka</label>
          <textarea
            id="bp-notes"
            placeholder="Np. po 5 min odpoczynku, przed śniadaniem..."
            bind:value={notes}
          ></textarea>
        </div>
      </div>
    </details>

    {#if errorMsg}
      <p class="error-text" role="alert">{errorMsg}</p>
    {/if}

    <button type="submit" class="btn btn-primary btn-block" disabled={saving}>
      {saving ? 'Zapisywanie…' : 'Zapisz pomiar'}
    </button>
  </form>

  <BpChart {entries} />

  <section class="stack-sm" aria-label="Historia pomiarów ciśnienia">
    <h2 class="section-title">Historia pomiarów ({entries.length})</h2>
    {#if entries.length === 0}
      <div class="card">
        <p class="muted">Brak pomiarów. Dodaj pierwszy wynik powyżej.</p>
      </div>
    {:else}
      {#each entries as entry (entry.id)}
        <article class="card stack-sm">
          <div class="row-between">
            <div>
              <span class="kpi-value">{entry.avg_systolic}/{entry.avg_diastolic}</span>
              <span class="muted"> mmHg</span>
              {#if entry.avg_pulse}
                <span class="muted"> · {entry.avg_pulse} ud./min</span>
              {/if}
            </div>
            <span class={`badge badge-${bpCategoryTone(entry.category)}`}>
              {bpCategoryLabel(entry.category)}
            </span>
          </div>

          <div class="row-between muted">
            <span>{formatDateTimePl(entry.measured_at)} · {dayPeriodLabel(entry.day_period)}</span>
            <button
              type="button"
              class="btn btn-ghost"
              onclick={() => (deleteTarget = entry)}
              aria-label={`Usuń pomiar z ${formatDateTimePl(entry.measured_at)}`}
            >
              Usuń
            </button>
          </div>

          {#if entry.systolic_2 && entry.diastolic_2}
            <p class="muted" style="font-size: 0.82rem">
              Seria: {entry.systolic}/{entry.diastolic} oraz {entry.systolic_2}/{entry.diastolic_2}
            </p>
          {/if}

          <div class="row">
            {#if entry.arrhythmia_detected}
              <span class="badge badge-danger">Arytmia</span>
            {/if}
            {#each entry.symptoms as sym}
              <span class="badge badge-neutral">{sym}</span>
            {/each}
          </div>

          {#if entry.notes}
            <p class="muted">{entry.notes}</p>
          {/if}
        </article>
      {/each}
    {/if}
  </section>
</div>

<ConfirmDialog
  open={deleteTarget !== null}
  title="Usunąć pomiar ciśnienia?"
  message={deleteTarget
    ? `Pomiar ${deleteTarget.avg_systolic}/${deleteTarget.avg_diastolic} mmHg z ${formatDateTimePl(deleteTarget.measured_at)} zostanie trwale usunięty.`
    : ''}
  onConfirm={confirmDelete}
  onCancel={() => (deleteTarget = null)}
/>
