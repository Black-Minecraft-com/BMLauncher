<script lang="ts">
	import OtherSkins from '../popular/OtherSkins.svelte';
	import DefaultSkins from './DefaultSkins.svelte';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page }: { page: SkinsPage } = $props();
</script>

<DefaultSkins {page} />
<OtherSkins {page} />
