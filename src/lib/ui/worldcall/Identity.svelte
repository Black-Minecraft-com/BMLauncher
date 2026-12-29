<script lang="ts">
	import { Globe } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { Profile } from './FriendProfiles.svelte.ts';
	import PresenceDot from './PresenceDot.svelte';

	let { name, profile, online = true, world = null }: { name: string; profile?: Profile; online?: boolean | null; world?: string | null } = $props();
	const mode = $derived(online ? profile?.presence ?? 'online' : 'offline');
</script>

<span class="avatar">
	{#if profile?.avatar}<img src={profile.avatar} alt="" />{:else}{name.charAt(0).toUpperCase()}{/if}
	<PresenceDot {mode} />
</span>
<span class="identity">
	<b>{name}</b>
	<small class:world={!!world} aria-label={world ? t('friends.world', { name: world }) : undefined}>{#if world}<Globe size={12} /><span>{world}</span>{:else}{online === null ? t('friends.check') : online && profile?.note ? profile.note : t('profile.' + mode)}{/if}</small>
</span>

<style>
	.avatar { position: relative; display: grid; place-items: center; flex: none; width: var(--face, 35px); height: var(--face, 35px); border-radius: 50%; color: var(--ui-accent); background: var(--ui-accent-tint); font: 800 17px var(--ui-head); }
	img { width: 100%; height: 100%; border-radius: inherit; }
	.identity { min-width: 0; text-align: left; flex: 1; }
	b, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
	b { font-size: 14px; color: var(--ui-text-strong); }
	small { color: var(--ui-text-soft); font-size: 12px; font-weight: 500; line-height: 1.5; }
	.world { display: flex; align-items: center; gap: 4px; color: var(--ui-accent); }
	.world :global(svg) { flex: none; }
	.world span { overflow: hidden; text-overflow: ellipsis; }
</style>
