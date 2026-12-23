<script lang="ts">
  import { fileName, linkParts, tokens, type Look } from '../lib/content';
  import { api } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import type { Card } from '../lib/types';

  let { card, shape }: { card: Card; shape: Look | null } = $props();
  const FILES = 4;
  let broken = $state(false);
  const link = $derived(card.kind === 'link' ? linkParts(card.text) : null);
</script>

{#if card.kind === 'image'}
  {#if card.image && !broken}
    <div class="image"><img src={api.media(card.image)} alt="" draggable="false" decoding="async" onerror={() => (broken = true)} /></div>
  {:else}
    <p class="text muted">{t('missingImage')}</p>
  {/if}
{:else if link}
  <div class="link">
    <strong>{link.site}</strong>
    {#if link.rest}<span>{link.rest}</span>{/if}
  </div>
{:else if card.files.length === 1}
  <div class="file">
    <img src={api.media(`file/${card.id}/0`)} alt="" draggable="false" />
    <span>{fileName(card.files[0])}</span>
  </div>
{:else if card.files.length}
  <ul>
    {#each card.files.slice(0, FILES) as file, i (i)}
      <li><img src={api.media(`file/${card.id}/${i}`)} alt="" draggable="false" /><span class="cut">{fileName(file)}</span></li>
    {/each}
    {#if card.files.length > FILES}<li class="muted">{t('moreFiles', { count: card.files.length - FILES })}</li>{/if}
  </ul>
{:else if shape === 'color'}
  <div class="color" style:background={card.text.trim()}></div>
  <p class="value cut">{card.text.trim()}</p>
{:else if shape === 'code'}
  <pre>{#each tokens(card.text) as [type, text], i (i)}{#if type}<span class={type}>{text}</span>{:else}{text}{/if}{/each}</pre>
{:else}
  <p class={['text', { short: shape === 'short' }]}>{card.text}</p>
{/if}

<style>
  .text, pre { flex: 1; min-height: 0; margin: 0; overflow: hidden; }
  .text { padding: 1px 14px 0; white-space: pre-wrap; overflow-wrap: anywhere; -webkit-mask-image: linear-gradient(#000 calc(100% - 34px), transparent); mask-image: linear-gradient(#000 calc(100% - 34px), transparent); }
  .short { font-size: 19px; line-height: 1.35; color: var(--strong); padding-top: 6px; }
  pre { padding: 10px 14px 0; border-block: 1px solid var(--line); background: var(--bg); font: 11.5px/1.6 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; tab-size: 2; }
  .comment { color: var(--comment); font-style: italic; }
  .string { color: var(--string); }
  .number { color: var(--constant); }
  .keyword { color: var(--keyword); }
  .function { color: var(--function); }
  .tag { color: var(--tag); }

  .image { flex: 1; min-height: 0; background: var(--raised); }
  .image img { display: block; width: 100%; height: 100%; object-fit: cover; object-position: top; }

  .link { flex: 1; min-height: 0; display: flex; flex-direction: column; justify-content: flex-end; gap: 5px; padding: 0 14px 6px; overflow: hidden; }
  .link strong { font-size: 20px; line-height: 1.2; font-weight: 650; letter-spacing: -0.01em; color: var(--modified); overflow-wrap: anywhere; }
  .link span { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 4; line-clamp: 4; overflow: hidden; overflow-wrap: anywhere; font: 11.5px/1.55 var(--mono); color: var(--muted); }

  .file { flex: 1; min-height: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; padding: 0 16px; }
  .file img { width: 104px; height: 104px; }
  .file span { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; text-align: center; font-weight: 550; color: var(--strong); overflow-wrap: anywhere; }
  ul { flex: 1; min-height: 0; margin: 0; padding: 4px 14px; list-style: none; display: grid; align-content: start; gap: 6px; }
  li { display: flex; align-items: center; gap: 10px; }
  li img { width: 30px; height: 30px; }

  .color { flex: 1; min-height: 0; }
  .value { padding: 9px 14px 0; font: 600 14px/1.3 var(--mono); color: var(--strong); }
</style>
