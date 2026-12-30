<script lang="ts">
	let { purring }: { purring: boolean } = $props();
</script>

<span class="musya" class:musya--purring={purring}>
	<img src="/about/musya.png" alt="" width="80" height="80" draggable="false" />
	<img class="blink" src="/about/musya-blink.png" alt="" width="80" height="80" draggable="false" />
</span>

<style>
	.musya {
		position: relative;
		display: block;
		width: 80px;
		height: 80px;
		border-radius: 50%;
		overflow: hidden;
	}

	img {
		position: absolute;
		inset: 0;
		border-radius: 0;
		image-rendering: pixelated;
	}

	.blink {
		opacity: 0;
		animation: blink 5.5s steps(1, end) infinite;
	}

	.musya--purring .blink {
		opacity: 1;
		animation: none;
	}

	.musya--purring {
		animation: purr 0.16s linear infinite;
	}

	@keyframes blink {
		0%,
		94% {
			opacity: 0;
		}

		95%,
		98% {
			opacity: 1;
		}

		99% {
			opacity: 0;
		}
	}

	@keyframes purr {
		50% {
			transform: translateY(1px);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.blink,
		.musya--purring {
			animation: none;
		}
	}
</style>
