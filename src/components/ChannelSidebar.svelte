<script lang="ts">
  import type { Channel, Server } from '../types/chat';
  import { t } from '../i18n/i18n.svelte';
  let { server, channels, providerName, providerError, onRefresh, activeChannelId, onSelect, onManage, onProfile }: { server: Server; channels: Channel[]; providerName: string; providerError: string; onRefresh: () => void; activeChannelId: string; onSelect: (id: string) => void; onManage: () => void; onProfile: () => void } = $props();
</script>
<aside class="channel-sidebar panel" aria-label={t('channels')}>
  <div class="server-heading"><div><span class="eyebrow">{providerName}</span><h1>{server.name}</h1></div><div><button class="icon-button" aria-label="Обновить" onclick={onRefresh}>↻</button><button class="icon-button" aria-label={t('serverMenu')} onclick={onManage}>•••</button></div></div>
  {#if providerError}<p class="provider-error">{providerError}</p>{/if}
  <div class="sidebar-section"><span class="section-label">Каналы сервера</span>
    {#each channels.filter((channel) => channel.kind === 'category') as category}
      <span class="channel-category">{category.name}</span>
      {#each channels.filter((channel) => channel.parentId === category.id) as channel}
        <button class:active={channel.id === activeChannelId} class="channel-button" onclick={() => onSelect(channel.id)}><span class="channel-icon">{channel.kind === 'voice' ? '◖' : '#'}</span><span>{channel.name}</span>{#if channel.unreadCount > 0}<span class="channel-unread">{channel.unreadCount}</span>{/if}</button>
      {/each}
    {/each}
    {#each channels.filter((channel) => channel.kind !== 'category' && !channel.parentId) as channel}
      <button class:active={channel.id === activeChannelId} class="channel-button" onclick={() => onSelect(channel.id)}><span class="channel-icon">{channel.kind === 'voice' ? '◖' : '#'}</span><span>{channel.name}</span>{#if channel.unreadCount > 0}<span class="channel-unread">{channel.unreadCount}</span>{/if}</button>
    {/each}
  </div>
  <div class="sidebar-footer"><div class="profile-card"><div class="avatar avatar-green">В</div><div class="profile-copy"><strong>{t('profile')}</strong><span>{t('mockAccount')}</span></div><button class="icon-button" aria-label={t('profileSettings')} onclick={onProfile}>⚙</button></div></div>
</aside>

