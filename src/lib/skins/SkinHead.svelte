<script lang="ts" module>
	const faces = new Map<string, Promise<string | null>>();

	function face(url: string): Promise<string | null> {
		let hit = faces.get(url);
		if (!hit) {
			hit = new Promise((resolve) => {
				const img = new Image();
				img.crossOrigin = 'anonymous';
				img.onload = () => {
					try {
						const c = document.createElement('canvas');
						c.width = 8;
						c.height = 8;
						const x = c.getContext('2d');
						if (!x) return resolve(null);
						x.imageSmoothingEnabled = false;
						x.drawImage(img, 8, 8, 8, 8, 0, 0, 8, 8);
						if (img.height >= 32) x.drawImage(img, 40, 8, 8, 8, 0, 0, 8, 8);
						resolve(c.toDataURL('image/png'));
					} catch {
						resolve(null);
					}
				};
				img.onerror = () => resolve(null);
				img.src = url;
			});
			faces.set(url, hit);
		}
		return hit;
	}
</script>

<script lang="ts">
	let { url, size = 38, radius = 6 }: { url: string | null; size?: number; radius?: number } = $props();

	let src = $state<string | null>(null);

	$effect(() => {
		const u = url;
		if (!u) {
			src = null;
			return;
		}
		let alive = true;
		void face(u).then((s) => {
			if (alive) src = s;
		});
		return () => {
			alive = false;
		};
	});
</script>

{#if src}
	<img class="skin-head" {src} alt="" width={size} height={size} draggable="false" style:border-radius={`${radius}px`} />
{:else}
	<span class="skin-head skin-head--empty" style:width={`${size}px`} style:height={`${size}px`} style:border-radius={`${radius}px`}></span>
{/if}

<style>
	.skin-head {
		display: block;
		flex-shrink: 0;
		image-rendering: pixelated;
	}

	.skin-head--empty {
		background: var(--ui-surface-hover);
	}
</style>
