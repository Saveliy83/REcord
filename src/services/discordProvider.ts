import type { Channel, Message, Server } from '../types/chat';
import type { ChatProvider } from '../types/provider';
import { listDiscordChannels, listDiscordMembers, listDiscordMessages, listDiscordServers, sendDiscordMessage } from './discord';

function channelKind(kind: number): Channel['kind'] {
  if (kind === 4) return 'category';
  if (kind === 2 || kind === 13 || kind === 15) return 'voice';
  return 'text';
}

function toMessage(message: Awaited<ReturnType<typeof listDiscordMessages>>[number]): Message {
  return {
    id: message.id,
    author: message.author,
    initials: message.author.trim().slice(0, 1).toUpperCase() || '?',
    body: message.body,
    timestamp: new Date(message.timestamp).toLocaleString(),
    accent: 'blue',
  };
}

export const discordBotProvider: ChatProvider = {
  kind: 'discord-bot',
  displayName: 'Discord bot',
  async connect() {},
  async disconnect() {},
  async listServers(): Promise<Server[]> {
    return (await listDiscordServers()).map((server) => ({
      id: server.id,
      name: server.name,
      icon: server.name.trim().slice(0, 1).toUpperCase() || '•',
      unreadCount: 0,
    }));
  },
  async listChannels(serverId: string): Promise<Channel[]> {
    return (await listDiscordChannels(serverId))
      .map((channel) => ({
        id: channel.id,
        name: channel.name,
        kind: channelKind(channel.kind),
        parentId: channel.parent_id,
        position: channel.position,
        unreadCount: 0,
      }))
      .sort((left, right) => (left.position ?? 0) - (right.position ?? 0));
  },
  async listMessages(channelId: string): Promise<Message[]> {
    const messages = await listDiscordMessages(channelId);
    return messages.reverse().map(toMessage);
  },
  async listMembers(serverId: string) { return listDiscordMembers(serverId); },
  async sendMessage(channelId: string, body: string): Promise<Message> {
    return toMessage(await sendDiscordMessage(channelId, body));
  },
};
