<script lang="ts">
	import { Search } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';

	let { query = $bindable() }: { query: string } = $props();
</script>

<header class="head">
	<h1 class="head__title">{t('instances.title')}</h1>
	<label class="search">
		<Search size={15} />
		<input class="search__input" type="search" placeholder={t('instances.search')} bind:value={query} />
	</label>
</header>

<style>
	.head {
		container-type: inline-size;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px 12px;
	}

	@container (max-width: 1120px) {
		.search {
			width: 180px;
		}
	}

	.head__title {
		margin: 0;
		margin-right: auto;
		color: var(--ui-text-strong);
		font-size: 20px;
		font-weight: 600;
	}

	.search {
		display: flex;
		align-items: center;
		gap: 6px;
		width: 220px;
		padding: 0 10px;
		border-radius: 8px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.search__input {
		flex: 1;
		min-width: 0;
		padding: 7px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
	}
</style>
