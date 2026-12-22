<script lang="ts">
  import { CodeXml, Scale, UserRound } from '@lucide/svelte';
  import { version } from '../../package.json';
  import icon from '../../src-tauri/icons/icon.svg';
  import { api } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { session } from '../lib/session.svelte';

  const links = [
    { key: 'profile', icon: UserRound, page: 'author' },
    { key: 'project', icon: CodeXml, page: 'project' },
    { key: 'license', icon: Scale, page: 'license' },
  ] as const;
</script>

<div class="about">
  <img src={icon} alt="" width="96" height="96" />
  <h2>Paste vlv</h2>
  <p class="muted selectable">{t('version', { version })}</p>
  <p class="tagline">{t('tagline')}</p>
  <div class="links">
    {#each links as link (link.key)}
      <button class="quiet row" onclick={() => session.run(api.openPage(link.page))}><link.icon size={14} />{t(link.key)}</button>
    {/each}
  </div>
  <p class="muted small">{t('createdBy')}</p>
  <p class="muted small">{t('copyright')}</p>
</div>

<style>
  .about { min-height: 100%; display: grid; align-content: center; justify-items: center; text-align: center; padding-bottom: 30px; }
  h2 { margin-top: 10px; font-size: 22px; line-height: 1.3; color: var(--strong); }
  .tagline { margin-top: 12px; }
  .links { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; margin: 22px 0; }
  .small { font-size: 12px; }
</style>
