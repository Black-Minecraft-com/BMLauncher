<script lang="ts">
	import PixelBar from '#lib/ui/PixelBar.svelte';
	import { partOf } from '#lib/ui/pixelBar.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Select from '#lib/ui/Select.svelte';
	import type { JavaRuntimes } from '#lib/ui/settings/javaRuntimes.svelte.ts';

	let { java }: { java: JavaRuntimes } = $props();
</script>

{#if java.vendors.length}
	<p class="muted">{t('settings.java.vendorsHint')}</p>
	<div class="row">
		<Select
			value={java.vendor}
			label={t('settings.java.vendor')}
			disabled={java.locked}
			options={java.vendors.map((v) => ({ value: v.id, label: v.name }))}
			onchange={(v) => java.pickVendor(v)}
		/>
	</div>
	<p class="muted">{t('settings.java.aheadHint')}</p>
	<div class="row">
		<div class="row__narrow">
			<Select
				value={java.major}
				label={t('settings.java.version')}
				disabled={java.locked}
				options={[...java.majors].sort((a, b) => b - a).map((m) => ({
					value: m,
					label: `Java ${m}`,
					note: java.has(m) ? t('settings.java.alreadyHave') : undefined
				}))}
				onchange={(v) => (java.major = v)}
			/>
		</div>
		<button
			type="button"
			class="ui-btn ui-btn--accent"
			disabled={java.locked || java.has(java.major)}
			onclick={() => java.installPicked()}
		>
			{t('common.download')}
		</button>
	</div>
{/if}
{#if java.progress}
	<div class="progress">
		<PixelBar part={partOf(java.percent)} label={java.progressText} />
		<span class="muted">{java.progressText}</span>
	</div>
{/if}

<style>
	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.row {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-top: 8px;
	}

	.row__narrow {
		flex: 0 0 150px;
	}

	.progress {
		margin-top: 10px;
	}
</style>
