<script lang="ts">
	import { Copy, ExternalLink, Share2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import Select, { type SelectOption } from '#lib/ui/Select.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import { errorText } from '#lib/ui/home/describe.ts';
	import WriteUs from '#lib/ui/report/WriteUs.svelte';
	import { logUi } from '#lib/ui/uiLog.ts';

	type Service = 'mclogs' | 'hastebin' | 'pastegg';

	const KEY = 'log-paste-service';

	let { text, build = '', onclose }: { text: () => string; build?: string; onclose: () => void } = $props();

	function saved(): Service {
		try {
			const v = localStorage.getItem(KEY);
			if (v === 'mclogs' || v === 'hastebin' || v === 'pastegg') return v;
		} catch {
			void 0;
		}
		return 'mclogs';
	}

	let service = $state<Service>(saved());
	let sending = $state(false);
	let url = $state<string | null>(null);
	let error = $state<string | null>(null);
	let copied = $state(false);

	const options = $derived<SelectOption<Service>[]>([
		{ value: 'mclogs', label: 'mclo.gs', note: t('logs.upload.mclogsNote') },
		{ value: 'hastebin', label: 'hst.sh', note: t('logs.upload.plainNote') },
		{ value: 'pastegg', label: 'paste.gg', note: t('logs.upload.plainNote') }
	]);

	function pick(v: Service) {
		service = v;
		try {
			localStorage.setItem(KEY, v);
		} catch {
			void 0;
		}
	}

	async function send() {
		if (sending) return;
		sending = true;
		error = null;
		try {
			url = await invoke<string>('log_upload', { service, text: text() });
			logUi(`Лог отправлен на ${service}`);
			await copy();
		} catch (e) {
			error = errorText(e);
		} finally {
			sending = false;
		}
	}

	async function copy() {
		if (!url) return;
		try {
			await navigator.clipboard.writeText(url);
			copied = true;
		} catch {
			copied = false;
		}
	}
</script>

<Modal title={t('logs.upload.title')} {onclose} locked={sending}>
	{#if url}
		<p class="text">{t('logs.upload.done')}</p>
		<div class="link">
			<input class="ui-input link__input" readonly value={url} onfocus={(e) => e.currentTarget.select()} />
			<button type="button" class="ui-btn" onclick={copy}><Copy size={14} /> {copied ? t('logs.copied') : t('logs.upload.copy')}</button>
			<button type="button" class="ui-btn" onclick={() => url && openExternal(url)}><ExternalLink size={14} /> {t('logs.upload.open')}</button>
		</div>
		<p class="text ours">{t('report.ours')}</p>
		<WriteUs log={url} {build} />
	{:else}
		<p class="text">{t('logs.upload.text')}</p>
		<div class="ui-label">
			{t('logs.upload.service')}
			<Select value={service} {options} label={t('logs.upload.service')} onchange={pick} />
		</div>
		{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}
	{/if}
	{#snippet actions()}
		{#if url}
			<button type="button" class="ui-btn ui-btn--accent" onclick={onclose}>{t('common.close')}</button>
		{:else}
			<button type="button" class="ui-btn" disabled={sending} onclick={onclose}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" disabled={sending} onclick={send}>
				<Share2 size={15} />
				{sending ? t('logs.upload.sending') : t('logs.upload.send')}
			</button>
		{/if}
	{/snippet}
</Modal>

<style>
	.text {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.ours {
		color: var(--ui-text);
		font-weight: 700;
	}

	.link {
		display: flex;
		gap: 8px;
	}

	.link__input {
		flex: 1;
		min-width: 0;
		font-family: 'JetBrains Mono', 'Cascadia Mono', Consolas, monospace;
		font-size: 12px;
	}
</style>
