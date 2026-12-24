import { InstancesFacade } from '../application/InstancesFacade';

export type InstancesWorkbench = {
	instances: InstancesFacade;
};

export function createInstancesWorkbench(): InstancesWorkbench {
	return { instances: new InstancesFacade() };
}
