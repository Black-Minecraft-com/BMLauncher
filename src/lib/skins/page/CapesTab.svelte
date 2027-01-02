<script lang="ts">
	import { onMount } from 'svelte';
	import { Check, Pencil, Trash2, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { SavedCape } from '#lib/workshop/capes/api.ts';
	import CapeWave from '#lib/workshop/capes/CapeWave.svelte';
	import { pack, type Cape } from '#lib/workshop/capes/design.ts';
	import { OFFICIAL, officialUrl } from '#lib/workshop/capes/official.ts';
	import { optifineOf } from '#lib/workshop/capes/optifine.ts';
	import { optifineShelf } from '#lib/workshop/capes/optifineShelf.svelte.ts';
	import OfficialWave from '#lib/workshop/capes/OfficialWave.svelte';
	import { PRESETS } from '#lib/workshop/capes/presets.ts';
	import { CapeStudio } from '#lib/workshop/capes/studio.svelte.ts';
	import { wishCape, type CapeWish } from '#lib/workshop/capes/wish.ts';
	import { reach } from '../cosmetics/reach.svelte.ts';
	import { wardrobe } from '../cosmetics/wardrobe.svelte.ts';
	import CapesGroup from './CapesGroup.svelte';
	import SkinGroup from './SkinGroup.svelte';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const studio = new CapeStudio();
	const SHOW = PRESETS.map((p) => p.cape);

	let mineOpen = $state(true);
	let readyOpen = $state(true);
	let gameOpen = $state(true);
	let over = $state<string | null>(null);
	let doomed = $state.raw<SavedCape | null>(null);

	const licensed = $derived(!!page.shelf.msUuid);
	const worn = $derived(wardrobe.drape && !page.trial.value?.changeCape ? wardrobe.cape : null);
	const official = $derived(!!page.shelf.activeCape);
	const nick = $derived(page.shelf.profile?.name ?? page.shelf.account?.name ?? null);
	const bought = $derived(optifineShelf.url(nick));
	const inGame = $derived([...(nick && bought ? [{ id: optifineOf(nick)!, name: 'OptiFine', url: bought }] : []), ...OFFICIAL.map(({ id, name }) => ({ id, name, url: officialUrl(id) }))]);

	$effect(() => {
		if (nick && optifineOf(nick)) void optifineShelf.ask(nick);
	});

	function hang(cape: string | null) {
		page.trial.uncape();
		wardrobe.hang(cape);
	}

	function draw(wish: CapeWish) {
		wishCape(wish);
		void navigateApp('/workshop/capes');
	}

	onMount(() => {
		void studio.open();
		page.controls.stage?.face(true);
		return () => page.controls.stage?.face(false);
	});
</script>

{#snippet card(key: string, name: string, cape: Cape, wish: CapeWish, saved: SavedCape | null)}
	{@const on = worn === pack(cape)}
	<div class="cape" class:cape--on={on} role="group" aria-label={name} onpointerenter={() => (over = key)} onpointerleave={() => (over = null)}
		onfocusin={() => (over = key)} onfocusout={() => (over = null)}>
		<button type="button" class="pick" aria-pressed={on} onclick={() => hang(pack(cape))}>
			<CapeWave capes={[cape]} live={on || over === key} width={78} />
			<span class="name">{name}</span>
		</button>
		{#if on}<span class="check"><Check size={13} strokeWidth={3} /></span>{/if}
		<div class="tools">
			<button type="button" class="tool" aria-label={t('capes.page.edit')} use:tip={{ text: t('capes.page.edit'), side: 'top' }} onclick={() => draw(wish)}><Pencil size={14} /></button>
			{#if saved}<button type="button" class="tool" aria-label={t('capes.forget')} use:tip={{ text: t('ink.forgetYes'), side: 'top' }} onclick={() => (doomed = saved)}><Trash2 size={14} /></button>{/if}
		</div>
	</div>
{/snippet}

<PixelSays>
	{#if worn && official}
		<p class="say">{t('capes.say.official')}</p>
	{:else}
		<p class="say">{t(worn ? 'capes.say.worn' : licensed ? 'capes.page.microsoft' : 'capes.page.own')}</p>
	{/if}
	{#if reach.text}<p class="say say--muted">{t('pseudo.pixelMod', { loaders: reach.text })}</p>{/if}
</PixelSays>

{#if studio.error || wardrobe.error}<div class="ui-error" role="alert">{studio.error ?? wardrobe.error}</div>{/if}

{#if licensed}<CapesGroup {page} />{/if}

<SkinGroup title={t('capes.page.mine')} bind:open={mineOpen} plain>
	<div class="capes">
		<div class="cape cape--new">
			<button type="button" class="pick" onclick={() => draw({ blank: true })}>
				<CapeWave capes={SHOW} painting width={78} />
				<span class="name">{t('capes.page.draw')}</span>
			</button>
		</div>
		{#if !page.shelf.profile}
			<div class="cape" class:cape--on={!worn}>
				<button type="button" class="pick" aria-pressed={!worn} onclick={() => hang(null)}>
					<span class="none"><X size={22} /></span>
					<span class="name">{t('skins.noCape')}</span>
				</button>
				{#if !worn}<span class="check"><Check size={13} strokeWidth={3} /></span>{/if}
			</div>
		{/if}
		{#each studio.shelf as saved (saved.id)}{@render card(saved.id, saved.name, saved.cape, { saved }, saved)}{/each}
	</div>
</SkinGroup>

<SkinGroup title={t('capes.page.ready')} bind:open={readyOpen} plain>
	<div class="capes">
		{#each PRESETS as { id, cape } (id)}{@render card(id, t(`capes.ready.${id}`), cape, { cape }, null)}{/each}
	</div>
</SkinGroup>

<SkinGroup title={t('capes.page.game')} bind:open={gameOpen} plain>
	<div class="capes">
		{#each inGame as { id, name, url } (id)}
			{@const on = worn === id}
			<div class="cape" class:cape--on={on} role="group" aria-label={name} onpointerenter={() => (over = id)} onpointerleave={() => (over = null)}
				onfocusin={() => (over = id)} onfocusout={() => (over = null)}>
				<button type="button" class="pick" aria-pressed={on} onclick={() => hang(id)}>
					<OfficialWave {url} live={on || over === id} width={78} />
					<span class="name">{name}</span>
				</button>
				{#if on}<span class="check"><Check size={13} strokeWidth={3} /></span>{/if}
			</div>
		{/each}
	</div>
</SkinGroup>

{#if doomed}
	{@const { id } = doomed}
	<ConfirmDelete
		title={t('capes.forget')}
		text={t('capes.forgetText')}
		confirmLabel={t('ink.forgetYes')}
		onclose={() => (doomed = null)}
		onconfirm={() => {
			doomed = null;
			void studio.forget(id);
		}}
	/>
{/if}

<style>
	.say {
		margin: 0;
	}

	.say--muted {
		margin-top: 4px;
		color: var(--ui-text-muted);
	}

	.capes {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
		gap: 12px;
	}

	.cape {
		position: relative;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		transition: background-color 0.2s ease;
	}

	.cape:hover {
		background: var(--ui-surface-hover);
	}

	.cape--new,
	.cape--new:hover {
		background: color-mix(in srgb, var(--ui-accent) 16%, var(--ui-surface));
	}

	.cape--new:hover {
		background: color-mix(in srgb, var(--ui-accent) 24%, var(--ui-surface));
	}

	.cape--on,
	.cape--on:hover {
		background: color-mix(in srgb, var(--ui-accent) 12%, var(--ui-surface));
	}

	.pick {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		box-sizing: border-box;
		width: 100%;
		height: 100%;
		padding: 16px 8px 12px;
		border: 0;
		border-radius: inherit;
		background: none;
		color: var(--ui-text-soft);
		font: inherit;
		cursor: pointer;
	}

	.name {
		max-width: 100%;
		overflow: hidden;
		font-size: 13px;
		font-weight: 650;
		line-height: 1.25;
		text-align: center;
		text-overflow: ellipsis;
	}

	.cape--on .name,
	.cape--new .name {
		color: var(--ui-text-strong);
	}

	.none {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 65px;
		height: 104px;
		margin-bottom: 6px;
		border-radius: 4px;
		background: rgb(0 0 0 / 0.16);
		color: var(--ui-text-muted);
	}

	.check {
		position: absolute;
		top: 8px;
		left: 8px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: 50%;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		pointer-events: none;
	}

	.tools {
		position: absolute;
		top: 6px;
		right: 6px;
		display: flex;
		flex-direction: column;
		gap: 4px;
		opacity: 0;
		transition: opacity 0.15s ease;
	}

	.cape:hover .tools,
	.cape:focus-within .tools {
		opacity: 1;
	}

	.tool {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		padding: 0;
		border: 0;
		border-radius: 8px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.tool:hover {
		color: var(--ui-accent);
	}
</style>
