<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import type { Question } from '../lib/session.svelte';
  import Modal from './Modal.svelte';

  let { question }: { question: Question & { answer: (yes: boolean) => void } } = $props();
</script>

<Modal label={question.title} onclose={() => question.answer(false)}>
  <div class="content">
    <h2>{question.title}</h2>
    {#each question.body as line (line)}<p>{line}</p>{/each}
    <div class="row">
      <span class="grow"></span>
      <!-- svelte-ignore a11y_autofocus -->
      <button autofocus onclick={() => question.answer(false)}>{t('cancel')}</button>
      <button class="danger" onclick={() => question.answer(true)}>{question.action}</button>
    </div>
  </div>
</Modal>

<style>
  .content { padding: 18px; display: grid; gap: 10px; }
  h2 { font-size: 15px; color: var(--strong); overflow-wrap: anywhere; }
  .row { margin-top: 6px; }
</style>
