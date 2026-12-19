<script lang="ts">import { t } from '../i18n/i18n.svelte'; import type { DiscordMember } from '../services/discord'; let { members = [], visible = true, onHide }: { members?: DiscordMember[]; visible?: boolean; onHide?: () => void } = $props();</script>
{#if visible}<aside class="member-sidebar panel" aria-label={t('members')}>
  <div class="member-heading"><span class="section-label">{t('members')}</span><button class="icon-button" aria-label={t('hideMembers')} onclick={onHide}>×</button></div>
  <div class="member-list">
    <div class="member-group"><span class="group-label">{t('online')} — {members.filter((member) => member.online).length}</span>{#each members.filter((member) => member.online) as member}<div class="member"><div class="avatar avatar-blue">{member.name.slice(0, 1).toUpperCase()}</div><div><strong>{member.name}</strong><span>{t('online')}</span></div><i class="online"></i></div>{/each}</div>
    <div class="member-group"><span class="group-label">Не в сети — {members.filter((member) => !member.online).length}</span>{#each members.filter((member) => !member.online) as member}<div class="member"><div class="avatar avatar-blue">{member.name.slice(0, 1).toUpperCase()}</div><div><strong>{member.name}</strong><span>{member.status === 'offline' ? 'Не в сети' : member.status}</span></div></div>{/each}</div>
  </div>
</aside>{/if}


