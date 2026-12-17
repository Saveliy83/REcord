# REcord

REcord — независимый desktop-клиент с провайдерной архитектурой. Текущий MVP работает на локальном MockProvider и показывает стеклянный интерфейс, каналы, сообщения, режим Eco и сохранение настроек.

## Стек

- Tauri 2 и Rust
- Svelte 5, TypeScript и Vite
- Vanilla CSS

## Запуск после установки инструментов

```text
npm install
npm run tauri dev
```

Для сборки frontend используется `npm run build`.

## Границы Discord-интеграции

Планируемый DiscordBotProvider работает через bot account, REST и Gateway. Пользовательские токены, self-bot-механики и вход в обычный аккаунт Discord не используются. Личные сообщения пользователя, список друзей и пользовательские видеозвонки Discord требуют отдельного провайдера.

## Состояние MVP

MockProvider, визуальная оболочка, локальная отправка сообщений и сохранение режима производительности готовы. SQLite, Credential Manager, OAuth2 PKCE и DiscordBotProvider входят в следующие этапы архитектурного плана.
