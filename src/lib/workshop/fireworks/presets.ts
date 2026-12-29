import type { Burst, Firework, Shape } from './design.ts';

const burst = (shape: Shape, colors: string, fades = '', more: Partial<Burst> = {}): Burst => ({ shape, colors: colors.split(' '), fades: fades ? fades.split(' ') : [], trail: false, twinkle: false, ...more });

export const PRESETS: readonly { id: 'pixel' | 'creeper' | 'gold' | 'ocean' | 'candy' | 'dragon' | 'newyear' | 'rainbow'; firework: Firework }[] = [
	{ id: 'pixel', firework: { flight: 1, bursts: [burst('large_ball', 'pink magenta', 'white', { trail: true }), burst('star', 'white', 'pink', { twinkle: true })] } },
	{ id: 'creeper', firework: { flight: 1, bursts: [burst('creeper', 'lime green', 'yellow', { twinkle: true })] } },
	{ id: 'gold', firework: { flight: 2, bursts: [burst('large_ball', 'yellow orange', 'white', { trail: true, twinkle: true })] } },
	{ id: 'ocean', firework: { flight: 2, bursts: [burst('large_ball', 'blue light_blue', 'cyan', { trail: true }), burst('small_ball', 'white', 'light_blue')] } },
	{ id: 'candy', firework: { flight: 1, bursts: [burst('burst', 'pink light_blue yellow', '', { twinkle: true })] } },
	{ id: 'dragon', firework: { flight: 3, bursts: [burst('large_ball', 'purple', 'magenta', { trail: true }), burst('burst', 'magenta white', 'purple')] } },
	{ id: 'newyear', firework: { flight: 2, bursts: [burst('star', 'yellow', 'white', { trail: true }), burst('large_ball', 'red green', '', { twinkle: true })] } },
	{ id: 'rainbow', firework: { flight: 2, bursts: [burst('large_ball', 'red orange yellow lime light_blue purple', '', { trail: true })] } }
];
