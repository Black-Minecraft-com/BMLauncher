<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ArrowLeft, Bold, Dices, Gift, Italic, Redo2, RotateCcw, Save, Sparkles, Strikethrough, Underline, Undo2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import { createDialog } from '#lib/ui/create/createDialog.svelte.ts';
	import Select from '#lib/ui/Select.svelte';
	import { library } from '#lib/ui/library.svelte.ts';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import Bones, { type Block } from '../Bones.svelte';
	import NeedGame from '../NeedGame.svelte';
	import InkPlaces from './InkPlaces.svelte';
	import InkScene from './InkScene.svelte';
	import InkShelf from './InkShelf.svelte';
	import InkTake from './InkTake.svelte';
	import SignStage from './SignStage.svelte';
	import TopBones from '../TopBones.svelte';
	import { flatText, MOST_LETTERS, STYLES } from './ink.ts';
	import { InkStudio } from './studio.svelte.ts';

	const studio = new InkStudio();
	const ICONS = { bold: Bold, italic: Italic, underlined: Underline, strikethrough: Strikethrough, obfuscated: Sparkles };

	let taking = $state(false);

	const speech = $derived.by(() => {
		const { place, version } = studio;
		if (studio.empty) return t('ink.say.empty');
		if (studio.unnamed) return t('ink.say.itemOld', { version: version ?? '' });
		if (studio.full) return t(`ink.say.${studio.full}Full`);
		if (studio.spills) return t(place === 'sign' ? 'ink.say.signLong' : 'ink.say.motdLong');
		if (place === 'server') return t('ink.say.server');
		if (!studio.hex) return t('ink.say.sixteen', { version: version ?? '' });
		if (studio.sixteen) return t('ink.say.sixteenHere');
		return t(place === 'item' && studio.item?.id === 'name_tag' ? 'ink.say.tag' : `ink.say.${place}`);
	});

	let fields = $state<HTMLInputElement[]>([]);
	let sign = $state<SignStage>();

	function step(e: KeyboardEvent, row: number) {
		const to = e.key === 'Enter' || e.key === 'ArrowDown' ? row + 1 : e.key === 'ArrowUp' ? row - 1 : row;
		if (to === row || e.isComposing || studio.fields[to] === undefined) return;
		e.preventDefault();
		fields[to]?.focus();
	}

	function paste(e: ClipboardEvent & { currentTarget: HTMLInputElement }, row: number) {
		if (studio.tall < 2) return;
		const { value, selectionStart, selectionEnd } = e.currentTarget;
		const text = e.clipboardData?.getData('text/plain').trim() ?? '';
		if (!text) return;
		e.preventDefault();
		const at = studio.paste(value.slice(0, selectionStart ?? 0) + text + value.slice(selectionEnd ?? value.length), row);
		const { full } = studio;
		fields[at]?.focus();
		studio.full = full;
	}

	function type(field: HTMLInputElement, row: number) {
		const { value, selectionStart } = field;
		const kept = () => studio.fields[row] ?? '';
		studio.write(value, row);
		if (value === kept()) return;
		const at = Math.max(0, (selectionStart ?? value.length) - (value.length - kept().length));
		field.value = kept();
		field.setSelectionRange(at, at);
	}

	function onKey(e: KeyboardEvent) {
		if (taking || settingsDialog.open || !(e.ctrlKey || e.metaKey) || e.altKey) return;
		const back = e.code === 'KeyZ' && !e.shiftKey;
		const forth = e.code === 'KeyY' || (e.code === 'KeyZ' && e.shiftKey);
		if (!back && !forth) return;
		e.preventDefault();
		if (back) studio.undo();
		else studio.redo();
	}

	$effect(() => {
		const { text } = studio.design;
		if (studio.face) void studio.learn(flatText(text));
	});

	$effect(() => {
		void library.rows.length;
		untrack(() => {
			if (!studio.kit && !studio.loading) void studio.open();
		});
	});

	onMount(() => {
		void studio.open();
		return createDialog.onCreated(() => void studio.open());
	});

	const LEFT: Block[] = [{ high: 20, wide: '60%' }, { high: 72, count: 5 }];
	const TYPE: Block[] = [{ high: 44 }, { high: 38, count: 5, across: 5, wide: '224px' }];
	const RIGHT: Block[] = [{ high: 37 }, { high: 26 }, { high: 34, count: 3, across: 3, wide: '122px' }, { high: 128 }, { high: 16 }, { high: 36 }, { high: 16, wide: '45%' }, { high: 27, count: 16, across: 8, gap: 7 }];
</script>

<svelte:window onkeydown={onKey} />

<div class="editor">
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp('/workshop')}><ArrowLeft size={18} /></button>
		<h1>{t('workshop.text.title')}</h1>
		{#if studio.kit}
			<span class="gap"></span>
			<span class="version" use:tip={{ text: t('ink.versionTip'), side: 'bottom' }}>
				<Select value={studio.version} options={studio.versions.map((v) => ({ value: v, label: `Minecraft ${v}` }))} label={t('banners.version')} onchange={(v) => void studio.use(v)} />
			</span>
			<button type="button" class="ui-btn big" disabled={studio.fresh || studio.empty} onclick={() => void studio.save()}><Save size={16} />{t(studio.fresh ? 'banners.saved' : 'common.save')}</button>
			<button type="button" class="ui-btn ui-btn--accent big" disabled={studio.empty} onclick={() => (taking = true)}><Gift size={17} />{t('banners.take')}</button>
		{:else if studio.loading}
			<TopBones />
		{/if}
	</header>

	{#if studio.error}
		<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{studio.error}</div>
	{/if}

	{#if studio.kit || studio.loading}
		<div class="main">
			{#if studio.kit}<InkPlaces {studio} />{:else}<Bones blocks={LEFT} />{/if}
			<div class="middle">
				<div class="stage">
					<div class="clouds" aria-hidden="true"><i></i><i></i><i></i></div>
					{#if studio.kit}
						{#if studio.place === 'sign'}<SignStage bind:this={sign} {studio} />{:else}<InkScene {studio} />{/if}
						<div class="corner corner--steps">
							{#if studio.place === 'sign'}<button type="button" class="ui-btn square" aria-label={t('banners.home')} use:tip={{ text: t('banners.home'), side: 'bottom' }} onclick={() => sign?.home()}><RotateCcw size={18} /></button>{/if}
							<button type="button" class="ui-btn square" disabled={!studio.canUndo} aria-label={t('draw.undo')} use:tip={{ text: `${t('draw.undo')} · Ctrl+Z`, side: 'bottom' }} onclick={() => studio.undo()}><Undo2 size={19} /></button>
							<button type="button" class="ui-btn square" disabled={!studio.canRedo} aria-label={t('draw.redo')} use:tip={{ text: `${t('draw.redo')} · Ctrl+Y`, side: 'bottom' }} onclick={() => studio.redo()}><Redo2 size={19} /></button>
						</div>
					{/if}
					<div class="pixel">
						<Pixel size={62} pet />
						{#if studio.kit}{#key speech}<p class="pixel__says" aria-live="polite" in:fly={{ y: 6, duration: 160 }}>{speech}</p>{/key}{/if}
					</div>
					{#if studio.kit}
						<button type="button" class="ui-btn ui-btn--accent dice" aria-label={t('banners.random')} onclick={() => studio.shuffle()}><Dices size={19} /><span>{t('banners.random')}</span></button>
					{/if}
				</div>
				<div class="type">
					{#if studio.kit}
						<div class="rows" class:rows--many={studio.tall > 1}>
							{#each studio.fields as text, row (row)}
								{@const label = studio.tall > 1 ? t('ink.row', { n: row + 1 }) : t('ink.text')}
								<label class="row" class:row--full={studio.fills[row] > 0.93}>
									<input bind:this={fields[row]} type="text" spellcheck="false" maxlength={MOST_LETTERS * 2} aria-label={label} placeholder={label} value={text} onfocus={() => (studio.full = null)} onkeydown={(e) => step(e, row)} onpaste={(e) => paste(e, row)} oninput={(e) => (e as unknown as InputEvent).isComposing || type(e.currentTarget, row)} oncompositionend={(e) => type(e.currentTarget, row)} />
									{#if studio.tall > 1}<i style:transform="scaleX({studio.fills[row]})"></i>{/if}
								</label>
							{/each}
						</div>
						<div class="styles" role="group" aria-label={t('ink.styles')}>
							{#each STYLES as style (style)}
								{@const Icon = ICONS[style]}
								{@const on = studio.design.styles.includes(style)}
								<button type="button" class="ui-btn square" class:ui-btn--accent={on} aria-pressed={on} aria-label={t(`ink.style.${style}`)} use:tip={{ text: t(`ink.style.${style}`), side: 'top' }} onclick={() => studio.toggle(style)}><Icon size={18} strokeWidth={2.6} /></button>
							{/each}
						</div>
					{:else}<Bones blocks={TYPE} flat />{/if}
				</div>
			</div>
			{#if studio.kit}<InkShelf {studio} />{:else}<Bones blocks={RIGHT} />{/if}
		</div>
	{:else}
		<NeedGame text={t('ink.noVersionText')} from="1.8" failed={!!studio.error} onopen={() => void studio.open()} />
	{/if}
</div>

{#if taking && studio.kit}
	<InkTake {studio} onclose={() => (taking = false)} />
{/if}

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

	h1 {
		margin: 0;
		color: var(--ui-text-strong);
		font: 800 20px/1.3 var(--ui-head);
	}

	.version {
		width: 186px;
		flex-shrink: 0;
	}

	.main {
		display: grid;
		flex: 1;
		grid-template-columns: 218px minmax(0, 1fr) 286px;
		grid-template-rows: minmax(0, 1fr);
		gap: 13px;
		min-height: 0;
	}

	.main > :global(:is(:first-child, :last-child)) {
		align-self: start;
		max-height: 100%;
	}

	.middle {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		min-height: 0;
	}

	.type {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		gap: 10px;
	}

	.rows {
		display: grid;
		flex: 1 1 240px;
		gap: 6px;
		min-width: 0;
	}

	.row {
		position: relative;
		display: block;
		overflow: hidden;
		border-radius: 12px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.row:focus-within {
		box-shadow: 0 0 0 2.5px var(--ui-accent);
	}

	.row i {
		position: absolute;
		inset: auto 0 0;
		height: 3px;
		background: var(--ui-accent);
		transform-origin: left;
		transition: transform 0.15s ease-out;
		pointer-events: none;
	}

	.row--full i {
		background: #f7d25a;
	}

	.type .rows--many input {
		height: 36px;
	}

	.type input {
		width: 100%;
		min-width: 0;
		height: 44px;
		box-sizing: border-box;
		padding: 0 15px;
		border: 0;
		outline: none;
		background: none;
		color: var(--ui-text-strong);
		font: 600 16px/1 inherit;
		font-family: inherit;
		user-select: text;
	}

	.styles {
		display: flex;
		align-items: center;
		align-self: flex-start;
		min-height: 44px;
		gap: 8px;
	}

	.stage {
		position: relative;
		flex: 1;
		min-height: 0;
		overflow: hidden;
		border-radius: 18px;
		background: #3a4152;
	}

	.clouds i {
		position: absolute;
		width: 96px;
		height: 24px;
		background: #465066;
	}

	.clouds i::before {
		content: '';
		position: absolute;
		top: -24px;
		left: 24px;
		width: 48px;
		height: 24px;
		background: inherit;
	}

	.clouds i:nth-child(1) {
		top: 25%;
		left: 7%;
	}

	.clouds i:nth-child(2) {
		top: 17%;
		right: 9%;
		width: 120px;
	}

	.clouds i:nth-child(3) {
		top: 47%;
		right: -30px;
	}

	.corner {
		position: absolute;
		z-index: 2;
		top: 13px;
	}

	.corner--steps {
		right: 14px;
		display: flex;
		gap: 9px;
	}

	.pixel {
		position: absolute;
		z-index: 1;
		bottom: 12px;
		left: 13px;
		display: flex;
		align-items: flex-end;
		gap: 10px;
		max-width: calc(100% - 190px);
		pointer-events: none;
	}

	.pixel :global(svg),
	.pixel :global(canvas) {
		pointer-events: auto;
	}

	.pixel__says {
		max-width: 230px;
		margin: 0 0 8px;
		padding: 9px 13px;
		border-radius: 12px;
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-size: 13px;
		font-weight: 700;
		line-height: 1.35;
		transform: rotate(-1deg);
	}

	.dice {
		position: absolute;
		z-index: 2;
		right: 15px;
		bottom: 16px;
		height: 42px;
		padding: 0 15px;
		font-weight: 800;
	}

	@media (max-width: 1140px) {
		.main {
			grid-template-columns: 174px minmax(0, 1fr) 224px;
			gap: 10px;
		}

		.corner--steps {
			flex-direction: column;
		}

		.pixel {
			max-width: calc(100% - 88px);
		}

		.pixel__says {
			max-width: 150px;
			padding: 8px 11px;
			font-size: 12px;
		}

		.dice {
			width: 42px;
			padding: 0;
		}

		.dice span {
			display: none;
		}

		.version {
			width: 160px;
		}
	}
</style>
