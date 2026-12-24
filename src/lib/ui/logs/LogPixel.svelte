<script lang="ts">
	let { mood, text }: { mood: 'sleep' | 'watch' | 'empty'; text: string } = $props();

	const eyes = $derived(mood === 'sleep' ? '-.-' : mood === 'watch' ? 'o.o' : '·_·');
	const aside = $derived(mood === 'sleep' ? 'z z' : mood === 'watch' ? '. . .' : '?');
</script>

<div class="pixel" class:pixel--watch={mood === 'watch'}>
	<pre class="art" aria-hidden="true"><span class="cat">       /\_/\</span>
<span class="cat">      ( {eyes} )</span>  <span class="aside">{aside}</span>
<span class="desk">  _____</span><span class="cat">)   (</span><span class="desk">______</span>
<span class="desk"> |  </span><span class="prompt">&gt;</span><span class="cursor">_</span><span class="desk">            |</span>
<span class="desk"> |________________|</span></pre>
	<p class="text">{text}</p>
</div>

<style>
	.pixel {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 14px;
		max-width: 420px;
		text-align: center;
	}

	.art {
		margin: 0;
		font-family: var(--ui-mono, ui-monospace, 'Cascadia Mono', Consolas, monospace);
		font-size: 15px;
		line-height: 1.25;
		color: var(--ui-text-muted);
		text-align: left;
		user-select: none;
	}

	.cat {
		color: var(--ui-text-strong);
		font-weight: 700;
	}

	.aside {
		color: var(--ui-accent);
	}

	.pixel--watch .aside {
		animation: dots 1.4s steps(4) infinite;
	}

	.prompt {
		color: var(--ui-accent);
		font-weight: 700;
	}

	.cursor {
		color: var(--ui-accent);
		font-weight: 700;
		animation: blink 1s steps(1) infinite;
	}

	.text {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
		line-height: 1.5;
	}

	@keyframes blink {
		50% {
			opacity: 0;
		}
	}

	@keyframes dots {
		0% {
			opacity: 0.25;
		}
		50% {
			opacity: 1;
		}
		100% {
			opacity: 0.25;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.cursor,
		.pixel--watch .aside {
			animation: none;
		}
	}
</style>
