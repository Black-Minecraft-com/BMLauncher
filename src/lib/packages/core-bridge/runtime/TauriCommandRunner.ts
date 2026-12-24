import type { InvokeFn } from './TauriRuntime';

export class TauriCommandRunner {
	constructor(private readonly exec: InvokeFn) {}

	run<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
		return this.exec<T>(cmd, args);
	}
}
