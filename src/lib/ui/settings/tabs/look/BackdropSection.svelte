<script lang="ts">
	import { Plus, Trash2 } from '@lucide/svelte';
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { backdrop, pictureUrl } from '#lib/ui/backdrop.svelte.ts';
	import { MAX_DIM, MIN_DIM, TURN_MINUTES } from '#lib/ui/backdrop.ts';
	import { errorText } from '#lib/ui/home/describe.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import Slider from '#lib/ui/Slider.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';

	let error = $state<string | null>(null);
	const minutes = $derived(TURN_MINUTES.map((id) => ({ id, label: t('settings.backdrop.minutes', { n: id }) })));

	onMount(() => void backdrop.load());

	async function run(work: Promise<void>) {
		error = null;
		try {
			await work;
		} catch (e) {
			error = errorText(e);
			void backdrop.load();
		}
	}
</script>

<SettingsGroup title={t('settings.backdrop.title')} hint={t('settings.backdrop.hint')}>
	<div class="pictures">
		<button type="button" class="picture picture--none" class:picture--on={!backdrop.file} aria-pressed={!backdrop.file} onclick={() => backdrop.choose(null)}>
			{t('settings.backdrop.none')}
		</button>
		{#each backdrop.files as file, i (file)}
			<div class="cell">
				<button
					type="button"
					class="picture"
					class:picture--on={backdrop.file === file}
					aria-pressed={backdrop.file === file}
					aria-label={t('settings.backdrop.number', { n: i + 1 })}
					onclick={() => backdrop.choose(file)}
				>
					<img src={pictureUrl(file)} alt="" loading="lazy" decoding="async" />
				</button>
				<button
					type="button"
					class="ui-icon-btn bin"
					aria-label={t('settings.backdrop.remove')}
					use:tip={{ text: t('settings.backdrop.remove'), side: 'top' }}
					onclick={() => void run(backdrop.remove(file))}
				>
					<Trash2 size={14} />
				</button>
			</div>
		{/each}
		<button type="button" class="picture picture--add" disabled={backdrop.busy} onclick={() => void run(backdrop.add(t('settings.backdrop.add')))}>
			<Plus size={18} />
			{t('settings.backdrop.add')}
		</button>
	</div>
	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}
	{#if backdrop.file}
		<div class="more">
			<span class="label">{t('settings.backdrop.dim')}</span>
			<Slider
				value={backdrop.dim}
				min={MIN_DIM}
				max={MAX_DIM}
				step={5}
				label={t('settings.backdrop.dim')}
				valueText={`${backdrop.dim}%`}
				tone="var(--ui-accent)"
				oninput={(v) => (backdrop.dim = v)}
				onchange={(v) => {
					backdrop.dim = v;
					backdrop.save();
				}}
			/>
		</div>
		{#if backdrop.files.length > 1}
			<div class="more">
				<Switch checked={backdrop.turning} hint={t('settings.backdrop.turnHint')} onchange={(on) => backdrop.turn(on)}>{t('settings.backdrop.turn')}</Switch>
				{#if backdrop.turning}
					<Segments items={minutes} value={backdrop.minutes} label={t('settings.backdrop.turn')} onpick={(m) => backdrop.every(m)} />
				{/if}
			</div>
		{/if}
	{/if}
</SettingsGroup>

<style>
	.pictures {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
		gap: 10px;
		margin-top: 8px;
	}

	.cell {
		position: relative;
	}

	.picture {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		width: 100%;
		height: 84px;
		padding: 0;
		overflow: hidden;
		border: 2px solid transparent;
		border-radius: var(--ui-radius);
		background: var(--ui-chip);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
		transition:
			border-color 0.15s ease,
			color 0.15s ease;
	}

	.picture:hover {
		border-color: var(--ui-line);
		color: var(--ui-text-strong);
	}

	.picture--on,
	.picture--on:hover {
		border-color: var(--ui-accent);
		color: var(--ui-text-strong);
	}

	.picture--add {
		border: 2px dashed var(--ui-line);
		background: transparent;
	}

	.picture img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.bin {
		position: absolute;
		top: 6px;
		right: 6px;
		background: var(--ui-surface);
	}

	.more {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 8px;
		margin-top: 14px;
	}

	.more > :global(.segments) {
		align-self: flex-start;
		max-width: 100%;
	}

	.label {
		color: var(--ui-text-soft);
		font-size: 13px;
	}
</style>
