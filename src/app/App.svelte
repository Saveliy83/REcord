<script lang="ts">
  import ChannelSidebar from '../components/ChannelSidebar.svelte';
  import ChatPanel from '../components/ChatPanel.svelte';
  import MemberSidebar from '../components/MemberSidebar.svelte';
  import ServerRail from '../components/ServerRail.svelte';
  import ThemeSettings from '../components/ThemeSettings.svelte';
  import OAuthPanel from '../components/OAuthPanel.svelte';
  import BotTokenPanel from '../components/BotTokenPanel.svelte';
  import { channels, createAppStore, servers } from '../stores/app.svelte';
  const app = createAppStore();
</script>
<svelte:head><title>REcord · {app.activeServer.name}</title></svelte:head>
<div class="app-shell" data-perf={app.perfMode}>
  <ServerRail {servers} activeServerId={app.activeServerId} onSelect={(id) => (app.activeServerId = id)} />
  <ChannelSidebar server={app.activeServer} {channels} activeChannelId={app.activeChannelId} onSelect={(id) => (app.activeChannelId = id)} />
  <ChatPanel channel={app.activeChannel} messages={app.messages} draft={app.draft} perfMode={app.perfMode} onDraft={(value) => (app.draft = value)} onSend={app.sendMessage} onToggle={app.togglePerformance} />
  <MemberSidebar />
  <ThemeSettings activeTheme={app.theme} locale={app.locale} onSelect={app.setTheme} onImport={app.importThemeFile} onLocale={app.setLocale} />
  <OAuthPanel />
  <BotTokenPanel />
</div>
