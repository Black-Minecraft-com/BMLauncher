<script lang="ts">
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { recordResult, recordTitle, type DoctorRecord } from './doctorText.ts';

	let { records }: { records: DoctorRecord[] } = $props();

	const day = (at: number) => new Date(at).toLocaleDateString(intlTag(), { day: 'numeric', month: 'short' });
</script>

<section>
	<h3 class="title">{t('doctor.history.title')}</h3>
	<ul class="history">
		{#each records as r (r.at)}
			<li class="history__item">
				<span class="history__day">{day(r.at)}</span>
				<span class="history__what">{recordTitle(r, t)}</span>
				<span class="history__result" class:history__result--good={r.outcome === 'helped'}>{recordResult(r, t)}</span>
			</li>
		{/each}
	</ul>
</section>

<style>
	.title {
		margin: 0 0 8px;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 700;
	}

	.history {
		display: flex;
		flex-direction: column;
		gap: 8px;
		max-height: 220px;
		margin: 0;
		padding: 0;
		overflow-y: auto;
		list-style: none;
	}

	.history__item {
		display: grid;
		grid-template-columns: 56px 1fr;
		column-gap: 10px;
		font-size: 13px;
	}

	.history__day {
		grid-row: span 2;
		color: var(--ui-text-muted);
	}

	.history__what {
		overflow-wrap: anywhere;
		color: var(--ui-text-strong);
	}

	.history__result {
		color: var(--ui-text-muted);
	}

	.history__result--good {
		color: var(--ui-success);
	}
</style>
