<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import FurPaw from '#lib/ui/FurPaw.svelte';
	import { applyFur, FURS, readFur, type FurId } from '#lib/ui/theme.ts';

	let fur = $state<FurId>(readFur());

	function pick(next: FurId) {
		fur = next;
		applyFur(next);
	}
</script>

<div class="paws">
	{#each FURS as f (f.id)}
		<button type="button" class:on={fur === f.id} style:--back={f.back} style:--paw={f.paw} aria-pressed={fur === f.id} onclick={() => pick(f.id)}>
			<FurPaw awake={fur === f.id} />
			{t(`settings.fur.${f.id}`)}
		</button>
	{/each}
</div>

<style>
	.paws {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		margin-top: 12px;
	}

	button {
		display: flex;
		align-items: center;
		gap: 9px;
		padding: 7px 14px 7px 10px;
		border: 0;
		border-radius: var(--ui-radius);
		background: var(--back);
		color: #b4b4ba;
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	button :global(svg) {
		width: 28px;
		height: 24.5px;
		transform: rotate(-14deg);
		will-change: transform;
	}

	button:nth-child(2) :global(svg) {
		transform: rotate(11deg);
	}

	button:nth-child(3) :global(svg) {
		transform: rotate(-9deg);
	}

	:global(:root.ui-straight) button :global(svg) {
		transform: none;
	}

	.on {
		box-shadow: var(--ui-sticker-small);
		color: #ffffff;
		font-weight: 600;
	}
</style>
