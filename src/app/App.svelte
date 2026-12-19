<script lang="ts">
  import ChannelSidebar from '../components/ChannelSidebar.svelte';
  import ChatPanel from '../components/ChatPanel.svelte';
  import MemberSidebar from '../components/MemberSidebar.svelte';
  import ServerRail from '../components/ServerRail.svelte';
  import BotTokenPanel from '../components/BotTokenPanel.svelte';
  import ChannelManagementPanel from '../components/ChannelManagementPanel.svelte';
  import { servers, createAppStore } from '../stores/app.svelte';
  import { deleteDiscordMessage, editDiscordMessage, pinDiscordMessage } from '../services/discord';
  const app = createAppStore();
  let showManagement = $state(false); let showMembers = $state(true); let notice = $state(""); let searchOpen = $state(false); let searchQuery = $state("");
  async function deleteMessage(id: string) { if (!confirm('Удалить сообщение?')) return; try { await deleteDiscordMessage(app.activeChannelId, id); notice = 'Сообщение удалено'; await app.refreshDiscordData(); } catch (error) { notice = error instanceof Error ? error.message : String(error); } }
  $effect(() => {
    const refresh = () => { void app.refreshDiscordData().catch(() => undefined); };
    window.addEventListener('record:bot-token-updated', refresh);
    return () => window.removeEventListener('record:bot-token-updated', refresh);
  });
</script>
<svelte:head><title>REcord · {app.activeServer.name}</title></svelte:head>
<div class="app-shell" data-perf={app.perfMode}>
  <header class="workspace-bar"><div class="workspace-brand"><span class="brand-pulse"></span><strong>REcord</strong><span>УПРАВЛЕНИЕ БОТОМ</span></div><div class="workspace-context"><span>{app.providerName}</span><b>/</b><span>{app.activeServer.name}</span><b>/</b><span>#{app.activeChannel.name}</span></div><div class="workspace-actions"><span class="connection-state"><i></i>{app.providerError ? 'Ошибка подключения' : 'Подключение активно'}</span><button class="workspace-action" onclick={() => app.refreshDiscordData()}>Обновить</button></div></header>
  {#if showManagement}<ChannelManagementPanel server={app.activeServer} channels={app.channels} activeChannel={app.activeChannel} onChanged={() => { showManagement = false; void app.refreshDiscordData(); }} />{/if}
  <div class="workspace-grid">
    <ServerRail servers={app.servers} activeServerId={app.activeServerId} onSelect={app.selectServer} onAdd={() => notice = 'Добавление сервера выполняется через Discord Developer Portal.'} />
    <ChannelSidebar server={app.activeServer} channels={app.channels} providerName={app.providerName} providerError={app.providerError} onRefresh={() => app.refreshDiscordData()} onManage={() => (showManagement = true)} onProfile={() => notice = 'Профиль бота управляется через токен и настройки Discord.'} activeChannelId={app.activeChannelId} onSelect={(id) => (app.activeChannelId = id)} />
    <ChatPanel channel={app.activeChannel} messages={app.messages} draft={app.draft} perfMode={app.perfMode} searchQuery={searchQuery} onDraft={(value) => (app.draft = value)} onSend={app.sendMessage} onToggle={app.togglePerformance} onSearch={() => searchOpen = !searchOpen} onNotifications={() => notice = 'Уведомления для текущего канала включены.'} onMembers={() => showMembers = !showMembers} onAttach={() => notice = 'Вложения пока доступны через Discord API отдельно.'} onDelete={deleteMessage} />
    <aside class="context-column"><MemberSidebar members={app.members} visible={showMembers} onHide={() => showMembers = false} /><div class="context-auth"><BotTokenPanel /></div></aside>
  </div>
  {#if searchOpen}
    <div class="quick-popover panel">
      <label>Поиск по сообщениям<input value={searchQuery} oninput={(event) => searchQuery = event.currentTarget.value} placeholder="Введите текст" /></label>
      <button onclick={() => { searchOpen = false; searchQuery = ""; }}>Закрыть</button>
    </div>
  {/if}
  {#if notice}<button class="toast" onclick={() => notice = ''}>{notice} ×</button>{/if}
</div>











