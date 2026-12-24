<script lang="ts">
	import { setSidebarFolded, sidebarFold } from './sidebarFold.svelte';
	import { SidebarPull } from './sidebarPull.ts';

	let { pull = $bindable() }: { pull: SidebarPull | null } = $props();

	function grab(e: PointerEvent & { currentTarget: HTMLElement }) {
		if (e.button !== 0) return;
		e.preventDefault();
		e.currentTarget.setPointerCapture(e.pointerId);
		pull = SidebarPull.start(sidebarFold.folded, e.clientX, e.timeStamp);
	}

	function release(e: PointerEvent) {
		if (!pull) return;
		const folds = pull.folds(e.timeStamp);
		pull = null;
		if (folds !== sidebarFold.folded) setSidebarFolded(folds);
	}
</script>

<div class="edge" aria-hidden="true">
	<div
		class="edge__grip"
		role="presentation"
		onpointerdown={grab}
		onpointermove={(e) => (pull = pull?.to(e.clientX, e.timeStamp) ?? null)}
		onpointerup={release}
		onlostpointercapture={() => (pull = null)}
		ondblclick={() => setSidebarFolded(!sidebarFold.folded)}
	></div>
</div>

<style>
	.edge {
		position: relative;
		z-index: 5;
		flex-shrink: 0;
		width: 0;
	}

	.edge__grip {
		position: absolute;
		inset: 0 -4px 0 -7px;
		cursor: ew-resize;
		touch-action: none;
	}
</style>
