<script lang="ts">
	import { noteGroups } from './noteGroups.ts';

	let { notes }: { notes: readonly string[] } = $props();

	const groups = $derived(noteGroups(notes));
</script>

<div class="notes">
	{#each groups as group (group.title)}
		<section>
			{#if group.title}<h4 class="notes__title">{group.title}</h4>{/if}
			<ul class="notes__list">
				{#each group.items as item, i (i)}<li>{item}</li>{/each}
			</ul>
		</section>
	{/each}
</div>

<style>
	.notes {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.notes__title {
		margin: 0 0 6px;
		color: var(--ui-text-strong);
		font-size: 15px;
		font-weight: 700;
	}

	.notes__list {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin: 0;
		padding-left: 1.2em;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}
</style>
