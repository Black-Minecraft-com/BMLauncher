<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { storage } from '#lib/ui/storage/storage.svelte.ts';

	let { full = false }: { full?: boolean } = $props();

	const vault = $derived(storage.info?.vault ?? null);
	const lines = $derived.by(() => {
		if (!vault) return [];
		const out: string[] = [];
		if (vault.unreadable) out.push(t('storage.vault.unreadable'));
		if (!vault.encrypted) out.push(t('storage.vault.plain'));
		else if (vault.portable && vault.otherComputers) out.push(t('storage.vault.otherComputers'));
		else if (vault.portable && full) out.push(t('storage.vault.portable'));
		return out;
	});

	onMount(() => {
		if (!storage.info) void storage.load();
	});
</script>

{#each lines as line (line)}
	<div class="vault">
		<PixelSays>{line}</PixelSays>
	</div>
{/each}

<style>
	.vault {
		margin-top: 10px;
	}
</style>
