<script lang="ts">
	import { untrack } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Turntable from '../Turntable.svelte';
	import { BannerScene } from './scene.ts';
	import type { BannerStudio } from './studio.svelte.ts';

	let { studio }: { studio: BannerStudio } = $props();

	let scene = $state.raw<BannerScene | null>(null);

	export function home() {
		scene?.look(studio.target);
	}

	export function shot(side: number): string | null {
		return scene?.shot(studio.target, side) ?? null;
	}

	$effect(() => {
		if (!scene || !studio.cloths) return;
		scene.dress(studio.cloths, studio.design);
		scene.gust();
	});

	$effect(() => {
		const { target } = studio;
		untrack(() => scene)?.look(target);
	});
</script>

<Turntable label={t('banners.stage')} make={(canvas, still) => new BannerScene(canvas, still)} onready={(made) => (scene = made)} onhome={home} />
