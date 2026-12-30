<script lang="ts">
	const NAMES = [64, 92, 78, 110, 48, 84];
	const BUILDS = [[128, 92], [96, 64], [150, 41], [84, 26]];
</script>

<div class="bones" aria-hidden="true">
	<div class="bar">
		{#each [38, 22, 16, 12, 7, 5] as part (part)}<i class="bone" style:flex-grow={part}></i>{/each}
	</div>
	<div class="legend">
		{#each NAMES as width, i (i)}
			<div><i class="bone dot"></i><i class="bone line" style:width={`${width}px`}></i><i class="bone line size"></i></div>
		{/each}
	</div>
	<i class="bone line title"></i>
	<div class="builds">
		{#each BUILDS as [name, rail], i (i)}
			<div><i class="bone line" style:width={`${name}px`}></i><span><i class="bone meter" style:width={`${rail}%`}></i></span><i class="bone line size"></i></div>
		{/each}
	</div>
</div>

<style>
	.bones {
		animation: breathe 1.4s ease-in-out infinite both;
	}

	.bone {
		display: block;
		background: color-mix(in srgb, var(--ui-text) 15%, transparent);
	}

	.bar {
		display: flex;
		gap: 3px;
		height: 16px;
		margin: 14px 0 12px;
		border-radius: 6px;
		overflow: hidden;
	}

	.legend {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
		gap: 8px 22px;
	}

	.legend div {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 20px;
	}

	.dot {
		flex-shrink: 0;
		width: 10px;
		height: 10px;
		border-radius: 3px;
	}

	.line {
		height: 11px;
		border-radius: 5px;
	}

	.size {
		width: 52px;
		margin-left: auto;
	}

	.title {
		width: 170px;
		height: 14px;
		margin: 38px 0 16px;
	}

	.builds {
		display: grid;
		gap: 8px;
	}

	.builds div {
		display: grid;
		grid-template-columns: minmax(0, 220px) 1fr 76px;
		align-items: center;
		gap: 14px;
		height: 20px;
	}

	.meter {
		height: 8px;
		border-radius: 4px;
	}

	@keyframes breathe {
		50% {
			opacity: 0.5;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.bones {
			animation: none;
		}
	}
</style>
