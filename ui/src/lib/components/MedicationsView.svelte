<script lang="ts">
  import { api } from '../api';
  import {
    formatDate,
    formatDateTime,
    formatTimeSeconds,
    medCategoryLabel,
    nowLocalIsoSeconds,
    todayIso,
  } from '../format';
  import { t } from '../i18n/index.svelte';
  import {
    checkNotificationPermission,
    compute12hPair,
    ensureNotificationPermission,
  } from '../reminders';
  import type {
    Medication,
    MedicationCategory,
    MedicationIntake,
    ScheduledDoseItem,
  } from '../types';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import TodayScheduleCard from './TodayScheduleCard.svelte';

  interface Props {
    medications: Medication[];
    todaySchedule: ScheduledDoseItem[];
    intakes: MedicationIntake[];
    nowHHMM: string;
    onTakeNow: (dose: ScheduledDoseItem) => Promise<void>;
    onSkip: (dose: ScheduledDoseItem) => Promise<void>;
    onUndoIntake: (intakeId: string) => Promise<void>;
    onChanged: (message: string) => Promise<void>;
  }

  let {
    medications,
    todaySchedule,
    intakes,
    nowHHMM,
    onTakeNow,
    onSkip,
    onUndoIntake,
    onChanged,
  }: Props = $props();

  let name = $state('');
  let dosage = $state('');
  let schedule = $state('');
  let category = $state<MedicationCategory>('epilepsy');
  let startedAt = $state('');
  let changedAt = $state('');
  let notes = $state('');
  let reminderEnabled = $state(true);
  let firstDoseTime = $state('08:00');
  let reminderTimes = $state<string[]>(['08:00', '20:00']);
  let customTimeInput = $state('14:00');

  let saving = $state(false);
  let errorMsg = $state('');
  let deleteTarget = $state<Medication | null>(null);
  let editingReminderMedId = $state<string | null>(null);
  let editReminderEnabled = $state(false);
  let editReminderTimes = $state<string[]>([]);
  let editFirstTime = $state('08:00');
  let editCustomTime = $state('14:00');

  let notifGranted = $state(true);

  const pair12h = $derived(compute12hPair(firstDoseTime));
  const editPair12h = $derived(compute12hPair(editFirstTime));

  $effect(() => {
    void checkNotificationPermission().then((ok) => {
      notifGranted = ok;
    });
  });

  function apply12hToNew() {
    reminderEnabled = true;
    reminderTimes = [...pair12h];
    if (!schedule.trim()) {
      schedule = `${pair12h[0]} & ${pair12h[1]} (12h)`;
    }
  }

  function addCustomTimeToNew() {
    if (!customTimeInput || reminderTimes.includes(customTimeInput)) return;
    reminderEnabled = true;
    reminderTimes = [...reminderTimes, customTimeInput].sort();
  }

  function removeNewTime(time: string) {
    reminderTimes = reminderTimes.filter((tItem) => tItem !== time);
  }

  async function requestOsNotifications() {
    const ok = await ensureNotificationPermission();
    notifGranted = ok;
    await onChanged(ok ? t('reminder.perm_granted') : t('reminder.perm_denied'));
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    errorMsg = '';
    if (!name.trim() || !dosage.trim()) {
      errorMsg = t('meds.err_required');
      return;
    }
    if (reminderEnabled && reminderTimes.length === 0) {
      errorMsg = t('reminder.times_empty');
      return;
    }
    saving = true;
    try {
      if (reminderEnabled) {
        const ok = await ensureNotificationPermission();
        notifGranted = ok;
      }
      await api.createMedication({
        name,
        dosage,
        schedule,
        category,
        active: true,
        started_at: startedAt.trim() || null,
        changed_at: changedAt.trim() || null,
        notes,
        reminder_enabled: reminderEnabled,
        reminder_times: reminderEnabled ? reminderTimes : [],
      });
      name = '';
      dosage = '';
      schedule = '';
      startedAt = '';
      changedAt = '';
      notes = '';
      reminderEnabled = true;
      reminderTimes = [...compute12hPair(firstDoseTime)];
      await onChanged(t('meds.added_notice'));
    } catch (err) {
      errorMsg = String(err);
    } finally {
      saving = false;
    }
  }

  function startEditReminders(med: Medication) {
    editingReminderMedId = med.id;
    editReminderEnabled = med.reminder_enabled;
    editReminderTimes = [...med.reminder_times];
    editFirstTime = med.reminder_times[0] ?? '08:00';
  }

  async function saveEditReminders(med: Medication) {
    if (editReminderEnabled && editReminderTimes.length === 0) return;
    if (editReminderEnabled) {
      notifGranted = await ensureNotificationPermission();
    }
    await api.updateMedication(med.id, {
      name: med.name,
      dosage: med.dosage,
      schedule: med.schedule,
      category: med.category,
      active: med.active,
      started_at: med.started_at,
      changed_at: med.changed_at,
      notes: med.notes,
      reminder_enabled: editReminderEnabled,
      reminder_times: editReminderEnabled ? editReminderTimes : [],
    });
    editingReminderMedId = null;
    await onChanged(t('settings.saved_notice'));
  }

  async function toggleActive(med: Medication) {
    await api.updateMedication(med.id, {
      name: med.name,
      dosage: med.dosage,
      schedule: med.schedule,
      category: med.category,
      active: !med.active,
      started_at: med.started_at,
      changed_at: med.changed_at,
      notes: med.notes,
      reminder_enabled: med.reminder_enabled,
      reminder_times: med.reminder_times,
    });
    await onChanged(med.active ? t('meds.stopped_notice') : t('meds.activated_notice'));
  }

  async function logAdHocDose(med: Medication) {
    const exactNow = nowLocalIsoSeconds();
    await api.recordMedicationIntake({
      medication_id: med.id,
      scheduled_date: todayIso(),
      scheduled_time: null,
      status: 'taken',
      taken_at: exactNow,
      notes: '',
    });
    await onChanged(
      t('reminder.taken_notice', {
        name: med.name,
        dosage: med.dosage,
        time: formatTimeSeconds(exactNow),
      }),
    );
  }

  async function confirmDelete() {
    if (!deleteTarget) return;
    const id = deleteTarget.id;
    deleteTarget = null;
    await api.deleteMedication(id);
    await onChanged(t('meds.deleted_notice'));
  }
</script>

<div class="stack">
  {#if !notifGranted}
    <div class="card perm-box stack-sm">
      <p class="muted">{t('reminder.perm_banner')}</p>
      <button type="button" class="btn btn-primary" onclick={requestOsNotifications}>
        {t('reminder.perm_btn')}
      </button>
    </div>
  {/if}

  <TodayScheduleCard
    schedule={todaySchedule}
    {nowHHMM}
    {onTakeNow}
    {onSkip}
    onUndo={onUndoIntake}
  />

  <form class="card stack" onsubmit={handleSubmit} aria-labelledby="med-form-heading">
    <h2 id="med-form-heading" class="section-title">{t('meds.form_title')}</h2>

    <div class="grid-2">
      <div class="field">
        <label for="med-name">{t('meds.name')}</label>
        <input
          id="med-name"
          type="text"
          required
          placeholder={t('meds.name_placeholder')}
          bind:value={name}
        />
      </div>
      <div class="field">
        <label for="med-dosage">{t('meds.dosage')}</label>
        <input
          id="med-dosage"
          type="text"
          required
          placeholder={t('meds.dosage_placeholder')}
          bind:value={dosage}
        />
      </div>
    </div>

    <div class="grid-2">
      <div class="field">
        <label for="med-cat">{t('meds.category')}</label>
        <select id="med-cat" bind:value={category}>
          <option value="epilepsy">{t('meds.category.epilepsy')}</option>
          <option value="blood_pressure">{t('meds.category.blood_pressure')}</option>
          <option value="rescue">{t('meds.category.rescue')}</option>
          <option value="other">{t('meds.category.other')}</option>
        </select>
      </div>
      <div class="field">
        <label for="med-sched">{t('meds.schedule')}</label>
        <input
          id="med-sched"
          type="text"
          placeholder={t('meds.schedule_placeholder')}
          bind:value={schedule}
        />
      </div>
    </div>

    <fieldset class="stack-sm">
      <legend>{t('reminder.times_label')}</legend>
      <label class="check-row">
        <input type="checkbox" bind:checked={reminderEnabled} />
        <span>{t('reminder.enable')}</span>
      </label>

      {#if reminderEnabled}
        <div class="grid-2">
          <div class="field">
            <label for="rem-first">{t('reminder.first_dose_time')}</label>
            <input id="rem-first" type="time" bind:value={firstDoseTime} />
          </div>
          <div class="field" style="align-self: end">
            <button type="button" class="btn btn-block" onclick={apply12hToNew}>
              {t('reminder.apply_12h', { t1: pair12h[0], t2: pair12h[1] })}
            </button>
          </div>
        </div>

        <div class="row">
          <input
            type="time"
            aria-label={t('reminder.add_time')}
            style="width: auto; flex: 1"
            bind:value={customTimeInput}
          />
          <button type="button" class="btn" onclick={addCustomTimeToNew}>
            + {t('reminder.add_time')}
          </button>
        </div>

        <div class="chip-group">
          {#each reminderTimes as time}
            <button
              type="button"
              class="chip active"
              aria-label={t('reminder.remove_time_aria', { time })}
              onclick={() => removeNewTime(time)}
            >
              {time} ×
            </button>
          {/each}
        </div>
      {/if}
    </fieldset>

    <details class="panel">
      <summary>{t('meds.started_at')} / {t('meds.notes')}</summary>
      <div class="stack">
        <div class="grid-2">
          <div class="field">
            <label for="med-start">{t('meds.started_at')}</label>
            <input id="med-start" type="date" bind:value={startedAt} />
          </div>
          <div class="field">
            <label for="med-chg">{t('meds.changed_at')}</label>
            <input id="med-chg" type="date" bind:value={changedAt} />
          </div>
        </div>
        <div class="field">
          <label for="med-notes">{t('meds.notes')}</label>
          <input
            id="med-notes"
            type="text"
            placeholder={t('meds.notes_placeholder')}
            bind:value={notes}
          />
        </div>
      </div>
    </details>

    {#if errorMsg}
      <p class="error-text" role="alert">{errorMsg}</p>
    {/if}

    <button type="submit" class="btn btn-primary btn-block" disabled={saving}>
      {saving ? t('meds.adding') : t('meds.add_btn')}
    </button>
  </form>

  <section class="stack-sm" aria-label={t('meds.list_aria')}>
    <h2 class="section-title">{t('meds.list_title', { count: medications.length })}</h2>
    {#if medications.length === 0}
      <div class="card">
        <p class="muted">{t('meds.list_empty')}</p>
      </div>
    {:else}
      {#each medications as med (med.id)}
        <article class="card stack-sm">
          <div class="row-between">
            <div>
              <strong>{med.name}</strong> — <span>{med.dosage}</span>
            </div>
            <span class={`badge ${med.active ? 'badge-ok' : 'badge-neutral'}`}>
              {med.active ? t('meds.status_active') : t('meds.status_inactive')}
            </span>
          </div>
          <div class="row">
            <span class="badge badge-info">{medCategoryLabel(med.category)}</span>
            {#if med.reminder_enabled && med.reminder_times.length > 0}
              <span class="badge badge-ok">{med.reminder_times.join(' · ')}</span>
            {/if}
            {#if med.schedule}
              <span class="muted">{med.schedule}</span>
            {/if}
          </div>
          {#if med.started_at || med.changed_at}
            <p class="muted" style="font-size: 0.82rem">
              {#if med.started_at}{t('meds.since', { date: formatDate(med.started_at) })}{/if}
              {#if med.started_at && med.changed_at} · {/if}
              {#if med.changed_at}{t('meds.dose_changed', { date: formatDate(med.changed_at) })}{/if}
            </p>
          {/if}
          {#if med.notes}
            <p class="muted">{med.notes}</p>
          {/if}

          {#if editingReminderMedId === med.id}
            <div class="edit-rem-box stack-sm">
              <label class="check-row">
                <input type="checkbox" bind:checked={editReminderEnabled} />
                <span>{t('reminder.enable')}</span>
              </label>
              {#if editReminderEnabled}
                <div class="row">
                  <input type="time" style="width: auto" bind:value={editFirstTime} />
                  <button
                    type="button"
                    class="btn"
                    onclick={() => (editReminderTimes = [...editPair12h])}
                  >
                    {t('reminder.apply_12h', { t1: editPair12h[0], t2: editPair12h[1] })}
                  </button>
                </div>
                <div class="row">
                  <input type="time" style="width: auto" bind:value={editCustomTime} />
                  <button
                    type="button"
                    class="btn"
                    onclick={() => {
                      if (editCustomTime && !editReminderTimes.includes(editCustomTime)) {
                        editReminderTimes = [...editReminderTimes, editCustomTime].sort();
                      }
                    }}
                  >
                    + {t('reminder.add_time')}
                  </button>
                </div>
                <div class="chip-group">
                  {#each editReminderTimes as time}
                    <button
                      type="button"
                      class="chip active"
                      onclick={() =>
                        (editReminderTimes = editReminderTimes.filter((x) => x !== time))}
                    >
                      {time} ×
                    </button>
                  {/each}
                </div>
              {/if}
              <div class="row">
                <button
                  type="button"
                  class="btn btn-primary"
                  onclick={() => saveEditReminders(med)}
                >
                  {t('reminder.save_times')}
                </button>
                <button
                  type="button"
                  class="btn"
                  onclick={() => (editingReminderMedId = null)}
                >
                  {t('dialog.cancel')}
                </button>
              </div>
            </div>
          {/if}

          <div class="row-between">
            <div class="row">
              {#if med.active}
                <button type="button" class="btn" onclick={() => logAdHocDose(med)}>
                  {t('reminder.log_ad_hoc')}
                </button>
              {/if}
              <button
                type="button"
                class="btn btn-ghost"
                onclick={() => startEditReminders(med)}
              >
                {t('reminder.edit_times')}
              </button>
            </div>
            <div class="row">
              <button type="button" class="btn btn-ghost" onclick={() => toggleActive(med)}>
                {med.active ? t('meds.mark_stopped') : t('meds.mark_active')}
              </button>
              <button type="button" class="btn btn-ghost" onclick={() => (deleteTarget = med)}>
                {t('dialog.delete')}
              </button>
            </div>
          </div>
        </article>
      {/each}
    {/if}
  </section>

  <details class="panel">
    <summary>{t('reminder.history_title', { count: intakes.length })}</summary>
    {#if intakes.length === 0}
      <p class="muted">{t('reminder.history_empty')}</p>
    {:else}
      <div class="stack-sm">
        {#each intakes.slice(0, 30) as intake (intake.id)}
          <div class="history-row row-between">
            <div>
              <strong>{intake.medication_name}</strong> {intake.dosage}
              <div class="muted" style="font-size: 0.82rem">
                {formatDateTime(intake.taken_at)} ({formatTimeSeconds(intake.taken_at)})
                · {intake.scheduled_time ?? t('reminder.ad_hoc_badge')}
              </div>
            </div>
            <div class="row">
              <span
                class={`badge ${intake.status === 'taken' ? 'badge-ok' : 'badge-danger'}`}
              >
                {intake.status === 'taken'
                  ? t('dashboard.meds_taken')
                  : t('reminder.skip')}
              </span>
              <button
                type="button"
                class="btn btn-ghost"
                onclick={() => onUndoIntake(intake.id)}
              >
                {t('dialog.delete')}
              </button>
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </details>
</div>

<ConfirmDialog
  open={deleteTarget !== null}
  title={t('meds.delete_title')}
  message={deleteTarget
    ? t('meds.delete_message', { name: deleteTarget.name, dosage: deleteTarget.dosage })
    : ''}
  onConfirm={confirmDelete}
  onCancel={() => (deleteTarget = null)}
/>

<style>
  .perm-box {
    border-color: var(--info);
    background: var(--info-soft);
  }

  .edit-rem-box {
    background: var(--surface-alt);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.65rem;
  }

  .history-row {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.5rem 0.65rem;
    font-size: 0.88rem;
  }
</style>
