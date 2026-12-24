import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { ContentDrag } from './ContentDrag.svelte.ts';
import { GroupBook, type ContentGroup } from './groupBook.ts';

export class ContentGroups {
	book = $state(new GroupBook());
	editing = $state<string | null>(null);
	readonly drag: ContentDrag;

	private readonly rowIdOf: () => string;

	constructor(rowId: () => string) {
		this.rowIdOf = rowId;
		this.drag = new ContentDrag(this);
	}

	get hasAny(): boolean {
		return !this.book.empty;
	}

	async load() {
		try {
			const groups = await invoke<ContentGroup[]>('content_groups_load', { rowId: this.rowIdOf() });
			this.book = new GroupBook(groups);
		} catch {
			this.book = new GroupBook();
		}
	}

	createFrom(paths: readonly string[]): string {
		const id = ContentGroups.newId();
		const name = t('content.group.default', { n: this.book.groups.length + 1 });
		this.apply(this.book.create(id, name, paths));
		this.editing = id;
		return id;
	}

	move(paths: readonly string[], groupId: string | null) {
		if (paths.length === 0) return;
		this.apply(this.book.assign(paths, groupId));
	}

	rename(groupId: string, name: string) {
		this.editing = null;
		this.apply(this.book.rename(groupId, name));
	}

	toggle(groupId: string) {
		this.apply(this.book.toggle(groupId));
	}

	remove(groupId: string) {
		this.apply(this.book.remove(groupId));
	}

	prune(existing: ReadonlySet<string>, scope: string) {
		const next = this.book.prune(existing, scope);
		if (JSON.stringify(next.groups) !== JSON.stringify(this.book.groups)) this.apply(next);
	}

	place(paths: readonly string[], groupId: string | null, before: string | null) {
		if (paths.length === 0) return;
		const next = this.book.place(paths, groupId, before);
		if (next !== this.book) this.apply(next);
	}

	open(groupId: string) {
		if (this.book.groups.some((g) => g.id === groupId && g.collapsed)) this.apply(this.book.open(groupId));
	}

	private apply(next: GroupBook) {
		this.book = next;
		void invoke<ContentGroup[]>('content_groups_save', { rowId: this.rowIdOf(), groups: next.groups }).catch(() => {});
	}

	private static newId(): string {
		return `k${crypto.randomUUID().replace(/-/g, '').slice(0, 16)}`;
	}
}
