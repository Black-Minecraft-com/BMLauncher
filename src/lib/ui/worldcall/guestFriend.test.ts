import assert from 'node:assert/strict';
import test from 'node:test';
import { friendsInside, guestFriend } from './guestFriend.ts';

const finch = { id: 'finch', name: 'SilverFinch' };
const owl = { id: 'owl', name: 'Owl' };
const guest = (over: object) => ({ id: 'door', friend: null, nick: 'Player', place: 'here' as const, ...over });

test('гость узнаётся по ключу друга, а без ключа по нику', () => {
	assert.equal(guestFriend(guest({ friend: 'finch' }), [finch, owl]), finch);
	assert.equal(guestFriend(guest({ id: 'owl' }), [finch, owl]), owl);
	assert.equal(guestFriend(guest({ nick: 'silverfinch' }), [finch, owl]), finch);
	assert.equal(guestFriend(guest({ friend: 'gone', nick: 'Owl' }), [finch, owl]), null);
	assert.equal(guestFriend(guest({ nick: 'Owl' }), [owl, { id: 'owl2', name: 'Owl' }]), null);
});

test('кто уже в мире, того второй раз не зовут, а кто ушёл, того можно', () => {
	const inside = friendsInside([guest({ friend: 'finch' }), guest({ friend: 'owl', place: 'away' })], [finch, owl]);
	assert.deepEqual([...inside], ['finch']);
});
