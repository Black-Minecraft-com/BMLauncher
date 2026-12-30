<script lang="ts">
	let { awake }: { awake: boolean } = $props();
</script>

<svg class:awake viewBox="0 0 16 14" width="48" height="42" shape-rendering="crispEdges" aria-hidden="true">
	<path class="fur" d="M4 1h3v1H4zM9 1h3v1H9zM4 2h1v1H4zM7 2h2v1H7zM11 2h1v1H11zM1 3h2v1H1zM4 3h1v1H4zM7 3h2v1H7zM11 3h1v1H11zM13 3h2v1H13zM0 4h1v1H0zM3 4h2v1H3zM7 4h2v1H7zM11 4h2v1H11zM15 4h1v1H15zM0 5h1v1H0zM3 5h10v1H3zM15 5h1v1H15zM0 6h1v1H0zM3 6h3v1H3zM10 6h3v1H10zM15 6h1v1H15zM0 7h5v1H0zM11 7h5v1H11zM1 8h3v1H1zM12 8h3v1H12zM2 9h2v1H2zM12 9h2v1H12zM2 10h2v1H2zM7 10h2v1H7zM12 10h2v1H12zM2 11h12v1H2zM2 12h12v1H2zM3 13h10v1H3z" />
	<path class="pad" d="M5 2h2v1H5zM9 2h2v1H9zM5 3h2v1H5zM9 3h2v1H9zM1 4h2v1H1zM5 4h2v1H5zM9 4h2v1H9zM13 4h2v1H13zM1 5h2v1H1zM13 5h2v1H13zM1 6h2v1H1zM6 6h4v1H6zM13 6h2v1H13zM5 7h6v1H5zM4 8h8v1H4zM4 9h8v1H4zM4 10h3v1H4zM9 10h3v1H9z" />
	{#if awake}<path class="claw" d="M5 0h1v1H5zM10 0h1v1H10zM1 2h1v1H1zM14 2h1v1H14z" />{/if}
</svg>

<style>
	svg {
		display: block;
	}

	.fur {
		fill: var(--paw);
	}

	.pad {
		fill: color-mix(in srgb, var(--ui-accent) 45%, var(--paw));
		transition: fill 0.15s;
	}

	.awake .pad,
	:global(button:hover) > svg .pad,
	:global(button:focus-visible) > svg .pad {
		fill: var(--ui-accent);
	}

	.claw {
		fill: #ffffff;
	}
</style>
