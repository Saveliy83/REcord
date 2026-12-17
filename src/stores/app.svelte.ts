import type { Channel, Message, Server } from '../types/chat';
import { mockProvider } from '../services/mockProvider';
import { loadSettings, saveSettings, type PerformanceMode } from '../services/settings';
import { applyTheme, importTheme, themes, type RecordTheme } from '../themes/themes';
import { cacheMessage, loadCachedMessages } from '../services/storage';
import { getLocale, setLocale, type Locale } from '../i18n/i18n.svelte';

export const servers: Server[] = [
  { id: 'mock-home', name: 'Дом', icon: 'Д', unreadCount: 0 },
  { id: 'mock-lab', name: 'Лаборатория', icon: 'Л', unreadCount: 3 },
  { id: 'mock-art', name: 'Творчество', icon: 'Т', unreadCount: 0 },
];

export const channels: Channel[] = [
  { id: 'general', name: 'общий', kind: 'text', unreadCount: 0 },
  { id: 'ideas', name: 'идеи', kind: 'text', unreadCount: 2 },
  { id: 'lounge', name: 'Гостиная', kind: 'voice', unreadCount: 0 },
];

export function createAppStore() {
  let activeServerId = $state('mock-home');
  let activeChannelId = $state('general');
  let draft = $state('');
  let perfMode = $state<PerformanceMode>(loadSettings().performanceMode);
  const initialSettings = loadSettings();
  const initialTheme = themes.find((item) => item.id === initialSettings.themeId) ?? themes[0];
  let theme = $state<RecordTheme>(initialTheme);
  applyTheme(initialTheme);
  let messages = $state<Message[]>([
    { id: 'welcome', author: 'REcord', initials: 'R', body: 'Добро пожаловать в MockProvider. Здесь можно безопасно проверить интерфейс без подключения к Discord.', timestamp: 'сегодня в 18:40', accent: 'violet' },
    { id: 'design', author: 'Алиса', initials: 'А', body: 'Стекло выглядит мягко. В режиме экономии эффект можно отключить одним переключателем.', timestamp: 'сегодня в 18:42', accent: 'blue' },
  ]);

  async function hydrateMessages(channelId: string) {
    const cached = await loadCachedMessages(channelId);
    if (cached.length > 0) messages = cached;
  }

  void hydrateMessages('general');

  const activeServer = $derived(servers.find((server) => server.id === activeServerId) ?? servers[0]);
  const activeChannel = $derived(channels.find((channel) => channel.id === activeChannelId) ?? channels[0]);

  function persistSettings() {
    saveSettings({ schemaVersion: 1, performanceMode: perfMode, locale: getLocale(), notificationsEnabled: true, themeId: theme.id });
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
    messages.push(await mockProvider.sendMessage(activeChannelId, body));
    void cacheMessage(activeChannelId, messages[messages.length - 1]);
    persistSettings();
    draft = '';
  }

  return {
    get theme() { return theme; },
    get locale() { return getLocale(); },
    setLocale(value: Locale) { setLocale(value); },
    setTheme(value: RecordTheme) { theme = value; applyTheme(value); },
    importThemeFile,
    get activeServer() { return activeServer; },
    get activeChannel() { return activeChannel; },
    get activeServerId() { return activeServerId; },
    set activeServerId(value: string) { activeServerId = value; },
    get activeChannelId() { return activeChannelId; },
    set activeChannelId(value: string) { activeChannelId = value; void hydrateMessages(value); },
    get draft() { return draft; },
    set draft(value: string) { draft = value; },
    get perfMode() { return perfMode; },
    togglePerformance() { perfMode = perfMode === 'eco' ? 'normal' : 'eco'; persistSettings(); },
    get messages() { return messages; },
    sendMessage,
  };
}
