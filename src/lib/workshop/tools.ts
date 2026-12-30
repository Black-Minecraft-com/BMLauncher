import { Castle, Flag, Hammer, Image, Music, Paintbrush, Rainbow, Shirt, Skull, Sparkles, Swords } from '@lucide/svelte';
import type { Component } from 'svelte';
import { navigateApp } from '#lib/navigateApp.ts';
import { drawing } from '#lib/skins/draw/drawing.svelte.ts';

export type WorkshopTool = { id: 'banners' | 'text' | 'recipes' | 'gear' | 'decor' | 'fireworks' | 'bosses' | 'rounds' | 'capes' | 'songs' | 'skins'; icon: Component; open: () => void };

export const TOOLS: readonly WorkshopTool[] = [
	{ id: 'banners', icon: Flag, open: () => void navigateApp('/workshop/banners') },
	{ id: 'text', icon: Rainbow, open: () => void navigateApp('/workshop/text') },
	{ id: 'recipes', icon: Hammer, open: () => void navigateApp('/workshop/recipes') },
	{ id: 'gear', icon: Swords, open: () => void navigateApp('/workshop/gear') },
	{ id: 'decor', icon: Image, open: () => void navigateApp('/workshop/decor') },
	{ id: 'fireworks', icon: Sparkles, open: () => void navigateApp('/workshop/fireworks') },
	{ id: 'bosses', icon: Skull, open: () => void navigateApp('/workshop/bosses') },
	{ id: 'rounds', icon: Castle, open: () => void navigateApp('/workshop/rounds') },
	{ id: 'capes', icon: Shirt, open: () => void navigateApp('/workshop/capes') },
	{ id: 'songs', icon: Music, open: () => void navigateApp('/workshop/songs') },
	{
		id: 'skins',
		icon: Paintbrush,
		open: () => {
			if (!drawing.open) drawing.begin();
			void navigateApp('/skins');
		}
	}
];
