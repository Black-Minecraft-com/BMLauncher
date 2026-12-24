<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { Pipette, RefreshCw, Save, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import IconPreview from './IconPreview.svelte';
	import type { IconComposer } from './IconComposer.svelte.ts';
	import ColorSlider from './ColorSlider.svelte';
	import { hexToHsv, hsvToHex, isCustomBackground, readHex, type Hsv } from './iconColor.ts';

	let {
		composer,
		current = null,
		above = false,
		onsave,
		onclose
	}: { composer: IconComposer; current?: string | null; above?: boolean; onsave: () => void; onclose: () => void } = $props();

	const before = untrack(() => composer.snapshot());
	const manifest = $derived(composer.manifest);
	const picked = $derived(composer.choice);
	const shown = $derived(composer.uploaded ?? (picked ? null : current));

	function cancel() {
		composer.restore(before);
		onclose();
	}

	function save() {
		composer.remember();
		onsave();
	}

	onMount(() => void composer.load());

	const bgId = $derived(picked?.background ?? null);
	const custom = $derived(!!bgId && isCustomBackground(bgId) && !composer.uploaded);
	let hsv = $state<Hsv>({ h: 240, s: 70, v: 100 });
	let hexText = $state('');
	let typing = $state(false);
	const hex = $derived(hsvToHex(hsv));

	$effect(() => {
		const id = bgId;
		if (!id) return;
		const base = manifest.background(id)?.from;
		if (!base) return;
		const from = readHex(base);
		if (!from) return;
		untrack(() => {
			if (hsvToHex(hsv) !== from) hsv = hexToHsv(from);
			if (!typing) hexText = from.slice(1);
		});
	});

	function tune(next: Partial<Hsv>) {
		hsv = { ...hsv, ...next };
		composer.setBackground(hsvToHex(hsv));
	}

	function typeHex(text: string) {
		hexText = text.replace(/[^0-9a-f]/gi, '').slice(0, 6);
		const parsed = hexText.length === 6 || hexText.length === 3 ? readHex(hexText) : null;
		if (!parsed) return;
		hsv = hexToHsv(parsed);
		composer.setBackground(parsed);
	}

	function useCustom() {
		if (!custom) composer.setBackground(hex);
	}

	const hueTrack = 'linear-gradient(90deg, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00)';
	const satTrack = $derived(`linear-gradient(90deg, ${hsvToHex({ ...hsv, s: 0 })}, ${hsvToHex({ ...hsv, s: 100 })})`);
	const valTrack = $derived(`linear-gradient(90deg, #000, ${hsvToHex({ ...hsv, v: 100 })})`);
</script>

<Modal title={t('icon.editor.title')} onclose={cancel} huge {above}>
	<div class="editor">
		<aside class="side">
			<div class="side__big">
				<IconPreview {manifest} background={picked?.background ?? null} symbol={picked?.symbol ?? null} uploaded={shown} size={132} />
			</div>
			<div class="side__sizes">
				{#each [48, 32, 20] as px (px)}
					<IconPreview {manifest} background={picked?.background ?? null} symbol={picked?.symbol ?? null} uploaded={shown} size={px} />
				{/each}
			</div>
			<button type="button" class="ui-btn" disabled={!composer.ready} onclick={() => composer.randomize()}>
				<RefreshCw size={15} /> {t('icon.randomize')}
			</button>
			{#if composer.recent.length > 0}
				<div class="caption">{t('icon.recents')}</div>
				<div class="recents">
					{#each composer.recent as r (r.background + r.symbol)}
						<button type="button" class="recent" aria-label={t('icon.recents')} onclick={() => composer.pick(r)}>
							<IconPreview {manifest} background={r.background} symbol={r.symbol} size={40} />
						</button>
					{/each}
				</div>
			{/if}
		</aside>

		<div class="main">
			{#if composer.failed}
				<p class="note">{t('icon.loadFailed')}</p>
			{:else if !composer.loaded}
				<p class="note">{t('common.loading')}</p>
			{:else}
				<div class="caption">{t('icon.background')}</div>
				<div class="backgrounds" role="radiogroup" aria-label={t('icon.background')}>
					{#each manifest.backgrounds as b (b.id)}
						<button
							type="button"
							class="bg"
							class:bg--on={picked?.background === b.id && !composer.uploaded}
							role="radio"
							aria-checked={picked?.background === b.id}
							aria-label={b.id}
							style:background={manifest.gradient(b.id)}
							onclick={() => composer.setBackground(b.id)}
						></button>
					{/each}
					<button
						type="button"
						class="bg bg--custom"
						class:bg--on={custom}
						role="radio"
						aria-checked={custom}
						aria-label={t('icon.custom')}
						style:--custom={custom && bgId ? manifest.gradient(bgId) : null}
						onclick={useCustom}
					>
						<Pipette size={18} />
					</button>
				</div>
				<div class="mixer">
					<div class="mixer__top">
						<span class="mixer__chip" style:background={manifest.gradient(hex)}></span>
						<div class="mixer__title">
							<span class="mixer__name">{t('icon.custom')}</span>
							<span class="mixer__hint">{t('icon.customHint')}</span>
						</div>
						<label class="hex">
							<span class="hex__hash">#</span>
							<input
								class="hex__input"
								value={hexText}
								maxlength="7"
								spellcheck="false"
								aria-label="HEX"
								onfocus={() => (typing = true)}
								onblur={() => ((typing = false), (hexText = hex.slice(1)))}
								oninput={(e) => typeHex(e.currentTarget.value)}
							/>
						</label>
					</div>
					<ColorSlider label={t('icon.hue')} value={hsv.h} max={359} unit="°" track={hueTrack} thumb={hsvToHex({ h: hsv.h, s: 100, v: 100 })} oninput={(h) => tune({ h })} />
					<ColorSlider label={t('icon.saturation')} value={hsv.s} max={100} unit="%" track={satTrack} thumb={hex} oninput={(s) => tune({ s })} />
					<ColorSlider label={t('icon.brightness')} value={hsv.v} max={100} unit="%" track={valTrack} thumb={hex} oninput={(v) => tune({ v })} />
				</div>
				<div class="caption">{t('icon.symbol')}</div>
				<div class="symbols" role="radiogroup" aria-label={t('icon.symbol')}>
					{#each manifest.symbols as s (s.id)}
						<button
							type="button"
							class="sym"
							class:sym--on={picked?.symbol === s.id && !composer.uploaded}
							role="radio"
							aria-checked={picked?.symbol === s.id}
							aria-label={s.id}
							onclick={() => composer.setSymbol(s.id)}
						>
							<img src={manifest.symbolUrl(s.id)} alt="" width="56" height="56" loading="lazy" />
						</button>
					{/each}
				</div>
			{/if}
		</div>
	</div>
	{#snippet actions()}
		<button type="button" class="ui-btn" onclick={cancel}><X size={15} /> {t('common.cancel')}</button>
		<button type="button" class="ui-btn ui-btn--accent" disabled={!composer.choice && !composer.uploaded} onclick={save}>
			<Save size={15} /> {t('icon.save')}
		</button>
	{/snippet}
</Modal>

<style>
	.editor {
		display: grid;
		grid-template-columns: 200px 1fr;
		gap: 18px;
		min-height: 360px;
	}

	.side {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 12px;
	}

	.side__big {
		display: flex;
		justify-content: center;
		padding: 14px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-field);
	}

	.side__sizes {
		display: flex;
		align-items: flex-end;
		justify-content: center;
		gap: 10px;
	}

	.caption {
		margin-top: 4px;
		color: var(--ui-text-muted);
		font-size: 12px;
		font-weight: 700;
	}

	.recents {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.recent {
		padding: 0;
		border: 0;
		border-radius: 10px;
		background: transparent;
		cursor: pointer;
	}

	.main {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
		max-height: 60vh;
		overflow-y: auto;
	}

	.note {
		margin: 24px 0;
		color: var(--ui-text-muted);
		text-align: center;
	}

	.backgrounds {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(52px, 1fr));
		gap: 8px;
	}

	.bg {
		aspect-ratio: 1;
		border: 0;
		border-radius: 12px;
		cursor: pointer;
		box-shadow: inset 0 0 0 3px transparent;
	}

	.bg--custom {
		display: grid;
		place-items: center;
		color: #fff;
		background: var(--custom, conic-gradient(from 200deg, #ff5f6d, #ffc93c, #7ed321, #2f9bff, #7a3cff, #ff5f6d));
		filter: drop-shadow(0 1px 2px rgb(0 0 0 / 0.35));
	}

	.mixer {
		display: flex;
		flex-direction: column;
		gap: 12px;
		margin: 6px 0 4px;
		padding: 14px 16px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-field);
	}

	.mixer__top {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.mixer__chip {
		width: 44px;
		height: 44px;
		flex-shrink: 0;
		border-radius: 12px;
	}

	.mixer__title {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.mixer__name {
		color: var(--ui-text-strong);
		font-weight: 700;
	}

	.mixer__hint {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.hex {
		display: flex;
		align-items: center;
		gap: 2px;
		padding: 0 12px;
		height: 38px;
		border-radius: 10px;
		background: var(--ui-surface);
		box-shadow: inset 0 0 0 1px var(--ui-border, rgb(127 127 127 / 0.25));
		cursor: text;
	}

	.hex:focus-within {
		box-shadow: inset 0 0 0 2px var(--ui-text-strong);
	}

	.hex__hash {
		color: var(--ui-text-muted);
		font-weight: 700;
	}

	.hex__input {
		width: 72px;
		border: 0;
		background: transparent;
		color: var(--ui-text-strong);
		font: inherit;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		text-transform: uppercase;
		outline: none;
	}

	.bg--on {
		box-shadow: 0 0 0 3px var(--ui-surface), 0 0 0 5px var(--ui-text-strong);
	}

	.symbols {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(72px, 1fr));
		gap: 8px;
	}

	.sym {
		display: grid;
		place-items: center;
		aspect-ratio: 1;
		padding: 0;
		border: 0;
		border-radius: 12px;
		background: var(--ui-field);
		cursor: pointer;
		box-shadow: inset 0 0 0 2px transparent;
	}

	.sym:hover {
		box-shadow: inset 0 0 0 2px var(--ui-text-muted);
	}

	.sym--on,
	.sym--on:hover {
		box-shadow: inset 0 0 0 2px var(--ui-text-strong);
	}
</style>
