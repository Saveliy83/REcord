export type ProviderKind = 'mock' | 'discord-bot' | 'matrix';

export interface Server {
  id: string;
  name: string;
  icon: string;
  unreadCount: number;
}

export interface Channel {
  id: string;
  name: string;
  kind: 'text' | 'voice';
  unreadCount: number;
}

export interface Message {
  id: string;
  author: string;
  initials: string;
  body: string;
  timestamp: string;
  accent: string;
}
