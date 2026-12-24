<script lang="ts">
	import { clickOutside, hint } from '#lib/packages/hint/index.ts';

	export let versionId: string;
	export let versionInstalled: boolean;
	export let disabled = false;
	export let onOpenLauncherFolder: () => void;
	export let onOpenMinecraftGameFolder: () => void;
	export let onOpenVersionFolder: () => void;

	let open = false;

	function toggle() {
		if (disabled) return;
		open = !open;
	}

	function close() {
		open = false;
	}
</script>

<div class="folder-trigger-wrap" use:clickOutside={close}>
	<button
		type="button"
		class="icon-folder-trigger"
		aria-expanded={open}
		aria-haspopup="menu"
		aria-label="Папки"
		{disabled}
		use:hint={{ text: 'Папки данных', placement: 'left' }}
		on:click={toggle}
	>
		<img src="/icons/folder.png" width="22" height="22" alt="" />
	</button>
	{#if open}
		<div class="folder-popover" role="menu">
			<button type="button" class="folder-popover__item" role="menuitem" on:click={() => { close(); onOpenLauncherFolder(); }}>
				Папка лаунчера (конфиг)
			</button>
			<button type="button" class="folder-popover__item" role="menuitem" on:click={() => { close(); onOpenMinecraftGameFolder(); }}>
				Корень Minecraft (общие assets)
			</button>
			<button
				type="button"
				class="folder-popover__item"
				role="menuitem"
				disabled={!versionInstalled}
				on:click={() => {
					if (!versionInstalled) return;
					close();
					onOpenVersionFolder();
				}}
			>
				Открыть папку версии{#if versionId} ({versionId}){/if}
			</button>
		</div>
	{/if}
</div>
