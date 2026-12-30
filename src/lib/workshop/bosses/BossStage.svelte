<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { currentSkin } from '#lib/skins/current.svelte.ts';
	import Turntable from '../Turntable.svelte';
	import { BossScene } from './scene.ts';
	import type { BossStudio } from './studio.svelte.ts';

	let { studio }: { studio: BossStudio } = $props();

	let scene = $state.raw<BossScene | null>(null);
	let body = $state.raw<Promise<void>>(Promise.resolve());

	const mob = $derived(studio.mob.id);
	const skin = $derived(studio.kit?.mobs[mob]);

	export function home() {
		scene?.home();
	}

	$effect(() => {
		if (scene) void scene.dress(currentSkin.url, currentSkin.variant).catch(() => undefined);
	});

	$effect(() => {
		if (scene && studio.solids && studio.gear) scene.use(studio.gear, studio.solids, studio.things);
	});

	$effect(() => {
		if (scene && skin && studio.solids) body = scene.become({ id: mob, skin }).catch(() => undefined);
	});

	$effect(() => {
		const { worn } = studio;
		const made = scene;
		if (made && studio.solids) void body.then(() => made.wear(worn)).catch(() => undefined);
	});

	$effect(() => scene?.grow(studio.size));
</script>

<Turntable label={t('bosses.stage')} make={(canvas, still) => new BossScene(canvas, still)} onready={(made) => (scene = made)} onhome={home} />
