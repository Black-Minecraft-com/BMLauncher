<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { applyPalette, PALETTES, readPalette, type PaletteId } from '#lib/ui/theme.ts';

	let palette = $state<PaletteId>(readPalette());

	function pickPalette(next: PaletteId) {
		palette = next;
		applyPalette(next);
	}
</script>

<SettingsGroup title={t('settings.paletteTitle')} hint={t('settings.paletteHint')}>
	<div class="palettes">
		{#each PALETTES as p (p.id)}
			{@const on = palette === p.id}
			<button
				type="button"
				class="swatch ui-glass"
				class:swatch--active={on}
				style:--sw={p.base}
				style:--sw2={p.second}
				aria-pressed={on}
				onclick={() => pickPalette(p.id)}
			>
				<span class="swatch__preview" aria-hidden="true">
					<span class="swatch__row"><span class="swatch__dot"></span><span class="swatch__line"></span></span>
					<span class="swatch__body">
						<span class="swatch__line swatch__line--short"></span>
						<span class="swatch__bar"></span>
					</span>
				</span>
				<span class="swatch__label">
					<span class="swatch__radio" aria-hidden="true"></span>
					{t(`settings.palette.${p.id}`)}
				</span>
			</button>
		{/each}
	</div>
</SettingsGroup>

<style>
	.palettes {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
		gap: 10px;
		margin-top: 10px;
	}

	.swatch {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 10px;
		border: 0;
		border-radius: var(--ui-radius);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
		transition:
			color 0.15s ease,
			transform 0.15s ease;
	}

	.swatch:hover {
		color: var(--ui-text-strong);
	}

	.swatch:active {
		transform: scale(0.97);
	}

	.swatch--active,
	.swatch--active:hover {
		color: var(--sw);
	}

	.swatch__preview {
		display: flex;
		flex-direction: column;
		gap: 6px;
		height: 62px;
		padding: 8px;
		border-radius: 8px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.swatch__row {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.swatch__dot {
		width: 9px;
		height: 9px;
		border-radius: 50%;
		background: var(--sw);
	}

	.swatch__line {
		width: 40px;
		height: 4px;
		border-radius: 2px;
		background: color-mix(in srgb, var(--ui-text-muted) 35%, transparent);
	}

	.swatch__line--short {
		width: 48px;
		opacity: 0.6;
	}

	.swatch__body {
		display: flex;
		flex: 1;
		flex-direction: column;
		justify-content: space-between;
		padding: 5px;
		border-radius: 5px;
		background: color-mix(in srgb, var(--ui-text-muted) 10%, transparent);
	}

	.swatch__bar {
		height: 9px;
		border-radius: 3px;
		background: linear-gradient(135deg, var(--sw), var(--sw2));
	}

	.swatch__label {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.swatch__radio {
		flex-shrink: 0;
		width: 14px;
		height: 14px;
		border-radius: 50%;
		box-shadow: inset 0 0 0 2px currentColor;
		transition: box-shadow 0.15s ease;
	}

	.swatch--active .swatch__radio {
		box-shadow:
			inset 0 0 0 2px currentColor,
			inset 0 0 0 4px var(--ui-surface),
			inset 0 0 0 7px currentColor;
	}
</style>
