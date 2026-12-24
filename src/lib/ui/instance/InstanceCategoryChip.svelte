<script lang="ts">
	let { label, emoji = null }: { label: string; emoji?: string | null } = $props();
</script>

<span class="cchip">
	{#if emoji}<span class="cchip__emoji" aria-hidden="true">{emoji}</span>{/if}
	<span class="cchip__text">{label}</span>
</span>

<style>
	.cchip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		max-width: 100%;
		padding: 2px 9px 2px 7px;
		border-radius: 999px;
		background: var(--ui-accent-tint);
		box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--ui-accent) 22%, transparent);
		color: var(--ui-accent);
		font-size: 11px;
		line-height: 1.5;
		white-space: nowrap;
	}

	.cchip__emoji {
		font-size: 12px;
		line-height: 1;
	}

	.cchip__text {
		overflow: hidden;
		text-overflow: ellipsis;
	}
</style>
