<script lang="ts">
	import { page } from '$app/state';
	import SongEditor from '#lib/workshop/songs/SongEditor.svelte';
</script>

{#key page.url.search}<SongEditor />{/key}
