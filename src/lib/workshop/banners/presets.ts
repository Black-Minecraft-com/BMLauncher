import { recipe, type Design } from './design.ts';

export const PRESETS: readonly { id: string; design: Design }[] = [
	{ id: 'pixel', design: recipe('pink', 'gru:magenta tts:black bs:magenta pig:black') },
	{ id: 'dragon', design: recipe('black', 'gru:purple bts:black sku:magenta tts:purple cbo:black') },
	{ id: 'sunset', design: recipe('orange', 'gra:purple mc:yellow hhb:blue ms:magenta bts:black') },
	{ id: 'wave', design: recipe('light_blue', 'mc:white hhb:blue ms:cyan bts:cyan gra:white') },
	{ id: 'forest', design: recipe('light_blue', 'gru:white bt:green cs:brown tt:light_blue bts:lime bs:green') },
	{ id: 'volcano', design: recipe('black', 'gra:red mc:orange bt:gray bts:orange') },
	{ id: 'night', design: recipe('black', 'gru:blue mc:white bt:gray bts:black') },
	{ id: 'mountain', design: recipe('light_blue', 'gra:blue mc:yellow bt:white bts:green') },
	{ id: 'treasure', design: recipe('red', 'mr:yellow sc:black mc:red flo:yellow bo:yellow') },
	{ id: 'knight', design: recipe('blue', 'vh:white sc:yellow mr:yellow flo:blue bo:yellow') },
	{ id: 'candy', design: recipe('white', 'ss:pink mc:white flo:magenta bo:pink') },
	{ id: 'creeper', design: recipe('lime', 'gru:green mr:green mc:lime cre:black bo:green') }
];
