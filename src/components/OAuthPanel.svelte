<script lang="ts">
  import { createPkceRequest, exchangePkceCode, parseCallback } from '../services/oauth';
  import { t } from '../i18n/i18n.svelte';
  let clientId = $state('');
  let code = $state('');
  let verifier = $state('');
  let state = $state('');
  let authorizationUrl = $state('');
  let status = $state('');
  let busy = $state(false);

  async function begin() {
    status = ''; authorizationUrl = '';
    if (!clientId.trim()) { status = 'Введите Client ID'; return; }
    const request = await createPkceRequest(clientId.trim());
    verifier = request.verifier; state = request.state; authorizationUrl = request.url;
  }

  async function complete() {
    if (!verifier || !state || !code.trim()) { status = 'Вставьте полный redirect URL'; return; }
    busy = true;
    try { const callback = parseCallback(code.trim(), state); await exchangePkceCode(clientId.trim(), callback.code, verifier); status = 'OAuth2 подключение подтверждено'; code = ''; verifier = ''; state = ''; }
    catch (error) { status = error instanceof Error ? error.message : 'OAuth2 обмен кода завершился ошибкой'; }
    finally { busy = false; }
  }
</script>

<section class="oauth-panel" aria-label="OAuth2">
  <div class="theme-settings-heading"><strong>Подключение аккаунта</strong><span>OAuth2 PKCE</span></div>
  <input class="oauth-input" bind:value={clientId} placeholder="Discord Client ID" aria-label="Discord Client ID" />
  <button class="oauth-button" onclick={begin}>Получить ссылку авторизации</button>
  {#if authorizationUrl}<a class="oauth-link" href={authorizationUrl} target="_blank" rel="noreferrer">Открыть страницу авторизации</a><input class="oauth-input" bind:value={code} placeholder="Authorization code" aria-label="Authorization code" /><button class="oauth-button" disabled={busy} onclick={complete}>Подтвердить</button>{/if}
  {#if status}<p class="oauth-status">{status}</p>{/if}
</section>
