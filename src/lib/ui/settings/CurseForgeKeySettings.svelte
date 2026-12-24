<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { onMount } from 'svelte';
	import { ExternalLink } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import { logUi } from '#lib/ui/uiLog.ts';
	import { errorText } from '#lib/ui/home/describe.ts';

	type KeyState = { custom: string | null; builtIn: boolean };

	const CONSOLE = 'https://console.curseforge.com/';

	let info = $state<KeyState | null>(null);
	let draft = $state('');
	let error = $state<string | null>(null);
	let saved = $state<'custom' | 'builtIn' | null>(null);
	let busy = $state(false);

	const trimmed = $derived(draft.trim());

	onMount(() => {
		if (!isTauriAvailable()) return;
		void invoke<KeyState>('curseforge_key_state')
			.then((s) => (info = s))
			.catch((e) => (error = errorText(e)));
	});

	async function apply(value: string) {
		if (busy) return;
		busy = true;
		error = null;
		saved = null;
		try {
			const next = await invoke<KeyState>('curseforge_key_set', { value });
			info = next;
			draft = '';
			saved = next.custom ? 'custom' : 'builtIn';
			logUi(`CurseForge: ${next.custom ? 'свой ключ' : 'встроенный ключ'}`);
		} catch (e) {
			error = errorText(e);
		}
		busy = false;
	}
</script>

<section class="group">
	<h2 class="group__title">{t('settings.cf.title')}</h2>
	<PixelSays>{t('settings.cf.pixel')}</PixelSays>
	<p class="status">
		{#if info?.custom}
			{t('settings.cf.usingCustom', { key: info.custom })}
		{:else if info?.builtIn}
			{t('settings.cf.usingBuiltIn')}
		{:else if info}
			{t('settings.cf.noKey')}
		{/if}
	</p>
	<label class="field">
		<span class="field__label">{t('settings.cf.label')}</span>
		<input
			class="ui-input key"
			type="password"
			spellcheck="false"
			autocomplete="off"
			placeholder={t('settings.cf.placeholder')}
			bind:value={draft}
			oninput={() => {
				error = null;
				saved = null;
			}}
			onkeydown={(e) => {
				if (e.key === 'Enter' && trimmed) void apply(draft);
			}}
		/>
	</label>
	<p class="muted">{t('settings.cf.hint')}</p>
	<div class="row">
		<button type="button" class="ui-btn" disabled={busy || !trimmed || !info} onclick={() => void apply(draft)}>
			{busy ? t('settings.cf.checking') : t('settings.cf.save')}
		</button>
		{#if info?.custom}
			<button type="button" class="ui-btn" disabled={busy} onclick={() => void apply('')}>{t('settings.cf.reset')}</button>
		{/if}
	</div>
	{#if saved}
		<PixelSays>{t(saved === 'custom' ? 'settings.cf.savedCustom' : 'settings.cf.savedBuiltIn')}</PixelSays>
	{/if}
	<div class="row">
		<button type="button" class="ui-btn link" onclick={() => openExternal(CONSOLE)}>
			<ExternalLink size={14} /> {t('settings.cf.guide')}
		</button>
	</div>
	{#if error}
		<p class="ui-error">{error}<ProxyFix text={error} /></p>
	{/if}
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

	.status {
		margin: 10px 0 0;
		color: var(--ui-text);
		font-size: 13px;
	}

	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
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

	.key {
		width: 100%;
		max-width: 420px;
		font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
		font-size: 12px;
	}

	.link {
		gap: 6px;
	}
</style>
