import type { Channel, Message, Server } from '../types/chat';
import { loadSettings, saveSettings, type PerformanceMode } from '../services/settings';
import { applyTheme, importTheme, themes, type RecordTheme } from '../themes/themes';
import { cacheMessage, loadCachedMessages } from '../services/storage';
import { getLocale, setLocale, type Locale } from '../i18n/i18n.svelte';
import { hasBotToken } from '../services/secrets';
import { discordBotProvider } from '../services/discordProvider';
import { listen } from '@tauri-apps/api/event';

export const servers: Server[] = [];
export const channels: Channel[] = [];

export function createAppStore() {
  let provider = $state<'discord-bot'>('discord-bot');
  let providerError = $state('');
  let availableServers = $state<Server[]>(servers);
  let activeServerId = $state('');
  let activeChannelId = $state('');
  let serverChannels = $state<Record<string, Channel[]>>({});
  let draft = $state('');
  let perfMode = $state<PerformanceMode>(loadSettings().performanceMode);
  const initialSettings = loadSettings();
  const initialTheme = themes.find((item) => item.id === initialSettings.themeId) ?? themes[0];
  let theme = $state<RecordTheme>(initialTheme);
  applyTheme(initialTheme);
  let messages = $state<Message[]>([]);
  let members = $state<Array<{ id: string; name: string; online: boolean; status: string }>>([]);

  void listen<{ userId: string; status: string; online: boolean }>('discord-presence-update', (event) => {
    const update = event.payload;
    const member = members.find((item) => item.id === update.userId);
    if (member) { member.online = update.online; member.status = update.status; }
  });

  async function loadDiscordData() {
    providerError = '';
    if (!(await hasBotToken())) { providerError = 'Сохраните bot token, чтобы загрузить данные Discord.'; return; }
    const remoteServers = await discordBotProvider.listServers();
    if (remoteServers.length === 0) { providerError = 'Бот не видит серверы. Проверьте, что он добавлен на сервер.'; return; }
    provider = 'discord-bot';
    availableServers = remoteServers;
    const firstServer = remoteServers[0];
    activeServerId = firstServer.id;
    const remoteChannels = await discordBotProvider.listChannels(firstServer.id);
    members = await discordBotProvider.listMembers?.(firstServer.id) ?? [];
    serverChannels = { [firstServer.id]: remoteChannels };
    const firstChannel = remoteChannels.find((channel) => channel.kind === 'text');
    if (firstChannel) {
      activeChannelId = firstChannel.id;
      messages = await discordBotProvider.listMessages(firstChannel.id);
    } else {
      providerError = 'На выбранном сервере нет доступного текстового канала.';
    }
  }

  void loadDiscordData().catch((error) => { providerError = error instanceof Error ? error.message : String(error); });

  async function hydrateMessages(channelId: string) {
    messages = await discordBotProvider.listMessages(channelId);
  }


  const activeServer = $derived(availableServers.find((server) => server.id === activeServerId) ?? { id: '', name: 'Discord', icon: 'D', unreadCount: 0 });
  const activeChannels = $derived(serverChannels[activeServerId] ?? channels);
  const activeChannel = $derived(activeChannels.find((channel) => channel.id === activeChannelId) ?? activeChannels.find((channel) => channel.kind !== 'category') ?? { id: '', name: 'Канал', kind: 'text', unreadCount: 0 });

  function persistSettings() {
    saveSettings({ schemaVersion: 1, performanceMode: perfMode, locale: getLocale(), notificationsEnabled: true, themeId: theme.id });
  }

  async function selectServer(value: string) {
    activeServerId = value;
    if (provider === 'discord-bot' && !serverChannels[value]) {
      serverChannels[value] = await discordBotProvider.listChannels(value);
    }
    const next = (serverChannels[value] ?? []).find((channel) => channel.kind === 'text');
    if (next) {
      activeChannelId = next.id;
      messages = provider === 'discord-bot' ? await discordBotProvider.listMessages(next.id) : messages;
    }
  }

  async function importThemeFile(file: File) {
    const imported = await importTheme(file);
    theme = imported;
    applyTheme(imported);
    persistSettings();
  }

  async function sendMessage() {
    const body = draft.trim();
    if (!body) return;
    const sent = await discordBotProvider.sendMessage(activeChannelId, body);
    messages.push(sent);
    void cacheMessage(activeChannelId, messages[messages.length - 1]);
    persistSettings();
    draft = '';
  }

  return {
    get servers() { return availableServers; },
    refreshDiscordData: async () => { try { await loadDiscordData(); } catch (error) { providerError = error instanceof Error ? error.message : String(error); throw error; } },
    get providerName() { return 'Discord bot'; },
    get providerError() { return providerError; },
    get theme() { return theme; },
    get locale() { return getLocale(); },
    setLocale(value: Locale) { setLocale(value); },
    setTheme(value: RecordTheme) { theme = value; applyTheme(value); },
    importThemeFile,
    get activeServer() { return activeServer; },
    get activeChannel() { return activeChannel; },
    get activeServerId() { return activeServerId; },
    set activeServerId(value: string) { void selectServer(value); },
    selectServer,
    get channels() { return activeChannels; },
    get activeChannelId() { return activeChannelId; },
    set activeChannelId(value: string) { activeChannelId = value; void hydrateMessages(value).catch((error) => { providerError = error instanceof Error ? error.message : String(error); }); },
    get draft() { return draft; },
    set draft(value: string) { draft = value; },
    get perfMode() { return perfMode; },
    togglePerformance() { perfMode = perfMode === 'eco' ? 'normal' : 'eco'; persistSettings(); },
    get messages() { return messages; },
    get members() { return members; },
    sendMessage,
  };
}
