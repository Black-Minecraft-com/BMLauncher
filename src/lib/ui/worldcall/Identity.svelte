<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { Profile } from './FriendProfiles.svelte.ts';

	let { name, profile, online = true }: { name: string; profile?: Profile; online?: boolean | null } = $props();
	const mode = $derived(online ? profile?.presence ?? 'online' : 'offline');
</script>

<span class="avatar">
	{#if profile?.avatar}<img src={profile.avatar} alt="" />{:else}{name.charAt(0).toUpperCase()}{/if}
	<i class={mode} aria-hidden="true"></i>
</span>
<span class="identity">
	<b>{name}</b>
	<small>{online === null ? t('friends.check') : online && profile?.note ? profile.note : t('profile.' + mode)}</small>
</span>

<style>
	.avatar { position: relative; display: grid; place-items: center; flex: none; width: 35px; height: 35px; border-radius: 50%; color: var(--ui-accent); background: var(--ui-accent-tint); font: 800 17px var(--ui-head); }
	img { width: 100%; height: 100%; border-radius: inherit; }
	.identity { min-width: 0; text-align: left; flex: 1; }
	b, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
	b { font-size: 14px; color: var(--ui-text-strong); }
	small { color: var(--ui-text-soft); font-size: 12px; font-weight: 500; line-height: 1.5; }
	i { position: absolute; bottom: -1px; right: -1px; width: 10px; height: 10px; border: 2px solid var(--ui-surface); border-radius: 50%; background: var(--ui-text-muted); box-sizing: content-box; }
	.online { background: #35bb81; }
	.quiet { background: #ee5969; }
	.quiet::after { content: ''; position: absolute; top: 4px; left: 2px; width: 6px; height: 2px; background: white; }
</style>
