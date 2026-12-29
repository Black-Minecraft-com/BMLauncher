<script lang="ts">
	import { WifiOff } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';

	let { kind, silent = false }: { kind: 'microsoft' | 'ely' | 'offline'; silent?: boolean } = $props();

	const label = $derived(kind === 'microsoft' ? t('accounts.kind.licensed') : kind === 'ely' ? 'Ely.by' : t('accounts.kind.offline'));
</script>

<span class="mark" role={silent ? undefined : 'img'} aria-label={silent ? undefined : label} aria-hidden={silent ? 'true' : undefined}>
	{#if kind === 'microsoft'}
		<svg viewBox="0 0 14 14" width="12" height="12" aria-hidden="true">
			<rect x="0" y="0" width="6.5" height="6.5" fill="#f25022" />
			<rect x="7.5" y="0" width="6.5" height="6.5" fill="#7fba00" />
			<rect x="0" y="7.5" width="6.5" height="6.5" fill="#00a4ef" />
			<rect x="7.5" y="7.5" width="6.5" height="6.5" fill="#ffb900" />
		</svg>
	{:else if kind === 'ely'}
		<svg viewBox="0 0 14 14" width="14" height="14" aria-hidden="true">
			<rect width="14" height="14" rx="3.5" fill="#1f8a4c" />
			<path d="M4 3h6v2H6.2v1.1h3.2v1.8H6.2V9H10v2H4z" fill="#fff" />
		</svg>
	{:else}
		<WifiOff size={13} />
	{/if}
</span>

<style>
	.mark {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 14px;
		height: 14px;
		color: var(--ui-text-muted);
	}
</style>
