<script lang="ts">
  import { api } from '../api';
  import {
    bpCategoryLabel,
    bpCategoryTone,
    dayPeriodLabel,
    formatDateTime,
    nowLocalInput,
    suggestDayPeriod,
  } from '../format';
  import { t, tagLabel } from '../i18n/index.svelte';
  import {
    BP_SYMPTOM_KEYS,
    type AppSettings,
    type Arm,
    type BloodPressureEntry,
    type DayPeriod,
    type MedicationRelation,
    type Posture,
  } from '../types';
  import BpChart from './BpChart.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import DateTimePicker from './DateTimePicker.svelte';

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
      errorMsg = t('bp.err_required');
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
      await onChanged(t('bp.saved_notice'));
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
    await onChanged(t('bp.deleted_notice'));
  }
</script>

<div class="stack">
  <form class="card stack" onsubmit={handleSubmit} aria-labelledby="bp-form-heading">
    <div class="row-between">
      <h2 id="bp-form-heading" class="section-title">{t('bp.form_title')}</h2>
      <span class="muted">{t('bp.guideline')}</span>
    </div>

    <div class="grid-3">
      <div class="field">
        <label for="bp-sys">{t('bp.sys_label')}</label>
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
        <label for="bp-dia">{t('bp.dia_label')}</label>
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
        <label for="bp-hr">{t('bp.hr_label')}</label>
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
      <span>{t('bp.second_reading_toggle')}</span>
    </label>

    {#if showSecondReading}
      <fieldset class="stack-sm">
        <legend>{t('bp.second_reading_legend')}</legend>
        <div class="grid-3">
          <div class="field">
            <label for="bp-sys2">{t('bp.sys2_label')}</label>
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
            <label for="bp-dia2">{t('bp.dia2_label')}</label>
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
            <label for="bp-hr2">{t('bp.hr2_label')}</label>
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
          <p class="muted">{t('bp.series_mean')} <strong>{liveAvg.sys}/{liveAvg.dia} mmHg</strong></p>
        {/if}
      </fieldset>
    {/if}

    <div class="grid-datetime-pair">
      <div class="field">
        <label for="bp-dt">{t('bp.datetime')}</label>
        <DateTimePicker
          id="bp-dt"
          mode="datetime"
          value={measuredAt}
          required
          onChange={handleDateChange}
        />
      </div>
      <div class="field">
        <label for="bp-period">{t('bp.day_period')}</label>
        <select id="bp-period" bind:value={dayPeriod}>
          <option value="morning">{t('bp.period.morning')}</option>
          <option value="afternoon">{t('bp.period.afternoon')}</option>
          <option value="evening">{t('bp.period.evening')}</option>
          <option value="night">{t('bp.period.night')}</option>
        </select>
      </div>
    </div>

    <details class="panel">
      <summary>{t('bp.context_summary')}</summary>
      <div class="stack">
        <fieldset>
          <legend>{t('bp.med_rel_legend')}</legend>
          <div class="radio-group">
            <label class="radio-pill">
              <input type="radio" name="med_rel" value="before_meds" bind:group={medRelation} />
              <span>{t('bp.med_rel.before_meds')}</span>
            </label>
            <label class="radio-pill">
              <input type="radio" name="med_rel" value="after_meds" bind:group={medRelation} />
              <span>{t('bp.med_rel.after_meds')}</span>
            </label>
            <label class="radio-pill">
              <input type="radio" name="med_rel" value="not_applicable" bind:group={medRelation} />
              <span>{t('bp.med_rel.not_applicable')}</span>
            </label>
          </div>
        </fieldset>

        <div class="grid-2">
          <div class="field">
            <label for="bp-arm">{t('bp.arm')}</label>
            <select id="bp-arm" bind:value={arm}>
              <option value="left">{t('bp.arm.left')}</option>
              <option value="right">{t('bp.arm.right')}</option>
            </select>
          </div>
          <div class="field">
            <label for="bp-posture">{t('bp.posture')}</label>
            <select id="bp-posture" bind:value={posture}>
              <option value="sitting">{t('bp.posture.sitting')}</option>
              <option value="lying">{t('bp.posture.lying')}</option>
              <option value="standing">{t('bp.posture.standing')}</option>
            </select>
          </div>
        </div>

        <label class="check-row">
          <input type="checkbox" bind:checked={arrhythmiaDetected} />
          <span>{t('bp.arrhythmia_check')}</span>
        </label>

        <fieldset>
          <legend>{t('bp.symptoms_legend')}</legend>
          <div class="chip-group">
            {#each BP_SYMPTOM_KEYS as symKey}
              <button
                type="button"
                class="chip"
                aria-pressed={symptoms.includes(symKey)}
                onclick={() => toggleSymptom(symKey)}
              >
                {tagLabel('bp', symKey)}
              </button>
            {/each}
          </div>
        </fieldset>

        <div class="field">
          <label for="bp-notes">{t('bp.notes')}</label>
          <textarea
            id="bp-notes"
            placeholder={t('bp.notes_placeholder')}
            bind:value={notes}
          ></textarea>
        </div>
      </div>
    </details>

    {#if errorMsg}
      <p class="error-text" role="alert">{errorMsg}</p>
    {/if}

    <button type="submit" class="btn btn-primary btn-block" disabled={saving}>
      {saving ? t('bp.saving') : t('bp.save_btn')}
    </button>
  </form>

  <BpChart {entries} />

  <section class="stack-sm" aria-label={t('bp.history_aria')}>
    <h2 class="section-title">{t('bp.history_title', { count: entries.length })}</h2>
    {#if entries.length === 0}
      <div class="card">
        <p class="muted">{t('bp.history_empty')}</p>
      </div>
    {:else}
      {#each entries as entry (entry.id)}
        <article class="card stack-sm">
          <div class="row-between">
            <div>
              <span class="kpi-value">{entry.avg_systolic}/{entry.avg_diastolic}</span>
              <span class="muted"> mmHg</span>
              {#if entry.avg_pulse}
                <span class="muted"> · {entry.avg_pulse} {t('bp.unit_hr')}</span>
              {/if}
            </div>
            <span class={`badge badge-${bpCategoryTone(entry.category)}`}>
              {bpCategoryLabel(entry.category)}
            </span>
          </div>

          <div class="row-between muted">
            <span>{formatDateTime(entry.measured_at)} · {dayPeriodLabel(entry.day_period)}</span>
            <button
              type="button"
              class="btn btn-ghost"
              onclick={() => (deleteTarget = entry)}
              aria-label={t('bp.delete_aria', { date: formatDateTime(entry.measured_at) })}
            >
              {t('dialog.delete')}
            </button>
          </div>

          {#if entry.systolic_2 && entry.diastolic_2}
            <p class="muted" style="font-size: 0.82rem">
              {t('bp.series_detail', {
                s1: entry.systolic,
                d1: entry.diastolic,
                s2: entry.systolic_2,
                d2: entry.diastolic_2,
              })}
            </p>
          {/if}

          <div class="row">
            {#if entry.arrhythmia_detected}
              <span class="badge badge-danger">{t('bp.arrhythmia_badge')}</span>
            {/if}
            {#each entry.symptoms as sym}
              <span class="badge badge-neutral">{tagLabel('bp', sym)}</span>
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
  title={t('bp.delete_title')}
  message={deleteTarget
    ? t('bp.delete_message', {
        sys: deleteTarget.avg_systolic,
        dia: deleteTarget.avg_diastolic,
        date: formatDateTime(deleteTarget.measured_at),
      })
    : ''}
  onConfirm={confirmDelete}
  onCancel={() => (deleteTarget = null)}
/>
