<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Turntable from '../Turntable.svelte';
	import { SignScene } from './signScene.ts';
	import type { InkStudio } from './studio.svelte.ts';

	let { studio }: { studio: InkStudio } = $props();

	let scene = $state.raw<SignScene | null>(null);

	export function home() {
		scene?.home();
	}

	$effect(() => {
		const { face, lines, design } = studio;
		void studio.learned;
		if (!scene || !face) return;
		const made = scene;
		const draw = () => made.write(face, lines, design.styles);
		draw();
		if (!design.styles.includes('obfuscated')) return;
		const beat = setInterval(draw, 70);
		return () => clearInterval(beat);
	});
</script>

<Turntable label="{t('ink.sign.stage')}: {studio.rows.join(' ')}" make={(canvas, still) => new SignScene(canvas, still)} onready={(made) => (scene = made)} onhome={home} />
