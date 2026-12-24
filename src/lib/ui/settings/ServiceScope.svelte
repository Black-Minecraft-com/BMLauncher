<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';

	const SERVICES = ['minecraft', 'java', 'microsoft', 'modrinth', 'curseforge', 'ely', 'logs', 'backups'] as const;

	let {
		off,
		disabled = false,
		onchange
	}: { off: string[]; disabled?: boolean; onchange: (next: string[]) => void } = $props();

	function toggle(id: string, on: boolean) {
		const rest = off.filter((x) => x !== id);
		onchange(on ? rest : [...rest, id]);
	}
</script>

<div class="scope" class:scope--off={disabled}>
	<span class="scope__title">{t('settings.scope.title')}</span>
	<div class="scope__grid">
		{#each SERVICES as id (id)}
			<div class="scope__item" use:tip={{ text: t(`settings.scope.${id}.hint`), side: 'top' }}>
				<Switch checked={!off.includes(id)} {disabled} onchange={(on) => toggle(id, on)}>
					{t(`settings.scope.${id}`)}
				</Switch>
			</div>
		{/each}
	</div>
</div>

<style>
	.scope {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin-top: 4px;
		transition: opacity 0.15s ease;
	}

	.scope--off {
		opacity: 0.55;
	}

	.scope__title {
		color: var(--ui-text);
		font-size: 13px;
	}

	.scope__grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
		gap: 6px 18px;
	}

	.scope__item {
		min-width: 0;
	}
</style>
