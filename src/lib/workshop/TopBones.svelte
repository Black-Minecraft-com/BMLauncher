<span class="gap"></span>
{#each [186, 116, 149] as wide (wide)}<i aria-hidden="true" style:width="{wide}px"></i>{/each}

<style>
	.gap {
		flex: 1;
	}

	i {
		height: 38px;
		flex-shrink: 1;
		border-radius: 11px;
		background: rgba(255, 255, 255, 0.065);
	}
</style>
