<script lang="ts">
  import { api } from '../api';
  import { formatDate, medCategoryLabel } from '../format';
  import { t } from '../i18n/index.svelte';
  import type { Medication, MedicationCategory } from '../types';
  import ConfirmDialog from './ConfirmDialog.svelte';

  interface Props {
    medications: Medication[];
    onChanged: (message: string) => Promise<void>;
  }

  let { medications, onChanged }: Props = $props();

  let name = $state('');
  let dosage = $state('');
  let schedule = $state('');
  let category = $state<MedicationCategory>('epilepsy');
  let startedAt = $state('');
  let changedAt = $state('');
  let notes = $state('');
  let saving = $state(false);
  let errorMsg = $state('');
  let deleteTarget = $state<Medication | null>(null);

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    errorMsg = '';
    if (!name.trim() || !dosage.trim()) {
      errorMsg = t('meds.err_required');
      return;
    }
    saving = true;
    try {
      await api.createMedication({
        name,
        dosage,
        schedule,
        category,
        active: true,
        started_at: startedAt.trim() || null,
        changed_at: changedAt.trim() || null,
        notes,
      });
      name = '';
      dosage = '';
      schedule = '';
      startedAt = '';
      changedAt = '';
      notes = '';
      await onChanged(t('meds.added_notice'));
    } catch (err) {
      errorMsg = String(err);
    } finally {
      saving = false;
    }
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
    });
    await onChanged(med.active ? t('meds.stopped_notice') : t('meds.activated_notice'));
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
          <div class="row-between">
            <button type="button" class="btn btn-ghost" onclick={() => toggleActive(med)}>
              {med.active ? t('meds.mark_stopped') : t('meds.mark_active')}
            </button>
            <button type="button" class="btn btn-ghost" onclick={() => (deleteTarget = med)}>
              {t('dialog.delete')}
            </button>
          </div>
        </article>
      {/each}
    {/if}
  </section>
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
