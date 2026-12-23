<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { session } from '../lib/session.svelte';
  import Setting from './Setting.svelte';
  import ShortcutField from './ShortcutField.svelte';

  const DEFAULT = { keys: 'shift+super+Semicolon', label: '⇧⌘Ñ' };
  const KEYS = [
    ['keys.move', ['←', '→']],
    ['keys.paste', ['⏎']],
    ['keys.plain', ['⇧⏎']],
    ['keys.quick', ['⌘1', '⌘9']],
    ['keys.groups', ['⌘←', '⌘→']],
    ['keys.group', ['⌥1', '⌥9']],
    ['keys.history', ['⌥0']],
    ['keys.extend', ['⇧←', '⇧→']],
    ['keys.all', ['⌘A']],
    ['keys.delete', ['⌘⌫']],
    ['keys.undo', ['⌘Z']],
    ['keys.close', ['Esc']],
  ] as const;
  const shortcut = $derived(session.settings!.shortcut);
</script>

<section>
  <div class="box">
    <Setting label={t('openPanel')} note={t('recordNote')}>
      {#if shortcut.keys !== DEFAULT.keys}<button class="quiet" onclick={() => session.change({ shortcut: DEFAULT })}>{t('reset')}</button>{/if}
      <ShortcutField label={shortcut.label} onchange={(shortcut) => session.change({ shortcut })} />
    </Setting>
  </div>
</section>
<section>
  <h2>{t('inPanel')}</h2>
  <dl class="box">
    {#each KEYS as [name, keys] (name)}
      <div><dt>{t(name)}</dt><dd>{#each keys as key (key)}<kbd>{key}</kbd>{/each}</dd></div>
    {/each}
  </dl>
</section>

<style>
  dl { margin: 0; }
  dl div { display: flex; align-items: center; justify-content: space-between; padding: 6px 14px; }
  dl div + div { border-top: 1px solid var(--line); }
  dd { display: flex; gap: 5px; margin: 0; }
  kbd { min-width: 26px; padding: 0 7px; border: 1px solid var(--line); border-radius: 6px; background: var(--bg); color: var(--strong); text-align: center; font: 500 12px/21px -apple-system, system-ui, sans-serif; }
</style>
