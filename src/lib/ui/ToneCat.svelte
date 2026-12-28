<script lang="ts">
	let { awake }: { awake: boolean } = $props();
</script>

<svg class:awake viewBox="0 0 18 15" width="36" height="30" shape-rendering="crispEdges" aria-hidden="true">
	<path class="fur" d="M2 0h1v1H2zM15 0h1v1H15zM1 1h3v1H1zM14 1h3v1H14zM1 2h4v1H1zM13 2h4v1H13zM1 3h16v1H1zM1 4h16v1H1zM0 5h18v1H0zM0 6h18v1H0zM0 7h18v1H0zM0 8h18v1H0zM0 9h18v1H0zM0 10h18v1H0zM0 11h18v1H0zM1 12h16v1H1zM2 13h14v1H2zM4 14h10v1H4z" />
	<path class="shade" d="M6 4h1v1H6zM8 4h2v1H8zM11 4h1v1H11zM8 5h2v1H8zM2 13h14v1H2zM4 14h10v1H4z" />
	<path class="pink" d="M2 2h1v1H2zM15 2h1v1H15zM2 3h2v1H2zM14 3h2v1H14z" />
	{#if awake}
		<path class="face" d="M6 5h1v1H6zM13 5h1v1H13zM5 6h2v1H5zM12 6h2v1H12zM4 7h3v1H4zM11 7h3v1H11zM4 8h2v1H4zM11 8h2v1H11zM6 10h1v1H6zM8 10h2v1H8zM11 10h1v1H11zM7 11h1v1H7zM10 11h1v1H10z" />
		<path class="shine" d="M4 5h2v1H4zM11 5h2v1H11zM4 6h1v1H4zM11 6h1v1H11zM6 8h1v1H6zM13 8h1v1H13z" />
		<path class="pink" d="M8 9h2v1H8zM2 10h2v1H2zM14 10h2v1H14z" />
	{:else}
		<path class="face" d="M3 7h1v1H3zM6 7h1v1H6zM11 7h1v1H11zM14 7h1v1H14zM4 8h2v1H4zM12 8h2v1H12zM8 10h2v1H8z" />
		<path class="pink" d="M8 9h2v1H8z" />
	{/if}
</svg>

<style>
	svg { display: block; opacity: .6; transition: opacity .15s; }
	.awake, :global(button:hover) > svg, :global(button:focus-visible) > svg { opacity: 1; }
	.fur { fill: var(--ink); }
	.shade { fill: #1b1626; opacity: .25; }
	.pink { fill: #ff9dbe; }
	.face { fill: #1b1626; }
	.shine { fill: #fff; }
</style>
