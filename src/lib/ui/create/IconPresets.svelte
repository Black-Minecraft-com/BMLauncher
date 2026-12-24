<script lang="ts" module>
	export type IconPreset = 'default' | 'block' | 'blockLogo' | 'dragon' | 'pixel' | 'pixel3d';
</script>

<script lang="ts">
	import { Boxes } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { lightPixel, toIconPng } from '#lib/ui/shortcut/iconImage.ts';

	let {
		picked,
		disabled = false,
		onpick
	}: {
		picked: IconPreset | null;
		disabled?: boolean;
		onpick: (preset: IconPreset, png: string | null) => void;
	} = $props();

	const BLOCK = '/shortcut/grass-block.svg';
	const PIXEL = '/shortcut/pixel.png';
	const LOGO = '/logo.png';
	const DRAGON = '/shortcut/dragon.png';

	let images = $state<Record<'block' | 'blockLogo' | 'dragon' | 'pixel', string> | null>(null);
	let pixel3d = $state<string | null>(null);

	$effect(() => {
		let alive = true;
		const light = document.documentElement.dataset.theme === 'light';
		const accent = getComputedStyle(document.documentElement).getPropertyValue('--ui-accent').trim() || '#e0659f';
		void Promise.all([toIconPng(BLOCK, false), toIconPng(LOGO, false), toIconPng(DRAGON, false), light ? lightPixel(accent) : toIconPng(PIXEL, false)])
			.then(([block, blockLogo, dragon, pixel]) => {
				if (alive) images = { block, blockLogo, dragon, pixel };
			})
			.catch(() => undefined);
		void import('#lib/ui/about/pixel3d.ts')
			.then(({ snapPixel }) => snapPixel())
			.then((png) => {
				if (alive) pixel3d = png;
			})
			.catch(() => undefined);
		return () => {
			alive = false;
		};
	});

	const tiles = $derived<{ id: Exclude<IconPreset, 'default'>; label: string; src: string | null; fallback: string }[]>([
		{ id: 'block', label: t('shortcut.iconBlock'), src: images?.block ?? null, fallback: BLOCK },
		{ id: 'blockLogo', label: t('shortcut.iconBlockLogo'), src: images?.blockLogo ?? null, fallback: LOGO },
		{ id: 'dragon', label: t('shortcut.iconDragon'), src: images?.dragon ?? null, fallback: DRAGON },
		{ id: 'pixel', label: t('shortcut.iconPixel'), src: images?.pixel ?? null, fallback: PIXEL },
		...(pixel3d ? [{ id: 'pixel3d' as const, label: t('shortcut.iconPixel3d'), src: pixel3d, fallback: pixel3d }] : [])
	]);
</script>

<div class="presets" role="radiogroup" aria-label={t('shortcut.iconPresets')}>
	<button
		type="button"
		class="preset"
		class:preset--on={picked === 'default'}
		role="radio"
		aria-checked={picked === 'default'}
		aria-label={t('instance.icon.default')}
		use:tip={t('instance.icon.default')}
		{disabled}
		onclick={() => onpick('default', null)}
	>
		<Boxes size={17} strokeWidth={1.7} />
	</button>
	{#each tiles as x (x.id)}
		<button
			type="button"
			class="preset"
			class:preset--on={picked === x.id}
			role="radio"
			aria-checked={picked === x.id}
			aria-label={x.label}
			use:tip={x.label}
			disabled={disabled || !x.src}
			onclick={() => x.src && onpick(x.id, x.src)}
		>
			<img src={x.src ?? x.fallback} alt="" />
		</button>
	{/each}
</div>

<style>
	.presets {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.preset {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		padding: 4px;
		border: 0;
		border-radius: 8px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		box-shadow: inset 0 0 0 2px transparent;
		cursor: pointer;
		transition: box-shadow 0.15s ease;
	}

	.preset:hover {
		box-shadow: inset 0 0 0 2px color-mix(in srgb, var(--ui-accent) 40%, transparent);
	}

	.preset--on,
	.preset--on:hover {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.preset:disabled {
		cursor: default;
		opacity: 0.6;
	}

	.preset img {
		width: 100%;
		height: 100%;
		object-fit: contain;
	}
</style>
