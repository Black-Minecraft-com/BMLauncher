<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ListSkeleton from '#lib/ui/catalog/ListSkeleton.svelte';
	import Modal from '../Modal.svelte';
	import PixelRunner from '../PixelRunner.svelte';
	import PixelSays from '../PixelSays.svelte';
	import Switch from '../Switch.svelte';
	import { Boost, type BoostItem } from './boost.svelte.ts';

	let { rowId, onchanged, onclose }: { rowId: string; onchanged: () => void; onclose: () => void } = $props();

	const boost = untrack(() => new Boost(rowId, () => onchanged()));

	onMount(() => void boost.load());

	function hint(item: BoostItem): string {
		if (item.state === 'yours') return t('boost.yours');
		if (item.neededBy.length > 0) return t('boost.needed', { list: item.neededBy.join(', ') });
		return t(`boost.slot.${item.slot}`);
	}
</script>

<Modal title={t('boost.title')} {onclose} wide>
	<PixelSays>{boost.loading || boost.offline || boost.items.length > 0 ? t('boost.lead') : t('boost.none')}</PixelSays>

	{#if boost.error}<div class="ui-error" role="alert">{boost.error}</div>{/if}
	{#if boost.skipped.length > 0}<p class="note">{t('boost.skipped', { list: boost.skipped.join(', ') })}</p>{/if}

	{#if boost.loading && boost.items.length === 0}
		<ListSkeleton count={5} compact />
	{:else if boost.items.length > 0}
		<ul class="mods">
			{#each boost.items as item (item.slot)}
				<li>
					<Switch
						checked={item.state === 'on' || item.state === 'yours'}
						disabled={!!boost.working || item.state === 'yours' || (item.state === 'on' && item.neededBy.length > 0)}
						onchange={(on) => void boost.flip(item, on)}
						hint={hint(item)}
					>
						<span class="name">{item.title}{#if boost.working === item.slot}<PixelRunner size={14} />{/if}</span>
					</Switch>
				</li>
			{/each}
		</ul>
	{/if}

	{#if boost.offline}
		<div class="offline">
			<p class="note">{t('boost.offline')}</p>
			<button type="button" class="ui-btn" disabled={boost.loading} onclick={() => void boost.load()}>{t('boost.retry')}</button>
		</div>
	{/if}

	{#snippet actions()}
		{#if boost.ours.length > 0}
			<button type="button" class="ui-btn" disabled={!!boost.working} onclick={() => void boost.removeAll()}>
				{#if boost.working === 'remove'}<PixelRunner size={14} />{/if}
				{t('boost.remove')}
			</button>
		{/if}
		{#if boost.missing.length > 0}
			<button type="button" class="ui-btn ui-btn--accent" disabled={!!boost.working} onclick={() => void boost.installAll()}>
				{#if boost.working === 'all'}<PixelRunner size={14} />{/if}
				{t('boost.install')}
			</button>
		{/if}
	{/snippet}
</Modal>

<style>
	.mods {
		margin: 0;
		padding: 2px 14px;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
		list-style: none;
	}

	.name {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		color: var(--ui-text-strong);
	}

	.note {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.offline {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}
</style>
