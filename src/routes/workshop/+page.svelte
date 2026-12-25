<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { ART } from '#lib/workshop/art.ts';
	import ToolArt from '#lib/workshop/ToolArt.svelte';
	import { TOOLS } from '#lib/workshop/tools.ts';
</script>

<div class="page">
	<PixelSays cat>{t('workshop.hello')}</PixelSays>
	<div class="tools">
		{#each TOOLS as { id, icon: Icon, open } (id)}
			<button type="button" class="tool tool--{id}" onclick={open}>
				<span class="tool__art"><ToolArt art={ART[id]} /></span>
				<span class="tool__text">
					<span class="tool__name"><Icon size={20} />{t(`workshop.${id}.title`)}</span>
					<span class="tool__about">{t(`workshop.${id}.about`)}</span>
				</span>
			</button>
		{/each}
	</div>
</div>

<style>
	.page {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 24px;
		min-height: 0;
		overflow: hidden auto;
		padding: 4px 6px 10px 2px;
	}

	.tools {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
		gap: 20px;
		max-width: 1080px;
	}

	.tool {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		padding: 0;
		border: 0;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-sticker);
		color: var(--ui-text);
		font: inherit;
		text-align: left;
		cursor: pointer;
		transition: transform 0.22s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.tool:hover {
		background: var(--ui-surface-hover);
		transform: translateY(-4px) rotate(-0.6deg);
	}

	.tool:active {
		transform: scale(0.98);
	}

	.tool__art {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 210px;
		box-sizing: border-box;
		padding: 18px;
		background: #3a4152;
	}

	.tool--skins .tool__art {
		background: #4a3d52;
	}

	.tool__text {
		display: grid;
		gap: 6px;
		padding: 16px 18px 19px;
	}

	.tool__name {
		display: flex;
		align-items: center;
		gap: 9px;
		color: var(--ui-text-strong);
		font: 800 19px/1.3 var(--ui-head);
	}

	.tool__about {
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.5;
	}
</style>
