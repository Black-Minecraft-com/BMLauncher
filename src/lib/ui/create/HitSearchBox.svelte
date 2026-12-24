<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { Search } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { Hit } from '#lib/ui/catalog/types.ts';
	import type { PackSearch } from './PackSearch.svelte.ts';

	let { search, label, placeholder, onpick }: { search: PackSearch; label: string; placeholder: string; onpick: (hit: Hit) => void } = $props();

	function under(list: HTMLElement) {
		const box = list.parentElement as HTMLElement;
		const place = () => {
			const r = box.getBoundingClientRect();
			list.style.top = `${r.bottom + 4}px`;
			list.style.left = `${r.left}px`;
			list.style.width = `${r.width}px`;
			list.style.maxHeight = `${Math.max(120, Math.min(260, window.innerHeight - r.bottom - 16))}px`;
		};
		place();
		window.addEventListener('resize', place);
		window.addEventListener('scroll', place, true);
		return {
			destroy() {
				window.removeEventListener('resize', place);
				window.removeEventListener('scroll', place, true);
			}
		};
	}
</script>

<div class="find">
	<label class="box">
		<Search size={15} />
		<input
			class="box__input"
			type="search"
			aria-label={label}
			{placeholder}
			value={search.query}
			oninput={(e) => search.input(e.currentTarget.value)}
			onfocus={() => search.query.trim().length > 1 && (search.open = true)}
		/>
		{#if search.busy}<PixelRunner size={14} />{/if}
	</label>
	{#if search.open}
		<ul class="hits" use:under role="listbox" aria-label={label}>
			{#each search.hits as hit (hit.projectId)}
				<li>
					<button type="button" class="hit" role="option" aria-selected="false" onclick={() => (search.close(), onpick(hit))}>
						{#if hit.iconUrl}<img class="hit__icon" src={hit.iconUrl} alt="" width="26" height="26" />{:else}<span class="hit__icon"></span>{/if}
						<span class="hit__title">{hit.title}</span>
						<span class="hit__by">{hit.author}</span>
					</button>
				</li>
			{:else}
				{#if !search.busy}<li class="hits__none">{t('common.nothingFound')}</li>{/if}
			{/each}
		</ul>
	{/if}
</div>

<style>
	.find {
		position: relative;
	}

	.box {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 0 12px;
		border-radius: 10px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.box__input {
		flex: 1;
		min-width: 0;
		padding: 10px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
	}

	.hits {
		position: fixed;
		z-index: 60;
		box-sizing: border-box;
		margin: 0;
		padding: 4px;
		overflow-y: auto;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
		list-style: none;
	}

	.hits__none {
		padding: 10px;
		color: var(--ui-text-muted);
		font-size: 13px;
		text-align: center;
	}

	.hit {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 6px 8px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.hit:hover {
		background: var(--ui-surface-hover);
	}

	.hit__icon {
		width: 26px;
		height: 26px;
		flex-shrink: 0;
		border-radius: 6px;
		background: var(--ui-field);
	}

	.hit__title {
		flex: 1;
		overflow: hidden;
		color: var(--ui-text-strong);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.hit__by {
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
