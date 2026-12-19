import { invoke } from '@tauri-apps/api/core';

export interface DiscordServer { id: string; name: string; icon?: string; }
export interface DiscordChannel { id: string; name: string; kind: number; parent_id?: string; position: number; }
export interface DiscordMessage { id: string; channel_id: string; author: string; body: string; timestamp: string; }
export interface DiscordMember { id: string; name: string; online: boolean; }

export const listDiscordServers = () => invoke<DiscordServer[]>('discord_list_servers');
export const listDiscordChannels = (serverId: string) => invoke<DiscordChannel[]>('discord_list_channels', { serverId });
export const listDiscordMessages = (channelId: string, limit = 50) => invoke<DiscordMessage[]>('discord_list_messages', { channelId, limit });
export const sendDiscordMessage = (channelId: string, content: string) => invoke<DiscordMessage>('discord_send_message', { channelId, content });
export const listDiscordMembers = (serverId: string) => invoke<DiscordMember[]>('discord_list_members', { serverId, limit: 1000 });
export const connectDiscordGateway = () => invoke<string>('discord_gateway_connect');
