import { invoke } from '@tauri-apps/api/core';
export const saveBotToken = (token: string) => invoke('save_bot_token', { token });
export const hasBotToken = () => invoke<boolean>('has_bot_token');
export const deleteBotToken = () => invoke('delete_bot_token');
