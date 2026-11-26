<script lang="ts">
  import { api } from '../api';
  import { formatDatePl, medCategoryLabel } from '../format';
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
      errorMsg = 'Podaj nazwę leku i dawkę.';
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
      await onChanged('Dodano lek do listy.');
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
    await onChanged(med.active ? 'Oznaczono lek jako zakończony.' : 'Przywrócono lek jako aktywny.');
  }

  async function confirmDelete() {
    if (!deleteTarget) return;
    const id = deleteTarget.id;
    deleteTarget = null;
    await api.deleteMedication(id);
    await onChanged('Usunięto lek z listy.');
  }
</script>

<div class="stack">
  <form class="card stack" onsubmit={handleSubmit} aria-labelledby="med-form-heading">
    <h2 id="med-form-heading" class="section-title">Dodaj lek (do raportu dla lekarza)</h2>

    <div class="grid-2">
      <div class="field">
        <label for="med-name">Nazwa leku *</label>
        <input id="med-name" type="text" required placeholder="np. Levetiracetam" bind:value={name} />
      </div>
      <div class="field">
        <label for="med-dosage">Dawka *</label>
        <input id="med-dosage" type="text" required placeholder="np. 500 mg" bind:value={dosage} />
      </div>
    </div>

    <div class="grid-2">
      <div class="field">
        <label for="med-cat">Kategoria</label>
        <select id="med-cat" bind:value={category}>
          <option value="epilepsy">Przeciwpadaczkowy</option>
          <option value="blood_pressure">Nadciśnienie</option>
          <option value="rescue">Doraźny (ratunkowy)</option>
          <option value="other">Inny</option>
        </select>
      </div>
      <div class="field">
        <label for="med-sched">Pory przyjmowania</label>
        <input id="med-sched" type="text" placeholder="np. rano i wieczorem" bind:value={schedule} />
      </div>
    </div>

    <div class="grid-2">
      <div class="field">
        <label for="med-start">Stosowany od</label>
        <input id="med-start" type="date" bind:value={startedAt} />
      </div>
      <div class="field">
        <label for="med-chg">Ostatnia zmiana dawki</label>
        <input id="med-chg" type="date" bind:value={changedAt} />
      </div>
    </div>

    <div class="field">
      <label for="med-notes">Uwagi</label>
      <input id="med-notes" type="text" placeholder="Opcjonalne uwagi o tolerancji" bind:value={notes} />
    </div>

    {#if errorMsg}
      <p class="error-text" role="alert">{errorMsg}</p>
    {/if}

    <button type="submit" class="btn btn-primary btn-block" disabled={saving}>
      {saving ? 'Dodawanie…' : 'Dodaj lek'}
    </button>
  </form>

  <section class="stack-sm" aria-label="Lista zapisanych leków">
    <h2 class="section-title">Twoje leki ({medications.length})</h2>
    {#if medications.length === 0}
      <div class="card">
        <p class="muted">Brak zapisanych leków. Dodaj aktualne leczenie, aby uwzględnić je w raporcie PDF.</p>
      </div>
    {:else}
      {#each medications as med (med.id)}
        <article class="card stack-sm">
          <div class="row-between">
            <div>
              <strong>{med.name}</strong> — <span>{med.dosage}</span>
            </div>
            <span class={`badge ${med.active ? 'badge-ok' : 'badge-neutral'}`}>
              {med.active ? 'Aktywny' : 'Zakończony'}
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
              {#if med.started_at}Od: {formatDatePl(med.started_at)}{/if}
              {#if med.started_at && med.changed_at} · {/if}
              {#if med.changed_at}Zmiana dawki: {formatDatePl(med.changed_at)}{/if}
            </p>
          {/if}
          {#if med.notes}
            <p class="muted">{med.notes}</p>
          {/if}
          <div class="row-between">
            <button type="button" class="btn btn-ghost" onclick={() => toggleActive(med)}>
              {med.active ? 'Oznacz jako zakończony' : 'Oznacz jako aktywny'}
            </button>
            <button type="button" class="btn btn-ghost" onclick={() => (deleteTarget = med)}>
              Usuń
            </button>
          </div>
        </article>
      {/each}
    {/if}
  </section>
</div>

<ConfirmDialog
  open={deleteTarget !== null}
  title="Usunąć lek z listy?"
  message={deleteTarget ? `Lek ${deleteTarget.name} (${deleteTarget.dosage}) zostanie usunięty.` : ''}
  onConfirm={confirmDelete}
  onCancel={() => (deleteTarget = null)}
/>
