<script lang="ts">
  import { deleteBotToken, hasBotToken, saveBotToken } from '../services/secrets';
  let token = $state(''); let saved = $state(false); let status = $state('');
  void hasBotToken().then((value) => { saved = value; }).catch(() => undefined);
  async function save() { try { await saveBotToken(token); token = ''; saved = true; status = 'Токен сохранён в Credential Manager'; } catch (error) { status = error instanceof Error ? error.message : 'Не удалось сохранить токен'; } }
  async function remove() { try { await deleteBotToken(); saved = false; status = 'Токен удалён'; } catch (error) { status = error instanceof Error ? error.message : 'Не удалось удалить токен'; } }
</script>
<section class="bot-token-panel" aria-label="Bot token"><div class="theme-settings-heading"><strong>Bot token</strong><span>Windows Credential Manager</span></div><input class="oauth-input" type="password" bind:value={token} placeholder="Вставьте bot token" aria-label="Bot token" /><button class="oauth-button" onclick={save}>Сохранить</button>{#if saved}<button class="oauth-button" onclick={remove}>Удалить сохранённый токен</button>{/if}{#if status}<p class="oauth-status">{status}</p>{/if}</section>
