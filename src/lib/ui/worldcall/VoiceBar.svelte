<script lang="ts">
	import { Mic, MicOff, Phone, PhoneOff, PhoneIncoming, PhoneOutgoing } from '@lucide/svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { voice } from './VoiceCall.svelte.ts';

	const incoming = $derived(voice.phase === 'ringing');
	const live = $derived(voice.phase === 'live');
	const microphone = $derived(t(voice.muted ? 'voice.unmute' : 'voice.mute'));
	const hangup = $derived(t(incoming ? 'friends.no' : 'voice.end'));
</script>

<div class="voice">
	<span class:active={live} aria-hidden="true">
		{#if incoming}<PhoneIncoming size={16} />{:else if live}<Phone size={15} />{:else}<PhoneOutgoing size={16} />{/if}
	</span>
	<div class="who" aria-live="polite">
		<b>{voice.current?.person.name}</b>
		<small>{t(incoming ? 'voice.incoming' : live ? voice.muted ? 'voice.muted' : 'voice.live' : 'voice.dialing')}</small>
	</div>
	{#if incoming}
		<button class="accept" use:tip={{ text: t('voice.accept'), side: 'bottom' }} aria-label={t('voice.accept')} onclick={() => voice.start()}><Phone size={16} /></button>
	{:else if live}
		<button disabled={voice.changing} use:tip={{ text: microphone, side: 'bottom' }} aria-label={microphone} onclick={() => voice.toggleMic()}>
			{#if voice.muted}<MicOff size={16} />{:else}<Mic size={16} />{/if}
		</button>
	{/if}
	<button class="end" use:tip={{ text: hangup, side: 'bottom' }} aria-label={hangup} onclick={() => voice.end()}><PhoneOff size={16} /></button>
	{#if voice.error}
		<button class="error" onclick={() => voice.error = ''}>{t(voice.error)}</button>
	{/if}
</div>

<style>
	.voice {
		position: relative;
		display: flex;
		align-items: center;
		min-width: 0;
		gap: 6px;
		padding: 3px 4px 3px 10px;
		border-radius: 12px;
		background: var(--ui-surface);
	}
	.who { display: grid; min-width: 0; margin-right: 4px; }
	b, small { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
	b { font-size: 13px; color: var(--ui-text-strong); }
	small { font-size: 11px; }
	span, button { display: grid; place-items: center; }
	span { color: var(--ui-accent); }
	.active, .accept { color: #33bb88; }
	button {
		border: 0;
		color: var(--ui-text-strong);
		background: var(--ui-surface-hover);
		width: 29px;
		height: 29px;
		border-radius: 9px;
		cursor: pointer;
		flex-shrink: 0;
	}
	.accept { background: rgb(51 187 136 / .18); }
	.end { background: rgb(236 77 99 / .16); color: #ed516b; }
	button:hover { filter: brightness(1.2); }
	.error {
		z-index: 45;
		position: absolute;
		right: 0;
		top: calc(100% + 6px);
		background: var(--ui-surface);
		width: 240px;
		height: auto;
		font-size: 13px;
		padding: 12px;
		box-shadow: 0 8px 26px rgb(0 0 0 / .24);
	}
</style>
