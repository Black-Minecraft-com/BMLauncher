<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { untrack } from 'svelte';
	import { CircleCheck, CircleX } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { EMPTY_PROXY, type ProxyPrefsDto } from '#lib/packages/home/index.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import Select from '#lib/ui/Select.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import ServiceScope from '#lib/ui/settings/ServiceScope.svelte';
	import { errorText } from '#lib/ui/home/describe.ts';
	import { proxyState } from '#lib/ui/proxyState.svelte.ts';
	import { logUi } from '#lib/ui/uiLog.ts';

	let { value, onsave }: { value: ProxyPrefsDto | undefined; onsave: (next: ProxyPrefsDto) => Promise<void> } = $props();

	const initial = untrack(() => ({ ...EMPTY_PROXY, ...value, kind: value?.kind || 'http' }) as ProxyPrefsDto);
	let draft = $state<ProxyPrefsDto>(initial);
	let portText = $state(initial.port > 0 ? String(initial.port) : '');
	let check = $state<{ kind: 'busy' } | { kind: 'ok'; ms: number } | { kind: 'fail'; error: string } | null>(null);
	let timer: ReturnType<typeof setTimeout> | undefined;

	const ready = $derived(draft.host.trim() !== '' && draft.port > 0);

	function parsePort(raw: string): number {
		const n = Number.parseInt(raw.replace(/\D/g, ''), 10);
		return Number.isFinite(n) && n > 0 && n <= 65535 ? n : 0;
	}

	function change(patch: Partial<ProxyPrefsDto>, delay = 0) {
		draft = { ...draft, ...patch };
		check = null;
		clearTimeout(timer);
		timer = setTimeout(() => void onsave($state.snapshot(draft)).then(() => proxyState.check()), delay);
	}

	function toggle(on: boolean) {
		logUi(`Прокси лаунчера: ${on ? 'включаю' : 'выключаю'}`);
		change({ enabled: on });
	}

	function onHost(raw: string) {
		const m = raw.trim().match(/^(?:[a-z0-9]+:\/\/)?([^\s:/]+):(\d{1,5})\/?$/i);
		if (m) {
			portText = m[2];
			change({ host: m[1], port: parsePort(m[2]) }, 500);
			return;
		}
		change({ host: raw.trim() }, 500);
	}

	async function test() {
		if (!ready) {
			check = { kind: 'fail', error: t('settings.proxy.needHost') };
			return;
		}
		check = { kind: 'busy' };
		try {
			const ms = await invoke<number>('proxy_test', { proxy: $state.snapshot(draft) });
			check = { kind: 'ok', ms };
			logUi(`Прокси лаунчера: проверка прошла за ${ms} мс`);
		} catch (e) {
			check = { kind: 'fail', error: errorText(e) };
			logUi(`Прокси лаунчера: проверка не прошла — ${errorText(e)}`);
		}
	}
</script>

<section class="group">
	<h2 class="group__title">{t('settings.proxy.title')}</h2>
	<PixelSays>{t('settings.proxy.pixel')}</PixelSays>
	<div class="gap">
		<Switch checked={draft.enabled} onchange={toggle} hint={t('settings.proxy.enableHint')}>
			{t('settings.proxy.enable')}
		</Switch>
	</div>

	<div class="form" class:form--off={!draft.enabled}>
		<div class="line">
			<div class="kind">
				<Select
					value={draft.kind || 'http'}
					label={t('settings.proxy.type')}
					disabled={!draft.enabled}
					options={[
						{ value: 'http', label: 'HTTP', note: t('settings.proxy.httpNote') },
						{ value: 'socks5', label: 'SOCKS5', note: t('settings.proxy.socksNote') }
					]}
					onchange={(v) => change({ kind: v as ProxyPrefsDto['kind'] })}
				/>
			</div>
			<label class="ui-label host">
				{t('settings.proxy.host')}
				<input
					class="ui-input"
					spellcheck="false"
					autocomplete="off"
					placeholder="127.0.0.1"
					disabled={!draft.enabled}
					value={draft.host}
					oninput={(e) => onHost(e.currentTarget.value)}
				/>
			</label>
			<label class="ui-label port">
				{t('settings.proxy.port')}
				<input
					class="ui-input"
					inputmode="numeric"
					placeholder={draft.kind === 'socks5' ? '1080' : '8080'}
					disabled={!draft.enabled}
					bind:value={portText}
					oninput={() => change({ port: parsePort(portText) }, 500)}
				/>
			</label>
		</div>
		<div class="line">
			<label class="ui-label half">
				<span>{t('settings.proxy.user')} <span class="opt">{t('settings.proxy.optional')}</span></span>
				<input
					class="ui-input"
					spellcheck="false"
					autocomplete="off"
					disabled={!draft.enabled}
					value={draft.user}
					oninput={(e) => change({ user: e.currentTarget.value }, 500)}
				/>
			</label>
			<label class="ui-label half">
				<span>{t('settings.proxy.password')} <span class="opt">{t('settings.proxy.optional')}</span></span>
				<input
					class="ui-input"
					type="password"
					autocomplete="new-password"
					disabled={!draft.enabled}
					value={draft.password}
					oninput={(e) => change({ password: e.currentTarget.value }, 500)}
				/>
			</label>
		</div>
		<div class="test">
			<button type="button" class="ui-btn" disabled={!draft.enabled || check?.kind === 'busy'} onclick={test}>
				{check?.kind === 'busy' ? t('settings.proxy.testing') : t('settings.proxy.test')}
			</button>
			{#if check?.kind === 'busy'}
				<span class="result"><PixelRunner size={14} /></span>
			{:else if check?.kind === 'ok'}
				<span class="result result--ok"><CircleCheck size={14} /> {t('settings.proxy.ok', { ms: check.ms })}</span>
			{:else if check?.kind === 'fail'}
				<span class="result result--fail"><CircleX size={14} /> {t('settings.proxy.fail', { error: check.error })}</span>
			{/if}
		</div>
		<ServiceScope off={draft.off ?? []} disabled={!draft.enabled} onchange={(off) => change({ off })} />
		<p class="muted">{t('settings.proxy.scope')}</p>
	</div>
</section>

<style>
	.group {
		padding: 6px 0 18px;
	}

	.group__title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.gap {
		margin-top: 8px;
	}

	.form {
		display: flex;
		flex-direction: column;
		gap: 10px;
		margin-top: 10px;
		transition: opacity 0.15s ease;
	}

	.form--off {
		opacity: 0.55;
	}

	.line {
		display: flex;
		align-items: flex-end;
		gap: 10px;
	}

	.kind {
		width: 150px;
		flex-shrink: 0;
	}

	.host {
		flex: 1;
		min-width: 0;
	}

	.port {
		width: 110px;
		flex-shrink: 0;
	}

	.half {
		flex: 1;
		min-width: 0;
	}

	.opt {
		color: var(--ui-text-muted);
		font-size: 11px;
	}

	.test {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 32px;
	}

	.result {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.result--ok {
		color: var(--ui-accent);
	}

	.result--fail {
		color: var(--ui-danger);
	}

	.muted {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
