<script lang="ts">
		import { t } from '#lib/i18n/index.svelte.ts';
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { errorText } from '#lib/ui/home/describe.ts';
	import { invalidateContentUpdates } from '../contentUpdates.svelte.ts';

	type Duplicate = { modId: string; name: string; keep: string; extra: string[] };

	let { rowId, revision, onchanged }: { rowId: string; revision: number; onchanged: () => void } = $props();

	let dupes = $state<Duplicate[]>([]);
	let sure = $state<string | null>(null);
	let clearing = $state<string | null>(null);
	let error = $state<string | null>(null);

	async function load() {
		dupes = await invoke<Duplicate[]>('instance_mod_duplicates', { rowId }).catch(() => []);
	}

	async function clear(d: Duplicate) {
		if (clearing) return;
		clearing = d.modId;
		error = null;
		try {
			await invoke('instance_mod_duplicate_remove', { rowId, modId: d.modId });
		} catch (e) {
			error = errorText(e);
		}
		invalidateContentUpdates(rowId);
		clearing = null;
		sure = null;
		onchanged();
	}

	$effect(() => {
		void rowId;
		void revision;
		void load();
	});
</script>

{#if error}<div class="ui-error" role="alert">{error}</div>{/if}

{#each dupes as d (d.modId)}
	<PixelSays>
		<span class="dupe">
			<span class="dupe__text">
				{sure === d.modId
					? t('instance.mods.dupeSure', { extra: d.extra.join(', '), keep: d.keep })
					: t('instance.mods.dupe', { name: d.name, extra: d.extra.join(', '), keep: d.keep })}
			</span>
			<span class="dupe__actions">
				{#if sure === d.modId}
					<button type="button" class="ui-btn ui-btn--accent" disabled={clearing === d.modId} onclick={() => clear(d)}>
						{#if clearing === d.modId}<PixelRunner size={14} />{/if}
						{t('instance.mods.dupeYes')}
					</button>
					<button type="button" class="ui-btn" disabled={clearing === d.modId} onclick={() => (sure = null)}>{t('instance.mods.keep')}</button>
				{:else}
					<button type="button" class="ui-btn" onclick={() => (sure = d.modId)}>{t('instance.mods.dupeFix')}</button>
				{/if}
			</span>
		</span>
	</PixelSays>
{/each}

<style>
	.dupe {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 12px;
	}

	.dupe__text {
		flex: 1 1 260px;
		overflow-wrap: anywhere;
	}

	.dupe__actions {
		display: flex;
		gap: 8px;
	}
</style>
