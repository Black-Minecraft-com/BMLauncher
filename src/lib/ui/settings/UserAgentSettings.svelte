<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { untrack } from 'svelte';
	import { CircleCheck, CircleX } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { errorText } from '#lib/ui/home/describe.ts';
	import { logUi } from '#lib/ui/uiLog.ts';
	import { checkUserAgent } from './userAgent.ts';
	import ServiceScope from '#lib/ui/settings/ServiceScope.svelte';

	let {
		value,
		off,
		onsave,
		onscope
	}: {
		value: string | null | undefined;
		off: string[] | undefined;
		onsave: (next: string | null) => Promise<void>;
		onscope: (next: string[]) => Promise<void>;
	} = $props();

	let scope = $state<string[]>(untrack(() => off ?? []));

	function setScope(next: string[]) {
		scope = next;
		logUi(`User-Agent: применять к — выключено ${next.length ? next.join(', ') : 'ничего'}`);
		void onscope(next);
	}

	let stored = $state(untrack(() => value?.trim() ?? ''));
	let draft = $state(untrack(() => value?.trim() ?? ''));
	let saved = $state(false);
	let check = $state<{ kind: 'busy' } | { kind: 'ok'; ms: number } | { kind: 'fail'; error: string } | null>(null);

	const trimmed = $derived(draft.trim());
	const problem = $derived(trimmed === '' ? null : checkUserAgent(trimmed));
	const unchanged = $derived(trimmed === stored);

	async function apply(next: string) {
		const v = next.trim();
		if (v !== '' && checkUserAgent(v)) return;
		check = null;
		await onsave(v === '' ? null : v);
		stored = v;
		draft = v;
		saved = true;
		logUi(`User-Agent: ${v ? 'свой' : 'встроенный'}`);
	}

	async function test() {
		if (trimmed === '' || problem) return;
		check = { kind: 'busy' };
		try {
			const ms = await invoke<number>('user_agent_test', { value: trimmed });
			check = { kind: 'ok', ms };
		} catch (e) {
			const text = errorText(e);
			check = { kind: 'fail', error: text.startsWith('ua:') ? t(`settings.ua.err.${text.slice(3)}`) : text };
		}
	}
</script>

<section class="group">
	<h2 class="group__title">{t('settings.ua.title')}</h2>
	<PixelSays>{t('settings.ua.pixel')}</PixelSays>
	<label class="field">
		<span class="field__label">{t('settings.ua.label')}</span>
		<input
			class="ui-input ua"
			spellcheck="false"
			autocomplete="off"
			maxlength="300"
			placeholder={t('settings.ua.placeholder')}
			aria-invalid={!!problem}
			bind:value={draft}
			oninput={() => {
				saved = false;
				check = null;
			}}
			onkeydown={(e) => {
				if (e.key === 'Enter' && !problem && !unchanged) void apply(draft);
			}}
		/>
	</label>
	<p class="muted">{t('settings.ua.hint')}</p>
	{#if problem}
		<p class="ui-error">{t(`settings.ua.err.${problem}`)}</p>
	{/if}
	<div class="row">
		<button type="button" class="ui-btn" disabled={!!problem || unchanged} onclick={() => void apply(draft)}>
			{t('common.save')}
		</button>
		<button type="button" class="ui-btn" disabled={trimmed === '' || !!problem || check?.kind === 'busy'} onclick={test}>
			{#if check?.kind === 'busy'}<PixelRunner size={14} />{/if}
			{t('settings.ua.test')}
		</button>
		{#if stored}
			<button type="button" class="ui-btn" onclick={() => void apply('')}>{t('settings.ua.reset')}</button>
		{/if}
		{#if check?.kind === 'ok'}
			<span class="status status--ok"><CircleCheck size={14} /> {t('settings.ua.ok', { ms: check.ms })}</span>
		{/if}
	</div>
	{#if check?.kind === 'fail'}
		<p class="ui-error status"><CircleX size={14} /> {check.error}<ProxyFix text={check.error} /></p>
	{/if}
	{#if saved}
		<p class="muted">{t(stored ? 'settings.ua.savedCustom' : 'settings.ua.savedBuiltIn')}</p>
	{/if}
	<div class="scope">
		<ServiceScope off={scope} disabled={!stored} onchange={setScope} />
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

	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.scope {
		margin-top: 14px;
	}

	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		margin-top: 10px;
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

	.ua {
		width: 100%;
		max-width: 520px;
		font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
		font-size: 12px;
		-webkit-user-select: text;
		user-select: text;
	}

	.status {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: 12px;
	}

	.status--ok {
		color: var(--ui-success, #3fb950);
	}
</style>
