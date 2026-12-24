<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { untrack } from 'svelte';
	import { FolderOpen, KeyRound, LogIn, ShieldAlert, ShieldQuestion } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { errorText } from '../home/describe.ts';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import ProxyFix from '../ProxyFix.svelte';
	import Select from '../Select.svelte';
	import Switch from '../Switch.svelte';
	import { authPage, isCloud, kindName, type CloudKind, type Saved, type StorageDto, type StorageKind } from './types.ts';

	let {
		storage = null,
		clouds,
		onsaved,
		onclose
	}: { storage?: StorageDto | null; clouds: readonly CloudKind[]; onsaved: () => void; onclose: () => void } = $props();

	const was = untrack(() => storage);
	const firstKind = untrack<StorageKind>(() => was?.kind ?? clouds[0] ?? 'sftp');

	let kind = $state<StorageKind>(firstKind);
	let name = $state(was?.name ?? '');
	let host = $state(was?.host ?? '');
	let port = $state(was && was.port > 0 ? String(was.port) : '');
	let user = $state(was?.user ?? '');
	let path = $state(was?.path ?? '');
	let implicitTls = $state(was?.implicitTls ?? false);
	let byKey = $state(was?.withKey ?? false);
	let password = $state('');
	let keyPath = $state('');
	let passphrase = $state('');
	let busy = $state(false);
	let error = $state<string | null>(null);
	let code = $state('');
	let codeSent = $state(false);
	let trust = $state<{ fingerprint: string; changed: boolean } | null>(null);

	const cloud = $derived(isCloud(kind));
	const typed = $derived(kind === 'yandex');
	const unencrypted = $derived(kind === 'ftp' || (kind === 'webdav' && /^http:\/\//i.test(host.trim())));
	const ready = $derived(
		cloud ||
			(kind === 'folder' ? path.trim() !== '' : host.trim() !== '' && (byKey && kind === 'sftp' ? !!keyPath || !!was?.withKey : !!password || !!was))
	);
	const kinds = $derived(
		([...clouds, 'sftp', 'ftps', 'ftp', 'webdav', 'folder'] as StorageKind[]).map((k) => ({
			value: k,
			label: kindName(k),
			note: t(`worldCloud.kindNote.${k}`)
		}))
	);
	const defaultPort = $derived(kind === 'sftp' ? '22' : kind === 'ftps' && implicitTls ? '990' : '21');

	function pickKind(next: StorageKind) {
		kind = next;
		path = '';
		trust = null;
		error = null;
	}

	function parsePort(raw: string): number {
		const n = Number.parseInt(raw.replace(/\D/g, ''), 10);
		return Number.isFinite(n) && n > 0 && n <= 65535 ? n : 0;
	}

	async function pickFolder() {
		const dir = await invoke<string | null>('world_cloud_pick_folder', { title: t('worldCloud.form.folderPick') }).catch(() => null);
		if (dir) path = dir;
	}

	async function pickKey() {
		const file = await invoke<string | null>('instance_pick_file', { title: t('worldCloud.form.keyPick') }).catch(() => null);
		if (file) keyPath = file;
	}

	async function connect() {
		await invoke('world_storage_connect', { kind, name: name.trim() || kindName(kind), id: was?.id ?? null, page: authPage() });
		onsaved();
	}

	async function sendCode() {
		if (codeSent || !code.trim()) return;
		codeSent = true;
		error = null;
		try {
			await invoke('world_storage_connect_code', { code: code.trim() });
		} catch (e) {
			codeSent = false;
			error = errorText(e);
		}
	}

	async function save(fingerprint: string | null) {
		const useKey = kind === 'sftp' && byKey;
		const saved = await invoke<Saved>('world_storage_save', {
			draft: {
				id: was?.id ?? null,
				name: name.trim() || kindName(kind),
				kind,
				host: host.trim(),
				port: parsePort(port),
				user: user.trim(),
				path: path.trim(),
				implicitTls,
				password: useKey ? '' : password,
				keyPath: useKey ? keyPath : '',
				passphrase: useKey ? passphrase : '',
				trust: fingerprint
			}
		});
		if (saved.fingerprint) {
			trust = { fingerprint: saved.fingerprint, changed: saved.changed };
			return;
		}
		onsaved();
	}

	async function submit(fingerprint: string | null = null) {
		if (busy || !ready) return;
		busy = true;
		error = null;
		trust = null;
		code = '';
		codeSent = false;
		try {
			if (cloud) await connect();
			else await save(fingerprint);
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	function close() {
		if (busy && cloud) void invoke('world_storage_connect_cancel').catch(() => {});
		onclose();
	}
</script>

<Modal title={was ? t('worldCloud.form.editTitle') : t('worldCloud.form.addTitle')} onclose={close} locked={busy && !cloud} above>
	<div class="form">
		{#if !was}
			<div class="ui-label">
				{t('worldCloud.form.kind')}
				<Select value={kind} label={t('worldCloud.form.kind')} disabled={busy} options={kinds} onchange={pickKind} />
			</div>
		{/if}
		<label class="ui-label">
			{t('worldCloud.form.name')}
			<input class="ui-input" maxlength="60" disabled={busy} placeholder={kindName(kind)} bind:value={name} />
		</label>

		{#if cloud}
			{#if typed}
				<PixelSays>{busy ? t('worldCloud.form.codeWaiting') : t('worldCloud.form.codeHint')}</PixelSays>
			{:else}
				<PixelSays>{busy ? t('worldCloud.form.cloudWaiting') : t('worldCloud.form.cloudHint')}</PixelSays>
			{/if}
			{#if typed && busy}
				<div class="line">
					<label class="ui-label grow">
						{t('worldCloud.form.code')}
						<input
							class="ui-input"
							spellcheck="false"
							autocomplete="off"
							disabled={codeSent}
							bind:value={code}
							onkeydown={(e) => {
								if (e.key === 'Enter') void sendCode();
							}}
						/>
					</label>
					<button type="button" class="ui-btn ui-btn--accent" disabled={codeSent || !code.trim()} onclick={() => void sendCode()}>
						{codeSent ? t('worldCloud.form.checking') : t('worldCloud.form.codeSend')}
					</button>
				</div>
			{/if}
		{:else if kind === 'folder'}
			<div class="line">
				<label class="ui-label grow">
					{t('worldCloud.form.folder')}
					<input class="ui-input" spellcheck="false" disabled={busy} bind:value={path} />
				</label>
				<button type="button" class="ui-btn" disabled={busy} onclick={pickFolder}><FolderOpen size={15} /> {t('worldCloud.form.choose')}</button>
			</div>
			<p class="muted">{t('worldCloud.form.folderHint')}</p>
		{:else}
			<div class="line">
				<label class="ui-label grow">
					{kind === 'webdav' ? t('worldCloud.form.url') : t('worldCloud.form.host')}
					<input
						class="ui-input"
						spellcheck="false"
						autocomplete="off"
						disabled={busy}
						placeholder={kind === 'webdav' ? 'https://cloud.example.com/remote.php/dav/files/me' : 'server.example.com'}
						bind:value={host}
					/>
				</label>
				{#if kind !== 'webdav'}
					<label class="ui-label port">
						{t('settings.proxy.port')}
						<input class="ui-input" inputmode="numeric" disabled={busy} placeholder={defaultPort} bind:value={port} />
					</label>
				{/if}
			</div>
			{#if kind === 'ftps'}
				<Switch checked={implicitTls} disabled={busy} onchange={(v) => (implicitTls = v)} hint={t('worldCloud.form.implicitHint')}>
					{t('worldCloud.form.implicit')}
				</Switch>
			{/if}
			<label class="ui-label">
				{t('worldCloud.form.user')}
				<input class="ui-input" spellcheck="false" autocomplete="off" disabled={busy} bind:value={user} />
			</label>
			{#if kind === 'sftp'}
				<Switch checked={byKey} disabled={busy} onchange={(v) => (byKey = v)} hint={t('worldCloud.form.byKeyHint')}>
					{t('worldCloud.form.byKey')}
				</Switch>
			{/if}
			{#if kind === 'sftp' && byKey}
				<div class="line">
					<label class="ui-label grow">
						{t('worldCloud.form.key')}
						<input
							class="ui-input"
							spellcheck="false"
							disabled={busy}
							placeholder={was?.withKey ? t('worldCloud.form.savedKey') : ''}
							bind:value={keyPath}
						/>
					</label>
					<button type="button" class="ui-btn" disabled={busy} onclick={pickKey}><KeyRound size={15} /> {t('worldCloud.form.choose')}</button>
				</div>
				<label class="ui-label">
					{t('worldCloud.form.passphrase')}
					<input class="ui-input" type="password" autocomplete="new-password" disabled={busy} bind:value={passphrase} />
				</label>
			{:else}
				<label class="ui-label">
					{t('worldCloud.form.password')}
					<input
						class="ui-input"
						type="password"
						autocomplete="new-password"
						disabled={busy}
						placeholder={was?.hasAccess && !was.withKey ? t('worldCloud.form.savedPassword') : ''}
						bind:value={password}
					/>
				</label>
			{/if}
			<label class="ui-label">
				{t('worldCloud.form.path')}
				<input class="ui-input" spellcheck="false" disabled={busy} placeholder="BM Launcher" bind:value={path} />
			</label>
			<p class="muted">{kind === 'webdav' ? t('worldCloud.form.webdavHint') : t('worldCloud.form.pathHint')}</p>
		{/if}

		{#if unencrypted}
			<div class="warn" role="note"><ShieldAlert size={18} /> <span>{t('worldCloud.unencrypted')}</span></div>
		{/if}
		{#if trust}
			<div class="warn" class:warn--bad={trust.changed} role="alert">
				<ShieldQuestion size={18} />
				<div class="warn__text">
					<span>{trust.changed ? t('worldCloud.trust.changed') : t('worldCloud.trust.first')}</span>
					<code>{trust.fingerprint}</code>
					<button type="button" class="ui-btn" disabled={busy} onclick={() => void submit(trust?.fingerprint ?? null)}>{t('worldCloud.trust.accept')}</button>
				</div>
			</div>
		{/if}
		{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}
		<p class="muted">{t('worldCloud.form.secretNote')}</p>
	</div>

	{#snippet actions()}
		<button type="button" class="ui-btn" disabled={busy && !cloud} onclick={close}>{t('common.cancel')}</button>
		<button type="button" class="ui-btn ui-btn--accent" disabled={busy || !ready} onclick={() => void submit()}>
			{#if busy}<PixelRunner size={15} />{:else if cloud}<LogIn size={15} />{/if}
			{cloud ? t('worldCloud.form.signIn') : busy ? t('worldCloud.form.checking') : t('worldCloud.form.save')}
		</button>
	{/snippet}
</Modal>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.line {
		display: flex;
		align-items: flex-end;
		gap: 10px;
	}

	.grow {
		flex: 1;
		min-width: 0;
	}

	.port {
		width: 100px;
		flex-shrink: 0;
	}

	.muted {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.warn {
		display: flex;
		gap: 10px;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
		color: var(--ui-text);
		font-size: 12px;
		line-height: 1.5;
	}

	.warn :global(svg) {
		flex-shrink: 0;
		color: var(--ui-danger);
	}

	.warn--bad {
		box-shadow: inset 0 0 0 1px var(--ui-danger);
	}

	.warn__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
		min-width: 0;
	}

	.warn__text code {
		overflow-wrap: anywhere;
		user-select: text;
	}
</style>
