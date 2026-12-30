export type Sound = {
	id: string;
	block: string;
	octave: number;
	voice: 'ring' | 'wave' | 'kick' | 'snare' | 'hat';
	aside?: boolean;
};

export const CLICKS = 24;
export const LOWEST = 54;

export const MELODIC: readonly Sound[] = [
	{ id: 'harp', block: 'dirt', octave: 0, voice: 'ring' },
	{ id: 'flute', block: 'clay', octave: 1, voice: 'wave' },
	{ id: 'bell', block: 'gold_block', octave: 2, voice: 'ring' },
	{ id: 'guitar', block: 'white_wool', octave: -1, voice: 'ring' },
	{ id: 'bass', block: 'oak_planks', octave: -2, voice: 'wave' },
	{ id: 'chime', block: 'packed_ice', octave: 2, voice: 'ring', aside: true },
	{ id: 'xylophone', block: 'bone_block', octave: 2, voice: 'ring' },
	{ id: 'iron_xylophone', block: 'iron_block', octave: 0, voice: 'ring' },
	{ id: 'cow_bell', block: 'soul_sand', octave: 1, voice: 'ring', aside: true },
	{ id: 'didgeridoo', block: 'pumpkin', octave: -2, voice: 'wave', aside: true },
	{ id: 'bit', block: 'emerald_block', octave: 0, voice: 'wave' },
	{ id: 'banjo', block: 'hay_block', octave: 0, voice: 'ring' },
	{ id: 'pling', block: 'glowstone', octave: 0, voice: 'ring', aside: true }
];

export const DRUM_SOUNDS = {
	kick: { id: 'basedrum', block: 'stone', octave: 0, voice: 'kick' },
	snare: { id: 'snare', block: 'sand', octave: 0, voice: 'snare' },
	hat: { id: 'hat', block: 'glass', octave: 0, voice: 'hat', aside: true }
} as const satisfies Record<string, Sound>;

export type Struck = { sound: Sound; click: number };

export const pitchAt = (click: number) => 2 ** ((click - CLICKS / 2) / 12);
export const midiAt = ({ sound, click }: Struck) => LOWEST + click + sound.octave * 12;
