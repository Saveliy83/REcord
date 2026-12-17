<script lang="ts">
  import type { Channel, Server } from '../types/chat';
  import { t } from '../i18n/i18n.svelte';
  let { server, channels, activeChannelId, onSelect }: { server: Server; channels: Channel[]; activeChannelId: string; onSelect: (id: string) => void } = $props();
</script>
<aside class="channel-sidebar panel" aria-label={t('channels')}>
  <div class="server-heading"><div><span class="eyebrow">{t('provider')}</span><h1>{server.name}</h1></div><button class="icon-button" aria-label={t('serverMenu')}>•••</button></div>
  <div class="sidebar-section"><span class="section-label">{t('channelGroup')}</span>
    {#each channels as channel}<button class:active={channel.id === activeChannelId} class="channel-button" onclick={() => onSelect(channel.id)}><span class="channel-icon">{channel.kind === 'voice' ? '◖' : '#'}</span><span>{channel.name}</span>{#if channel.unreadCount > 0}<span class="channel-unread">{channel.unreadCount}</span>{/if}</button>{/each}
  </div>
  <div class="sidebar-footer"><div class="profile-card"><div class="avatar avatar-green">В</div><div class="profile-copy"><strong>{t('profile')}</strong><span>{t('mockAccount')}</span></div><button class="icon-button" aria-label={t('profileSettings')}>⚙</button></div></div>
</aside>
