<script lang="ts">
  import { CircleCheck, TriangleAlert, X } from '@lucide/svelte';
  import { t } from '../lib/i18n.svelte';
  import { session } from '../lib/session.svelte';
</script>

<div class="stack" role="status" aria-live="polite">
  {#each session.toasts as toast (toast.id)}
    <div class={['toast', { error: toast.kind === 'error' }]}>
      <span class="sign">{#if toast.kind === 'error'}<TriangleAlert size={16} />{:else}<CircleCheck size={16} />{/if}</span>
      <div class="grow">
        <p>{toast.text}</p>
        {#if toast.detail}<pre class="selectable">{toast.detail}</pre>{/if}
      </div>
      {#if toast.action}<button class="action" onclick={toast.action.run}>{toast.action.label}</button>{/if}
      <button class="icon" aria-label={t('close')} onclick={() => session.dismiss(toast.id)}><X size={14} /></button>
    </div>
  {/each}
</div>

<style>
  .stack { position: fixed; left: 50%; bottom: 18px; z-index: 50; translate: -50%; max-width: min(460px, 90vw); }
  .toast { display: flex; align-items: center; gap: 9px; padding: 6px 6px 6px 13px; background: var(--raised); border: 1px solid var(--line); border-radius: 10px; box-shadow: var(--shadow); }
  .sign { display: inline-flex; color: var(--added); }
  .error { border-color: var(--danger); }
  .error .sign { color: var(--danger); }
  p { font-weight: 550; color: var(--strong); }
  .action { font-weight: 600; color: var(--accent-ink); }
  pre { margin: 3px 0 0; max-height: 90px; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; font: 11.5px/1.45 var(--mono); color: var(--muted); }
</style>
