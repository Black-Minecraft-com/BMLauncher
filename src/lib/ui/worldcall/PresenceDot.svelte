<script lang="ts">
	import type { Presence } from './FriendProfiles.svelte.ts';

	let { mode }: { mode: Presence } = $props();
</script>

<span class={mode} aria-hidden="true"></span>

<style>
	span { position: absolute; bottom: var(--dot-inset, -1px); right: var(--dot-inset, -1px); width: 10px; height: 10px; border: 2px solid var(--dot-ring, var(--ui-surface)); border-radius: 50%; background: var(--ui-text-muted); box-sizing: content-box; }
	.online { background: #35bb81; }
	.quiet { background: #ee5969; }
	.quiet::after { content: ''; position: absolute; top: 4px; left: 2px; width: 6px; height: 2px; background: white; }
</style>
