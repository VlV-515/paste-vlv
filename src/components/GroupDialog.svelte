<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { COLORS, panel, type GroupForm } from '../lib/panel.svelte';
  import Modal from './Modal.svelte';

  let { form }: { form: GroupForm } = $props();
  // The form does not change while the dialog is open.
  // svelte-ignore state_referenced_locally
  const editing = 'edit' in form ? form.edit : null;
  let name = $state(editing?.name ?? '');
  let color = $state<string>(editing?.colorHex ?? COLORS[panel.pinboards.length % COLORS.length]);
  const title = $derived(t(editing ? 'editGroup' : 'newGroup'));

  function save(e: SubmitEvent) {
    e.preventDefault();
    if (name.trim()) void panel.saveGroup(form, name.trim(), color);
  }
</script>

<Modal label={title} width="360px" onclose={() => (panel.form = null)}>
  <form onsubmit={save}>
    <h2>{title}</h2>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="field" bind:value={name} placeholder={t('name')} aria-label={t('name')} autofocus autocomplete="off" spellcheck="false" />
    <div class="colors" role="radiogroup" aria-label={t('color')}>
      {#each COLORS as option (option)}
        <label title={t(`color.${option}`)} style:--color={option}>
          <input type="radio" name="color" value={option} bind:group={color} aria-label={t(`color.${option}`)} />
        </label>
      {/each}
    </div>
    <div class="row">
      <span class="grow"></span>
      <button type="button" onclick={() => (panel.form = null)}>{t('cancel')}</button>
      <button class="primary" disabled={!name.trim()}>{t(editing ? 'save' : 'create')}</button>
    </div>
  </form>
</Modal>

<style>
  form { display: grid; gap: 14px; padding: 18px; }
  h2 { font-size: 15px; color: var(--strong); }
  .field { padding: 7px 10px; }
  .colors { display: flex; gap: 12px; padding: 2px; }
  .colors label { width: 24px; height: 24px; border-radius: 50%; background: var(--color); }
  .colors label:has(:checked) { box-shadow: 0 0 0 3px var(--bg), 0 0 0 5px var(--color); }
  .colors label:has(:focus-visible) { box-shadow: 0 0 0 3px var(--bg), 0 0 0 5px var(--accent); }
  .colors input { width: 100%; height: 100%; margin: 0; opacity: 0; }
</style>
