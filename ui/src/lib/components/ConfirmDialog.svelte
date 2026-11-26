<script lang="ts">
  import { t } from '../i18n/index.svelte';

  interface Props {
    open: boolean;
    title: string;
    message: string;
    confirmLabel?: string;
    cancelLabel?: string;
    onConfirm: () => void;
    onCancel: () => void;
  }

  let {
    open,
    title,
    message,
    confirmLabel,
    cancelLabel,
    onConfirm,
    onCancel,
  }: Props = $props();

  let dialogEl: HTMLDialogElement | undefined = $state();

  $effect(() => {
    if (!dialogEl) return;
    if (open && !dialogEl.open) {
      dialogEl.showModal();
    } else if (!open && dialogEl.open) {
      dialogEl.close();
    }
  });

  function handleClose() {
    if (!dialogEl) return;
    const result = dialogEl.returnValue;
    dialogEl.returnValue = '';
    if (result === 'confirm') {
      onConfirm();
    } else {
      onCancel();
    }
  }
</script>

<dialog bind:this={dialogEl} aria-labelledby="confirm-dialog-title" onclose={handleClose}>
  <h1 id="confirm-dialog-title" class="dialog-title">{title}</h1>
  <p class="muted">{message}</p>
  <form method="dialog" class="dialog-actions">
    <!-- svelte-ignore a11y_autofocus -->
    <button type="submit" value="cancel" class="btn" autofocus>
      {cancelLabel ?? t('dialog.cancel')}
    </button>
    <button type="submit" value="confirm" class="btn btn-danger">
      {confirmLabel ?? t('dialog.delete')}
    </button>
  </form>
</dialog>

<style>
  .dialog-title {
    font-size: 1.1rem;
    font-weight: 700;
  }

  .dialog-actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.6rem;
    margin-top: 0.25rem;
  }
</style>
