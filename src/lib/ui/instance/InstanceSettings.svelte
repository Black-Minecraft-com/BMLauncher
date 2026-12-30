<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import {
		InstancesFacade,
		type InstanceListRowDto,
		type InstanceOverridesDto,
		type InstancePrefsDto,
		type UpdateChannelDto,
		type VersionTrackDto
	} from '#lib/packages/instances/index.ts';
	import { createHomeScreen, type BundledJavaRowDto } from '#lib/packages/home/index.ts';
	import { Coffee, Copy, Lock, LogIn, Monitor, Settings2, SquareTerminal, Trash2, Wrench } from '@lucide/svelte';
	import { BUILD_NAME_MAX } from '#lib/packages/instances/domain/emoji.ts';
	import Segments from '../Segments.svelte';
	import InstanceCopyDialog from './InstanceCopyDialog.svelte';
	import { contentUpdates } from './contentUpdates.svelte.ts';
	import PixelSays from '../PixelSays.svelte';
	import Select from '../Select.svelte';
	import Switch from '../Switch.svelte';
	import WhileGamingPicker from '../settings/WhileGamingPicker.svelte';
	import LaunchSettings from '../settings/LaunchSettings.svelte';
	import MemoryPicker from '../settings/MemoryPicker.svelte';
	import type { PackLoad } from '../settings/memory.ts';
	import type { Tweaks } from '../settings/launchTweaks.ts';
	import OverrideBlock from './OverrideBlock.svelte';
	import Modal from '../Modal.svelte';
	import InstanceIconPicker from './InstanceIconPicker.svelte';
	import { instanceSettings, type InstanceSettingsSection } from './instanceSettingsState.svelte.ts';
	import InstanceAdvanced from './InstanceAdvanced.svelte';
	import SandboxChoice from './SandboxChoice.svelte';
	import { displayName, errorText, splitVersionId } from '../home/describe';
	import { library } from '../library.svelte';
	import { deleteWait } from '../deleteWait.ts';
	import { nickTag } from '../streamer.svelte';
	import ConfirmDelete from '../ConfirmDelete.svelte';
	import { page } from '$app/state';
	import { navigateApp } from '#lib/navigateApp.ts';
	import { untrack } from 'svelte';

	type Mode = 'fixed' | VersionTrackDto;
	type Section = InstanceSettingsSection;
	type World = { folder: string };

	const CURRENT = '';
	const OTHER = '__other__';
	const AUTO = '__auto__';

	let { row, onclose }: { row: InstanceListRowDto; onclose: () => void } = $props();

	const instances = new InstancesFacade();
	const screen = createHomeScreen();

	let prefs = $state<InstancePrefsDto | null>(null);
	let global = $state<Tweaks | null>(null);
	let javas = $state<BundledJavaRowDto[]>([]);
	let worlds = $state<World[]>([]);
	let error = $state<string | null>(null);
	let saving = $state(false);
	const section = $derived<Section>(instanceSettings.section);
	let deleteOpen = $state(false);
	let keptShown = $state(false);
	let copyOpen = $state(false);
	let renaming = $state(false);
	let nameText = $state(untrack(() => displayName(row)));

	const channel = $derived<UpdateChannelDto>(prefs?.updateChannel ?? 'release');
	const channelItems = $derived<{ id: UpdateChannelDto; label: string }[]>([
		{ id: 'release', label: t('instance.channel.release') },
		{ id: 'beta', label: t('instance.channel.beta') },
		{ id: 'alpha', label: t('instance.channel.alpha') }
	]);

	async function setChannel(next: UpdateChannelDto) {
		if (next === channel) return;
		await persist(() => instances.setUpdateChannel(row.rowId, next));
		void contentUpdates(row.rowId).check(true);
	}

	async function saveName() {
		const name = nameText.trim();
		if (row.locked) return void (nameText = displayName(row));
		if (renaming || name === displayName(row)) return void (nameText = displayName(row));
		if (!name) {
			error = t('instances.error.emptyName');
			nameText = displayName(row);
			return;
		}
		renaming = true;
		error = null;
		try {
			await instances.rename(row.rowId, name);
			await library.refresh();
		} catch (e) {
			error = errorText(e);
			nameText = displayName(row);
		} finally {
			renaming = false;
		}
	}

	const game = $derived(splitVersionId(row.sourceVersionId).game);
	let modCount = $state(0);
	let packLoad = $state<PackLoad | null>(null);

	$effect(() => {
		const rowId = row.rowId;
		packLoad = null;
		if (section !== 'java' || !isTauriAvailable()) return;
		void invoke<PackLoad>('instance_pack_load', { rowId })
			.then((load) => {
				if (rowId === row.rowId) packLoad = load;
			})
			.catch(() => {});
	});

	$effect(() => {
		const rowId = row.rowId;
		modCount = 0;
		if (section !== 'java' || !splitVersionId(row.sourceVersionId).loader || !isTauriAvailable()) return;
		void invoke<{ enabled: boolean }[]>('instance_mods', { rowId })
			.then((list) => {
				if (rowId === row.rowId) modCount = list.filter((m) => m.enabled).length;
			})
			.catch(() => {});
	});

	function askDelete() {
		if (row.locked) return;
		if (row.isFavorite) keptShown = true;
		else if (!row.deletable) error = t('err.versionInUse');
		else deleteOpen = true;
	}

	async function deleteBuild() {
		try {
			await instances.deleteRow(row.rowId);
			onclose();
			await library.refresh();
			if (page.url.pathname.startsWith('/instances/browse')) void navigateApp('/instances');
		} catch (e) {
			error = errorText(e);
		}
	}

	const sections: { id: Section; label: string; icon: typeof Monitor }[] = [
		{ id: 'general', label: 'instance.settings.tab.general', icon: Settings2 },
		{ id: 'window', label: 'instance.settings.tab.window', icon: Monitor },
		{ id: 'java', label: 'instance.settings.tab.java', icon: Coffee },
		{ id: 'args', label: 'instance.settings.tab.args', icon: SquareTerminal },
		{ id: 'account', label: 'instance.settings.tab.account', icon: LogIn },
		{ id: 'advanced', label: 'instance.settings.tab.advanced', icon: Wrench }
	];

	const trackable = $derived(row.kind === 'copy' && !splitVersionId(row.sourceVersionId).loader);
	const mode = $derived<Mode>(prefs?.track ?? 'fixed');
	const discordOff = $derived(!!library.home?.discordRichPresenceDisabled);
	const o = $derived<InstanceOverridesDto>(prefs?.overrides ?? {});
	const home = $derived(library.home);

	const effective = $derived<Tweaks | null>(
		global
			? {
					...global,
					...(o.window ? { fullscreen: o.window.fullscreen, width: o.window.width, height: o.window.height } : {}),
					...(o.java ? { gc: o.java.gc, prealloc: o.java.prealloc, utf8: o.java.utf8 } : {}),
					...(o.args ?? {})
				}
			: null
	);

	const accountOptions = $derived([
		{
			value: CURRENT,
			label: t('instance.settings.accountCurrent'),
			note: library.account ? t('shortcut.accountCurrentNote', { name: nickTag(library.account.name) }) : ''
		},
		...library.accounts.map((a) => ({ value: `ms:${a.uuid}`, label: nickTag(a.name), note: a.kind === 'ely' ? 'Ely.by' : t('servers.licensed') })),
		...library.offlineNicks().map((n) => ({ value: `nick:${n}`, label: nickTag(n), note: t('servers.offline') }))
	]);

	const javaPath = $derived(prefs?.javaPath ?? (prefs?.javaAuto ? AUTO : ''));
	const javaOptions = $derived([
		{ value: '', label: t('settings.java.inherit'), note: home?.useCustomJava && home.customJavaExecutable ? home.customJavaExecutable : t('instance.settings.javaAuto') },
		{ value: AUTO, label: t('instance.settings.javaAuto'), note: t('instance.settings.javaAutoNote') },
		...javas.map((j) => ({ value: j.javaExecutable, label: `Java ${j.major}`, note: j.version ?? j.vendor })),
		...(javaPath && javaPath !== AUTO && !javas.some((j) => j.javaExecutable === javaPath) ? [{ value: javaPath, label: javaPath }] : []),
		{ value: OTHER, label: t('instance.settings.javaOther') }
	]);

	const joinKind = $derived(o.join?.kind ?? 'none');

	let joinServer = $state('');
	let joinTimer: ReturnType<typeof setTimeout> | undefined;

	async function load() {
		error = null;
		try {
			prefs = await instances.prefs(row.rowId);
			joinServer = prefs.overrides?.join?.kind === 'server' ? prefs.overrides.join.value : '';
		} catch (e) {
			prefs = { discordHidden: false };
			error = errorText(e);
		}
	}

	async function loadExtras() {
		if (!isTauriAvailable()) return;
		const [g, j, w] = await Promise.all([
			invoke<Tweaks>('launch_tweaks_get').catch(() => null),
			screen.listBundledJava().catch(() => [] as BundledJavaRowDto[]),
			invoke<World[]>('instance_worlds', { rowId: row.rowId }).catch(() => [] as World[])
		]);
		global = g;
		javas = j;
		worlds = w;
	}

	async function persist(task: () => Promise<unknown>) {
		if (saving) return;
		saving = true;
		error = null;
		try {
			await task();
		} catch (e) {
			error = errorText(e);
		} finally {
			saving = false;
		}
		await load();
	}

	async function override(patch: Partial<InstanceOverridesDto>) {
		if (!prefs) return;
		const next = { ...o, ...patch };
		prefs = { ...prefs, overrides: next };
		error = null;
		try {
			prefs = await instances.setOverrides(row.rowId, $state.snapshot(next) as InstanceOverridesDto);
		} catch (e) {
			error = errorText(e);
		}
	}

	function setWindowOn(on: boolean) {
		const g = global;
		void override({
			window: on && g
				? {
						fullscreen: g.fullscreen,
						width: g.width,
						height: g.height,
						whileGaming: home?.whileGaming ?? 'tray',
						quitWhenGameClosed: !!home?.quitWhenGameClosed
					}
				: null
		});
	}

	function saveWindowTweaks(tw: Tweaks) {
		if (!o.window) return;
		void override({ window: { ...o.window, fullscreen: tw.fullscreen, width: tw.width, height: tw.height } });
	}

	function setJavaOn(on: boolean) {
		const g = global;
		void override({ java: on && g ? { memoryMb: home?.memoryMb ?? null, gc: g.gc, prealloc: g.prealloc, utf8: g.utf8 } : null });
	}

	function saveJavaTweaks(tw: Tweaks) {
		if (!o.java) return;
		void override({ java: { ...o.java, gc: tw.gc, prealloc: tw.prealloc, utf8: tw.utf8 } });
	}

	function setArgsOn(on: boolean) {
		const g = global;
		void override({ args: on && g ? { customEnabled: g.customEnabled, jvmArgs: g.jvmArgs, gameArgs: g.gameArgs } : null });
	}

	function saveArgsTweaks(tw: Tweaks) {
		if (!o.args) return;
		void override({ args: { customEnabled: tw.customEnabled, jvmArgs: tw.jvmArgs, gameArgs: tw.gameArgs } });
	}

	async function pickJava(value: string) {
		if (value === OTHER) {
			const picked = await instances.pickFile(t('instance.settings.javaPickTitle')).catch(() => null);
			if (!picked) return;
			value = picked;
		}
		void persist(() => instances.setJava(row.rowId, value === AUTO ? null : value || null, value === AUTO));
	}

	function setJoinKind(kind: string) {
		if (kind === 'none') return void override({ join: null });
		if (kind === 'server') return void override({ join: { kind: 'server', value: joinServer.trim() } });
		void override({ join: { kind: 'world', value: worlds[0]?.folder ?? '' } });
	}

	function typeServer(value: string) {
		joinServer = value;
		clearTimeout(joinTimer);
		joinTimer = setTimeout(() => void override({ join: { kind: 'server', value: value.trim() } }), 500);
	}

	function setDiscord(show: boolean) {
		void persist(() => instances.setDiscordHidden(row.rowId, !show));
	}

	function setMode(next: Mode) {
		if (next === mode) return;
		void persist(() => instances.setTrack(row.rowId, next === 'fixed' ? null : next));
	}

	$effect(() => {
		void row.rowId;
		void load();
		void loadExtras();
		return () => clearTimeout(joinTimer);
	});
</script>

<Modal title={t('instance.settings.dialogTitle', { name: displayName(row) })} {onclose} huge>
	<div class="page">
		<div class="bar">
			<nav class="tabs" aria-label={t('instance.settings.sections')}>
				{#each sections as s (s.id)}
					{@const Icon = s.icon}
					<button type="button" class="tab" class:tab--active={section === s.id} onclick={() => (instanceSettings.section = s.id)}>
						<Icon size={14} />
						{t(s.label)}
					</button>
				{/each}
			</nav>
		</div>

		{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}

		<div class="scroll">
			<div class="settings">
				{#if prefs}
					{#if section === 'general'}
						<section class="identity">
							<InstanceIconPicker
								iconUrl={row.iconUrl}
								hasCustom={row.customIcon != null}
								locked={row.locked}
								save={async (png) => {
									await instances.setInstanceIcon(row.rowId, png);
									await library.refresh();
								}}
							>
								{#snippet head()}
									<label class="identity__name">
										<span class="identity__label">{t('instances.name')}</span>
										<input
											class="ui-input identity__input"
											maxlength={BUILD_NAME_MAX}
											disabled={renaming || row.locked}
											bind:value={nameText}
											onblur={() => void saveName()}
											onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()}
										/>
									</label>
									{#if row.locked}
										<p class="identity__lock" role="status"><Lock size={13} /> {t('instance.lock.identityLocked')}</p>
									{/if}
								{/snippet}
							</InstanceIconPicker>
						</section>

						<section class="group">
							<h2 class="group__title">{t('instances.makeCopy')}</h2>
							<p class="muted">{t('instance.copy.groupHint')}</p>
							<button type="button" class="ui-btn action" onclick={() => (copyOpen = true)}>
								<Copy size={15} /> {t('instances.makeCopy')}
							</button>
						</section>

						<section class="group">
							<h2 class="group__title">{t('instance.channel.title')}</h2>
							<div class="field">
								<Segments items={channelItems} value={channel} label={t('instance.channel.title')} onpick={setChannel} />
							</div>
							<p class="muted">{t(`instance.channel.${channel}Hint`)}</p>
						</section>

						<section class="group">
							<h2 class="group__title">{t('instance.settings.discordTitle')}</h2>
							<Switch
								checked={!prefs.discordHidden}
								disabled={saving}
								onchange={setDiscord}
								hint={discordOff ? t('instance.settings.discordGlobalOff') : t('instance.settings.discordHint')}
							>
								{t('instance.settings.discordShow')}
							</Switch>
						</section>

						<section class="group">
							<h2 class="group__title">{t('instance.settings.timeTitle')}</h2>
							<Switch checked={!o.playTimeOff} onchange={(v) => void override({ playTimeOff: !v })} hint={t('instance.settings.timeHint')}>
								{t('instance.settings.timeCount')}
							</Switch>
						</section>

						{#if trackable}
							<section class="group">
								<h2 class="group__title">{t('instance.settings.versionTitle')}</h2>
								<div class="field">
									<Select
										value={mode}
										label={t('instances.mode')}
										disabled={saving}
										options={[
											{ value: 'fixed', label: t('instances.mode.fixed') },
											{ value: 'release', label: t('instances.mode.release') },
											{ value: 'snapshot', label: t('instances.mode.snapshot') }
										]}
										onchange={(v: Mode) => setMode(v)}
									/>
								</div>
								<div class="note">
									<PixelSays>
										{mode === 'snapshot'
											? t('instances.mode.snapshotHint')
											: mode === 'release'
												? t('instances.mode.releaseHint')
												: t('instance.settings.fixedHint')}
									</PixelSays>
								</div>
							</section>
						{/if}

						<section class="group danger">
							<h2 class="group__title">{t('instance.delete.title')}</h2>
							<p class="muted">{t('instance.delete.hint')}</p>
							<button type="button" class="ui-btn action" class:ui-btn--danger={!row.isFavorite && !row.locked} disabled={row.locked} onclick={askDelete}>
								{#if row.isFavorite || row.locked}<Lock size={15} />{:else}<Trash2 size={15} />{/if}
								{t('instance.delete.title')}
							</button>
							{#if row.locked}<p class="muted" role="status">{t('instance.lock.deleteLocked')}</p>{/if}
							{#if keptShown && row.isFavorite}<p class="muted" role="status">{t('err.favoriteIsKept')}</p>{/if}
						</section>
					{:else if section === 'window'}
						<div class="intro"><PixelSays>{t('instance.settings.windowPixel')}</PixelSays></div>
						<OverrideBlock title={t('instance.settings.windowTitle')} on={!!o.window} disabled={!global} onchange={setWindowOn}>
							{#if effective}
								<LaunchSettings part="window" value={effective} disabled={!o.window} onsave={saveWindowTweaks} />
							{/if}
							<WhileGamingPicker
								value={o.window?.whileGaming ?? (o.window?.hideWhileGaming ? 'tray' : (home?.whileGaming ?? 'tray'))}
								disabled={!o.window}
								onchange={(v) => o.window && void override({ window: { ...o.window, whileGaming: v } })}
							/>
							<Switch
								checked={o.window ? o.window.quitWhenGameClosed : !!home?.quitWhenGameClosed}
								disabled={!o.window}
								onchange={(v) => o.window && void override({ window: { ...o.window, quitWhenGameClosed: v } })}
								hint={t('settings.window.quitWithGameHint')}
							>
								{t('settings.window.quitWithGame')}
							</Switch>
						</OverrideBlock>
					{:else if section === 'java'}
						<section class="group">
							<h2 class="group__title">{t('instance.settings.javaTitle')}</h2>
							<div class="field field--wide">
								<Select value={javaPath} label={t('instance.settings.javaLabel')} disabled={saving} options={javaOptions} onchange={pickJava} />
							</div>
							<p class="muted">{t('instance.settings.javaHint')}</p>
						</section>
						<OverrideBlock title={t('instance.settings.memoryTitle')} on={!!o.java} disabled={!global} onchange={setJavaOn}>
							<MemoryPicker
								value={o.java ? o.java.memoryMb : home?.memoryMb}
								disabled={!o.java}
								{game}
								mods={modCount}
								packs={packLoad}
								onchange={(mb) => o.java && void override({ java: { ...o.java, memoryMb: mb } })}
							/>
							{#if effective}
								<LaunchSettings part="java" value={effective} disabled={!o.java} onsave={saveJavaTweaks} />
							{/if}
						</OverrideBlock>
					{:else if section === 'args'}
						<OverrideBlock title={t('instance.settings.argsTitle')} on={!!o.args} disabled={!global} onchange={setArgsOn}>
							{#if effective}
								<LaunchSettings part="args" value={effective} disabled={!o.args} onsave={saveArgsTweaks} />
							{/if}
						</OverrideBlock>
					{:else if section === 'account'}
						<section class="group">
							<h2 class="group__title">{t('instance.settings.accountTitle')}</h2>
							<div class="field">
								<Select
									value={o.account ?? CURRENT}
									label={t('instance.settings.accountTitle')}
									options={accountOptions}
									onchange={(v: string) => void override({ account: v || null })}
								/>
							</div>
							<p class="muted">{t('instance.settings.accountHint')}</p>
							{#if o.account && home?.instanceAccounts === false}
								<p class="muted">{t('instance.settings.accountIgnored')}</p>
							{/if}
						</section>

						<section class="group">
							<h2 class="group__title">{t('instance.settings.joinTitle')}</h2>
							<div class="field">
								<Select
									value={joinKind}
									label={t('instance.settings.joinTitle')}
									options={[
										{ value: 'none', label: t('instance.settings.joinNone') },
										{ value: 'server', label: t('instance.settings.joinServer') },
										{ value: 'world', label: t('instance.settings.joinWorld'), disabled: worlds.length === 0 }
									]}
									onchange={setJoinKind}
								/>
							</div>
							{#if joinKind === 'server'}
								<input
									class="ui-input join"
									spellcheck="false"
									placeholder="mc.example.net"
									aria-label={t('instance.settings.joinServerLabel')}
									value={joinServer}
									oninput={(e) => typeServer(e.currentTarget.value)}
								/>
							{:else if joinKind === 'world'}
								<div class="field">
									<Select
										value={o.join?.value ?? ''}
										label={t('instance.settings.joinWorld')}
										options={worlds.map((w) => ({ value: w.folder, label: w.folder }))}
										onchange={(v: string) => void override({ join: { kind: 'world', value: v } })}
									/>
								</div>
								<p class="muted">{t('instance.settings.joinWorldHint')}</p>
							{/if}
							<div class="note"><PixelSays>{t('instance.settings.joinPixel')}</PixelSays></div>
						</section>
					{:else}
						<SandboxChoice rowId={row.rowId} />
						<InstanceAdvanced overrides={o} onoverride={override} />
					{/if}
				{/if}
			</div>
		</div>
	</div>
</Modal>

{#if copyOpen}
	<InstanceCopyDialog {row} onclose={() => (copyOpen = false)} />
{/if}

{#if deleteOpen}
	<ConfirmDelete
		above
		title={t('instances.deleteTitle')}
		text={t('instances.deleteText', { name: displayName(row) })}
		delay={deleteWait()}
		onconfirm={() => void deleteBuild()}
		onclose={() => (deleteOpen = false)}
	/>
{/if}

<style>
	.page {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
	}

	.bar {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 12px;
	}

	.tabs {
		display: flex;
		flex: 1;
		flex-wrap: wrap;
		gap: 4px;
		min-width: 0;
	}

	.tab {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 6px 12px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.tab:hover {
		color: var(--ui-text-strong);
	}

	.tab--active,
	.tab--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
	}

	.scroll {
		flex: 1;
		min-height: 0;
		margin: -6px 0 0 -8px;
		overflow-y: auto;
		padding: 6px 8px 8px 8px;
	}

	.settings {
		display: flex;
		flex-direction: column;
		gap: 10px;
		max-width: 688px;
	}

	.group {
		padding: 6px 0 14px;
	}

	.identity {
		margin-bottom: 6px;
		padding: 16px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
	}

	.identity__name {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.identity__label {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.identity__lock {
		display: flex;
		align-items: center;
		gap: 6px;
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.identity__input {
		width: 100%;
		color: var(--ui-text-strong);
		font-size: 18px;
		font-weight: 700;
	}

	.action {
		margin-top: 10px;
	}

	.danger {
		margin-top: 8px;
		padding-top: 16px;
		border-top: 1px solid var(--ui-border, rgb(127 127 127 / 0.18));
	}

	.group__title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.field {
		margin-top: 8px;
		max-width: 360px;
	}

	.field--wide {
		max-width: 520px;
	}

	.join {
		width: 100%;
		max-width: 360px;
		margin-top: 8px;
	}

	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.note,
	.intro {
		margin-top: 12px;
	}

	.intro {
		margin: 0 0 4px;
	}
</style>
