<script lang="ts">
	import { Check, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { sameSkin } from '../api.ts';
	import { wardrobe } from '../cosmetics/wardrobe.svelte.ts';
	import { skinUi } from '../skinUi.svelte.ts';
	import CapeArt from './CapeArt.svelte';
	import SkinGroup from './SkinGroup.svelte';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const profile = $derived(page.shelf.profile);
	const capes = $derived(profile?.capes ?? []);
	const covered = $derived(!!wardrobe.drape && !page.trial.value?.changeCape);
	const selectedId = $derived(covered ? undefined : page.trial.shownCapeId);
	const busy = $derived(page.trial.applying);

	function pickCape(capeId: string | null) {
		if (busy || !profile) return;
		const shown = page.trial.shown;
		const current = page.shelf.current;
		const sameAsWorn = sameSkin(page.shelf.currentKey, shown.key) && shown.variant === current.variant && shown.url === current.url;
		page.trial.propose(shown, capeId, sameAsWorn);
		if (capeId === (page.shelf.activeCape?.id ?? null)) wardrobe.hang(null);
	}
</script>

{#if profile}
	<SkinGroup title={t('capes.page.official')} bind:open={skinUi.showCapes} plain>
		{#if capes.length === 0}
			<div class="empty">
				<CapeArt width={30} height={48} />
				<span class="empty__text">{t('skins.noCapes')}</span>
			</div>
		{:else}
			<div class="capes">
				<button type="button" class="cape" class:cape--selected={selectedId === null} aria-pressed={selectedId === null} disabled={busy} onclick={() => pickCape(null)}>
					<span class="cape__frame cape__frame--none"><X size={20} /></span>
					<span class="cape__name">{t('skins.noCape')}</span>
					{#if selectedId === null}<span class="cape__check"><Check size={13} strokeWidth={3} /></span>{/if}
				</button>
				{#each capes as c (c.id)}
					{@const label = c.alias || t('skins.capeUnnamed')}
					<button type="button" class="cape" class:cape--selected={selectedId === c.id} aria-pressed={selectedId === c.id} disabled={busy} onclick={() => pickCape(c.id)}>
						<span class="cape__frame">
							<CapeArt url={c.dataUrl} width={60} height={96} />
						</span>
						<span class="cape__name">{label}</span>
						{#if selectedId === c.id}<span class="cape__check"><Check size={13} strokeWidth={3} /></span>{/if}
					</button>
				{/each}
			</div>
		{/if}
	</SkinGroup>
{/if}

<style>
	.capes {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
		gap: 12px;
	}

	.cape {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 10px;
		padding: 14px 8px 10px;
		border: 0;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: inherit;
		font: inherit;
		cursor: pointer;
		transition: background-color 0.2s ease;
	}

	.cape:hover:not(:disabled) {
		background: var(--ui-surface-hover);
	}

	.cape:disabled {
		opacity: 0.6;
		cursor: default;
	}

	.cape--selected,
	.cape--selected:hover:not(:disabled) {
		background: color-mix(in srgb, var(--ui-accent) 12%, var(--ui-surface));
	}

	.cape__frame {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 60px;
		height: 96px;
		border-radius: 3px;
	}

	.cape__frame--none {
		border: 1px dashed color-mix(in srgb, var(--ui-text-muted) 45%, transparent);
		background: rgb(0 0 0 / 0.14);
		color: var(--ui-text-muted);
	}

	.cape__name {
		overflow: hidden;
		max-width: 100%;
		padding: 0 4px;
		color: var(--ui-text-soft);
		font-size: 12px;
		text-align: center;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cape--selected .cape__name {
		color: var(--ui-accent);
	}

	.cape__check {
		pointer-events: none;
		position: absolute;
		top: 8px;
		right: 8px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: 50%;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		animation: pop 0.25s ease-out;
	}

	.empty {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.empty__text {
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	@keyframes pop {
		from {
			transform: scale(0.4);
			opacity: 0;
		}
	}
</style>
