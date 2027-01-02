<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { page } from '$app/state';
	import { fly } from 'svelte/transition';
	import { flip } from 'svelte/animate';
	import { Check, ChevronDown, EyeOff, FolderOpen, PanelLeftClose, PanelLeftOpen, Play, Plus, Settings, Shirt, Users } from '@lucide/svelte';
	import SkinHead from '#lib/skins/SkinHead.svelte';
	import AccountHead from '#lib/skins/AccountHead.svelte';
	import SkinStage from '#lib/skins/SkinStage.svelte';
	import BuddyCard from '#lib/skins/BuddyCard.svelte';
	import DrawFile from '#lib/skins/draw/DrawFile.svelte';
	import { drawing } from '#lib/skins/draw/drawing.svelte.ts';
	import { fresh } from '#lib/skins/cosmetics/fresh.svelte.ts';
	import { warmShots } from '#lib/skins/cosmetics/shots.ts';
	import { wardrobe } from '#lib/skins/cosmetics/wardrobe.svelte.ts';
	import { currentSkin, skinUrlForNick } from '#lib/skins/current.svelte.ts';
	import { pseudo } from '#lib/skins/pseudo/pseudo.svelte.ts';
	import { appHref, navigateApp } from '#lib/navigateApp.ts';
	import { NAV_ITEMS } from './nav';
	import { library, type AccountChoice } from './library.svelte';
	import { hiddenAccounts } from './accounts/hiddenAccounts.svelte.ts';
	import MusicCard from './MusicCard.svelte';
	import MyMusicDialog from './MyMusicDialog.svelte';
	import MusicButton from './MusicButton.svelte';
	import { tip } from './tooltip';
	import { openFolder } from './folders';
	import { openSettings, settingsDialog } from './settingsState.svelte';
	import { createDialog } from './create/createDialog.svelte.ts';
	import { nickTag, streamer } from './streamer.svelte';
	import { navOrder } from './navOrder.svelte';
	import { DragOrder } from './dragOrder.svelte.ts';
	import { setAccountOrder } from './accounts/accountOrder.svelte.ts';
	import { accAvatar } from './accAvatar.svelte';
	import { settingsNews } from './settings/SettingsNews.svelte.ts';
	import { sidebarFigure } from '#lib/ui/sidebarFigure.svelte.ts';
	import { quickButton, quickLauncher, quickPlay, quickRow } from './quickPlay.svelte';
	import { sidebarFold, setSidebarFolded } from './sidebarFold.svelte';
	import SidebarEdge from './SidebarEdge.svelte';
	import type { SidebarPull } from './sidebarPull.ts';
	import { displayName } from './home/describe';
	import CrateButton from './downloads/CrateButton.svelte';
	import AccountMark from './accounts/AccountMark.svelte';
	import { activeWork, launchingNow } from '#lib/stores/activeWork.ts';

	let open = $state(false);
	let root = $state<HTMLElement | null>(null);
	let menuAt = $state({ top: 0, left: 0 });

	function place() {
		const r = root?.getBoundingClientRect();
		if (r) menuAt = { top: r.bottom + 6, left: r.left };
	}

	$effect(() => {
		if (!open) return;
		place();
		addEventListener('resize', place);
		return () => removeEventListener('resize', place);
	});
	let buddyBox = $state<HTMLElement | null>(null);
	let cardOpen = $state(false);
	let cardTimer: ReturnType<typeof setTimeout> | undefined;

	const account = $derived(library.account);
	const isMine = (p: AccountChoice) => (p.uuid ? account?.uuid === p.uuid : account?.kind === 'offline' && account.name === p.name);
	const people = $derived(library.people());
	const peopleDrag = new DragOrder(() => people.map((p) => p.key), setAccountOrder);
	const currentRow = $derived(page.url.pathname === '/' ? page.url.searchParams.get('row') : null);
	const playRow = $derived(quickButton.hidden || page.url.pathname === '/' || !library.account ? null : quickRow());
	const playBusy = $derived(quickLauncher.busy || launchingNow($activeWork));
	const NARROW_WINDOW = 900;
	let windowWidth = $state(1200);
	const tightWindow = $derived(windowWidth <= NARROW_WINDOW);
	let pull = $state.raw<SidebarPull | null>(null);
	const named = (text: string) => ({ text: narrow && !pull ? text : '', side: 'right' as const });
	const narrow = $derived(tightWindow || (pull?.narrow ?? sidebarFold.folded));
	const FIGURE_NEEDS = 150;
	let room = $state(FIGURE_NEEDS);
	const tightRoom = $derived(sidebarFigure.hidden || room < FIGURE_NEEDS);
	const onSkins = $derived(page.url.pathname.startsWith('/skins'));
	const figure = $derived(!onSkins && !!currentSkin.url && !narrow && !tightRoom);
	const mainItems = $derived([
		...NAV_ITEMS.filter((i) => i.href === '/'),
		...navOrder.list.filter((href) => !navOrder.hidden.includes(href)).flatMap((href) => NAV_ITEMS.filter((i) => i.href === href))
	]);

	function cardEnter() {
		clearTimeout(cardTimer);
		cardTimer = setTimeout(() => (cardOpen = true), 260);
	}

	function cardLeave() {
		clearTimeout(cardTimer);
		cardTimer = setTimeout(() => (cardOpen = false), 320);
	}

	let musicAt = $state<HTMLElement | null>(null);
	let musicTimer: ReturnType<typeof setTimeout> | undefined;
	let myMusic = $state(false);

	async function musicEnter(at: HTMLElement, immediate = false) {
		clearTimeout(musicTimer);
		if (immediate) {
			musicAt = at;
			await tick();
			const panel = document.querySelector<HTMLElement>('[data-music-panel]');
			const first = panel?.querySelector<HTMLElement>('[role="slider"]') ?? panel?.querySelector<HTMLElement>('[role="switch"]');
			first?.focus({ preventScroll: true });
			return;
		}
		musicTimer = setTimeout(() => (musicAt = at), 220);
	}

	function musicLeave() {
		clearTimeout(musicTimer);
		musicTimer = setTimeout(() => (musicAt = null), 320);
	}

	let rawLoaded = $state(false);

	function whenLoaded(img: HTMLImageElement) {
		rawLoaded = false;
		const done = () => (rawLoaded = true);
		if (img.complete && img.naturalWidth > 0) done();
		img.addEventListener('load', done);
		return { destroy: () => img.removeEventListener('load', done) };
	}

	function onPointer(e: PointerEvent) {
		if (open && root && !root.contains(e.target as Node)) open = false;
	}

	async function pick(choice: { uuid: string } | { nick: string }) {
		open = false;
		await library.chooseAccount(choice);
	}

	$effect(() => {
		library.start();
	});

	$effect(() => {
		fresh.init(wardrobe.items);
	});

	$effect(() => () => clearTimeout(cardTimer));

	let warmed = '';

	$effect(() => {
		const items = wardrobe.items;
		const url = currentSkin.url;
		const variant = currentSkin.variant;
		if (!items.length || !url) return;
		const key = `${variant}|${url.length}|${url.slice(-40)}`;
		if (key === warmed) return;
		const timer = setTimeout(() => {
			warmed = key;
			void warmShots(url, variant, items);
		}, 6000);
		return () => clearTimeout(timer);
	});

	$effect(() => {
		const acc = library.account;
		if (!library.ready) return;
		untrack(() => {
			currentSkin.sync(acc);
			void pseudo.follow(acc);
			void wardrobe.follow(acc);
		});
	});
</script>

<svelte:window onpointerdown={onPointer} bind:innerWidth={windowWidth} />

{#snippet skinButton()}
	<button
		type="button"
		class="nav__item skinbtn"
		class:nav__item--active={onSkins}
		aria-label={t('skins.editMine')}
		use:tip={named(t('skins.editMine'))}
		onclick={() => navigateApp('/skins')}
	>
		<span class="skinbtn__face">
			<SkinHead url={currentSkin.url} size={22} radius={5} />
			<span class="skinbtn__shirt"><Shirt size={10} strokeWidth={2.6} /></span>
		</span>
		<span class="nav__label">{t('skins.edit')}</span>
	</button>
{/snippet}

<nav class="side" class:side--narrow={narrow} class:side--pulled={!!pull} style:width={pull ? `${pull.width}px` : null} aria-label={t('nav.sections')}>
	<div class="acc" class:acc--noface={accAvatar.hidden} bind:this={root}>
		<button type="button" class="acc__card" aria-haspopup="menu" aria-expanded={open} use:tip={named(open ? '' : (account ? nickTag(account.name) : t('account.notSignedIn')))} onclick={() => (open = !open)}>
			<span class="acc__face">
				{#if account?.kind === 'microsoft' && account.uuid}
					<AccountHead account={{ uuid: account.uuid, name: account.name, kind: 'microsoft' }} current size={36} radius={8} />
				{:else}
					<SkinHead url={currentSkin.url} size={36} radius={8} />
				{/if}
			</span>
			<span class="acc__who">
				<span class="acc__name" class:nick={!!account}>{account ? hiddenAccounts.shown(account.name) : t('account.notSignedIn')}</span>
				<span class="acc__kind">
					{#if streamer.on}<span class="acc__streamer" use:tip={{ text: t('settings.streamer.title'), side: 'bottom' }}><EyeOff size={12} /></span>{/if}
					{#if account}<span class="acc__mark"><AccountMark kind={account.kind} silent /></span>{/if}
					{account ? (account.kind === 'microsoft' ? t('accounts.kind.licensed') : account.kind === 'ely' ? 'Ely.by' : t('accounts.kind.offline')) : t('account.signInMs')}
				</span>
			</span>
			<ChevronDown size={16} class={open ? 'acc__chev acc__chev--open' : 'acc__chev'} />
		</button>
		{#if open}
			<div class="acc__menu" class:acc__menu--dragging={!!peopleDrag.held} role="menu" style:top="{menuAt.top}px" style:left="{menuAt.left}px" transition:fly={{ y: -4, duration: 140 }}>
				{#each people as a (a.key)}
					{@const mine = isMine(a)}
					<button
						type="button"
						class="acc__item"
						class:acc__item--held={peopleDrag.held === a.key}
						use:peopleDrag.row={a.key}
						animate:flip={{ duration: 180 }}
						onclick={() => pick(a.uuid ? { uuid: a.uuid } : { nick: a.name })}
					>
						{#if !accAvatar.hidden}
							{#if a.kind !== 'offline' && a.uuid}
								<AccountHead account={{ uuid: a.uuid, name: a.name, kind: a.kind }} current={mine} size={22} radius={5} />
							{:else}
								<SkinHead url={skinUrlForNick(a.name)} size={22} radius={5} />
							{/if}
						{/if}
						<span class="acc__nick nick">{hiddenAccounts.shown(a.name)}</span>
						<AccountMark kind={a.kind} />
						<span class="acc__tick">{#if mine}<Check size={14} />{/if}</span>
					</button>
				{/each}
				<div class="acc__sep"></div>
				<button
					type="button"
					class="acc__item"
					onclick={() => {
						open = false;
						void navigateApp('/accounts');
					}}
				>
					<Users size={15} /> {t('account.manage')}
				</button>
			</div>
		{/if}
	</div>

	<ul class="nav">
		{#each mainItems as item (item.href)}
			{@const active = item.match(page.url.pathname) && !(item.href === '/' && currentRow)}
			<li class="nav__row" animate:flip={{ duration: 220 }}>
				<a
					class="nav__item"
					class:nav__item--active={active}
					href={appHref(item.href)}
					aria-current={active ? 'page' : undefined}
					aria-label={t(item.label)}
					use:tip={named(t(item.label))}
				>
					<item.icon size={19} strokeWidth={1.8} />
					<span class="nav__label">{t(item.label)}</span>
				</a>
				{#if item.href === '/' && playRow}
					<button
						type="button"
						class="nav__play"
						class:nav__play--busy={playBusy}
						disabled={playBusy}
						aria-label={t('nav.quickPlay', { name: displayName(playRow) })}
						use:tip={{ text: t('nav.quickPlay', { name: displayName(playRow) }), side: 'right' }}
						onclick={() => void quickPlay()}
					>
						<Play size={13} strokeWidth={2.6} fill="currentColor" />
					</button>
				{/if}
			</li>
		{/each}
		<li>
			<button
				type="button"
				class="nav__item"
				aria-label={t('instances.new')}
				use:tip={named(t('instances.new'))}
				onclick={() => {
					createDialog.show();
				}}
			>
				<Plus size={19} strokeWidth={1.8} />
				<span class="nav__label">{t('instances.new')}</span>
			</button>
		</li>
	</ul>

	{#if narrow && currentSkin.url}{@render skinButton()}{/if}

	{#if onSkins}
		<section class="skinfile">
			<div class="skinfile__head">
				<span>{t('panel.skinFile')}</span>
				<button type="button" class="skinfile__folder" aria-label={t('folders.skins')} use:tip={{ text: t('folders.skins'), side: 'top' }} onclick={() => openFolder.skins().catch(() => undefined)}>
					<FolderOpen size={16} />
				</button>
			</div>
			{#if drawing.open}
				<DrawFile />
			{:else}
				{#key currentSkin.url}
					<div class="skinfile__raw" class:skinfile__raw--loading={!rawLoaded}>
						{#if currentSkin.url}
							<img src={currentSkin.url} alt="" draggable="false" use:whenLoaded />
						{:else}
							<span class="skinfile__blank"></span>
						{/if}
					</div>
				{/key}
			{/if}
		</section>
	{:else if currentSkin.url && !narrow}
		<div class="room" bind:clientHeight={room}>
			{#if figure}<MusicButton onenter={musicEnter} onleave={musicLeave} />{/if}
			<div class="buddyhost" class:buddyhost--tight={tightRoom} role="presentation" bind:this={buddyBox} onpointerenter={cardEnter} onpointerleave={cardLeave} onfocusin={cardEnter} onfocusout={cardLeave}>
				{#if tightRoom}
					{@render skinButton()}
				{:else}
					<div class="buddy" role="link" tabindex="0" aria-label={t('skins.editMine')} onkeydown={(e) => e.key === 'Enter' && navigateApp('/skins')}>
						<SkinStage skin={currentSkin.url} variant={currentSkin.variant} cape={wardrobe.drape ?? currentSkin.cape} outfit={wardrobe.visible} calm snug roams ontap={() => navigateApp('/skins')} />
					</div>
				{/if}
				{#if cardOpen && buddyBox}
					<BuddyCard anchor={buddyBox} url={currentSkin.url} variant={currentSkin.variant} onclose={() => (cardOpen = false)} />
				{/if}
			</div>
		</div>
	{:else}
		<div class="buddy"></div>
	{/if}

	<div class="nav nav--bottom">
		{#if !figure}<MusicButton row {narrow} onenter={musicEnter} onleave={musicLeave} />{/if}
		<CrateButton {narrow} />
		<button
			type="button"
			class="nav__item"
			class:nav__item--active={settingsDialog.open}
			data-pad-settings
			class:has-news={settingsNews.any}
			aria-label={t('nav.settings')}
			use:tip={named(t('nav.settings'))}
			onclick={() => openSettings()}
		>
			<Settings size={19} strokeWidth={1.8} />
			<span class="nav__label">{t('nav.settings')}</span>
		</button>
		{#if !tightWindow}
			<button
				type="button"
				class="nav__item"
				aria-label={t(narrow ? 'nav.unfold' : 'nav.fold')}
				use:tip={named(t('nav.unfold'))}
				onclick={() => setSidebarFolded(!sidebarFold.folded)}
			>
				{#if narrow}<PanelLeftOpen size={19} strokeWidth={1.8} />{:else}<PanelLeftClose size={19} strokeWidth={1.8} />{/if}
				<span class="nav__label">{t(narrow ? 'nav.unfold' : 'nav.fold')}</span>
			</button>
		{/if}
	</div>
</nav>
{#if musicAt}
	{@const at = musicAt}
	<MusicCard
		anchor={at}
		onclose={() => {
			clearTimeout(musicTimer);
			musicAt = null;
			at.focus({ preventScroll: true });
		}}
		onenter={() => musicEnter(at)}
		onleave={musicLeave}
		onmine={() => {
			clearTimeout(musicTimer);
			musicAt = null;
			myMusic = true;
		}}
	/>
{/if}
{#if myMusic}<MyMusicDialog onclose={() => (myMusic = false)} />{/if}
{#if !tightWindow}<SidebarEdge bind:pull />{/if}

<style>
	.side {
		transition: width 0.2s ease;
		display: flex;
		flex-direction: column;
		gap: 12px;
		width: 236px;
		flex-shrink: 0;
		padding: 12px 12px 10px;
		background: var(--ui-rail);
		overflow-y: auto;
		scrollbar-width: none;
	}

	.acc {
		position: relative;
	}

	.acc__card {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 8px 10px;
		border: 0;
		border-radius: 12px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
		transition: background-color 0.15s ease;
	}

	.acc__card:hover {
		background: var(--ui-surface-hover);
	}

	.acc__face {
		display: flex;
		flex-shrink: 0;
	}

	.acc--noface .acc__face {
		display: none;
	}

	.acc__who {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-width: 0;
	}

	.acc__name {
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.acc__kind {
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.acc__streamer {
		display: inline-flex;
		margin-right: 4px;
		color: var(--ui-accent);
		vertical-align: -2px;
	}

	.acc__mark {
		display: inline-flex;
		margin-right: 4px;
		vertical-align: -2px;
	}

	.acc :global(.acc__chev) {
		flex-shrink: 0;
		color: var(--ui-text-muted);
		transition: transform 0.15s ease;
	}

	.acc :global(.acc__chev--open) {
		transform: rotate(180deg);
	}

	.acc__menu {
		position: fixed;
		z-index: 20;
		display: flex;
		flex-direction: column;
		width: 212px;
		max-height: calc(100vh - 80px);
		overflow-y: auto;
		padding: 4px;
		border-radius: 12px;
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
	}

	.acc__item {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 7px 8px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.acc__item--held {
		background: var(--ui-surface-hover);
	}

	.acc__menu--dragging,
	.acc__menu--dragging :global(*) {
		cursor: grabbing;
		user-select: none;
	}

	.acc__item:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.acc__nick {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.acc__tick {
		display: inline-flex;
		flex-shrink: 0;
		width: 14px;
		color: var(--ui-accent);
	}

	.acc__sep {
		height: 6px;
	}

	.nav {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin: 0;
		padding: 0 3px 0 1px;
		list-style: none;
	}

	.has-news {
		position: relative;
	}

	.has-news::after {
		content: '';
		position: absolute;
		right: 5px;
		top: 5px;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--ui-accent);
	}

	.nav__item {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		height: 38px;
		padding: 0 12px;
		border: 0;
		border-radius: 10px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 14px;
		font-weight: 500;
		text-align: left;
		text-decoration: none;
		cursor: pointer;
		transition:
			color 0.15s ease,
			background-color 0.15s ease,
			transform 0.25s cubic-bezier(0.3, 1.8, 0.5, 1);
	}

	.nav__item:hover {
		background: var(--ui-surface);
		color: var(--ui-text-strong);
	}

	.nav__item--active,
	.nav__item--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
		transform: rotate(var(--tilt, -1.5deg));
	}

	.nav__row {
		position: relative;
	}

	.nav__play {
		position: absolute;
		z-index: 2;
		top: 50%;
		right: 7px;
		display: grid;
		place-items: center;
		width: 26px;
		height: 26px;
		padding: 0 0 0 2px;
		border: 0;
		border-radius: 8px;
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		cursor: pointer;
		transform: translateY(-50%) rotate(-4deg);
		transition: transform 0.2s cubic-bezier(0.3, 1.8, 0.5, 1);
	}

	.nav__play:hover {
		filter: brightness(1.12);
	}

	.nav__play:active {
		transform: translateY(-50%) scale(0.92);
	}

	.nav__play--busy {
		cursor: default;
		opacity: 0.5;
	}

	.skinbtn {
		position: relative;
		flex-shrink: 0;
	}

	.skinbtn__face {
		position: relative;
		margin-left: -2px;
		display: flex;
		border-radius: 6px;
		box-shadow: 0 0 0 2px var(--ui-ink);
		transform: rotate(-3deg);
	}

	.skinbtn__shirt {
		position: absolute;
		right: -4px;
		bottom: -4px;
		display: grid;
		place-items: center;
		width: 16px;
		height: 16px;
		border-radius: 5px;
		background: var(--ui-accent);
		box-shadow: 0 0 0 2px var(--ui-ink);
		color: var(--ui-on-accent);
		transform: rotate(6deg);
	}

	.nav__label {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.nav--bottom {
		margin-top: auto;
		--tilt: 1.9deg;
		--ui-sticker-small: 0 0 0 2px var(--ui-ink), -2px 2px 0 2px var(--ui-ink);
		flex-shrink: 0;
	}

	.room {
		position: relative;
		display: flex;
		flex: 1 1 0;
		flex-direction: column;
		min-height: 38px;
	}

	.buddyhost--tight.buddyhost--tight {
		flex: none;
		margin-top: -8px;
		padding: 0 3px 0 1px;
	}

	.buddyhost {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-height: 0;
	}

	.buddy {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-height: 0;
	}

	.buddy :global(.stage) {
		flex: 1;
		width: auto;
		margin: 0 -12px;
		min-height: 0;
	}

	.skinfile {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 8px;
	}

	.skinfile__head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0 4px;
		color: var(--ui-text-soft);
		font-size: 13px;
		font-weight: 600;
	}

	.skinfile__folder {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		padding: 0;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-muted);
		cursor: pointer;
	}

	.skinfile__folder:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text);
	}

	.skinfile__raw {
		padding: 10px;
		border-radius: 12px;
		background-color: var(--ui-surface);
		background-image: conic-gradient(rgb(127 127 127 / 0.12) 25%, transparent 0 50%, rgb(127 127 127 / 0.12) 0 75%, transparent 0);
		background-size: 16px 16px;
		box-shadow: var(--ui-glass);
	}

	.skinfile__raw--loading {
		background-image: none;
		animation: skin-pulse 1.2s ease-in-out infinite alternate;
	}

	.skinfile__raw img {
		display: block;
		width: 100%;
		aspect-ratio: 1;
		object-fit: contain;
		image-rendering: pixelated;
		transition: opacity 0.25s ease;
	}

	.skinfile__raw--loading img {
		opacity: 0;
	}

	.skinfile__blank {
		display: block;
		aspect-ratio: 1;
	}

	@keyframes skin-pulse {
		to {
			opacity: 0.55;
		}
	}

	.side.side--narrow {
		width: 64px;
		padding: 12px 8px 10px;
	}

	.side--pulled {
		transition: none;
		overflow: hidden;
	}

	.side--narrow .acc__card {
		justify-content: center;
		padding: 6px;
	}

	.side--narrow .acc--noface .acc__face {
		display: flex;
	}

	.side--narrow .acc__who,
	.side--narrow .acc :global(.acc__chev),
	.side--narrow .nav__label,
	.side--narrow .buddy :global(.stage),
	.side--narrow .skinfile {
		display: none;
	}

	.side--narrow .skinbtn__face {
		margin-left: 0;
	}

	.side--narrow .nav__item {
		justify-content: center;
		padding: 0;
	}

	.side--narrow .nav__play {
		top: auto;
		right: -3px;
		bottom: -4px;
		width: 18px;
		height: 18px;
		border-radius: 6px;
		transform: rotate(-4deg);
	}

	.side--narrow .nav__play:hover {
		filter: brightness(1.12);
	}

	.side--narrow .nav__play:active {
		transform: scale(0.92);
	}

	.side--narrow .nav__play :global(svg) {
		width: 10px;
		height: 10px;
	}
</style>
