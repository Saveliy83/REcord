import { invoke } from '@tauri-apps/api/core';

export interface DiscordServer { id: string; name: string; icon?: string; }
export interface DiscordChannel { id: string; name: string; kind: number; parent_id?: string; position: number; }
export interface DiscordServerSettings { id: string; name: string; description?: string; icon?: string; verification_level: number; default_message_notifications: number; }
export interface DiscordMessage { id: string; channel_id: string; author: string; body: string; timestamp: string; }
export interface DiscordMember { id: string; name: string; online: boolean; status: string; }
export interface DiscordRole { id: string; name: string; color: number; position: number; permissions: string; managed: boolean; }

export const listDiscordServers = () => invoke<DiscordServer[]>('discord_list_servers');
export const listDiscordChannels = (serverId: string) => invoke<DiscordChannel[]>('discord_list_channels', { serverId });
export const createDiscordChannel = (serverId: string, input: { name: string; kind: number; parent_id?: string; topic?: string; rate_limit_per_user?: number }) => invoke<DiscordChannel>('discord_create_channel', { serverId, ...input });
export const updateDiscordChannel = (channelId: string, changes: { name?: string; kind?: number; parent_id?: string; position?: number; topic?: string; rate_limit_per_user?: number }) => invoke<DiscordChannel>('discord_update_channel', { channelId, ...changes });
export const deleteDiscordChannel = (channelId: string) => invoke<void>('discord_delete_channel', { channelId });
export const getDiscordServerSettings = (serverId: string) => invoke<DiscordServerSettings>('discord_get_server_settings', { serverId });
export const updateDiscordServerSettings = (serverId: string, changes: { name?: string; description?: string; verification_level?: number; default_message_notifications?: number }) => invoke<DiscordServerSettings>('discord_update_server_settings', { serverId, ...changes });
export const listDiscordMessages = (channelId: string, limit = 50) => invoke<DiscordMessage[]>('discord_list_messages', { channelId, limit });
export const sendDiscordMessage = (channelId: string, content: string) => invoke<DiscordMessage>('discord_send_message', { channelId, content });
export const editDiscordMessage = (channelId: string, messageId: string, content: string) => invoke<DiscordMessage>('discord_edit_message', { channelId, messageId, content });
export const deleteDiscordMessage = (channelId: string, messageId: string) => invoke<void>('discord_delete_message', { channelId, messageId });
export const pinDiscordMessage = (channelId: string, messageId: string, pinned: boolean) => invoke<void>('discord_pin_message', { channelId, messageId, pinned });
export const listDiscordMembers = (serverId: string) => invoke<DiscordMember[]>('discord_list_members', { serverId, limit: 1000 });
export const listDiscordRoles = (serverId: string) => invoke<DiscordRole[]>('discord_list_roles', { serverId });
export const updateDiscordRole = (serverId: string, roleId: string, changes: { name?: string; color?: number; permissions?: string }) => invoke<DiscordRole>('discord_update_role', { serverId, roleId, ...changes });
export const connectDiscordGateway = () => invoke<string>('discord_gateway_connect');
