<script lang="ts">
  import { api } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { session } from '../lib/session.svelte';
  import type { LoginItem } from '../lib/types';
  import Segmented from './Segmented.svelte';
  import Setting from './Setting.svelte';

  const settings = $derived(session.settings!);
  let login = $state<LoginItem>('off');
  let trusted = $state(true);

  /** Both can change in System Settings while this is open. */
  async function check() {
    trusted = await api.canPaste(false);
    login = await api.loginStatus();
  }
  void check();
  async function setLogin(on: boolean) {
    login = (await session.run(api.setLogin(on))) ?? login;
  }
</script>

<svelte:window onfocus={check} />
<section>
  <h2>{t('appearance')}</h2>
  <div class="box">
    <Setting label={t('languageLabel')}>
      <Segmented label={t('languageLabel')} value={settings.language} options={[{ value: 'english', label: 'English' }, { value: 'spanish', label: 'Español' }]} onchange={(language) => session.change({ language })} />
    </Setting>
    <Setting label={t('theme')}>
      <Segmented label={t('theme')} value={settings.theme} options={(['system', 'dark', 'light'] as const).map((value) => ({ value, label: t(`theme.${value}`) }))} onchange={(theme) => session.change({ theme })} />
    </Setting>
  </div>
</section>
<section>
  <h2>{t('pasting')}</h2>
  <div class="box">
    <Setting label={t('directPaste')} note={t('directPasteNote')} on={settings.directPaste} onchange={(directPaste) => session.change({ directPaste })} />
    {#if settings.directPaste && !trusted}
      <Setting label={t('needsAccess')}><button class="quiet" onclick={() => api.canPaste(true).then(check)}>{t('allow')}</button></Setting>
    {/if}
    <Setting label={t('plainText')} note={t('plainTextNote')} on={settings.plainText} onchange={(plainText) => session.change({ plainText })} />
    <Setting label={t('sounds')} on={settings.sounds} onchange={(sounds) => session.change({ sounds })} />
  </div>
</section>
<section>
  <h2>{t('system')}</h2>
  <div class="box">
    <Setting label={t('login')} note={login === 'approval' ? t('loginApproval') : undefined} on={login !== 'off'} onchange={setLogin} />
    <Setting label={t('menuBarIcon')} note={t('menuBarNote')} on={settings.menuBarIcon} onchange={(menuBarIcon) => session.change({ menuBarIcon })} />
  </div>
</section>
