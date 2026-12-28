<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Fold from '#lib/ui/Fold.svelte';
	import Select from '#lib/ui/Select.svelte';
	import type { JavaDefault } from '../../JavaDefault.svelte.ts';

	let { choice, majors }: { choice: JavaDefault; majors: number[] } = $props();
	const own = $derived(majors.filter(major => choice.pathFor(major)));
</script>

{#if majors.length}
	<div class="own">
		<Fold title={t('settings.java.byMajor')} note={own.map(major => `Java ${major}`).join(', ')}>
			<p>{t('settings.java.byMajorHint')}</p>
			{#each majors as major (major)}
				<div class="line">
					<span>Java {major}</span>
					<div class="file">
						<Select value={choice.pathFor(major)} label={`Java ${major}`} disabled={choice.saving} options={choice.optionsFor(major)} onchange={value => choice.chooseFor(major, value)} />
					</div>
				</div>
			{/each}
		</Fold>
	</div>
{/if}

<style>
	.own { max-width: 550px; margin-top: 12px; }
	p { margin: 0 0 10px; color: var(--ui-text-soft); font-size: 12px; line-height: 1.5; }
	.line { display: flex; align-items: center; gap: 12px; margin-top: 8px; }
	.line span { flex: 0 0 56px; color: var(--ui-text-strong); font-size: 13px; font-weight: 600; }
	.file { flex: 1; min-width: 0; }
</style>
