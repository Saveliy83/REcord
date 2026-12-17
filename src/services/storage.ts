import { invoke } from '@tauri-apps/api/core';
import type { Message } from '../types/chat';

interface CachedMessage {
  id: string;
  channel_id: string;
  author: string;
  body: string;
  timestamp: string;
}

function toCached(channelId: string, message: Message): CachedMessage {
  return { id: message.id, channel_id: channelId, author: message.author, body: message.body, timestamp: message.timestamp };
}

function fromCached(message: CachedMessage): Message {
  return { id: message.id, author: message.author, initials: message.author.slice(0, 1), body: message.body, timestamp: message.timestamp, accent: 'blue' };
}

export async function loadCachedMessages(channelId: string): Promise<Message[]> {
  try {
    const messages = await invoke<CachedMessage[]>('cached_messages', { channelId });
    return messages.map(fromCached);
  } catch {
    return [];
  }
}

export async function cacheMessage(channelId: string, message: Message): Promise<void> {
  try {
    await invoke('cache_message', { message: toCached(channelId, message) });
  } catch {
    // Browser preview and first launch can run without the Tauri backend.
  }
}

export async function clearMessageCache(): Promise<void> {
  await invoke('clear_cache');
}
