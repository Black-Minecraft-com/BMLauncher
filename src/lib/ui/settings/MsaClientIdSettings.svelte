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

	type ClientIdState = { custom: string | null; builtIn: string; microsoftAccounts: number };

	const GUID = /^\{?[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\}?$/i;
	const GUIDE_REGISTER = 'https://learn.microsoft.com/entra/identity-platform/quickstart-register-app';
	const GUIDE_MOJANG = 'https://aka.ms/mce-reviewappid';

	let info = $state<ClientIdState | null>(null);
	let draft = $state('');
	let error = $state<string | null>(null);
	let saved = $state<'custom' | 'builtIn' | null>(null);
	let busy = $state(false);

	const trimmed = $derived(draft.trim());
	const invalid = $derived(trimmed !== '' && !GUID.test(trimmed));
	const unchanged = $derived(trimmed.toLowerCase().replace(/[{}]/g, '') === (info?.custom ?? ''));

	onMount(() => {
		if (!isTauriAvailable()) return;
		void invoke<ClientIdState>('accounts_msa_client_id')
			.then((s) => {
				info = s;
				draft = s.custom ?? '';
			})
			.catch((e) => (error = errorText(e)));
	});

	async function apply(value: string) {
		if (busy) return;
		if (value.trim() !== '' && !GUID.test(value.trim())) {
			error = t('settings.msa.invalid');
			return;
		}
		busy = true;
		error = null;
		saved = null;
		try {
			const next = await invoke<ClientIdState>('accounts_msa_client_id_set', { value });
			info = next;
			draft = next.custom ?? '';
			saved = next.custom ? 'custom' : 'builtIn';
			logUi(`Вход Microsoft: ${next.custom ? 'свой ID приложения' : 'встроенный ID приложения'}`);
		} catch (e) {
			error = errorText(e);
		}
		busy = false;
	}
</script>

<section class="group">
	<h2 class="group__title">{t('settings.msa.title')}</h2>
	<PixelSays>{t('settings.msa.pixel')}</PixelSays>
	<label class="field">
		<span class="field__label">{t('settings.msa.label')}</span>
		<input
			class="ui-input id"
			spellcheck="false"
			autocomplete="off"
			placeholder={info?.builtIn ?? '00000000-0000-0000-0000-000000000000'}
			aria-invalid={invalid}
			bind:value={draft}
			oninput={() => {
				error = null;
				saved = null;
			}}
			onkeydown={(e) => {
				if (e.key === 'Enter' && !invalid && !unchanged) void apply(draft);
			}}
		/>
	</label>
	<p class="muted">{t('settings.msa.hint')}</p>
	{#if invalid}
		<p class="ui-error">{t('settings.msa.invalid')}</p>
	{/if}
	<div class="row">
		<button type="button" class="ui-btn" disabled={busy || invalid || unchanged || !info} onclick={() => void apply(draft)}>
			{t('common.save')}
		</button>
		{#if info?.custom}
			<button type="button" class="ui-btn" disabled={busy} onclick={() => void apply('')}>{t('settings.msa.reset')}</button>
		{/if}
	</div>
	{#if saved && info}
		<PixelSays>
			<p class="say">{t(saved === 'custom' ? 'settings.msa.savedCustom' : 'settings.msa.savedBuiltIn')}</p>
			{#if info.microsoftAccounts > 0}
				<p class="say say--next">{t('settings.msa.accountsNote')}</p>
			{/if}
		</PixelSays>
	{:else if !unchanged && !invalid && info && info.microsoftAccounts > 0}
		<p class="muted">{t('settings.msa.accountsNote')}</p>
	{/if}
	<div class="row">
		<button type="button" class="ui-btn link" onclick={() => openExternal(GUIDE_REGISTER)}>
			<ExternalLink size={14} /> {t('settings.msa.guideRegister')}
		</button>
		<button type="button" class="ui-btn link" onclick={() => openExternal(GUIDE_MOJANG)}>
			<ExternalLink size={14} /> {t('settings.msa.guideMojang')}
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

	.id {
		width: 100%;
		max-width: 420px;
		font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
		font-size: 12px;
		-webkit-user-select: text;
		user-select: text;
	}

	.link {
		gap: 6px;
	}

	.say {
		margin: 0;
	}

	.say--next {
		margin-top: 6px;
	}
</style>
