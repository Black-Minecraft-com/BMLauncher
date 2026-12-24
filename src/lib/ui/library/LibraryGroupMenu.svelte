<script lang="ts">
	import { Check, Layers } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Menu from '#lib/ui/Menu.svelte';
	import type { LibraryPrefs } from './libraryPrefs.svelte.ts';
	import { GROUP_MODES } from './libraryTypes.ts';

	let { prefs }: { prefs: LibraryPrefs } = $props();
</script>

<Menu label={t('library.group')} text={t(`library.group.${prefs.group}`)} icon={Layers} align="right">
	{#snippet children(close)}
		{#each GROUP_MODES as mode (mode)}
			<button type="button" class="menu-item" onclick={() => (prefs.setGroup(mode), close())}>
				<span class="pick">{#if prefs.group === mode}<Check size={15} />{/if}</span>
				{t(`library.group.${mode}`)}
			</button>
		{/each}
	{/snippet}
</Menu>

<style>
	.pick {
		display: inline-flex;
		width: 15px;
		color: var(--ui-text-strong);
	}
</style>
