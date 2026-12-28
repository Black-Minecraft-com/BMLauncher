<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import ToneCat from '#lib/ui/ToneCat.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { applyPalette, PALETTES, readPalette, type PaletteId } from '#lib/ui/theme.ts';
	import { tip } from '#lib/ui/tooltip.ts';

	let palette = $state<PaletteId>(readPalette());

	function pickPalette(next: PaletteId) {
		palette = next;
		applyPalette(next);
	}
</script>

<SettingsGroup title={t('settings.paletteTitle')} hint={t('settings.paletteHint')}>
	<div class="cats">
		{#each PALETTES as p (p.id)}
			{@const name = t(`settings.palette.${p.id}`)}
			<button
				type="button"
				style:--ink={p.base}
				aria-pressed={palette === p.id}
				aria-label={name}
				use:tip={{ text: name, side: 'top' }}
				onclick={() => pickPalette(p.id)}
			>
				<ToneCat awake={palette === p.id} />
			</button>
		{/each}
		<b>{t(`settings.palette.${palette}`)}</b>
	</div>
</SettingsGroup>

<style>
	.cats {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px;
		margin: 6px 0 0 -7px;
	}

	button {
		padding: 7px;
		border: 0;
		border-radius: 10px;
		background: none;
		cursor: pointer;
	}

	b {
		margin-left: 10px;
		color: var(--ui-accent);
		font-size: 14px;
	}
</style>
