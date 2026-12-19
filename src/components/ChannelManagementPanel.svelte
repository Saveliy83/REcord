<script lang="ts">
  import type { Channel, Server } from '../types/chat';
  import { createDiscordChannel, deleteDiscordChannel, getDiscordServerSettings, updateDiscordChannel, updateDiscordServerSettings } from '../services/discord';
  let { server, channels, activeChannel, onChanged }: { server: Server; channels: Channel[]; activeChannel: Channel; onChanged: () => void } = $props();
  let name = $state(''); let topic = $state(''); let slowmode = $state(0); let parentId = $state('');
  let serverName = $state(''); let description = $state(''); let verification = $state(0); let notice = $state(''); let busy = $state(false);
  $effect(() => { name = activeChannel.name; parentId = activeChannel.parentId ?? ''; serverName = server.name; });
  const categories = $derived(channels.filter((channel) => channel.kind === 'category'));
  async function editChannel() { busy = true; notice = ''; try { await updateDiscordChannel(activeChannel.id, { name, topic, parent_id: parentId || undefined, rate_limit_per_user: slowmode }); notice = 'Канал обновлён'; onChanged(); } catch (error) { notice = String(error); } finally { busy = false; } }
  async function createChannel() { busy = true; notice = ''; try { await createDiscordChannel(server.id, { name: name || 'новый-канал', kind: 0, parent_id: parentId || undefined, topic, rate_limit_per_user: slowmode }); notice = 'Канал создан'; onChanged(); } catch (error) { notice = String(error); } finally { busy = false; } }
  async function removeChannel() { if (!confirm(`Удалить канал «${activeChannel.name}»?`)) return; busy = true; try { await deleteDiscordChannel(activeChannel.id); notice = 'Канал удалён'; onChanged(); } catch (error) { notice = String(error); } finally { busy = false; } }
  async function loadServer() { try { const settings = await getDiscordServerSettings(server.id); serverName = settings.name; description = settings.description ?? ''; verification = settings.verification_level; } catch (error) { notice = String(error); } }
  async function saveServer() { busy = true; try { await updateDiscordServerSettings(server.id, { name: serverName, description, verification_level: verification }); notice = 'Настройки сервера сохранены'; onChanged(); } catch (error) { notice = String(error); } finally { busy = false; } }
  loadServer();
</script>
<section class="management-panel panel">
  <header><div><span class="eyebrow">АДМИНИСТРИРОВАНИЕ</span><h2>Сервер и каналы</h2></div><button class="icon-button" onclick={onChanged}>×</button></header>
  <div class="management-grid">
    <div><h3>Канал</h3><label>Название<input bind:value={name} maxlength="100" /></label><label>Тема<input bind:value={topic} maxlength="1024" placeholder="Необязательно" /></label><label>Категория<select bind:value={parentId}><option value="">Без категории</option>{#each categories as category}<option value={category.id}>{category.name}</option>{/each}</select></label><label>Slowmode<select bind:value={slowmode}><option value={0}>Выключен</option><option value={5}>5 секунд</option><option value={10}>10 секунд</option><option value={30}>30 секунд</option><option value={60}>1 минута</option><option value={300}>5 минут</option></select></label><div class="management-actions"><button onclick={editChannel} disabled={busy}>Сохранить канал</button><button onclick={createChannel} disabled={busy}>Создать текстовый канал</button><button class="danger" onclick={removeChannel} disabled={busy}>Удалить</button></div></div>
    <div><h3>Сервер</h3><label>Название<input bind:value={serverName} maxlength="100" /></label><label>Описание<textarea bind:value={description} maxlength="120" rows="3"></textarea></label><label>Уровень проверки<select bind:value={verification}><option value={0}>Нет</option><option value={1}>Низкий</option><option value={2}>Средний</option><option value={3}>Высокий</option><option value={4}>Самый высокий</option></select></label><button onclick={saveServer} disabled={busy}>Сохранить сервер</button></div>
  </div>{#if notice}<p class="management-notice">{notice}</p>{/if}
</section>


