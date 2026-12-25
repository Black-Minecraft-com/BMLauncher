<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Turntable from '../Turntable.svelte';
	import { flatTotem, loaded, skinSheet } from './canvas.ts';
	import { DecorScene } from './scene.ts';
	import type { DecorStudio } from './studio.svelte.ts';

	let { studio }: { studio: DecorStudio } = $props();

	let scene = $state.raw<DecorScene | null>(null);

	export function home() {
		scene?.home();
	}

	$effect(() => {
		if (scene && studio.kit) void scene.furnish(studio.kit).catch(() => undefined);
	});

	$effect(() => {
		const { kit, suit, work } = studio;
		const { look } = work.totem;
		const { url, variant } = suit;
		const on = scene;
		if (!on || !kit || !studio.shelfReady) return;
		let alive = true;
		void (async () => {
			if (look === 'game') {
				const image = kit.totem && (await loaded(kit.totem));
				if (alive && image) on.flat(image);
				return;
			}
			const skin = await skinSheet(url);
			if (!alive) return;
			if (look === 'doll') on.doll(skin, variant === 'slim');
			else on.flat(flatTotem(skin, variant === 'slim'));
		})().catch(() => undefined);
		return () => {
			alive = false;
		};
	});

	$effect(() => {
		const { painting, shot } = studio;
		const on = scene;
		if (!on || !painting) return;
		const mine = shot && studio.drawn.get(painting.id);
		if (mine) {
			on.hang(painting, mine.canvas);
			return;
		}
		let alive = true;
		void loaded(painting.art).then((image) => alive && on.hang(painting, image), () => undefined);
		return () => {
			alive = false;
		};
	});

	$effect(() => {
		scene?.look(studio.painting ? 'painting' : 'totem', studio.painting);
	});
</script>

<Turntable label={t('decor.stage')} make={(canvas, still) => new DecorScene(canvas, still)} onready={(made) => (scene = made)} onhome={home} onpoke={() => scene?.pop()} />
