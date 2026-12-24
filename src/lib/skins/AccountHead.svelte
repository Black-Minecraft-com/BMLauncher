<script lang="ts" module>
	import { defaultUrl, skinsApi } from './api';

	const skins = new Map<string, Promise<string | null | undefined>>();

	function skinOf(uuid: string): Promise<string | null | undefined> {
		let hit = skins.get(uuid);
		if (!hit) {
			hit = skinsApi.face(uuid).catch(() => {
				skins.delete(uuid);
				return undefined;
			});
			skins.set(uuid, hit);
		}
		return hit;
	}
</script>

<script lang="ts">
	import type { MicrosoftAccount } from '#lib/ui/account.ts';
	import SkinHead from './SkinHead.svelte';
	import { currentSkin } from './current.svelte';

	let { account, current = false, size = 38, radius = 6 }: { account: MicrosoftAccount; current?: boolean; size?: number; radius?: number } = $props();

	const uuid = $derived(account.uuid);
	const name = $derived(account.name);
	const ely = $derived(account.kind === 'ely');

	let fetched = $state<string | null | undefined>(undefined);

	const known = $derived(ely || current ? currentSkin.known(account) : undefined);
	const own = $derived(known?.url ?? null);

	$effect(() => {
		if (own && !ely) skins.set(uuid, Promise.resolve(own));
	});

	$effect(() => {
		if (ely) currentSkin.ask({ uuid, name, kind: 'ely' });
	});

	$effect(() => {
		if (own || ely) return;
		const u = uuid;
		let alive = true;
		void skinOf(u).then((url) => {
			if (alive) fetched = url;
		});
		return () => {
			alive = false;
		};
	});

	const url = $derived(own ?? (!ely && fetched === null ? defaultUrl('steve', 'classic') : ((!ely && fetched) || null)));
</script>

{#if ely && known && !known.url}
	<span class="letter" style:width={`${size}px`} style:height={`${size}px`} style:border-radius={`${radius}px`} style:font-size={`${size / 2}px`}>E</span>
{:else}
	<SkinHead {url} {size} {radius} />
{/if}

<style>
	.letter {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
		font-weight: 700;
	}
</style>
