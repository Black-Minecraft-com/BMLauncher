export type SortKey = 'name' | 'lastPlayed' | 'hours' | 'created' | 'modified' | 'loader' | 'game';

export type SortDir = 'asc' | 'desc';

export type GroupMode = 'none' | 'category' | 'loader' | 'game';

export type RowFacts = {
	name: string;
	loader: string | null;
	game: string;
};

export type SortableRow = {
	rowId: string;
	isFavorite: boolean;
	lastPlayed: number | null;
	totalSeconds: number;
	createdAt: number | null;
	modifiedAt: number | null;
};

export type CategoryRef = {
	categoryId: string;
	label: string;
	emoji: string | null;
	rowIds: readonly string[];
};

export type RowGroup<T> = {
	key: string;
	label: string;
	emoji: string | null;
	rows: T[];
};

export const SORT_KEYS: readonly SortKey[] = ['name', 'lastPlayed', 'hours', 'created', 'modified', 'loader', 'game'];

export const GROUP_MODES: readonly GroupMode[] = ['none', 'category', 'loader', 'game'];

export type DirKind = 'text' | 'time' | 'amount';

export const DIR_KIND: Record<SortKey, DirKind> = {
	name: 'text',
	loader: 'text',
	game: 'time',
	lastPlayed: 'time',
	created: 'time',
	modified: 'time',
	hours: 'amount'
};

export const DEFAULT_DIR: Record<SortKey, SortDir> = {
	name: 'asc',
	loader: 'asc',
	game: 'desc',
	lastPlayed: 'desc',
	created: 'desc',
	modified: 'desc',
	hours: 'desc'
};
