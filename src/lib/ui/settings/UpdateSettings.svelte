<script lang="ts">
	import PixelBar from '#lib/ui/PixelBar.svelte';
	import { partOf } from '#lib/ui/pixelBar.ts';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { onMount } from 'svelte';
	import { CircleAlert, CircleCheck, CircleSlash, Download, RotateCcw } from '@lucide/svelte';
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { backendText } from '#lib/i18n/backend.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Slider from '#lib/ui/Slider.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { launcherUpdate as lu } from '#lib/ui/launcherUpdate.svelte.ts';

	const s = $derived(lu.state);
	const info = $derived(s?.update ?? null);
	const items = $derived(lu.changes(info));
	const busy = $derived(!!s?.checking || !!s?.downloading || lu.installing);
	const gameOn = $derived((s?.gamesRunning ?? 0) > 0);
	const checked = $derived(
		s?.checkedAt ? new Date(s.checkedAt * 1000).toLocaleString(intlTag(), { dateStyle: 'medium', timeStyle: 'short' }) : null
	);
	const status = $derived(
		s?.checking
			? 'checking'
			: info
				? 'available'
				: s?.error
					? 'failed'
					: s && !s.checkedAt && !s.autoCheck
						? 'off'
						: s
							? 'fresh'
							: 'checking'
	);

	const STEPS = [5, 10, 15, 30, 60, 180, 360];
	const near = (min: number) => STEPS.reduce((best, x, i) => (Math.abs(x - min) < Math.abs(STEPS[best] - min) ? i : best), 0);
	let draft = $state<number | null>(null);
	const at = $derived(draft ?? near(s?.everyMin ?? 10));
	const every = (min: number) => (min < 60 ? t('lupdate.everyMin', { n: min }) : t('lupdate.everyHour', { n: min / 60 }));
	const ticks = STEPS.map((m, i) => ({ at: i, label: m < 60 ? t('lupdate.tickMin', { n: m }) : t('lupdate.tickHour', { n: m / 60 }) }));

	onMount(() => {
		void lu.init().then(() => lu.refresh());
	});
</script>

<section class="group">
	<PixelSays>{s && !s.autoCheck ? t('lupdate.settingsPixelOff') : t('lupdate.settingsPixel')}</PixelSays>
</section>

<section class="group">
	<h2 class="group__title">{t('lupdate.settingsTitle')}</h2>

	<div class="hero">
		<div class="hero__logo"><img src="/logo.png" alt="" /></div>
		<div class="hero__info">
			<div class="hero__name">
				BM Launcher
				<span class="ver">{s?.current ?? '…'}</span>
			</div>
			<div class="state state--{status}">
				{#if status === 'fresh'}
					<CircleCheck size={15} />
					<span>{t('lupdate.fresh')}</span>
				{:else if status === 'available' && info}
					<Download size={15} />
					<span>{t('lupdate.available', { version: info.version })}</span>
				{:else if status === 'off'}
					<CircleSlash size={15} />
					<span>{t('lupdate.off')}</span>
				{:else if status === 'failed'}
					<CircleAlert size={15} />
					<span>{t('lupdate.checkFailed')}</span>
				{:else}
					<RotateCcw size={15} class="spin" />
					<span>{t('lupdate.checking')}</span>
				{/if}
			</div>
			<div class="hero__when">{checked ? t('lupdate.lastCheck', { time: checked }) : t('lupdate.neverChecked')}</div>
		</div>
		<button type="button" class="ui-btn hero__check" disabled={busy} onclick={() => lu.check()}>
			<RotateCcw size={15} class={s?.checking ? 'spin' : ''} />
			{s?.checking ? t('lupdate.checking') : t('lupdate.checkNow')}
		</button>
	</div>

	<div class="auto">
		<Switch checked={s?.autoCheck ?? true} disabled={!s} onchange={(v) => lu.setAuto(v)} hint={t('lupdate.autoCheckHint')}>
			{t('lupdate.autoCheck')}
		</Switch>
		{#if s?.autoCheck}
			<div class="watch">
				<Switch checked={s.watch} onchange={(v) => lu.setWatch(v, s.everyMin)} hint={t('lupdate.watchHint')}>
					{t('lupdate.watch')}
				</Switch>
				{#if s.watch}
					<Slider
						value={at}
						min={0}
						max={STEPS.length - 1}
						step={1}
						label={t('lupdate.watch')}
						valueText={every(STEPS[at])}
						tone="var(--ui-accent)"
						{ticks}
						oninput={(i) => (draft = i)}
						onchange={(i) => {
							draft = null;
							void lu.setWatch(true, STEPS[i]);
						}}
					/>
				{/if}
			</div>
		{/if}
	</div>

	{#if info}
		<div class="next">
			<div class="next__head">
				<span class="next__title">{t('lupdate.changes')}</span>
				<span class="ver ver--accent">{info.version}</span>
				{#if info.required}<span class="mark">{t('lupdate.requiredMark')}</span>{/if}
			</div>
			{#if items.length}
				<ul class="next__list">
					{#each items as item, i (i)}<li>{item}</li>{/each}
				</ul>
			{/if}

			{#if s?.downloading}
				<div class="bar">
					<PixelBar part={partOf(lu.percent)} label={t('lupdate.downloading')} />
					<span class="hint">
						{lu.percent === null ? t('lupdate.downloading') : t('lupdate.downloadingPercent', { percent: lu.percent })}
					</span>
				</div>
			{:else if lu.installing}
				<p class="hint">{t('lupdate.installing')}</p>
			{/if}

			<div class="next__foot">
				<p class="hint">{gameOn ? t('lupdate.closeGame') : t('lupdate.restartHint')}</p>
				<button type="button" class="ui-btn ui-btn--accent" disabled={busy || gameOn} onclick={() => lu.install()}>
					<Download size={15} />
					{t('lupdate.install')}
				</button>
			</div>
		</div>
	{/if}

	{#if lu.actionError}
		<p class="ui-error">{backendText(lu.actionError)}<ProxyFix text={backendText(lu.actionError)} /></p>
	{/if}
</section>

<style>
	.group {
		padding: 6px 0 18px;
	}

	.group + .group {
		padding-top: 12px;
	}

	.group__title {
		margin: 0 0 10px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.hero {
		display: flex;
		align-items: center;
		gap: 16px;
		padding: 16px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.hero__logo {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 64px;
		height: 64px;
		flex-shrink: 0;
		border-radius: 16px;
		background: var(--ui-icon-glass-bg);
		box-shadow: var(--ui-icon-glass);
	}

	.hero__logo img {
		width: 46px;
		height: 46px;
	}

	.hero__info {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 4px;
	}

	.hero__name {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--ui-text-strong);
		font-size: 16px;
		font-weight: 700;
	}

	.ver {
		padding: 2px 8px;
		border-radius: 999px;
		background: var(--ui-chip);
		color: var(--ui-text-soft);
		font-size: 12px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.ver--accent {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	.state {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--ui-text);
		font-size: 13px;
	}

	.state--fresh,
	.state--available {
		color: var(--ui-accent);
	}

	.state--failed {
		color: var(--ui-danger);
	}

	.state--off,
	.state--checking {
		color: var(--ui-text-soft);
	}

	.hero__when {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.hero__check {
		flex-shrink: 0;
	}

	.auto {
		margin-top: 12px;
	}

	.watch {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin: 2px 0 0 14px;
		padding-left: 18px;
		border-left: 2.5px solid var(--ui-ink);
	}

	.next {
		display: flex;
		flex-direction: column;
		gap: 12px;
		margin-top: 12px;
		padding: 16px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-pixel-card);
		box-shadow: var(--ui-glass);
	}

	.next__head {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.next__title {
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.mark {
		color: var(--ui-accent);
		font-size: 12px;
		font-weight: 600;
	}

	.next__list {
		display: flex;
		flex-direction: column;
		gap: 4px;
		max-height: 220px;
		margin: 0;
		padding-left: 1.2em;
		overflow-y: auto;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.next__foot {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.next__foot .hint {
		flex: 1;
	}

	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.bar {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
</style>
