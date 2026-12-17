<script lang="ts">import { t } from '../i18n/i18n.svelte';</script>
<aside class="member-sidebar panel" aria-label={t('members')}>
  <div class="member-heading"><span class="section-label">{t('members')} — 3</span><button class="icon-button" aria-label={t('hideMembers')}>×</button></div>
  <div class="member-group"><span class="group-label">{t('online')}</span><div class="member"><div class="avatar avatar-green">R</div><div><strong>REcord</strong><span>{t('bot')}</span></div><i class="online"></i></div><div class="member"><div class="avatar avatar-blue">А</div><div><strong>Алиса</strong><span>{t('exploring')}</span></div><i class="online"></i></div><div class="member"><div class="avatar avatar-violet">М</div><div><strong>Макс</strong><span>{t('music')}</span></div><i class="online"></i></div></div>
  <div class="provider-note"><span class="provider-icon">◈</span><div><strong>{t('provider')}</strong><p>{t('localData')}</p></div></div>
</aside>
