<script lang="ts">
  import { themes, type RecordTheme } from '../themes/themes';
  import { t, type Locale } from '../i18n/i18n.svelte';
  let { activeTheme, locale, onSelect, onImport, onLocale }: { activeTheme: RecordTheme; locale: Locale; onSelect: (theme: RecordTheme) => void; onImport: (file: File) => Promise<void>; onLocale: (locale: Locale) => void } = $props();
  let error = $state('');

  async function handleImport(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    try { error = ''; await onImport(file); } catch (cause) { error = cause instanceof Error ? cause.message : t('invalidTheme'); }
    input.value = '';
  }
</script>

<section class="theme-settings" aria-label={t('theme')}>
  <div class="theme-settings-heading"><strong>{t('theme')}</strong><span>{t('appearance')}</span></div>
  <div class="theme-list">
    {#each themes as theme}
      <button class:active={theme.id === activeTheme.id} class="theme-option" onclick={() => onSelect(theme)}>
        <span class="theme-swatch" style={`background:${theme.background};border-color:${theme.accent}`}></span><span>{theme.id === 'dark' ? t('dark') : theme.id === 'light' ? t('light') : theme.name}</span>
      </button>
    {/each}
  </div>
  <label class="theme-import">{t('importTheme')}<input type="file" accept=".record-theme.json,application/json" onchange={handleImport} /></label>
  <div class="language-controls"><span>{t('language')}</span><button class:active={locale === 'ru'} onclick={() => onLocale('ru')}>RU</button><button class:active={locale === 'en'} onclick={() => onLocale('en')}>EN</button></div>
  {#if error}<p class="theme-error">{error}</p>{/if}
</section>
