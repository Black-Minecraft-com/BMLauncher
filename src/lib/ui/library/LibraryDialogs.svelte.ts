import { t } from '#lib/i18n/index.svelte.ts';
import {
	InstancesFacade,
	type InstanceCategoryDto,
	type InstanceListRowDto,
	type VersionTrackDto
} from '#lib/packages/instances/index.ts';
import { isCategoryEmoji } from '#lib/packages/instances/domain/emoji.ts';
import { displayName, errorText } from '#lib/ui/home/describe.ts';

export type CopyMode = 'fixed' | VersionTrackDto;

export type CopyForm = { source: string; label: string; nick: string; mode: CopyMode };

export type CategoryForm = {
	id: string | null;
	label: string;
	emoji: string;
	addRowId: string | null;
	icon: string | null;
	iconPreview: string | null;
};

export type LibraryDialogHost = {
	categories: () => readonly InstanceCategoryDto[];
	primaries: () => readonly InstanceListRowDto[];
	refresh: () => Promise<void>;
	onCategoryCreated: (id: string) => void;
	report: (message: string) => void;
};

export class LibraryDialogs {
	copy = $state<CopyForm | null>(null);
	rename = $state<{ row: InstanceListRowDto; label: string } | null>(null);
	removeRow = $state<InstanceListRowDto | null>(null);
	removeCategory = $state<InstanceCategoryDto | null>(null);
	category = $state<CategoryForm | null>(null);
	shortcutFor = $state<InstanceListRowDto | null>(null);
	error = $state<string | null>(null);
	creating = $state(false);

	private readonly instances = new InstancesFacade();

	constructor(private readonly host: LibraryDialogHost) {}

	get editingCategory(): InstanceCategoryDto | null {
		const id = this.category?.id;
		return id ? (this.host.categories().find((c) => c.categoryId === id) ?? null) : null;
	}

	openCopy(source?: string) {
		this.error = null;
		const from = source ?? this.host.primaries()[0]?.sourceVersionId ?? '';
		this.copy = { source: from, label: '', nick: '', mode: from ? 'fixed' : 'release' };
	}

	openRename(row: InstanceListRowDto) {
		this.error = null;
		this.rename = { row, label: displayName(row) };
	}

	openNewCategory(addRowId: string | null) {
		this.error = null;
		this.category = { id: null, label: '', emoji: '', addRowId, icon: null, iconPreview: null };
	}

	openEditCategory(cat: InstanceCategoryDto) {
		this.error = null;
		this.category = { id: cat.categoryId, label: cat.label, emoji: cat.emoji ?? '', addRowId: null, icon: null, iconPreview: null };
	}

	closeAll() {
		this.copy = null;
		this.rename = null;
		this.category = null;
	}

	async confirmCopy() {
		const d = this.copy;
		if (!d || this.creating) return;
		const label = d.label.trim();
		if (d.mode === 'fixed' && !d.source) return void (this.error = t('instances.error.noVersion'));
		if (!label) return void (this.error = t('instances.error.noName'));
		this.error = null;
		this.creating = true;
		try {
			const nick = d.nick.trim() || null;
			if (d.mode === 'fixed') await this.instances.createCopy({ sourceVersionId: d.source, label, nick });
			else await this.instances.createTracking({ label, nick, track: d.mode });
			this.copy = null;
			await this.host.refresh();
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.creating = false;
		}
	}

	async confirmRename() {
		const d = this.rename;
		if (!d) return;
		const label = d.label.trim();
		if (!label) return void (this.error = t('instances.error.emptyName'));
		try {
			await this.instances.rename(d.row.rowId, label);
			this.rename = null;
			await this.host.refresh();
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async confirmCategory() {
		const d = this.category;
		if (!d) return;
		const label = d.label.trim();
		const emoji = d.emoji.trim() || null;
		if (!label) return void (this.error = t('instances.error.noCategoryName'));
		if (emoji && !isCategoryEmoji(emoji)) return void (this.error = t('instances.error.emojiInvalid'));
		const taken = this.host.categories().some((c) => c.categoryId !== d.id && c.label.toLowerCase() === label.toLowerCase());
		if (taken) return void (this.error = t('instances.error.categoryExists'));
		try {
			if (d.id) {
				await this.instances.categoryUpdate(d.id, label, emoji);
				this.category = null;
				await this.host.refresh();
				return;
			}
			const created = await this.instances.categoryCreate(label, emoji);
			if (d.icon) await this.instances.categoryIconSet(created.categoryId, d.icon);
			if (d.addRowId) await this.instances.categoryAddRow(created.categoryId, d.addRowId);
			this.category = null;
			await this.host.refresh();
			this.host.onCategoryCreated(created.categoryId);
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async confirmRemoveRow() {
		const row = this.removeRow;
		this.removeRow = null;
		if (row) await this.attempt(() => this.instances.deleteRow(row.rowId));
	}

	async confirmRemoveCategory() {
		const cat = this.removeCategory;
		this.removeCategory = null;
		if (cat) await this.attempt(() => this.instances.categoryDelete(cat.categoryId));
	}

	async attempt(task: () => Promise<unknown>) {
		try {
			await task();
		} catch (e) {
			this.host.report(errorText(e));
		}
		await this.host.refresh();
	}

	async setCategoryIcon(png: string | null) {
		const d = this.category;
		if (!d) return;
		d.icon = png;
		d.iconPreview = png ? `data:image/png;base64,${png}` : null;
	}

	async saveCategoryIcon(categoryId: string, png: string | null) {
		await this.instances.categoryIconSet(categoryId, png);
		await this.host.refresh();
	}
}
