<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Checkbox from '#lib/ui/Checkbox.svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import { KIND_ORDER, type ContentUpdates } from '../contentUpdates.svelte.ts';

	let { updates, onclose }: { updates: ContentUpdates; onclose: () => void } = $props();

	let skipped = $state<ReadonlySet<string>>(new Set());
	const fresh = $derived(updates.updates.filter((i) => !i.frozen));
	const groups = $derived(
		KIND_ORDER.map((kind) => ({ kind, items: fresh.filter((i) => i.kind === kind) })).filter((g) => g.items.length > 0)
	);
	const chosen = $derived(fresh.filter((i) => !skipped.has(i.path)).map((i) => i.path));

	function pick(path: string, on: boolean) {
		const next = new Set(skipped);
		if (on) next.delete(path);
		else next.add(path);
		skipped = next;
	}

	function start() {
		const paths = chosen;
		onclose();
		void updates.update(paths);
	}
</script>

<Modal title={t('updates.all.title')} {onclose}>
	<p class="hint">{t('updates.all.hint')}</p>
	<div class="list">
		{#each groups as group (group.kind)}
			<h3 class="kind">{t(`updates.kind.${group.kind}`)}</h3>
			{#each group.items as item (item.path)}
				<Checkbox checked={!skipped.has(item.path)} onchange={(on) => pick(item.path, on)}>
					<span class="item">
						<span class="name">{item.title}</span>
						{#if item.world}<span class="note">{t('updates.world', { world: item.world })}</span>{/if}
						{#if !item.enabled}<span class="note">{t('updates.off')}</span>{/if}
						<span class="versions">{t('updates.versionArrow', { from: item.current.number, to: item.update?.number ?? '' })}</span>
					</span>
				</Checkbox>
			{/each}
		{/each}
	</div>
	{#snippet actions()}
		<button type="button" class="ui-btn ui-btn--accent" disabled={chosen.length === 0 || updates.busy || updates.loading} onclick={start}>
			{t('updates.all.go', { n: chosen.length })}
		</button>
		<button type="button" class="ui-btn" onclick={onclose}>{t('deepLink.card.notNow')}</button>
	{/snippet}
</Modal>

<style>
	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.list {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 10px;
		max-height: 46vh;
		padding-right: 6px;
		overflow-y: auto;
	}

	.kind {
		margin: 6px 0 0;
		font-size: 13px;
	}

	.item {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 2px 8px;
		min-width: 0;
	}

	.name,
	.versions {
		overflow-wrap: anywhere;
	}

	.note,
	.versions {
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
