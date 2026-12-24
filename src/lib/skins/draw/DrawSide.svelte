<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import type { Variant } from '../api.ts';
	import ColorField from './ColorField.svelte';
	import { css, hsvToRgb } from './color.ts';
	import DrawDoll from './DrawDoll.svelte';
	import { drawing } from './drawing.svelte.ts';
	import { SIZES } from './tools.svelte.ts';

	const { tools } = drawing;

	const now = $derived(css(hsvToRgb(tools.color)));
	const arms = $derived([
		{ id: 'classic' as Variant, label: t('skins.armsWide') },
		{ id: 'slim' as Variant, label: t('skins.armsSlim') }
	]);

	function paintReady() {
		if (tools.tool === 'eraser' || tools.tool === 'pipette' || tools.tool === 'turn') tools.tool = 'brush';
	}
</script>

<aside class="side">
	<section class="card">
		<ColorField
			value={tools.color}
			onpick={(c) => {
				tools.color = c;
				paintReady();
			}}
		/>
		<h2 class="name">{t('draw.skinColors')}</h2>
		<div class="swatches">
			{#each drawing.swatches as c (css(c))}
				<button
					type="button"
					class="swatch"
					class:swatch--on={css(c) === now}
					style:background={css(c)}
					aria-label={css(c)}
					onclick={() => {
						drawing.choose(c);
						paintReady();
					}}
				></button>
			{/each}
		</div>
	</section>

	<section class="card card--tight">
		<div class="row">
			<h2 class="name">{t('draw.size')}</h2>
			<div class="sizes">
				{#each SIZES as n (n)}
					<button type="button" class="size" class:size--on={tools.size === n} aria-pressed={tools.size === n} aria-label="{t('draw.size')} {n}" onclick={() => (tools.size = n)}>
						<span style:width="{1 + n * 5}px"></span>
					</button>
				{/each}
			</div>
		</div>
		<Switch checked={tools.mirror} onchange={(on) => (tools.mirror = on)} hint={t('draw.mirrorHint')}>{t('draw.mirror')}</Switch>
		{#if tools.tool === 'eraser'}
			<Switch checked={tools.through} onchange={(on) => (tools.through = on)} hint={t('draw.throughHint')}>{t('draw.through')}</Switch>
		{:else}
			<Switch checked={tools.lively} onchange={(on) => (tools.lively = on)} hint={t('draw.livelyHint')}>{t('draw.lively')}</Switch>
		{/if}
	</section>

	<section class="card">
		<div class="what">
			<DrawDoll />
			<div class="what__text">
				<h2 class="name">{t('draw.what')}</h2>
				<p class="hint">{t(drawing.focus === 'all' ? 'draw.whatHint' : 'draw.whatBack')}</p>
				<button type="button" class="ui-btn" class:ui-btn--accent={drawing.focus !== 'all'} disabled={drawing.focus === 'all'} onclick={() => (drawing.focus = 'all')}>
					{t(`draw.part.${drawing.focus}`)}
				</button>
			</div>
		</div>
		<div class="arms">
			<h2 class="name">{t('skins.arms')}</h2>
			<Segments items={arms} value={drawing.variant} label={t('skins.arms')} onpick={(v) => drawing.setVariant(v)} />
		</div>
	</section>
</aside>

<style>
	.side {
		display: flex;
		flex-direction: column;
		gap: 11px;
		min-height: 0;
		overflow: hidden auto;
		scrollbar-width: thin;
	}

	.card {
		display: flex;
		flex-direction: column;
		flex-shrink: 0;
		gap: 10px;
		padding: 12px;
		border-radius: 15px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.card--tight {
		gap: 0;
	}

	.name {
		margin: 0;
		color: var(--ui-text-strong);
		font-family: inherit;
		font-size: 13px;
		font-weight: 700;
	}

	.swatches {
		display: grid;
		grid-template-columns: repeat(9, 1fr);
		gap: 5px;
	}

	.swatch {
		aspect-ratio: 1;
		padding: 0;
		border: 0;
		border-radius: 6px;
		box-shadow: inset 0 0 0 1px rgb(127 127 127 / 0.4);
		cursor: pointer;
	}

	.swatch--on {
		box-shadow:
			0 0 0 2px var(--ui-surface),
			0 0 0 4px var(--ui-text-strong);
	}

	.row,
	.arms {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.sizes {
		display: flex;
		gap: 6px;
	}

	.size {
		display: grid;
		place-items: center;
		width: 31px;
		height: 31px;
		padding: 0;
		border: 0;
		border-radius: 9px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.size span {
		aspect-ratio: 1;
		background: currentColor;
	}

	.size--on {
		background: var(--ui-accent);
		color: var(--ui-on-accent);
	}

	.what {
		display: flex;
		gap: 12px;
	}

	.what__text {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		min-width: 0;
	}

	.hint {
		margin: 4px 0 10px;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.35;
	}

	@media (max-height: 720px) {
		.side {
			gap: 8px;
		}

		.card {
			gap: 7px;
			padding: 9px 11px;
		}

		.card--tight {
			gap: 0;
		}

		.card--tight :global(.switch) {
			padding: 4px 0;
		}
	}

	.arms :global(.segment) {
		padding: 5px 9px;
		font-size: 12px;
	}
</style>
