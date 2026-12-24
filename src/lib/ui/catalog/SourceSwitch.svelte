<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { CatalogSource } from './catalogSource.svelte.ts';
	import SourceLogo from './SourceLogo.svelte';

	let { value, onpick }: { value: CatalogSource; onpick: (next: CatalogSource) => void } = $props();

	const SOURCES: readonly { id: CatalogSource; label: string }[] = [
		{ id: 'modrinth', label: 'Modrinth' },
		{ id: 'curseforge', label: 'CurseForge' }
	];
</script>

<div class="sources" role="tablist" aria-label={t('catalog.source')}>
	{#each SOURCES as s (s.id)}
		<button
			type="button"
			role="tab"
			class="source source--{s.id}"
			class:source--active={value === s.id}
			aria-selected={value === s.id}
			use:tip={{ text: t(`catalog.source.${s.id}`), side: 'bottom' }}
			onclick={() => value !== s.id && onpick(s.id)}
		>
			<span class="source__badge"><SourceLogo source={s.id} size={17} /></span>
			{s.label}
		</button>
	{/each}
</div>

<style>
	.sources {
		display: inline-flex;
		gap: 8px;
	}

	.source {
		--brand: #1bd96a;
		display: inline-flex;
		align-items: center;
		gap: 9px;
		padding: 5px 14px 5px 5px;
		border: 0;
		border-radius: 11px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 14px;
		font-weight: 600;
		cursor: pointer;
		transition:
			background 0.15s ease,
			color 0.15s ease,
			box-shadow 0.15s ease;
	}

	.source--curseforge {
		--brand: #f16436;
	}

	.source:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.source--active,
	.source--active:hover {
		background: color-mix(in srgb, var(--brand) 14%, var(--ui-surface));
		box-shadow:
			inset 0 0 0 2px var(--brand),
			var(--ui-sticker-small);
		color: var(--ui-text-strong);
	}

	.source__badge {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border-radius: 8px;
		background: color-mix(in srgb, var(--brand) 16%, transparent);
		color: var(--brand);
		transition:
			background 0.15s ease,
			color 0.15s ease;
	}

	.source--active .source__badge {
		background: var(--brand);
		color: #fff;
	}
</style>
