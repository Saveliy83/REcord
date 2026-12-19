<script lang="ts">
  import ChannelSidebar from '../components/ChannelSidebar.svelte';
  import ChatPanel from '../components/ChatPanel.svelte';
  import MemberSidebar from '../components/MemberSidebar.svelte';
  import ServerRail from '../components/ServerRail.svelte';
  import BotTokenPanel from '../components/BotTokenPanel.svelte';
  import ChannelManagementPanel from '../components/ChannelManagementPanel.svelte';
  import { servers, createAppStore } from '../stores/app.svelte';
  const app = createAppStore();
  let showManagement = $state(false);
  $effect(() => {
    const refresh = () => { void app.refreshDiscordData().catch(() => undefined); };
    window.addEventListener('record:bot-token-updated', refresh);
    return () => window.removeEventListener('record:bot-token-updated', refresh);
  });
</script>
<svelte:head><title>REcord · {app.activeServer.name}</title></svelte:head>
<div class="app-shell" data-perf={app.perfMode}>
  <header class="workspace-bar"><div class="workspace-brand"><span class="brand-pulse"></span><strong>REcord</strong><span>УПРАВЛЕНИЕ БОТОМ</span></div><div class="workspace-context"><span>{app.providerName}</span><b>/</b><span>{app.activeServer.name}</span><b>/</b><span>#{app.activeChannel.name}</span></div><div class="workspace-actions"><span class="connection-state"><i></i>{app.providerError ? 'Ошибка подключения' : 'Подключение активно'}</span><button class="workspace-action" onclick={() => showManagement = !showManagement}>Управление</button><button class="workspace-action" onclick={() => app.refreshDiscordData()}>Обновить</button></div></header>
  {#if showManagement}<ChannelManagementPanel server={app.activeServer} channels={app.channels} activeChannel={app.activeChannel} onChanged={() => { showManagement = false; void app.refreshDiscordData(); }} />{/if}
  <div class="workspace-grid">
    <ServerRail servers={app.servers} activeServerId={app.activeServerId} onSelect={app.selectServer} />
    <ChannelSidebar server={app.activeServer} channels={app.channels} providerName={app.providerName} providerError={app.providerError} onRefresh={() => app.refreshDiscordData()} activeChannelId={app.activeChannelId} onSelect={(id) => (app.activeChannelId = id)} />
    <ChatPanel channel={app.activeChannel} messages={app.messages} draft={app.draft} perfMode={app.perfMode} onDraft={(value) => (app.draft = value)} onSend={app.sendMessage} onToggle={app.togglePerformance} />
    <aside class="context-column"><MemberSidebar members={app.members} /><div class="context-auth"><BotTokenPanel /></div></aside>
  </div>
</div>
