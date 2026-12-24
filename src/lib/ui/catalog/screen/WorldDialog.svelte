<script lang="ts">
	import { t as tr } from '#lib/i18n/index.svelte.ts';
	import { Globe2 } from '@lucide/svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';

	let { title, land, worlds, onpick, onclose }: { title: string; land: boolean; worlds: string[]; onpick: (world: string) => void; onclose: () => void } = $props();
</script>

<Modal title={tr('catalog.worldTitle', { title })} {onclose}>
	{#if worlds.length === 0}
		<PixelSays>{tr('catalog.noWorlds')}</PixelSays>
	{:else}
		{#if land}
			<PixelSays>{tr('catalog.worldLand')}</PixelSays>
		{/if}
		<p class="world-hint">{tr('catalog.worldHint')}</p>
		<ul class="worlds">
			{#each worlds as w (w)}
				<li>
					<button
						type="button"
						class="world"
						onclick={() => onpick(w)}
					>
						<Globe2 size={16} />
						{w}
					</button>
				</li>
			{/each}
		</ul>
	{/if}
	{#snippet actions()}
		<button type="button" class="ui-btn" onclick={onclose}>{tr('common.close')}</button>
	{/snippet}
</Modal>

<style>
	.world-hint {
		margin: 0;
	}

	.worlds {
		max-height: 260px;
		margin: 0;
		padding: 4px;
		overflow-y: auto;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		list-style: none;
	}

	.world {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		padding: 8px 10px;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.world:hover {
		color: var(--ui-accent);
	}
</style>
