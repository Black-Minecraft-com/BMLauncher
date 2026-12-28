<script lang="ts">
	import { CaretsToAxisDashedVertical, Plus, Trash2 } from '@lucide/svelte';
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { backdrop, pictureUrl } from '#lib/ui/backdrop.svelte.ts';
	import { MAX_DIM, MIN_DIM, TURN_MINUTES, type TurnMinutes } from '#lib/ui/backdrop.ts';
	import { errorText } from '#lib/ui/home/describe.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import Select from '#lib/ui/Select.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import Slider from '#lib/ui/Slider.svelte';
	import { tip } from '#lib/ui/tooltip.ts';

	let error = $state<string | null>(null);
	let removing = $state<string | null>(null);
	const turns = $derived<{ value: TurnMinutes | ''; label: string }[]>([
		{ value: '', label: t('settings.backdrop.turnOff') },
		...TURN_MINUTES.map((value) => ({ value, label: t('settings.backdrop.minutes', { n: value }) }))
	]);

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
					<img class:mirrored={backdrop.flipped.includes(file)} src={pictureUrl(file)} alt="" loading="lazy" decoding="async" />
				</button>
				<div class="tools">
					<button
						type="button"
						class="tool"
						aria-label={t('settings.backdrop.flip')}
						aria-pressed={backdrop.flipped.includes(file)}
						use:tip={{ text: t('settings.backdrop.flip'), side: 'top' }}
						onclick={() => backdrop.flip(file)}
					>
						<CaretsToAxisDashedVertical size={14} />
					</button>
					<button
						type="button"
						class="tool"
						aria-label={t('settings.backdrop.remove')}
						use:tip={{ text: t('settings.backdrop.remove'), side: 'top' }}
						onclick={() => (removing = file)}
					>
						<Trash2 size={14} />
					</button>
				</div>
			</div>
		{/each}
		<button type="button" class="picture picture--add" disabled={backdrop.busy} onclick={() => void run(backdrop.add(t('settings.backdrop.add')))}>
			<Plus size={18} />
			{t('settings.backdrop.add')}
		</button>
	</div>
	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}
	{#if backdrop.file}
		<div class="tune">
			<div class="line">
				<span>{t('settings.backdrop.dim')}</span>
				<div class="line__slider">
					<Slider
						slim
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
				<b>{backdrop.dim}%</b>
			</div>
			{#if backdrop.files.length > 1}
				<div class="line">
					<span>{t('settings.backdrop.turn')}</span>
					<div class="line__select">
						<Select
							value={backdrop.turning ? backdrop.minutes : ''}
							options={turns}
							label={t('settings.backdrop.turn')}
							onchange={(m) => (m ? backdrop.every(m) : backdrop.turn(false))}
						/>
					</div>
				</div>
			{/if}
		</div>
	{/if}
</SettingsGroup>

{#if removing}
	{@const file = removing}
	<ConfirmDelete
		above
		title={t('settings.backdrop.removeTitle')}
		text={t('settings.backdrop.removeText')}
		onconfirm={() => void run(backdrop.remove(file))}
		onclose={() => (removing = null)}
	/>
{/if}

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

	.picture img.mirrored {
		transform: scaleX(-1);
	}

	.tools {
		position: absolute;
		top: 6px;
		right: 6px;
		display: flex;
		border-radius: 8px;
		background: var(--ui-surface);
	}

	.tool {
		display: grid;
		place-items: center;
		width: 28px;
		height: 26px;
		padding: 0;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.tool:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.tool[aria-pressed='true'] {
		color: var(--ui-accent);
	}

	.tune {
		display: grid;
		gap: 2px;
		max-width: 420px;
		margin-top: 12px;
		padding: 6px 12px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface-hover);
	}

	.line {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 38px;
		color: var(--ui-text);
		font-size: 13px;
		font-weight: 600;
	}

	.line > span {
		flex: 1;
		min-width: 0;
	}

	.line b {
		width: 34px;
		color: var(--ui-text-soft);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		text-align: right;
	}

	.line__slider {
		flex: 0 0 150px;
	}

	.line__select {
		flex: 0 0 118px;
	}
</style>
