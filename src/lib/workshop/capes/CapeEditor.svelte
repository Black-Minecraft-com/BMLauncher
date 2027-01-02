<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ArrowLeft, Redo2, Save, Shirt, Undo2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import { currentSkin } from '#lib/skins/current.svelte.ts';
	import { wardrobe } from '#lib/skins/cosmetics/wardrobe.svelte.ts';
	import SkinStage from '#lib/skins/SkinStage.svelte';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import CapePad from './CapePad.svelte';
	import CapeShelf from './CapeShelf.svelte';
	import CapeTools from './CapeTools.svelte';
	import { pack } from './design.ts';
	import { capeUrl } from './picture.ts';
	import { CapeStudio, type Tool } from './studio.svelte.ts';
	import { takeWish } from './wish.ts';

	const studio = new CapeStudio();
	const wish = takeWish();
	if (wish) studio.grant(wish);
	const view = { spin: Math.PI, tilt: 0, zoom: 1, focus: 0 };
	const KEYS: Record<string, Tool> = { KeyB: 'brush', KeyG: 'fill', KeyI: 'pipette' };

	let back = $state<'cape' | 'wings'>('cape');
	let worn = $state(capeUrl(studio.cape));

	const backs = $derived([
		{ id: 'cape' as const, label: t('capes.back.cape') },
		{ id: 'wings' as const, label: t('capes.back.wings') }
	]);
	const hung = $derived(!!wardrobe.drape && wardrobe.cape === pack(studio.cape));
	const speech = $derived(t(hung ? (currentSkin.cape ? 'capes.say.official' : 'capes.say.worn') : studio.tool === 'brush' ? (studio.mirror ? 'capes.say.mirror' : 'capes.say.brush') : `draw.say.${studio.tool}`));

	$effect(() => {
		const { cape } = studio;
		const timer = setTimeout(() => (worn = capeUrl(cape)), 120);
		return () => clearTimeout(timer);
	});

	function onKey(e: KeyboardEvent) {
		if (settingsDialog.open || e.altKey || (e.target as HTMLElement | null)?.closest('input, textarea')) return;
		if (!(e.ctrlKey || e.metaKey)) {
			if (KEYS[e.code]) studio.tool = KEYS[e.code];
			return;
		}
		const back = e.code === 'KeyZ' && !e.shiftKey;
		const forth = e.code === 'KeyY' || (e.code === 'KeyZ' && e.shiftKey);
		if (!back && !forth) return;
		e.preventDefault();
		if (back) studio.undo();
		else studio.redo();
	}

	onMount(() => void studio.open());
</script>

<svelte:window onkeydown={onKey} />

<div class="editor">
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp(wish ? '/skins' : '/workshop')}><ArrowLeft size={18} /></button>
		<input class="name" type="text" maxlength="32" spellcheck="false" aria-label={t('capes.name')} placeholder={t('capes.mine')} value={studio.name} oninput={(e) => studio.rename(e.currentTarget.value)} onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
		<span class="gap"></span>
		<button type="button" class="ui-btn big" disabled={studio.fresh} onclick={() => void studio.save()}><Save size={16} />{t(studio.fresh ? 'banners.saved' : 'common.save')}</button>
		{#if wardrobe.cape}<button type="button" class="ui-btn big" onclick={() => wardrobe.hang(null)}>{t('capes.takeOff')}</button>{/if}
		{#if !hung}<button type="button" class="ui-btn ui-btn--accent big" onclick={() => wardrobe.hang(pack(studio.cape))}><Shirt size={16} />{t('capes.wear')}</button>{/if}
	</header>

	{#if studio.error}
		<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{studio.error}</div>
	{/if}

	<div class="main">
		<CapeTools {studio} />
		<div class="easel">
			<div class="steps">
				<button type="button" class="ui-btn square" disabled={!studio.canUndo} aria-label={t('draw.undo')} use:tip={{ text: `${t('draw.undo')} · Ctrl+Z`, side: 'bottom' }} onclick={() => studio.undo()}><Undo2 size={19} /></button>
				<button type="button" class="ui-btn square" disabled={!studio.canRedo} aria-label={t('draw.redo')} use:tip={{ text: `${t('draw.redo')} · Ctrl+Y`, side: 'bottom' }} onclick={() => studio.redo()}><Redo2 size={19} /></button>
			</div>
			<div class="pad"><CapePad {studio} /></div>
			<div class="pixel">
				<Pixel size={56} pet />
				{#key speech}<p aria-live="polite" in:fly={{ y: 6, duration: 160 }}>{speech}</p>{/key}
			</div>
		</div>
		<div class="side">
			<div class="figure">
				<Segments items={backs} value={back} label={t('capes.back')} onpick={(next) => (back = next)} />
				<div class="stage"><SkinStage wings={back === 'wings'} pullable hint={t(back === 'wings' ? 'capes.pull.wings' : 'capes.pull.cape')} skin={currentSkin.url} variant={currentSkin.variant} cape={worn} lively={false} zoomable remember={view} /></div>
			</div>
			<CapeShelf {studio} />
		</div>
	</div>
</div>

<style>
	.editor {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		min-height: 0;
		user-select: none;
	}

	.top {
		display: flex;
		align-items: center;
		gap: 11px;
		padding: 2px 4px 0 2px;
	}

	.square {
		width: 38px;
		height: 38px;
		flex-shrink: 0;
		padding: 0;
	}

	.big {
		height: 38px;
		flex-shrink: 0;
		padding: 0 16px;
	}

	.gap {
		flex: 1;
	}

	.name {
		flex: 0 1 250px;
		min-width: 0;
		margin: 0;
		padding: 3px 8px;
		border: 0;
		border-radius: 8px;
		outline: none;
		background: transparent;
		color: var(--ui-text-strong);
		font: 800 20px/1.3 var(--ui-head);
		text-overflow: ellipsis;
	}

	.name:hover,
	.name:focus {
		background: var(--ui-field);
	}

	.main {
		display: grid;
		flex: 1;
		grid-template-columns: 218px minmax(0, 1fr) 320px;
		grid-template-rows: minmax(0, 1fr);
		gap: 13px;
		min-height: 0;
	}

	.easel {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 14px;
		min-height: 0;
		padding: 18px 16px 12px;
		border-radius: 18px;
		background: #3a4152;
	}

	.steps {
		position: absolute;
		z-index: 2;
		top: 13px;
		right: 14px;
		display: flex;
		flex-direction: column;
		gap: 9px;
	}

	.pad {
		display: flex;
		flex: 1;
		align-items: center;
		justify-content: center;
		width: calc(100% - 100px);
		min-height: 0;
		container-type: size;
	}

	.pixel {
		display: flex;
		align-items: center;
		align-self: flex-start;
		gap: 10px;
		max-width: 100%;
	}

	p {
		margin: 0;
		padding: 9px 13px;
		border-radius: 12px;
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-size: 13px;
		font-weight: 700;
		line-height: 1.35;
	}

	.side {
		display: flex;
		flex-direction: column;
		gap: 13px;
		min-height: 0;
	}

	.stage {
		flex: 1;
		min-height: 0;
	}

	.figure {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px;
		flex: 1 0 52%;
		min-height: 0;
		border-radius: 18px;
		background: #3a4152;
	}

	@media (max-width: 1140px) {
		.main {
			grid-template-columns: 186px minmax(0, 1fr) 246px;
			gap: 10px;
		}
	}
</style>
