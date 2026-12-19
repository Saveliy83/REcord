import type { Channel, Message, Server } from './chat';

export type ProviderStatus = 'idle' | 'connecting' | 'ready' | 'offline' | 'error';

export interface ChatProvider {
  readonly kind: 'mock' | 'discord-bot' | 'matrix';
  readonly displayName: string;
  connect(): Promise<void>;
  disconnect(): Promise<void>;
  listServers(): Promise<Server[]>;
  listChannels(serverId: string): Promise<Channel[]>;
  listMessages(channelId: string): Promise<Message[]>;
  sendMessage(channelId: string, body: string): Promise<Message>;
  listMembers?(serverId: string): Promise<Array<{ id: string; name: string; online: boolean; status: string }>>;
}
