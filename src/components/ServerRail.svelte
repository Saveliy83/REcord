<script lang="ts">
  import type { Server } from '../types/chat';
  import { t } from '../i18n/i18n.svelte';
  let { servers, activeServerId, onSelect, onAdd }: { servers: Server[]; activeServerId: string; onSelect: (id: string) => void; onAdd: () => void } = $props();
</script>
<aside class="server-rail panel" aria-label={t('servers')}>
  <div class="brand-mark" aria-label="REcord">R</div><div class="rail-divider"></div>
  {#each servers as server}
    <button class:active={server.id === activeServerId} class="server-button" aria-label={server.name} title={server.name} onclick={() => onSelect(server.id)}>
      {server.icon}{#if server.unreadCount > 0}<span class="unread-dot">{server.unreadCount}</span>{/if}
    </button>
  {/each}
  <button class="add-button" aria-label={t('addServer')} onclick={onAdd}>+</button>
</aside>

