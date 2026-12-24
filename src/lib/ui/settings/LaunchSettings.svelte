<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import Select from '#lib/ui/Select.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import { logUi } from '#lib/ui/uiLog.ts';
	import { errorText } from '#lib/ui/home/describe.ts';

	import type { Tweaks, TweaksCheck as Check } from './launchTweaks.ts';

	const SIZES = ['1280x720', '1600x900', '1920x1080', '2560x1440'];

	let {
		part,
		value,
		onsave,
		disabled = false
	}: {
		part: 'java' | 'launch' | 'window' | 'args' | 'jvm' | 'game';
		value?: Tweaks;
		onsave?: (t: Tweaks) => void;
		disabled?: boolean;
	} = $props();

	const showWindow = $derived(part === 'launch' || part === 'window');
	const showArgs = $derived(part === 'launch' || part === 'args' || part === 'jvm' || part === 'game');
	const showJvm = $derived(part !== 'game');
	const showGame = $derived(part !== 'jvm');
	const split = $derived(part === 'jvm' || part === 'game');

	let tw = $state<Tweaks | null>(null);
	let sent = '';
	let check = $state<Check | null>(null);
	let error = $state<string | null>(null);
	let timer: ReturnType<typeof setTimeout> | undefined;

	type Danger = 'gc' | 'prealloc' | 'custom';
	let danger = $state<{ kind: Danger; patch: Partial<Tweaks> } | null>(null);

	function risky(kind: Danger, patch: Partial<Tweaks>) {
		danger = { kind, patch };
		logUi(`Параметры запуска: спрашиваю подтверждение (${kind})`);
	}

	function answerDanger(yes: boolean) {
		const d = danger;
		danger = null;
		if (!d) return;
		logUi(`Параметры запуска: ${d.kind} — ${yes ? 'включить' : 'отмена'}`);
		if (yes) update(d.patch);
	}

	function focusSafe(node: HTMLElement) {
		node.focus();
	}

	const size = $derived(tw?.width && tw?.height ? `${tw.width}x${tw.height}` : '');

	function update(patch: Partial<Tweaks>, delay = 0) {
		if (!tw) return;
		tw = { ...tw, ...patch };
		clearTimeout(timer);
		timer = setTimeout(async () => {
			if (!tw) return;
			try {
				const snap = $state.snapshot(tw);
				if (onsave) {
					sent = JSON.stringify(snap);
					onsave(snap);
					check = await invoke<Check>('launch_tweaks_check', { tweaks: snap });
				} else {
					check = await invoke<Check>('launch_tweaks_set', { tweaks: snap });
				}
				error = null;
			} catch (e) {
				error = errorText(e);
			}
		}, delay);
	}

	function pickSize(v: string) {
		const [w, h] = v.split('x').map(Number);
		update(v ? { width: w, height: h } : { width: null, height: null });
	}

	$effect(() => {
		if (!value) return;
		const j = JSON.stringify(value);
		if (j === sent) return;
		sent = j;
		tw = { ...value };
		if (isTauriAvailable()) void invoke<Check>('launch_tweaks_check', { tweaks: value }).then((c) => (check = c)).catch(() => {});
	});

	onMount(() => {
		if (!isTauriAvailable() || value) return;
		void (async () => {
			try {
				tw = await invoke<Tweaks>('launch_tweaks_get');
				check = await invoke<Check>('launch_tweaks_check', { tweaks: $state.snapshot(tw) });
			} catch (e) {
				error = errorText(e);
			}
		})();
		return () => clearTimeout(timer);
	});
</script>

{#if tw && showWindow}
	<section class="group">
		<h2 class="group__title">{t('settings.launch.window')}</h2>
		<Switch checked={tw.fullscreen} {disabled} onchange={(v) => update({ fullscreen: v })} hint={t('settings.launch.fullscreenHint')}>
			{t('settings.launch.fullscreen')}
		</Switch>
		<p class="muted">{t('settings.launch.sizeHint')}</p>
		<div class="row">
			<Select
				value={size}
				label={t('settings.launch.size')}
				disabled={disabled || tw.fullscreen}
				options={[
					{ value: '', label: t('settings.launch.sizeGame') },
					...SIZES.map((s) => ({ value: s, label: s.replace('x', ' × ') }))
				]}
				onchange={pickSize}
			/>
		</div>
	</section>
{/if}

{#if tw && showArgs}
	<section class="group">
		<h2 class="group__title">{t(part === 'jvm' ? 'settings.launch.customJvm' : part === 'game' ? 'settings.launch.customGame' : 'settings.launch.custom')}</h2>
		{#if part === 'jvm'}<p class="muted">{t('settings.launch.jvmAbout')}</p>{/if}
		{#if part === 'game'}<p class="muted">{t('settings.launch.gameAbout')}</p>{/if}
		<Switch checked={tw.customEnabled} {disabled} onchange={(v) => (v ? risky('custom', { customEnabled: true }) : update({ customEnabled: false }))} hint={t(split ? 'settings.launch.customHintShared' : 'settings.launch.customHint')}>
			{t('settings.launch.customOn')}
		</Switch>
		<p class="muted">{t('settings.launch.safety')}</p>
		{#if showJvm}
		<label class="field">
			<span class="field__label">{t('settings.launch.jvmLabel')}</span>
			<textarea
				class="ui-input args"
				spellcheck="false"
				rows="2"
				{disabled}
				placeholder="-XX:+UseStringDeduplication"
				value={tw.jvmArgs}
				oninput={(e) => update({ jvmArgs: e.currentTarget.value }, 400)}
			></textarea>
		</label>
		{/if}
		{#if showGame}
		<label class="field">
			<span class="field__label">{t('settings.launch.gameLabel')}</span>
			<textarea
				class="ui-input args"
				spellcheck="false"
				rows="2"
				{disabled}
				placeholder={'--quickPlaySingleplayer "World"'}
				value={tw.gameArgs}
				oninput={(e) => update({ gameArgs: e.currentTarget.value }, 400)}
			></textarea>
		</label>
		{/if}
		{#if check?.rejected.length}
			<div class="flags">
				<p class="flags__title">{t('settings.launch.skipped')}</p>
				<ul class="flags__list">
					{#each check.rejected as r, i (i)}
						<li><code>{r.arg}</code> — {t(`settings.launch.reason.${r.reason}`)}</li>
					{/each}
				</ul>
			</div>
		{/if}
		{#if showJvm && check?.warnings.length}
			<PixelSays>
				<p class="warn">{t('settings.launch.agentWarn', { args: check.warnings.map((w) => w.arg).join(', ') })}</p>
			</PixelSays>
		{/if}
	</section>
{/if}

{#if tw && part === 'java'}
	<section class="group">
		<h2 class="group__title">{t('settings.launch.java')}</h2>
		<p class="muted">{t('settings.launch.gcHint')}</p>
		<div class="row">
			<Select
				value={tw.gc || 'auto'}
				label={t('settings.launch.gc')}
				{disabled}
				options={[
					{ value: 'auto', label: t('settings.launch.gcAuto'), note: t('settings.launch.gcAutoNote') },
					{ value: 'g1', label: t('settings.launch.gcG1'), note: t('settings.launch.gcG1Note') },
					{ value: 'zgc', label: t('settings.launch.gcZgc'), note: t('settings.launch.gcZgcNote') }
				]}
				onchange={(v) => (v === 'auto' ? update({ gc: '' }) : risky('gc', { gc: v }))}
			/>
		</div>
		<Switch checked={tw.prealloc} {disabled} onchange={(v) => (v ? risky('prealloc', { prealloc: true }) : update({ prealloc: false }))} hint={t('settings.launch.preallocHint')}>
			{t('settings.launch.prealloc')}
		</Switch>
		<Switch checked={tw.utf8} {disabled} onchange={(v) => update({ utf8: v })} hint={t('settings.launch.utf8Hint')}>
			{t('settings.launch.utf8')}
		</Switch>
	</section>
{/if}

{#if error}
	<p class="ui-error">{error}<ProxyFix text={error} /></p>
{/if}

{#if danger}
	<Modal title={t('settings.launch.danger.title')} onclose={() => answerDanger(false)}>
		<PixelSays>
			<p class="warn">{t(`settings.launch.danger.${danger.kind}`)}</p>
			<p class="warn warn--next">{t('settings.launch.danger.text')}</p>
		</PixelSays>
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => answerDanger(true)}>{t('settings.launch.danger.yes')}</button>
			<button type="button" class="ui-btn ui-btn--accent" use:focusSafe onclick={() => answerDanger(false)}>
				{t('settings.launch.danger.no')}
			</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.group {
		padding: 6px 0 18px;
	}

	.group + .group {
		padding-top: 12px;
	}

	.group__title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.row {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-top: 8px;
	}

	.field {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin-top: 12px;
	}

	.field__label {
		color: var(--ui-text);
		font-size: 13px;
	}

	.args {
		width: 100%;
		min-height: 56px;
		font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
		font-size: 12px;
		resize: vertical;
		-webkit-user-select: text;
		user-select: text;
	}

	.flags {
		margin-top: 10px;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
	}

	.flags__title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 12px;
		font-weight: 600;
	}

	.flags__list {
		margin: 0;
		padding-left: 16px;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.6;
	}

	.flags__list code {
		color: var(--ui-text);
	}

	.warn {
		margin: 0;
	}

	.warn--next {
		margin-top: 6px;
	}
</style>
