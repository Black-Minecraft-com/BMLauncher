<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { currentSkin } from '#lib/skins/current.svelte.ts';
	import Turntable from '../Turntable.svelte';
	import type { Slot } from './design.ts';
	import { GearScene } from './scene.ts';
	import type { GearStudio } from './studio.svelte.ts';

	let { studio }: { studio: GearStudio } = $props();

	let scene = $state.raw<GearScene | null>(null);

	export function home() {
		scene?.home();
	}

	export function look(slot: Slot) {
		scene?.look(slot);
	}

	$effect(() => {
		if (scene) void scene.dress(currentSkin.url, currentSkin.variant).catch(() => undefined);
	});

	$effect(() => {
		if (scene && studio.solids && studio.kit) scene.use(studio.kit, studio.solids, studio.things);
	});

	$effect(() => {
		const { dressed } = studio;
		if (scene && studio.solids) void scene.show(dressed).catch(() => undefined);
	});
</script>

<Turntable label={t('gear.stage')} make={(canvas, still) => new GearScene(canvas, still)} onready={(made) => (scene = made)} onhome={home} />
