import { NICK_RE } from './account';

const COLORS = [
	'Red', 'Blue', 'Green', 'Gold', 'Pink', 'Mint', 'Ruby', 'Teal', 'Lime', 'Plum',
	'Amber', 'Coral', 'Ivory', 'Jade', 'Lemon', 'Peach', 'Sky', 'Snow', 'Sunny', 'Berry',
	'Cocoa', 'Cherry', 'Honey', 'Olive', 'Pearl', 'Silver', 'Violet', 'Copper', 'Frost', 'Maple'
];

const ANIMALS = [
	'Fox', 'Cat', 'Owl', 'Bear', 'Panda', 'Otter', 'Bunny', 'Kitten', 'Puppy', 'Duck',
	'Frog', 'Koala', 'Lynx', 'Wolf', 'Seal', 'Hedgehog', 'Turtle', 'Dolphin', 'Penguin', 'Squirrel',
	'Llama', 'Moose', 'Deer', 'Badger', 'Beaver', 'Mole', 'Lion', 'Tiger', 'Whale', 'Axolotl',
	'Parrot', 'Robin', 'Hamster', 'Raccoon', 'Zebra', 'Pony', 'Ferret', 'Chick', 'Bee', 'Ladybug'
];

const pick = <T>(list: readonly T[]) => list[Math.floor(Math.random() * list.length)];

export function randomNick(): string {
	for (let i = 0; i < 30; i++) {
		const name = `${pick(COLORS)}${Math.random() < 0.6 ? '' : '_'}${pick(ANIMALS)}`;
		if (NICK_RE.test(name)) return name;
	}
	return 'Teal_Otter';
}
