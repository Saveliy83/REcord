export type PerformanceMode = 'normal' | 'eco';

export interface AppSettings {
  schemaVersion: 1;
  performanceMode: PerformanceMode;
  locale: 'ru' | 'en';
  notificationsEnabled: boolean;
  themeId: string;
}

const defaults: AppSettings = {
  schemaVersion: 1,
  performanceMode: 'normal',
  locale: 'ru',
  notificationsEnabled: true,
  themeId: 'dark',
};

const storageKey = 'record.settings.v1';

export function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(storageKey);
    if (!raw) return { ...defaults };
    const value = JSON.parse(raw) as Partial<AppSettings>;
    return {
      ...defaults,
      ...value,
      performanceMode: value.performanceMode === 'eco' ? 'eco' : 'normal',
      locale: value.locale === 'en' ? 'en' : 'ru',
      notificationsEnabled: value.notificationsEnabled !== false,
      themeId: typeof value.themeId === 'string' ? value.themeId : defaults.themeId,
    };
  } catch {
    return { ...defaults };
  }
}

export function saveSettings(settings: AppSettings): void {
  localStorage.setItem(storageKey, JSON.stringify(settings));
}
