<script lang="ts">
	import { onMount } from 'svelte';
	import { Cpu } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';

	type Gpu = { name: string; memoryMb: number; fast: boolean; saver: boolean };

	let { linux = false, count = $bindable(0) }: { linux?: boolean; count?: number } = $props();

	let gpus = $state<Gpu[]>([]);
	let loaded = $state(false);

	function vram(mb: number): string {
		if (mb < 1024) return t('unit.mb', { v: mb });
		const v = Math.round(mb / 1024);
		return t('unit.gb', { v });
	}

	onMount(() => {
		if (!isTauriAvailable()) return;
		void invoke<Gpu[]>('system_gpus')
			.then((list) => {
				gpus = list;
				count = list.length;
			})
			.catch(() => {})
			.finally(() => (loaded = true));
	});
</script>

{#if loaded}
	{#if gpus.length === 1}
		<PixelSays>{t('settings.gpu.one', { name: gpus[0].name })}</PixelSays>
	{:else}
		<PixelSays>{t(linux ? 'settings.gpu.pixelLinux' : 'settings.gpu.pixel')}</PixelSays>
	{/if}
{/if}

{#if gpus.length}
	<ul class="gpus">
		{#each gpus as g, i (i)}
			<li class="gpu" class:gpu--fast={g.fast}>
				<Cpu size={16} />
				<span class="gpu__name">{g.name}</span>
				{#if g.memoryMb > 0}<span class="gpu__vram">{t('settings.gpu.vram', { value: vram(g.memoryMb) })}</span>{/if}
				{#if g.fast}<span class="gpu__tag gpu__tag--fast">{t('settings.gpu.fast')}</span>{/if}
				{#if g.saver}<span class="gpu__tag">{t('settings.gpu.saver')}</span>{/if}
			</li>
		{/each}
	</ul>
{/if}

<style>
	.gpus {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin: 12px 0 0;
		padding: 0;
		list-style: none;
	}

	.gpu {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 12px;
		border-radius: 10px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.gpu--fast {
		box-shadow:
			var(--ui-glass),
			inset 0 0 0 1px color-mix(in srgb, var(--ui-accent) 40%, transparent);
	}

	.gpu__name {
		color: var(--ui-text-strong);
		font-weight: 600;
	}

	.gpu__vram {
		color: var(--ui-text-muted);
		font-variant-numeric: tabular-nums;
	}

	.gpu__tag {
		margin-left: auto;
		padding: 1px 8px;
		border-radius: 999px;
		background: var(--ui-chip);
		color: var(--ui-text-soft);
		font-size: 11px;
		font-weight: 700;
	}

	.gpu__tag--fast {
		background: var(--ui-accent-tint);
		color: var(--ui-text-strong);
	}

	.gpu__tag + .gpu__tag {
		margin-left: 0;
	}
</style>
