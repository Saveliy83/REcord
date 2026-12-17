import type { Channel, Message, Server } from '../types/chat';
import type { ChatProvider } from '../types/provider';

const servers: Server[] = [
  { id: 'mock-home', name: 'Дом', icon: 'Д', unreadCount: 0 },
  { id: 'mock-lab', name: 'Лаборатория', icon: 'Л', unreadCount: 3 },
  { id: 'mock-art', name: 'Творчество', icon: 'Т', unreadCount: 0 },
];

const channels: Record<string, Channel[]> = {
  'mock-home': [
    { id: 'general', name: 'общий', kind: 'text', unreadCount: 0 },
    { id: 'ideas', name: 'идеи', kind: 'text', unreadCount: 2 },
    { id: 'lounge', name: 'Гостиная', kind: 'voice', unreadCount: 0 },
  ],
};

const messages: Record<string, Message[]> = {
  general: [
    { id: 'welcome', author: 'REcord', initials: 'R', body: 'Добро пожаловать в MockProvider. Здесь можно безопасно проверить интерфейс без подключения к Discord.', timestamp: 'сегодня в 18:40', accent: 'violet' },
    { id: 'design', author: 'Алиса', initials: 'А', body: 'Стекло выглядит мягко. В режиме экономии эффект можно отключить одним переключателем.', timestamp: 'сегодня в 18:42', accent: 'blue' },
  ],
};

export const mockProvider: ChatProvider = {
  kind: 'mock',
  displayName: 'MockProvider',
  async connect() {},
  async disconnect() {},
  async listServers() { return servers; },
  async listChannels(serverId) { return channels[serverId] ?? []; },
  async listMessages(channelId) { return messages[channelId] ?? []; },
  async sendMessage(channelId, body) {
    const message: Message = { id: crypto.randomUUID(), author: 'Вы', initials: 'В', body, timestamp: 'только что', accent: 'green' };
    messages[channelId] ??= [];
    messages[channelId].push(message);
    return message;
  },
};
