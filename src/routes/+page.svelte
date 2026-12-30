<script lang="ts">
	import { onMount } from 'svelte';
	import { isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import { createDialog } from '#lib/ui/create/createDialog.svelte.ts';
	import HomeServers from '#lib/ui/home/HomeServers.svelte';
	import { homeServers } from '#lib/ui/home/homeBlocks.svelte.ts';
	import WelcomeDialog from '#lib/ui/home/screen/WelcomeDialog.svelte';
	import HomeHero from '#lib/ui/home/screen/HomeHero.svelte';
	import HomeRecent from '#lib/ui/home/screen/HomeRecent.svelte';
	import HomeSoon from '#lib/ui/home/screen/HomeSoon.svelte';
	import { HomeScreenState } from '#lib/ui/home/screen/homeScreen.svelte.ts';
	import ImportOffer from '#lib/ui/import/ImportOffer.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { serverLauncher } from '#lib/ui/servers/serverPlay.svelte.ts';
	import UpdateNotice from '#lib/ui/UpdateNotice.svelte';

	const home = new HomeScreenState();
	const { hero, launcher, prefs } = home;

	$effect(() => hero.followLink());

	$effect(() => createDialog.onCreated((rowId) => home.choose(rowId)));

	$effect(() => {
		if (hero.row?.rowId) void home.folders.load();
	});

	onMount(() => {
		void home.start();
		if (!isTauriAvailable()) return;
		const heard = import('@tauri-apps/api/event').then(({ listen }) => listen<string>('main-build-changed', (e) => hero.launched(e.payload)));
		return () => void heard.then((stop) => stop());
	});
</script>

<div class="home">
	<PixelSays cat>{home.pixelLine}</PixelSays>

	<HomeHero {home} />

	<UpdateNotice {launcher} linked />

	<ImportOffer />

	<WelcomeDialog {prefs} />

	{#if prefs.actionError}
		<div class="ui-error" role="alert">{prefs.actionError}<ProxyFix text={prefs.actionError} /></div>
	{/if}

	<UpdateNotice launcher={serverLauncher} />


	{#if !homeServers.hidden}<HomeServers disabled={home.busy} row={hero.row} />{/if}

	<HomeRecent {home} />

	<HomeSoon servers={home.soon && !home.hasServers && !homeServers.hidden} builds={home.soon} />
</div>

<style>
	.home {
		display: flex;
		flex-direction: column;
		gap: 16px;
		min-height: 0;
		overflow-y: auto;
		padding-right: 2px;
	}
</style>
