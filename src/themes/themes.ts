export interface RecordTheme {
  schemaVersion: 1;
  id: string;
  name: string;
  accent: string;
  surface: string;
  background: string;
}

export const themes: RecordTheme[] = [
  { schemaVersion: 1, id: 'dark', name: 'Тёмная', accent: '#7adcb6', surface: '#151925', background: '#0d1018' },
  { schemaVersion: 1, id: 'light', name: 'Светлая', accent: '#4c6fff', surface: '#f4f6fb', background: '#e9edf7' },
];

export function validateTheme(value: unknown): value is RecordTheme {
  if (!value || typeof value !== 'object') return false;
  const theme = value as Partial<RecordTheme>;
  return theme.schemaVersion === 1 && typeof theme.id === 'string' && typeof theme.name === 'string'
    && typeof theme.accent === 'string' && typeof theme.surface === 'string' && typeof theme.background === 'string';
}

export function applyTheme(theme: RecordTheme): void {
  const root = document.documentElement;
  root.style.setProperty('--record-accent', theme.accent);
  root.style.setProperty('--record-surface', theme.surface);
  root.style.setProperty('--record-background', theme.background);
  root.dataset.theme = theme.id;
}

export async function importTheme(file: File): Promise<RecordTheme> {
  if (!file.name.endsWith('.record-theme.json')) throw new Error('Ожидается файл .record-theme.json');
  const value: unknown = JSON.parse(await file.text());
  if (!validateTheme(value)) throw new Error('Некорректная схема темы');
  return value;
}

export function exportTheme(theme: RecordTheme): Blob {
  return new Blob([JSON.stringify(theme, null, 2)], { type: 'application/json' });
}
