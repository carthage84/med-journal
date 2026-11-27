<script lang="ts">
  import { t } from '../i18n/index.svelte';

  export type TabId = 'dashboard' | 'bp' | 'seizures' | 'daily' | 'more';

  interface Props {
    activeTab: TabId;
    onSelect: (tab: TabId) => void;
  }

  let { activeTab, onSelect }: Props = $props();

  const items: { id: TabId; labelKey: string }[] = [
    { id: 'dashboard', labelKey: 'nav.dashboard' },
    { id: 'bp', labelKey: 'nav.bp' },
    { id: 'seizures', labelKey: 'nav.seizures' },
    { id: 'daily', labelKey: 'nav.daily' },
    { id: 'more', labelKey: 'nav.more' },
  ];
</script>

<nav class="bottom-nav" aria-label={t('nav.aria')}>
  {#each items as item}
    <button
      type="button"
      class="nav-item"
      class:active={activeTab === item.id}
      aria-current={activeTab === item.id ? 'page' : undefined}
      onclick={() => onSelect(item.id)}
    >
      <span class="nav-icon" aria-hidden="true">
        {#if item.id === 'dashboard'}
          <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M3 10.5 12 3l9 7.5" />
            <path d="M5 9.5V20h14V9.5" />
          </svg>
        {:else if item.id === 'bp'}
          <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M3 12h4l2.5-6 4 12 2.5-6H21" />
          </svg>
        {:else if item.id === 'seizures'}
          <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="12" cy="13" r="8" />
            <path d="M12 9v4l2.5 2.5M9 2h6" />
          </svg>
        {:else if item.id === 'daily'}
          <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2">
            <rect x="4" y="4" width="16" height="16" rx="2" />
            <path d="M8 10h8M8 14h5" />
          </svg>
        {:else}
          <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M12 3v12m0 0-4-4m4 4 4-4" />
            <path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
          </svg>
        {/if}
      </span>
      <span class="nav-label">{t(item.labelKey)}</span>
    </button>
  {/each}
</nav>

<style>
  .bottom-nav {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 0;
    width: 100%;
    max-inline-size: 100%;
    z-index: 20;
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    background: var(--surface);
    border-top: 1px solid var(--border);
    padding-bottom: max(0.35rem, env(safe-area-inset-bottom, 0px));
    padding-left: env(safe-area-inset-left, 0px);
    padding-right: env(safe-area-inset-right, 0px);
  }

  .nav-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.15rem;
    padding: 0.4rem 0.2rem;
    min-block-size: 56px;
    border: 0;
    background: transparent;
    color: var(--text-muted);
    font-size: 0.74rem;
    font-weight: 500;
    cursor: pointer;
    touch-action: manipulation;
  }

  .nav-item.active {
    color: var(--brand);
    font-weight: 700;
  }

  .nav-icon {
    display: flex;
    align-items: center;
    justify-content: center;
  }
</style>
