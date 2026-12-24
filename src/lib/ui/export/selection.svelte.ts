import { SvelteSet } from 'svelte/reactivity';
import type { CheckState, ExportNode } from './types';

export class ExportSelection {
	readonly nodes: ExportNode[];
	readonly #checked = new SvelteSet<string>();
	readonly #units = new Map<string, ExportNode>();

	constructor(nodes: ExportNode[], saved: string[] | null) {
		this.nodes = nodes;
		for (const top of nodes) for (const unit of ExportSelection.unitsOf(top)) this.#units.set(unit.path, unit);
		this.reset(saved);
	}

	static unitsOf(top: ExportNode): ExportNode[] {
		return top.children.length > 0 ? top.children : [top];
	}

	reset(saved: string[] | null) {
		this.#checked.clear();
		const picked = saved ? new Set(saved) : null;
		for (const top of this.nodes) {
			for (const unit of ExportSelection.unitsOf(top)) {
				const on = picked ? picked.has(top.path) || picked.has(unit.path) : top.defaultOn;
				if (on) this.#checked.add(unit.path);
			}
		}
	}

	isOn(path: string): boolean {
		return this.#checked.has(path);
	}

	stateOf(top: ExportNode): CheckState {
		const units = ExportSelection.unitsOf(top);
		const on = units.filter((u) => this.#checked.has(u.path)).length;
		if (on === 0) return 'off';
		return on === units.length ? 'on' : 'partial';
	}

	toggleTop(top: ExportNode) {
		const turnOn = this.stateOf(top) !== 'on';
		for (const u of ExportSelection.unitsOf(top)) {
			if (turnOn) this.#checked.add(u.path);
			else this.#checked.delete(u.path);
		}
	}

	toggle(path: string) {
		if (this.#checked.has(path)) this.#checked.delete(path);
		else this.#checked.add(path);
	}

	get size(): number {
		let total = 0;
		for (const path of this.#checked) total += this.#units.get(path)?.size ?? 0;
		return total;
	}

	get empty(): boolean {
		return this.#checked.size === 0;
	}

	paths(): string[] {
		const out: string[] = [];
		for (const top of this.nodes) {
			const state = this.stateOf(top);
			if (state === 'on' && top.isDir) out.push(top.path);
			else for (const u of ExportSelection.unitsOf(top)) if (this.#checked.has(u.path)) out.push(u.path);
		}
		return out;
	}
}
