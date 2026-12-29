<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { beforeNavigate } from '$app/navigation';
	import DrawEditor from '#lib/skins/draw/DrawEditor.svelte';
	import DrawStart from '#lib/skins/draw/DrawStart.svelte';
	import { drawing } from '#lib/skins/draw/drawing.svelte.ts';
	import { fresh } from '#lib/skins/cosmetics/fresh.svelte.ts';
	import { reach } from '#lib/skins/cosmetics/reach.svelte.ts';
	import { wardrobe } from '#lib/skins/cosmetics/wardrobe.svelte.ts';
	import { currentSkin } from '#lib/skins/current.svelte.ts';
	import SkinDialogs from '#lib/skins/page/SkinDialogs.svelte';
	import SkinLists from '#lib/skins/page/SkinLists.svelte';
	import { SkinsPage } from '#lib/skins/page/skinsPage.svelte.ts';
	import StagePane from '#lib/skins/page/StagePane.svelte';
	import { pseudo } from '#lib/skins/pseudo/pseudo.svelte.ts';
	import { skinUi } from '#lib/skins/skinUi.svelte.ts';
	import { library } from '#lib/ui/library.svelte.ts';

	const page = new SkinsPage();
	const { shelf, controls } = page;

	let fileInput = $state<HTMLInputElement | null>(null);
	let loadedFor: string | null | undefined = undefined;

	$effect(() => {
		const { profile } = shelf;
		if (!profile?.skinDataUrl) return;
		const { skinDataUrl, skinVariant } = profile;
		const cape = shelf.activeCape?.dataUrl ?? null;
		untrack(() => currentSkin.set(shelf.account, skinDataUrl, skinVariant, cape));
	});

	$effect(() => {
		fresh.init(wardrobe.items);
	});

	$effect(() => {
		const acc = shelf.account;
		if (!library.ready) return;
		untrack(() => {
			skinUi.kind = acc?.kind ?? null;
			void pseudo.follow(acc);
		});
	});

	onMount(() => {
		void library.refresh();
		void wardrobe.load();
		reach.ask();
		const wish = skinUi.wish;
		skinUi.wish = null;
		if (!wish) return;
		const timer = setTimeout(() => (wish === 'party' ? controls.toggleParty() : controls.toggleActivity('fly')), 900);
		return () => clearTimeout(timer);
	});

	$effect(() => {
		if (drawing.open) untrack(() => page.trial.drop());
	});

	beforeNavigate((nav) => page.guard.check(nav));

	$effect(() => {
		const uuid = shelf.msUuid;
		if (!library.ready || uuid === loadedFor) return;
		loadedFor = uuid;
		untrack(() => void page.load());
	});

	$effect(() => {
		if (!library.ready || shelf.account?.kind !== 'ely') return;
		const mine = shelf.account;
		untrack(() => currentSkin.sync(mine, true));
	});
</script>

<svelte:window ondragover={(e) => e.preventDefault()} ondrop={(e) => e.preventDefault()} />

<div class="page">
	{#if drawing.open}
		<DrawEditor {page} />
	{:else}
		<StagePane {page} />

		<SkinLists {page} onbrowse={() => fileInput?.click()} />
	{/if}
</div>

<input
	bind:this={fileInput}
	class="file"
	type="file"
	accept="image/png"
	onchange={(e) => {
		void page.addFiles(e.currentTarget.files);
		e.currentTarget.value = '';
	}}
/>

<SkinDialogs {page} />
<DrawStart {page} saved={shelf.store.saved} />

<style>
	.page {
		display: flex;
		flex: 1;
		gap: 22px;
		min-height: 0;
	}

	.file {
		display: none;
	}
</style>
