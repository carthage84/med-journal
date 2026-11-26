<script lang="ts">
  import { api } from '../api';
  import {
    consciousnessLabel,
    formatDateTimePl,
    formatDuration,
    nowLocalInput,
    reporterLabel,
  } from '../format';
  import {
    AURA_PRESETS,
    POST_ICTAL_PRESETS,
    SEIZURE_TYPE_PRESETS,
    TRIGGER_PRESETS,
    type ConsciousnessState,
    type Reporter,
    type SeizureEntry,
    type StopwatchCapture,
  } from '../types';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import SeizureTimer from './SeizureTimer.svelte';

  interface Props {
    entries: SeizureEntry[];
    pendingStopwatch: StopwatchCapture | null;
    onConsumeStopwatch: () => void;
    onChanged: (message: string) => Promise<void>;
  }

  let { entries, pendingStopwatch, onConsumeStopwatch, onChanged }: Props = $props();

  let occurredAt = $state(nowLocalInput());
  let durationMin = $state('');
  let durationSec = $state('');
  let usedStopwatch = $state(false);
  let consciousness = $state<ConsciousnessState>('unknown');
  let seizureTypes = $state<string[]>([]);
  let auraPresent = $state(false);
  let auraSymptoms = $state<string[]>([]);
  let triggers = $state<string[]>([]);
  let postIctal = $state<string[]>([]);
  let recoveryMinutes = $state('');
  let injuryOccurred = $state(false);
  let injuryDetails = $state('');
  let rescueMedGiven = $state(false);
  let rescueMedDetails = $state('');
  let emergencyCalled = $state(false);
  let reporter = $state<Reporter>('patient');
  let notes = $state('');

  let saving = $state(false);
  let errorMsg = $state('');
  let deleteTarget = $state<SeizureEntry | null>(null);

  function applyStopwatch(capture: StopwatchCapture) {
    occurredAt = capture.occurredAt;
    const mins = Math.floor(capture.durationSeconds / 60);
    const secs = capture.durationSeconds % 60;
    durationMin = mins > 0 ? String(mins) : '';
    durationSec = String(secs);
    usedStopwatch = true;
    reporter = 'witness';
  }

  $effect(() => {
    if (pendingStopwatch) {
      applyStopwatch(pendingStopwatch);
      onConsumeStopwatch();
    }
  });

  function toggleItem(list: string[], value: string): string[] {
    return list.includes(value) ? list.filter((v) => v !== value) : [...list, value];
  }

  function resetForm() {
    occurredAt = nowLocalInput();
    durationMin = '';
    durationSec = '';
    usedStopwatch = false;
    consciousness = 'unknown';
    seizureTypes = [];
    auraPresent = false;
    auraSymptoms = [];
    triggers = [];
    postIctal = [];
    recoveryMinutes = '';
    injuryOccurred = false;
    injuryDetails = '';
    rescueMedGiven = false;
    rescueMedDetails = '';
    emergencyCalled = false;
    reporter = 'patient';
    notes = '';
    errorMsg = '';
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    errorMsg = '';

    const m = durationMin.trim() ? Number.parseInt(durationMin, 10) : 0;
    const s = durationSec.trim() ? Number.parseInt(durationSec, 10) : 0;
    if (Number.isNaN(m) || Number.isNaN(s) || m < 0 || s < 0) {
      errorMsg = 'Podaj poprawny czas trwania (minuty i sekundy).';
      return;
    }
    const totalSeconds =
      durationMin.trim() || durationSec.trim() ? m * 60 + s : null;
    const recMins = recoveryMinutes.trim() ? Number.parseInt(recoveryMinutes, 10) : null;

    saving = true;
    try {
      await api.createSeizure({
        occurred_at: occurredAt,
        duration_seconds: totalSeconds,
        used_stopwatch: usedStopwatch,
        consciousness,
        seizure_types: seizureTypes,
        aura_present: auraPresent || auraSymptoms.length > 0,
        aura_symptoms: auraSymptoms,
        triggers,
        post_ictal_symptoms: postIctal,
        recovery_minutes: recMins !== null && !Number.isNaN(recMins) ? recMins : null,
        injury_occurred: injuryOccurred || injuryDetails.trim().length > 0,
        injury_details: injuryDetails,
        rescue_med_given: rescueMedGiven || rescueMedDetails.trim().length > 0,
        rescue_med_details: rescueMedDetails,
        emergency_called: emergencyCalled,
        reporter,
        notes,
      });
      resetForm();
      await onChanged('Zapisano wpis napadu.');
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
    await api.deleteSeizure(id);
    await onChanged('Usunięto wpis napadu.');
  }
</script>

<div class="stack">
  <SeizureTimer onFinish={applyStopwatch} />

  <form class="card stack" onsubmit={handleSubmit} aria-labelledby="sz-form-heading">
    <div class="row-between">
      <h2 id="sz-form-heading" class="section-title">Rejestr napadu (ILAE)</h2>
      {#if usedStopwatch}
        <span class="badge badge-info">Czas ze stopera</span>
      {/if}
    </div>

    <div class="field">
      <label for="sz-dt">Data i godzina rozpoczęcia *</label>
      <input id="sz-dt" type="datetime-local" required bind:value={occurredAt} />
    </div>

    <div class="grid-2">
      <div class="field">
        <label for="sz-min">Czas trwania — minuty</label>
        <input
          id="sz-min"
          type="text"
          inputmode="numeric"
          pattern="[0-9]*"
          placeholder="0"
          bind:value={durationMin}
        />
      </div>
      <div class="field">
        <label for="sz-sec">Sekundy</label>
        <input
          id="sz-sec"
          type="text"
          inputmode="numeric"
          pattern="[0-9]*"
          placeholder="45"
          bind:value={durationSec}
        />
      </div>
    </div>

    <fieldset>
      <legend>Stan świadomości podczas napadu</legend>
      <div class="radio-group">
        <label class="radio-pill">
          <input type="radio" name="consciousness" value="preserved" bind:group={consciousness} />
          <span>Zachowana</span>
        </label>
        <label class="radio-pill">
          <input type="radio" name="consciousness" value="impaired" bind:group={consciousness} />
          <span>Zaburzona</span>
        </label>
        <label class="radio-pill">
          <input type="radio" name="consciousness" value="lost" bind:group={consciousness} />
          <span>Utrata przytomności</span>
        </label>
        <label class="radio-pill">
          <input type="radio" name="consciousness" value="unknown" bind:group={consciousness} />
          <span>Nieznana</span>
        </label>
      </div>
    </fieldset>

    <fieldset>
      <legend>Przebieg i objawy napadu</legend>
      <div class="chip-group">
        {#each SEIZURE_TYPE_PRESETS as item}
          <button
            type="button"
            class="chip"
            aria-pressed={seizureTypes.includes(item)}
            onclick={() => (seizureTypes = toggleItem(seizureTypes, item))}
          >
            {item}
          </button>
        {/each}
      </div>
    </fieldset>

    <details class="panel">
      <summary>Aura i możliwe wyzwalacze</summary>
      <div class="stack">
        <label class="check-row">
          <input type="checkbox" bind:checked={auraPresent} />
          <span>Wystąpiła aura (objawy zwiastunowe przed napadem)</span>
        </label>

        <fieldset>
          <legend>Objawy aury</legend>
          <div class="chip-group">
            {#each AURA_PRESETS as item}
              <button
                type="button"
                class="chip"
                aria-pressed={auraSymptoms.includes(item)}
                onclick={() => {
                  auraSymptoms = toggleItem(auraSymptoms, item);
                  if (auraSymptoms.length > 0) auraPresent = true;
                }}
              >
                {item}
              </button>
            {/each}
          </div>
        </fieldset>

        <fieldset>
          <legend>Możliwe wyzwalacze (triggers)</legend>
          <div class="chip-group">
            {#each TRIGGER_PRESETS as item}
              <button
                type="button"
                class="chip"
                aria-pressed={triggers.includes(item)}
                onclick={() => (triggers = toggleItem(triggers, item))}
              >
                {item}
              </button>
            {/each}
          </div>
        </fieldset>
      </div>
    </details>

    <details class="panel">
      <summary>Stan po napadzie, bezpieczeństwo i opis świadka</summary>
      <div class="stack">
        <fieldset>
          <legend>Okres ponapadowy (post-ictal)</legend>
          <div class="chip-group">
            {#each POST_ICTAL_PRESETS as item}
              <button
                type="button"
                class="chip"
                aria-pressed={postIctal.includes(item)}
                onclick={() => (postIctal = toggleItem(postIctal, item))}
              >
                {item}
              </button>
            {/each}
          </div>
        </fieldset>

        <div class="field">
          <label for="sz-rec">Czas powrotu do pełnej sprawności (minuty)</label>
          <input
            id="sz-rec"
            type="text"
            inputmode="numeric"
            pattern="[0-9]*"
            placeholder="np. 20"
            bind:value={recoveryMinutes}
          />
        </div>

        <label class="check-row">
          <input type="checkbox" bind:checked={injuryOccurred} />
          <span>Doszło do upadku lub urazu</span>
        </label>
        {#if injuryOccurred}
          <div class="field">
            <label for="sz-injury">Opis urazu</label>
            <input id="sz-injury" type="text" placeholder="np. stłuczenie łokcia" bind:value={injuryDetails} />
          </div>
        {/if}

        <label class="check-row">
          <input type="checkbox" bind:checked={rescueMedGiven} />
          <span>Podano lek doraźny (ratunkowy)</span>
        </label>
        {#if rescueMedGiven}
          <div class="field">
            <label for="sz-rescue">Jaki lek i dawka?</label>
            <input id="sz-rescue" type="text" placeholder="np. midazolam 10 mg" bind:value={rescueMedDetails} />
          </div>
        {/if}

        <label class="check-row">
          <input type="checkbox" bind:checked={emergencyCalled} />
          <span>Wezwano pogotowie ratunkowe</span>
        </label>

        <fieldset>
          <legend>Kto obserwował / opisał napad?</legend>
          <div class="radio-group">
            <label class="radio-pill">
              <input type="radio" name="reporter" value="patient" bind:group={reporter} />
              <span>Pacjent</span>
            </label>
            <label class="radio-pill">
              <input type="radio" name="reporter" value="witness" bind:group={reporter} />
              <span>Świadek</span>
            </label>
            <label class="radio-pill">
              <input type="radio" name="reporter" value="both" bind:group={reporter} />
              <span>Pacjent i świadek</span>
            </label>
          </div>
        </fieldset>

        <div class="field">
          <label for="sz-notes">Dodatkowe notatki</label>
          <textarea
            id="sz-notes"
            placeholder="Co działo się tuż przed lub w trakcie napadu..."
            bind:value={notes}
          ></textarea>
        </div>
      </div>
    </details>

    {#if errorMsg}
      <p class="error-text" role="alert">{errorMsg}</p>
    {/if}

    <button type="submit" class="btn btn-primary btn-block" disabled={saving}>
      {saving ? 'Zapisywanie…' : 'Zapisz wpis napadu'}
    </button>
  </form>

  <section class="stack-sm" aria-label="Historia napadów">
    <h2 class="section-title">Historia napadów ({entries.length})</h2>
    {#if entries.length === 0}
      <div class="card">
        <p class="muted">Brak zarejestrowanych napadów.</p>
      </div>
    {:else}
      {#each entries as entry (entry.id)}
        <article class="card stack-sm">
          <div class="row-between">
            <strong>{formatDateTimePl(entry.occurred_at)}</strong>
            <div class="row">
              <span class="badge badge-danger">{formatDuration(entry.duration_seconds)}</span>
              {#if entry.used_stopwatch}
                <span class="badge badge-info">Stoper</span>
              {/if}
            </div>
          </div>

          <div class="row-between muted">
            <span>
              Świadomość: {consciousnessLabel(entry.consciousness)} · Opis: {reporterLabel(entry.reporter)}
            </span>
            <button
              type="button"
              class="btn btn-ghost"
              onclick={() => (deleteTarget = entry)}
              aria-label={`Usuń wpis napadu z ${formatDateTimePl(entry.occurred_at)}`}
            >
              Usuń
            </button>
          </div>

          {#if entry.seizure_types.length > 0}
            <div class="row">
              {#each entry.seizure_types as t}
                <span class="badge badge-neutral">{t}</span>
              {/each}
            </div>
          {/if}

          {#if entry.aura_present}
            <p class="muted">
              <strong>Aura:</strong>
              {entry.aura_symptoms.length > 0 ? entry.aura_symptoms.join(', ') : 'wystąpiła'}
            </p>
          {/if}

          {#if entry.triggers.length > 0}
            <p class="muted"><strong>Wyzwalacze:</strong> {entry.triggers.join(', ')}</p>
          {/if}

          {#if entry.post_ictal_symptoms.length > 0 || entry.recovery_minutes !== null}
            <p class="muted">
              <strong>Po napadzie:</strong>
              {[
                entry.post_ictal_symptoms.join(', '),
                entry.recovery_minutes !== null ? `powrót: ${entry.recovery_minutes} min` : '',
              ]
                .filter(Boolean)
                .join(' · ')}
            </p>
          {/if}

          {#if entry.injury_occurred || entry.rescue_med_given || entry.emergency_called}
            <div class="row">
              {#if entry.injury_occurred}
                <span class="badge badge-warn">
                  Uraz{entry.injury_details ? `: ${entry.injury_details}` : ''}
                </span>
              {/if}
              {#if entry.rescue_med_given}
                <span class="badge badge-warn">
                  Lek doraźny{entry.rescue_med_details ? `: ${entry.rescue_med_details}` : ''}
                </span>
              {/if}
              {#if entry.emergency_called}
                <span class="badge badge-danger">Pogotowie</span>
              {/if}
            </div>
          {/if}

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
  title="Usunąć wpis napadu?"
  message={deleteTarget
    ? `Wpis z ${formatDateTimePl(deleteTarget.occurred_at)} zostanie trwale usunięty.`
    : ''}
  onConfirm={confirmDelete}
  onCancel={() => (deleteTarget = null)}
/>
