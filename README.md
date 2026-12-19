# REcord

REcord — независимый desktop-клиент для управления и диагностики Discord-ботов. Он показывает доступные боту серверы, категории, каналы, участников и статусы, загружает историю сообщений и отправляет сообщения через Discord API.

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

## Как работает Discord-интеграция

DiscordBotProvider работает только через bot account, REST API v10 и Gateway. Bot token хранится в Windows Credential Manager и не записывается в файлы или логи. Пользовательские токены и self-bot-механики не используются.

## Быстрый старт

1. Создайте Discord application и bot в Developer Portal.
2. Добавьте бота на нужный сервер с правами `View Channels`, `Read Message History` и `Send Messages`.
3. Включите в разделе Bot → Privileged Gateway Intents intents `Server Members`, `Presence` и `Message Content`.
4. Вставьте bot token в панели REcord и нажмите «Сохранить».
5. Нажмите обновление рядом с названием сервера.

## Состояние MVP

Готовы визуальная оболочка, Credential Manager, DiscordBotProvider, загрузка серверов, категорий, каналов, участников и сообщений, статусы online через Gateway intents, отправка сообщений, Gateway heartbeat и reconnect, rate-limit обработка, локализация и режим экономии.
