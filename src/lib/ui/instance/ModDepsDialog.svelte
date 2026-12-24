<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import Switch from '../Switch.svelte';
	import { isLauncherMod } from './content/contentRow.ts';
	import { modNames } from './modNames';
	import type { ModPlan } from './modDeps.svelte.ts';

	let {
		plan,
		working = false,
		onconfirm,
		onclose
	}: { plan: ModPlan; working?: boolean; onconfirm: (chosen: Set<string>) => void; onclose: () => void } = $props();

	let chosen = $state(new Set<string>());

	$effect.pre(() => {
		chosen = new Set(plan.orphans.map((m) => m.file));
	});

	const removing = $derived(plan.kind === 'remove');
	const warned = $derived(plan.dependents.length > 0);
	const ours = $derived(isLauncherMod(plan.target.file));
	const confirmText = $derived(
		removing
			? warned
				? t('instance.mods.removeAnyway')
				: t('instance.mods.remove')
			: warned
				? t('instance.mods.disableAnyway')
				: t('instance.mods.disable')
	);

	function pick(file: string, on: boolean) {
		const next = new Set(chosen);
		if (on) next.add(file);
		else next.delete(file);
		chosen = next;
	}

	function close() {
		if (!working) onclose();
	}
</script>

<Modal
	title={removing ? t('instance.mods.removeTitle', { name: plan.target.name }) : t('instance.mods.disableTitle', { name: plan.target.name })}
	onclose={close}
	wide={plan.orphans.length > 0}
>
	{#if ours}
		<PixelSays>{removing ? t('content.row.oursRemove') : t('content.row.oursDisable')}</PixelSays>
	{:else if warned}
		<PixelSays>{t(removing ? 'instance.mods.neededRemove' : 'instance.mods.neededDisable', { list: modNames(plan.dependents) })}</PixelSays>
	{:else if plan.orphans.length === 0}
		<p class="text">{removing ? t('instance.mods.removeText') : t('instance.mods.disableText')}</p>
	{/if}

	{#if plan.orphans.length > 0}
		<PixelSays>{removing ? t('instance.mods.orphansRemove') : t('instance.mods.orphansDisable')}</PixelSays>
		<ul class="orphans ui-glass">
			{#each plan.orphans as m (m.file)}
				<li class="orphan">
					<Switch checked={chosen.has(m.file)} disabled={working} onchange={(v) => pick(m.file, v)}>
						<span class="orphan__name">{m.name}</span>
					</Switch>
				</li>
			{/each}
		</ul>
		<p class="note">{removing ? t('instance.mods.orphansKeepRemove') : t('instance.mods.orphansKeepDisable')}</p>
	{/if}

	{#snippet actions()}
		<button type="button" class="ui-btn" disabled={working} onclick={close}>{t('instance.mods.keep')}</button>
		<button
			type="button"
			class="ui-btn"
			class:ui-btn--danger={removing}
			class:ui-btn--accent={!removing}
			disabled={working}
			onclick={() => onconfirm(chosen)}
		>
			{confirmText}
		</button>
	{/snippet}
</Modal>

<style>
	.text,
	.note {
		margin: 0;
	}

	.note {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.orphans {
		max-height: 260px;
		margin: 0;
		padding: 2px 14px;
		overflow-y: auto;
		border-radius: var(--ui-radius);
		list-style: none;
	}

	.orphan__name {
		overflow: hidden;
		color: var(--ui-text-strong);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
