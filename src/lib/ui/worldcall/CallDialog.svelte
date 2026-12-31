<script lang="ts">
	import { BellOff, Phone, PhoneOff } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import Switch from '../Switch.svelte';
	import { profiles } from './FriendProfiles.svelte.ts';
	import { voice } from './VoiceCall.svelte.ts';

	function hush() {
		voice.end();
		void profiles.hush(true).catch(() => undefined);
	}

	const ringing = $derived(voice.phase === 'ringing');
	const dialing = $derived(voice.phase === 'dialing');
	const name = $derived(voice.current?.person.name ?? '');
	const direct = $derived(!!voice.current?.direct);
	const title = $derived(ringing ? 'voice.from' : dialing ? 'voice.to' : 'voice.call');
</script>

<Modal title={t(title, { name })} above onclose={() => voice.end()}>
	<PixelSays>{t(direct && !voice.hidden ? 'voice.direct' : 'voice.private', { name })}</PixelSays>
	{#if direct && !dialing}
		<Switch checked={voice.hidden} onchange={(on) => voice.hide(on)} hint={t('voice.hiddenHint')}>{t('worldCall.host.hidden')}</Switch>
	{/if}
	{#snippet actions()}
		{#if !dialing}
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => void voice.start()}><Phone size={15} /> {t(ringing ? 'voice.take' : 'friends.call')}</button>
		{/if}
		{#if ringing}
			<button type="button" class="ui-btn" onclick={hush}><BellOff size={15} /> {t('profile.quiet')}</button>
		{/if}
		<button type="button" class="ui-btn" onclick={() => voice.end()}><PhoneOff size={15} /> {t(ringing ? 'friends.no' : 'common.cancel')}</button>
	{/snippet}
</Modal>
