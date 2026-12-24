<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { untrack } from 'svelte';
	import { Baby, ChevronDown, FolderOpen, ImagePlus, Monitor } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import Select from '#lib/ui/Select.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { library } from '#lib/ui/library.svelte.ts';
	import { recentServers } from '#lib/ui/servers/recentServers.svelte.ts';
	import { displayName, errorText, splitVersionId } from '#lib/ui/home/describe.ts';
	import { logUi } from '#lib/ui/uiLog.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { nickTag } from '#lib/ui/streamer.svelte.ts';
	import { toIconPng } from './iconImage.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import { parentGate } from '#lib/ui/parentGate.svelte.ts';
	import type { KidRules } from './shortcutLaunch.svelte.ts';

	let { row, onclose }: { row: InstanceListRowDto; onclose: () => void } = $props();

	type Preset = 'block' | 'dragon' | 'pixel';
	type Join = 'none' | 'server' | 'world';
	type World = { folder: string };
	type Source = 'instance' | 'file' | Preset;
	type Icon = { kind: 'app' } | { kind: 'custom'; dataUrl: string; source: Source };

	const BLOCK = '/shortcut/grass-block.svg';
	const PIXEL = '/shortcut/pixel.png';
	const LOGO = '/logo.png';
	const DRAGON = '/shortcut/dragon.png';

	const MAX_FILE_BYTES = 20 * 1024 * 1024;
	const CURRENT = '';

	const rowTitle = $derived(displayName(row));

	let name = $state(untrack(() => displayName(row)));
	let account = $state<string>(CURRENT);
	let server = $state('');
	let join = $state<Join>('none');
	let world = $state('');
	let worlds = $state<World[]>([]);
	let icon = $state<Icon>({ kind: 'app' });
	let folder = $state<string | null>(null);
	let busy = $state(false);
	let error = $state<string | null>(null);
	let done = $state<{ path: string; name: string } | null>(null);
	let fileInput = $state<HTMLInputElement | null>(null);
	let kidOpen = $state(false);
	let kidMod = $state(false);
	let kid = $state<KidRules>({ noNetwork: false, onlyWorld: false, quiet: false, backup: false, minutes: 0 });

	const kidRules = $derived<KidRules>({
		noNetwork: kid.noNetwork && join !== 'server',
		onlyWorld: kid.onlyWorld && join === 'world',
		quiet: kid.quiet,
		backup: kid.backup && join === 'world',
		minutes: kid.minutes
	});
	const kidOn = $derived(kidRules.noNetwork || kidRules.onlyWorld || kidRules.quiet || kidRules.backup || kidRules.minutes > 0);
	const minuteOptions = $derived(
		[0, 30, 60, 90, 120, 180].map((m) => ({
			value: String(m),
			label: m === 0 ? t('kid.minutesNone') : t('kid.minutesPerDay', { m })
		}))
	);

	const current = $derived(library.account);
	const accountOptions = $derived([
		{
			value: CURRENT,
			label: t('shortcut.accountCurrent'),
			note: current ? t('shortcut.accountCurrentNote', { name: nickTag(current.name) }) : ''
		},
		...library.accounts.map((a) => ({
			value: `ms:${a.uuid}`,
			label: nickTag(a.name),
			note: a.kind === 'ely' ? 'Ely.by' : t('servers.licensed')
		})),
		...library.offlineNicks().map((n) => ({ value: `nick:${n}`, label: nickTag(n), note: t('servers.offline') }))
	]);
	const recent = $derived(recentServers.list.filter((r) => !!r.server.address).slice(0, 6));

	function quickPlayWorlds(game: string): boolean {
		const snapshot = /^(\d{2})w\d{2}[a-z]$/i.exec(game);
		if (snapshot) return Number(snapshot[1]) >= 23;
		const release = /^(\d+)\.(\d+)/.exec(game);
		if (!release) return true;
		const major = Number(release[1]);
		return major > 1 || Number(release[2]) >= 20;
	}

	const worldsSupported = $derived(quickPlayWorlds(splitVersionId(row.sourceVersionId).game));
	const joinOptions = $derived([
		{ value: 'none' as Join, label: t('shortcut.joinNone') },
		{ value: 'server' as Join, label: t('shortcut.joinServer') },
		{
			value: 'world' as Join,
			label: t('shortcut.joinWorld'),
			note: !worldsSupported ? t('shortcut.joinWorldOld') : worlds.length === 0 ? t('shortcut.joinNoWorlds') : '',
			disabled: !worldsSupported || worlds.length === 0
		}
	]);

	$effect(() => {
		if (!isTauriAvailable()) return;
		let alive = true;
		const rowId = row.rowId;
		void invoke<World[]>('instance_worlds', { rowId })
			.then((list) => {
				if (alive) worlds = list;
			})
			.catch(() => undefined);
		return () => {
			alive = false;
		};
	});

	$effect(() => {
		if (!isTauriAvailable()) return;
		let alive = true;
		const rowId = row.rowId;
		void invoke<boolean>('kid_mod_installed', { rowId })
			.then((installed) => {
				if (alive) kidMod = installed;
			})
			.catch(() => undefined);
		return () => {
			alive = false;
		};
	});

	function chooseJoin(kind: Join) {
		join = kind;
		if (kind === 'world' && !worlds.some((w) => w.folder === world)) world = worlds[0]?.folder ?? '';
	}

	async function useInstanceIcon() {
		if (!row.iconUrl) return;
		error = null;
		try {
			icon = { kind: 'custom', dataUrl: await toIconPng(row.iconUrl, true), source: 'instance' };
		} catch {
			error = t('shortcut.iconBad');
		}
	}

	let presets = $state<Record<Preset, string> | null>(null);

	$effect(() => {
		let alive = true;
		void Promise.all([toIconPng(BLOCK, false), toIconPng(DRAGON, false), toIconPng(PIXEL, false)])
			.then(([block, dragon, pixel]) => {
				if (alive) presets = { block, dragon, pixel };
			})
			.catch(() => undefined);
		return () => {
			alive = false;
		};
	});

	function choosePreset(source: Preset) {
		if (!presets) return;
		error = null;
		icon = { kind: 'custom', dataUrl: presets[source], source };
	}

	const isOn = (source: 'app' | Source) => (icon.kind === 'app' ? source === 'app' : icon.source === source);

	async function onFile(e: Event & { currentTarget: HTMLInputElement }) {
		const file = e.currentTarget.files?.[0];
		e.currentTarget.value = '';
		if (!file) return;
		error = null;
		if (file.size > MAX_FILE_BYTES) {
			error = t('shortcut.iconTooBig');
			return;
		}
		const url = URL.createObjectURL(file);
		try {
			icon = { kind: 'custom', dataUrl: await toIconPng(url, false), source: 'file' };
			logUi(`Ярлык: выбрана своя картинка (${file.type || 'без типа'}, ${Math.round(file.size / 1024)} КБ)`);
		} catch {
			error = t('shortcut.iconBad');
		} finally {
			URL.revokeObjectURL(url);
		}
	}

	async function pickFolder() {
		error = null;
		try {
			const picked = await invoke<string | null>('shortcut_pick_folder');
			if (picked) folder = picked;
		} catch (e) {
			error = errorText(e);
		}
	}

	async function create() {
		const title = name.trim();
		if (!title) {
			error = t('shortcut.needName');
			return;
		}
		busy = true;
		error = null;
		try {
			const made = await invoke<{ path: string }>('shortcut_create', {
				spec: {
					name: title,
					rowId: row.rowId,
					account: account || null,
					server: join === 'server' ? server.trim() || null : null,
					world: join === 'world' ? world || null : null,
					iconPng: icon.kind === 'custom' ? icon.dataUrl.replace(/^data:image\/png;base64,/, '') : null,
					folder,
					kid: kidOn ? kidRules : null
				}
			});
			done = { path: made.path, name: title };
			logUi(`Ярлык «${title}» для ${row.rowId} создан${kidOn ? ', детский' : ''}`);
		} catch (e) {
			error = errorText(e);
			logUi(`Ярлык не создан: ${errorText(e)}`);
		} finally {
			busy = false;
		}
	}

	function again() {
		done = null;
		name = `${rowTitle} 2`;
	}

	function focusOnMount(node: HTMLInputElement) {
		node.focus();
		node.select();
	}
</script>

<Modal title={t('shortcut.title')} {onclose} wide locked={busy}>
	{#if done}
		<div class="done">
			<PixelSays>
				{folder ? t('shortcut.doneFolder', { name: done.name, path: done.path }) : t('shortcut.done', { name: done.name })}
			</PixelSays>
		</div>
	{:else}
		<PixelSays>{t('shortcut.pixel')}</PixelSays>

		<div class="grid">
			<div class="icon">
				<div class="icon__preview" aria-hidden="true">
					<img src={icon.kind === 'custom' ? icon.dataUrl : LOGO} alt="" width="96" height="96" />
				</div>
				<div class="presets" role="radiogroup" aria-label={t('shortcut.iconPresets')}>
					<button type="button" class="preset" class:preset--on={isOn('app')} role="radio" aria-checked={isOn('app')} aria-label={t('shortcut.iconDefault')} use:tip={t('shortcut.iconDefault')} onclick={() => (icon = { kind: 'app' })}>
						<img src={LOGO} alt="" />
					</button>
					<button type="button" class="preset" class:preset--on={isOn('block')} role="radio" aria-checked={isOn('block')} aria-label={t('shortcut.iconBlock')} use:tip={t('shortcut.iconBlock')} disabled={!presets} onclick={() => choosePreset('block')}>
						<img src={presets?.block ?? BLOCK} alt="" />
					</button>
					<button type="button" class="preset" class:preset--on={isOn('dragon')} role="radio" aria-checked={isOn('dragon')} aria-label={t('shortcut.iconDragon')} use:tip={t('shortcut.iconDragon')} disabled={!presets} onclick={() => choosePreset('dragon')}>
						<img src={presets?.dragon ?? DRAGON} alt="" />
					</button>
					<button type="button" class="preset" class:preset--on={isOn('pixel')} role="radio" aria-checked={isOn('pixel')} aria-label={t('shortcut.iconPixel')} use:tip={t('shortcut.iconPixel')} disabled={!presets} onclick={() => choosePreset('pixel')}>
						<img src={PIXEL} alt="" />
					</button>
				</div>
				<input bind:this={fileInput} class="icon__file" type="file" accept="image/*" onchange={onFile} />
				<button type="button" class="ui-btn icon__btn" onclick={() => fileInput?.click()}>
					<ImagePlus size={15} /> {t('shortcut.iconUpload')}
				</button>
				{#if row.iconUrl && !(icon.kind === 'custom' && icon.source === 'instance')}
					<button type="button" class="ui-btn icon__btn" onclick={useInstanceIcon}>{t('shortcut.iconInstance')}</button>
				{/if}
				<p class="hint">{t('shortcut.iconHint')}</p>
			</div>

			<div class="fields">
				<label class="ui-label">
					{t('shortcut.name')}
					<input class="ui-input" maxlength="80" bind:value={name} use:focusOnMount />
				</label>

				<div class="ui-label">
					{t('shortcut.version')}
					<div class="fixed">{rowTitle}</div>
				</div>

				<div class="ui-label">
					{t('shortcut.account')}
					<Select value={account} label={t('shortcut.account')} options={accountOptions} onchange={(v) => (account = v)} />
				</div>

				<div class="ui-label">
					{t('shortcut.join')}
					<Select value={join} label={t('shortcut.join')} options={joinOptions} onchange={chooseJoin} />
				</div>

				{#if join === 'server'}
					<input
						class="ui-input"
						spellcheck="false"
						autocomplete="off"
						aria-label={t('shortcut.server')}
						placeholder={t('shortcut.serverPlaceholder')}
						bind:value={server}
					/>
				{:else if join === 'world'}
					<Select
						value={world}
						label={t('shortcut.joinWorld')}
						options={worlds.map((w) => ({ value: w.folder, label: w.folder }))}
						onchange={(v: string) => (world = v)}
					/>
				{/if}
				{#if join === 'server' && recent.length}
					<div class="chips">
						{#each recent as r (r.server.projectId)}
							<button
								type="button"
								class="chip"
								class:chip--on={server.trim() === r.server.address}
								onclick={() => (server = server.trim() === r.server.address ? '' : (r.server.address ?? ''))}
							>
								{r.server.name}
							</button>
						{/each}
					</div>
				{/if}

				<div class="kid">
					<button type="button" class="kid__head" aria-expanded={kidOpen} onclick={() => (kidOpen = !kidOpen)}>
						<Baby size={16} />
						<span class="kid__title">{t('kid.title')}</span>
						{#if kidOn}<span class="kid__badge">{t('kid.on')}</span>{/if}
						<span class="kid__chevron" class:kid__chevron--open={kidOpen}><ChevronDown size={16} /></span>
					</button>
					{#if kidOpen}
						<div class="kid__body">
							<Switch
								checked={kidRules.noNetwork}
								disabled={join === 'server'}
								onchange={(v) => (kid.noNetwork = v)}
								hint={join === 'server' ? t('kid.noNetworkServer') : t('kid.noNetworkHint')}
							>
								{t('kid.noNetwork')}
							</Switch>
							<Switch
								checked={kidRules.onlyWorld}
								disabled={join !== 'world'}
								onchange={(v) => (kid.onlyWorld = v)}
								hint={join === 'world' ? t('kid.onlyWorldHint') : t('kid.needWorld')}
							>
								{t('kid.onlyWorld')}
							</Switch>
							<Switch
								checked={kidRules.backup}
								disabled={join !== 'world'}
								onchange={(v) => (kid.backup = v)}
								hint={join === 'world' ? t('kid.backupHint') : t('kid.needWorld')}
							>
								{t('kid.backup')}
							</Switch>
							<Switch checked={kidRules.quiet} onchange={(v) => (kid.quiet = v)} hint={t('kid.quietHint')}>
								{t('kid.quiet')}
							</Switch>
							<div class="ui-label">
								{t('kid.minutes')}
								<Select
									value={String(kid.minutes)}
									label={t('kid.minutes')}
									options={minuteOptions}
									onchange={(v: string) => (kid.minutes = Number(v))}
								/>
							</div>
							<Switch checked={parentGate.on} onchange={(v) => void parentGate.set(v)} hint={t('kid.gate.settingHint')}>
								{t('kid.gate.setting')}
							</Switch>
							{#if kidMod && (kidRules.noNetwork || kidRules.onlyWorld || kidRules.minutes > 0)}
								<PixelSays>{t('kid.modScreens')}</PixelSays>
							{/if}
							{#if kidOn && !kidRules.quiet && !parentGate.on}
								<PixelSays>{t('kid.gateTip')}</PixelSays>
							{/if}
						</div>
					{/if}
				</div>

				<div class="ui-label">
					{t('shortcut.where')}
					<div class="where">
						<span class="where__path">
							{#if folder}<FolderOpen size={14} /> {folder}{:else}<Monitor size={14} /> {t('shortcut.desktop')}{/if}
						</span>
						<button type="button" class="ui-btn" onclick={pickFolder}>{t('shortcut.pickFolder')}</button>
						{#if folder}
							<button type="button" class="ui-btn" onclick={() => (folder = null)}>{t('shortcut.desktop')}</button>
						{/if}
					</div>
				</div>
			</div>
		</div>
	{/if}

	{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}

	{#snippet actions()}
		{#if done}
			<button type="button" class="ui-btn" onclick={again}>{t('shortcut.another')}</button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={onclose}>{t('common.close')}</button>
		{:else}
			<button type="button" class="ui-btn" disabled={busy} onclick={onclose}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" disabled={busy} onclick={create}>
				{busy ? t('shortcut.creating') : t('shortcut.create')}
			</button>
		{/if}
	{/snippet}
</Modal>

<style>
	.grid {
		display: grid;
		grid-template-columns: 150px 1fr;
		gap: 20px;
		margin-top: 14px;
	}

	.icon {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 8px;
	}

	.icon__preview {
		display: grid;
		place-items: center;
		width: 150px;
		height: 150px;
		border-radius: var(--ui-radius-lg);
		background:
			repeating-conic-gradient(color-mix(in srgb, var(--ui-text) 6%, transparent) 0 25%, transparent 0 50%) 0 0 / 16px 16px,
			var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.icon__preview img {
		width: 96px;
		height: 96px;
		object-fit: contain;
		filter: drop-shadow(0 6px 14px rgba(0, 0, 0, 0.35));
	}

	.presets {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 6px;
	}

	.preset {
		display: grid;
		place-items: center;
		aspect-ratio: 1;
		padding: 5px;
		border: 0;
		border-radius: 10px;
		background: var(--ui-field);
		box-shadow: inset 0 0 0 2px transparent;
		cursor: pointer;
		transition: box-shadow 0.15s ease;
	}

	.preset:hover {
		box-shadow: inset 0 0 0 2px color-mix(in srgb, var(--ui-accent) 40%, transparent);
	}

	.preset--on,
	.preset--on:hover {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.preset:disabled {
		cursor: default;
		opacity: 0.6;
	}

	.preset img {
		width: 100%;
		height: 100%;
		object-fit: contain;
	}

	.icon__file {
		display: none;
	}

	.icon__btn {
		justify-content: center;
	}

	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 11px;
		line-height: 1.45;
	}

	.fields {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
	}

	.fixed {
		padding: 8px 12px;
		border-radius: 10px;
		background: var(--ui-field);
		color: var(--ui-text-strong);
		font-size: 13px;
	}

	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin-top: -4px;
	}

	.chip {
		padding: 4px 10px;
		border: 0;
		border-radius: 999px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.chip:hover {
		color: var(--ui-text-strong);
	}

	.chip--on {
		background: color-mix(in srgb, var(--ui-accent) 22%, var(--ui-field));
		color: var(--ui-text-strong);
	}

	.where {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.where__path {
		display: inline-flex;
		flex: 1;
		align-items: center;
		gap: 6px;
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text);
		font-size: 13px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.done {
		padding: 6px 0;
	}

	.kid {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
	}

	.kid__head {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 0;
		border: 0;
		background: none;
		color: var(--ui-text-strong);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.kid__title {
		flex: 1;
		text-align: left;
	}

	.kid__badge {
		padding: 2px 8px;
		border-radius: 999px;
		background: color-mix(in srgb, var(--ui-accent) 22%, transparent);
		font-size: 11px;
	}

	.kid__chevron {
		display: flex;
		transition: transform 0.15s ease;
	}

	.kid__chevron--open {
		transform: rotate(180deg);
	}

	.kid__body {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
</style>
