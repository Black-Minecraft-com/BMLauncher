<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Turntable from '../Turntable.svelte';
	import { RecipeScene } from './scene.ts';
	import type { RecipeStudio, Spot } from './studio.svelte.ts';

	let { studio }: { studio: RecipeStudio } = $props();

	let scene = $state.raw<RecipeScene | null>(null);
	let pointing = $state(false);

	export function home() {
		scene?.home();
	}

	export function spotAt(x: number, y: number): Spot | null {
		return scene?.poke(x, y) ?? null;
	}

	$effect(() => {
		if (scene && studio.solids) scene.use(studio.solids, studio.things);
	});

	$effect(() => {
		if (!scene || !studio.solids) return;
		const { recipe, block, shown, result } = studio;
		void scene.show({ station: recipe.station, block, hot: shown.some((id) => id), ids: shown, result });
	});
</script>

<Turntable
	label={t('recipes.stage')}
	make={(canvas, still) => new RecipeScene(canvas, still)}
	onready={(made) => (scene = made)}
	onhome={home}
	{pointing}
	onpoint={(x, y) => (pointing = !!scene?.point(x, y))}
	onpoke={(x, y) => {
		const spot = spotAt(x, y);
		if (spot !== null) studio.poke(spot);
	}}
/>
