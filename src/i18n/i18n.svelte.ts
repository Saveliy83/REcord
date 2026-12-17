import { loadSettings, saveSettings, type AppSettings } from '../services/settings';

export type Locale = 'ru' | 'en';

const messages = {
  ru: {
    servers: 'Серверы', channels: 'Каналы', serverMenu: 'Меню сервера', profileSettings: 'Настройки профиля',
    addServer: 'Добавить сервер', provider: 'MockProvider', channelGroup: 'КАНАЛЫ', profile: 'Вы', mockAccount: 'Mock account',
    search: 'Поиск', notifications: 'Уведомления', members: 'Участники', testChannel: 'Тестовый канал', normal: 'Normal', eco: 'Eco',
    messages: 'Сообщения', welcome: 'Добро пожаловать в MockProvider. Здесь можно безопасно проверить интерфейс без подключения к Discord.',
    glass: 'Стекло выглядит мягко. В режиме экономии эффект можно отключить одним переключателем.', channelStart: 'Это начало канала. MockProvider помогает разрабатывать интерфейс без доступа к аккаунту Discord.',
    attach: 'Добавить вложение', send: 'Отправить сообщение', hideMembers: 'Скрыть участников', online: 'В СЕТИ — 3', bot: 'бот-провайдер', exploring: 'исследует интерфейс', music: 'слушает музыку', localData: 'Локальные тестовые данные',
    theme: 'Тема', appearance: 'Внешний вид', importTheme: 'Импорт .record-theme.json', language: 'Язык', invalidTheme: 'Не удалось импортировать тему', expectedTheme: 'Ожидается файл .record-theme.json', invalidSchema: 'Некорректная схема темы',
    dark: 'Тёмная', light: 'Светлая', write: 'Написать в',
  },
  en: {
    servers: 'Servers', channels: 'Channels', serverMenu: 'Server menu', profileSettings: 'Profile settings',
    addServer: 'Add server', provider: 'MockProvider', channelGroup: 'CHANNELS', profile: 'You', mockAccount: 'Mock account',
    search: 'Search', notifications: 'Notifications', members: 'Members', testChannel: 'Test channel', normal: 'Normal', eco: 'Eco',
    messages: 'Messages', welcome: 'Welcome to MockProvider. Safely test the interface without connecting to Discord.',
    glass: 'The glass effect is soft. Eco mode can disable it with one switch.', channelStart: 'This is the beginning of the channel. MockProvider helps develop the interface without Discord account access.',
    attach: 'Add attachment', send: 'Send message', hideMembers: 'Hide members', online: 'ONLINE — 3', bot: 'provider bot', exploring: 'exploring the interface', music: 'listening to music', localData: 'Local test data',
    theme: 'Theme', appearance: 'Appearance', importTheme: 'Import .record-theme.json', language: 'Language', invalidTheme: 'Could not import theme', expectedTheme: 'Expected a .record-theme.json file', invalidSchema: 'Invalid theme schema',
    dark: 'Dark', light: 'Light', write: 'Write in',
  },
} as const;

const initialSettings = loadSettings();
let locale = $state<Locale>(initialSettings.locale);

export function getLocale(): Locale {
  return locale;
}

export function t(key: keyof typeof messages.ru): string {
  return messages[locale][key] ?? messages.ru[key];
}

export function setLocale(value: Locale): void {
  locale = value;
  const settings: AppSettings = loadSettings();
  saveSettings({ ...settings, locale: value });
  document.documentElement.lang = value;
}

document.documentElement.lang = initialSettings.locale;
