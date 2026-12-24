<script lang="ts">
	import type { Action } from 'svelte/action';
	import { browser } from '$app/env';
	import { onMount, tick } from 'svelte';
	import type { MinecraftVersionBriefDto } from '#lib/packages/home/index.ts';
	import {
		formatVersionOptionLabel,
		isModLoaderFlavor,
		versionOptionKind
	} from '#lib/versionOptionUi.ts';

	export let controlId: string;
	export let versions: MinecraftVersionBriefDto[];
	export let selectedId: string | null;
	export let disabled = false;
	export let installedIds: Set<string>;
	export let onPick: (id: string) => void;

	const portalToBody: Action<HTMLElement> = (node) => {
		document.body.appendChild(node);
		return {
			destroy() {
				node.remove();
			}
		};
	};

	let open = false;
	let comboboxRoot: HTMLDivElement | undefined;
	let triggerEl: HTMLDivElement | undefined;
	let panelEl: HTMLDivElement | undefined;
	let searchInputEl: HTMLInputElement | undefined;
	let panelTop = 0;
	let panelLeft = 0;
	let panelW = 0;

	let searchExplicit = false;
	let filterQuery = '';

	function resetSearch() {
		filterQuery = '';
		searchExplicit = false;
	}

	function close() {
		open = false;
		resetSearch();
	}

	function onTriggerClick(e: MouseEvent) {
		if (disabled || versions.length === 0) return;
		const t = e.target;
		if (!open) {
			open = true;
			return;
		}
		if (t instanceof HTMLInputElement && t.classList.contains('version-combobox__search')) return;
		searchExplicit = true;
		void tick().then(() => {
			searchInputEl?.focus();
			const len = filterQuery.length;
			searchInputEl?.setSelectionRange(len, len);
		});
	}

	function pick(id: string) {
		onPick(id);
		close();
	}

	$: selected = selectedId ? versions.find((v) => v.id === selectedId) : undefined;
	$: triggerLabel = selected ? formatVersionOptionLabel(selected) : '—';

	$: showSearchInTrigger =
		open && (searchExplicit || filterQuery.length > 0);

	function rowMatches(v: MinecraftVersionBriefDto, q: string): boolean {
		if (v.id.toLowerCase().includes(q)) return true;
		return formatVersionOptionLabel(v).toLowerCase().includes(q);
	}

	$: rawQ = filterQuery.trim().toLowerCase();
	$: filteredVersions = !rawQ ? versions : versions.filter((v) => rowMatches(v, rawQ));

	function onTriggerKeydown(e: KeyboardEvent) {
		if (disabled) return;
		if (e.key === 'Escape' && open) {
			e.preventDefault();
			if (filterQuery.trim()) {
				resetSearch();
				return;
			}
			close();
			return;
		}
		if (!open && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
			e.preventDefault();
			open = true;
			return;
		}
		if (!open && (e.key === 'Enter' || e.key === ' ')) {
			e.preventDefault();
			open = true;
		}
	}

	function onSearchKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.preventDefault();
			if (filterQuery.trim()) resetSearch();
			else close();
		}
	}

	function onGlobalKeydown(e: KeyboardEvent) {
		if (!open || disabled) return;
		if (e.defaultPrevented) return;
		const t = e.target;
		if (t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement || t instanceof HTMLSelectElement) {
			if (t !== searchInputEl) return;
			return;
		}

		if (e.key === 'Escape') return;

		if (e.ctrlKey || e.metaKey || e.altKey) return;
		if (e.isComposing) return;

		if (e.key === 'Backspace') {
			if (filterQuery.length > 0) {
				e.preventDefault();
				filterQuery = filterQuery.slice(0, -1);
				searchExplicit = true;
			}
			return;
		}

		if (e.key.length === 1 && /[0-9.]/.test(e.key)) {
			e.preventDefault();
			filterQuery += e.key;
			searchExplicit = true;
			void tick().then(() => {
				searchInputEl?.focus();
				const len = filterQuery.length;
				searchInputEl?.setSelectionRange(len, len);
			});
		}
	}

	function syncPanelGeom() {
		if (!browser || !triggerEl || !panelEl?.isConnected) return;
		const r = triggerEl.getBoundingClientRect();
		panelTop = r.bottom;
		panelLeft = r.left;
		panelW = r.width;
	}

	$: if (open && browser) {
		void tick().then(() =>
			requestAnimationFrame(() => {
				syncPanelGeom();
				requestAnimationFrame(() => syncPanelGeom());
			})
		);
	}

	onMount(() => {
		if (!browser) return;
		let cancelled = false;

		const onPointer = (e: PointerEvent) => {
			const t = e.target;
			if (!(t instanceof Node)) return;
			if (!panelEl?.isConnected) return;
			if (comboboxRoot?.contains(t) || panelEl.contains(t)) return;
			if (filterQuery.trim()) {
				resetSearch();
				return;
			}
			close();
		};
		document.addEventListener('pointerdown', onPointer, true);
		document.addEventListener('keydown', onGlobalKeydown, true);

		const onReposition = () => syncPanelGeom();
		window.addEventListener('resize', onReposition);

		let scrollEl: HTMLElement | null = null;
		void tick().then(() => {
			if (cancelled) return;
			scrollEl = triggerEl?.closest('.view') ?? null;
			if (cancelled) return;
			scrollEl?.addEventListener('scroll', onReposition, { passive: true });
		});

		return () => {
			cancelled = true;
			document.removeEventListener('pointerdown', onPointer, true);
			document.removeEventListener('keydown', onGlobalKeydown, true);
			window.removeEventListener('resize', onReposition);
			scrollEl?.removeEventListener('scroll', onReposition);
		};
	});
</script>

<div
	bind:this={comboboxRoot}
	class="version-combobox"
	class:version-combobox--open={open}
	class:version-combobox--disabled={disabled}
>
	<div
		bind:this={triggerEl}
		id={controlId}
		class="version-combobox__trigger"
		role="button"
		tabindex={disabled ? -1 : 0}
		aria-haspopup="listbox"
		aria-expanded={open}
		aria-disabled={disabled}
		on:click={onTriggerClick}
		on:keydown={onTriggerKeydown}
	>
		{#if showSearchInTrigger}
			<input
				bind:this={searchInputEl}
				class="version-combobox__search"
				type="text"
				inputmode="decimal"
				autocomplete="off"
				spellcheck="false"
				aria-label="Поиск версии"
				bind:value={filterQuery}
				on:click|stopPropagation
				on:keydown={onSearchKeydown}
			/>
		{:else}
			<span class="version-combobox__trigger-text">{triggerLabel}</span>
		{/if}
		<span class="version-combobox__chev" aria-hidden="true"></span>
	</div>
	{#if open && !disabled && versions.length > 0}
		<div
			bind:this={panelEl}
			use:portalToBody
			class="version-combobox__panel"
			role="presentation"
			style="top:{panelTop}px;left:{panelLeft}px;width:{panelW}px;"
		>
			<ul class="version-combobox__scroll" role="listbox">
				{#if filteredVersions.length === 0}
					<li class="version-combobox__empty" role="presentation">Нет совпадений</li>
				{:else}
					{#each filteredVersions as v (v.id)}
						{@const vk = versionOptionKind(v.versionType)}
						{@const modFlavor = isModLoaderFlavor(v.versionType)}
						{@const vin = installedIds.has(v.id)}
						<li role="presentation">
							<button
								type="button"
								id="ver-opt-{v.id}"
								class="version-combobox__row ver-opt"
								class:ver-opt--release={vk === 'release'}
								class:ver-opt--snapshot={vk === 'snapshot'}
								class:ver-opt--archive={vk === 'archive'}
								class:ver-opt--other={vk === 'other'}
								class:ver-opt--mod-flavor={modFlavor}
								class:ver-opt--installed={vin}
								class:ver-opt--snapshot-pending={vk === 'snapshot' && !vin}
								class:ver-opt--current={v.id === selectedId}
								role="option"
								aria-selected={v.id === selectedId}
								on:click={() => pick(v.id)}
							>
								<span class="ver-opt__tick" aria-hidden="true">{#if vin}✓{/if}</span>
								<span class="ver-opt__label">{formatVersionOptionLabel(v)}</span>
							</button>
						</li>
					{/each}
				{/if}
			</ul>
		</div>
	{/if}
</div>

<style>
	.version-combobox {
		position: relative;
		flex: 1;
		min-width: 0;
		min-height: 36px;
		z-index: 0;
	}

	.version-combobox--open {
		z-index: 80;
	}

	.version-combobox__trigger {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		width: 100%;
		min-height: 36px;
		padding: 7px 11px;
		border: none;
		border-radius: 10px;
		font-size: 13px;
		font-family: inherit;
		text-align: left;
		cursor: pointer;
		color: inherit;
		background: rgb(22, 26, 38);
		box-shadow: none;
		transition: background-color 0.15s ease, border-radius 0.12s ease;
	}

	.version-combobox--open .version-combobox__trigger {
		border-radius: 10px 10px 0 0;
	}

	.version-combobox__trigger:hover:not([aria-disabled='true']) {
		background-color: rgb(27, 31, 45);
	}

	.version-combobox__trigger:focus {
		outline: none;
	}

	.version-combobox__trigger:focus-visible {
		box-shadow: 0 0 0 1px var(--color-focus-ring-soft, rgb(var(--ui-accent-rgb) / 0.22));
	}

	.version-combobox--disabled .version-combobox__trigger {
		opacity: 0.45;
		cursor: not-allowed;
		pointer-events: none;
	}

	.version-combobox__trigger-text {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.version-combobox__search {
		flex: 1;
		min-width: 0;
		border: none;
		padding: 0;
		margin: 0;
		font: inherit;
		font-size: inherit;
		color: inherit;
		background: transparent;
		outline: none;
		caret-color: rgb(var(--ui-accent-rgb) / 0.95);
	}

	.version-combobox__search::placeholder {
		color: transparent;
	}

	.version-combobox__chev {
		flex-shrink: 0;
		width: 0;
		height: 0;
		border-left: 4px solid transparent;
		border-right: 4px solid transparent;
		border-top: 5px solid rgba(248, 250, 255, 0.38);
		margin-top: 1px;
		transition: transform 0.15s ease;
	}

	.version-combobox--open .version-combobox__chev {
		transform: rotate(180deg);
	}

	.version-combobox__panel {
		position: fixed;
		z-index: 9000;
		margin: 0;
		padding: 0;
		background: rgb(22, 26, 38);
		border-radius: 0 0 4px 4px;
		overflow: hidden;
		box-shadow: 0 18px 40px rgba(0, 0, 0, 0.35);
	}

	.version-combobox__scroll {
		list-style: none;
		margin: 0;
		padding: 2px 0 3px;
		max-height: min(52vh, 320px);
		overflow-y: auto;
		scrollbar-width: thin;
		scrollbar-color: rgba(255, 255, 255, 0.16) transparent;
	}

	.version-combobox__scroll::-webkit-scrollbar {
		width: 6px;
	}

	.version-combobox__scroll::-webkit-scrollbar-track {
		background: transparent;
		margin-block: 4px;
	}

	.version-combobox__scroll::-webkit-scrollbar-thumb {
		background: rgba(255, 255, 255, 0.18);
		border-radius: 999px;
	}

	.version-combobox__scroll::-webkit-scrollbar-thumb:hover {
		background: rgba(255, 255, 255, 0.26);
	}

	.version-combobox__empty {
		padding: 10px 12px;
		font-size: 12px;
		color: var(--color-text-muted, rgba(248, 250, 255, 0.45));
	}

	.version-combobox__row {
		display: flex;
		align-items: center;
		gap: 4px;
		width: calc(100% - 8px);
		margin: 1px 4px;
		padding: 7px 9px;
		border: none;
		border-radius: 3px;
		font-size: 13px;
		font-family: inherit;
		font-weight: inherit;
		text-align: left;
		cursor: pointer;
		color: inherit;
		background: transparent;
		transition: background 0.12s ease;
	}

	.version-combobox__row:hover {
		background: rgba(255, 255, 255, 0.06);
	}

	.ver-opt__tick {
		flex-shrink: 0;
		min-width: 1.1em;
		text-align: center;
		font-size: 12px;
		font-weight: 700;
		line-height: 1;
		color: rgba(110, 220, 160, 0.92);
	}

	.ver-opt__label {
		flex: 1;
		min-width: 0;
	}

	.version-combobox__row.ver-opt--mod-flavor .ver-opt__label {
		padding-inline-start: 1.1em;
	}

	.version-combobox__row.ver-opt--snapshot-pending {
		background-color: rgb(8, 10, 16);
		color: rgba(198, 204, 216, 0.88);
	}

	.version-combobox__row.ver-opt--installed.ver-opt--release {
		font-weight: 650;
		background: linear-gradient(90deg, rgba(255, 255, 255, 0.1), rgba(255, 255, 255, 0.035));
	}

	.version-combobox__row.ver-opt--installed.ver-opt--snapshot {
		font-weight: 650;
		background: linear-gradient(
			90deg,
			rgba(130, 185, 255, 0.34),
			rgba(88, 145, 235, 0.14) 55%,
			rgba(70, 115, 210, 0.06)
		);
		color: rgb(245, 248, 255);
	}

	.version-combobox__row.ver-opt--installed.ver-opt--archive,
	.version-combobox__row.ver-opt--installed.ver-opt--other {
		font-weight: 600;
		background-color: rgba(255, 255, 255, 0.09);
	}

	.version-combobox__row.ver-opt--current {
		background: rgb(var(--ui-accent-rgb) / 0.1);
	}
</style>
