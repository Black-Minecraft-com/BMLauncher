import { DEFAULT_SKINS, defaultChoice } from '../api.ts';
import { currentSkin } from '../current.svelte.ts';
import { wardrobe } from '../cosmetics/wardrobe.svelte.ts';
import { pseudo } from '../pseudo/pseudo.svelte.ts';
import { skinUi } from '../skinUi.svelte.ts';
import { CapeConflict } from './capeConflict.svelte.ts';
import { LeaveGuard } from './leaveGuard.svelte.ts';
import { SkinEditor } from './skinEditor.svelte.ts';
import { SkinShelf } from './skinShelf.svelte.ts';
import { SkinTrial } from './skinTrial.svelte.ts';
import { t } from '#lib/i18n/index.svelte.ts';
import { StageControls } from './stageControls.svelte.ts';

export class SkinsPage {
	readonly shelf = new SkinShelf();
	readonly trial = new SkinTrial(this.shelf);
	readonly editor = new SkinEditor(this.shelf, this.trial);
	readonly capes = new CapeConflict(this.shelf, this.trial);
	readonly guard = new LeaveGuard(this.trial);
	readonly controls = new StageControls();
	removing = $state<{ id: string; name: string } | null>(null);
	readonly stage = $derived.by(() => {
		if (skinUi.tab === 'pseudo' && pseudo.dataUrl && !this.trial.value) return { skin: pseudo.dataUrl, variant: pseudo.variant, cape: wardrobe.drape ?? currentSkin.cape };
		const { loading, profile } = this.shelf;
		if ((loading || !profile) && !this.trial.value) return { skin: currentSkin.url, variant: currentSkin.variant, cape: wardrobe.drape ?? currentSkin.cape };
		const { shown, shownCape } = this.trial;
		return { skin: shown.url, variant: shown.variant, cape: (this.trial.value?.changeCape ? null : wardrobe.drape) ?? shownCape?.dataUrl ?? null };
	});
	readonly stageName = $derived.by(() => {
		if (this.trial.value) return this.trial.value.choice.name;
		const own = pseudo.able ? pseudo.library.findIndex((l) => l.dataUrl === pseudo.dataUrl) : -1;
		return own < 0 ? this.shelf.displayName : t('pseudo.libraryName', { n: pseudo.library.length - own });
	});
	readonly stageUrl = $derived(this.stage.skin ?? defaultChoice(DEFAULT_SKINS[0]).url);

	async load() {
		this.trial.drop();
		await this.shelf.load();
	}

	async addFiles(files: FileList | File[] | null) {
		const choice = await this.shelf.add(files);
		if (choice) this.trial.pick(choice);
	}
}
