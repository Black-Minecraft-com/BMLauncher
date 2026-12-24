import { ACTIONS } from './actions';
import { EMOTIONS } from './emotions';
import { EVERYDAY } from './everyday';
import { MEME_DANCES } from './memeDances';
import { PARTY_DANCES } from './partyDances';
import { SPECIAL } from './special';
import { YABLOCHKO } from './yablochko';
import type { Gesture } from '../pose';

export const GESTURES: Gesture[] = [...EVERYDAY, ...ACTIONS, ...EMOTIONS, ...PARTY_DANCES, ...MEME_DANCES, YABLOCHKO, ...SPECIAL];

export const findGesture = (name: string): Gesture | null => GESTURES.find((g) => g.name === name) ?? null;
