import type { Cape } from './design.ts';

const drawn = (colors: Record<string, string>, rows: readonly string[]): Cape => rows.flatMap((row) => [...row].map((c) => colors[c]));

export const preset = (id: (typeof PRESETS)[number]['id']): Cape => PRESETS.find((p) => p.id === id)!.cape;

export const PRESETS: readonly { id: 'beast' | 'claws' | 'ash' | 'cubes' | 'shock' | 'cat' | 'heart' | 'block' | 'sunset' | 'bolt' | 'knight'; cape: Cape }[] = [
	{
		id: 'beast',
		cape: drawn({ a: '#090b10', b: '#10131b', c: '#191e29', d: '#252c3b', e: '#364057', f: '#4a5774', g: '#d8ccac', h: '#fbf5e0', i: '#020203', j: '#74a31a', k: '#a9dc26', l: '#d8f748', m: '#fdffd8', n: '#24040a', o: '#4d0812', p: '#8a0f1c', q: '#d1202a' }, [
			'defeeeefed', 'cdedeededc', 'bcdeddedcb', 'jbcdccdcbj', 'lkdbccbdkl', 'lmkdbbdkml', 'kmikbbkimk', 'bkllaallkb', 'bbjkaakjbb', 'aabbccbbaa', 'qaabaabaaq', 'pqppppppqp', 'ohphpphpho', 'ngohnnhogn', 'apngnngnpa', 'abphqqhpba'
		])
	},
	{
		id: 'claws',
		cape: drawn({ a: '#090b10', b: '#10131b', c: '#191e29', d: '#252c3b', e: '#364057', f: '#4a5774', g: '#c8f542', h: '#8fc022', i: '#ff4f8b', j: '#ff9cc2', k: '#b3265c', l: '#020203' }, [
			'defedeefed', 'cdedcdfilc', 'bcfglfkilb', 'bfhglfkilb', 'afhgfkijla', 'fhglfkijlg', 'fhglfkijlg', 'fglfkijlhg', 'hglekijlhg', 'glcekijlgl', 'glekijlhgl', 'abekilehgl', 'baekilhglb', 'aekileglba', 'aeileglaba', 'abaaaaabaa'
		])
	},
	{
		id: 'ash',
		cape: drawn({ a: '#0d0d10', b: '#141417', c: '#08080a', d: '#1f0406', e: '#3d0609', f: '#6b090d', g: '#a80f12', h: '#e3201c', i: '#ff5a3c', j: '#f4c266', k: '#d99a45', l: '#8a5a22' }, [
			'kbaccacbak', 'jacaccacaj', 'kjaccccajk', 'ckjaccajkc', 'dcljkkjlcd', 'fccajlaccf', 'hfccccccfh', 'gihdccdhig', 'cfgieeigfc', 'ccdfddfdcc', 'acccaaccca', 'eccdccdcce', 'fececdecef', 'gfdfedfefg', 'hgfgfegfgh', 'ihghgfhghi'
		])
	},
	{
		id: 'cubes',
		cape: drawn({ a: '#f084c0', b: '#fc3c84', c: '#60183c', d: '#f03c90', e: '#d884d8', f: '#481854', g: '#b430c0', h: '#b478fc', i: '#30186c', j: '#8430fc', k: '#9c9cfc', l: '#24246c', m: '#5460fc', n: '#78c0fc', o: '#183c6c', p: '#309cfc', q: '#6cd8fc' }, [
			'aabcaabcaa', 'aacdaacdaa', 'dccddccddc', 'dceedceedc', 'fgeefgeefg', 'fggffggffg', 'hhgfhhgfhh', 'hhijhhijhh', 'jiijjiijji', 'jikkjikkji', 'lmkklmkklm', 'lmmllmmllm', 'nnmlnnmlnn', 'nnopnnopnn', 'pooppooppo', 'poqqpoqqpo'
		])
	},
	{
		id: 'shock',
		cape: drawn({ a: '#fc90c0', b: '#fc3c84', c: '#902448', d: '#481830', e: '#0c0c0c', f: '#f03c90', g: '#842454', h: '#f090c0', i: '#782460', j: '#48183c', k: '#f090cc', l: '#d83ca8', m: '#3c183c', n: '#e490d8', o: '#cc30b4', p: '#78246c', q: '#d890e4', r: '#b430c0', s: '#6c2478', t: '#cc90e4', u: '#a830d8', v: '#601878', w: '#301848', x: '#9030e4', y: '#541884', z: '#300c48', A: '#c090f0', B: '#481890', C: '#240c54', D: '#c090fc', E: '#8430fc', F: '#241854', G: '#b490fc', H: '#7830fc', I: '#482490', J: '#a89cfc', K: '#6048fc', L: '#3c3090', M: '#a8a8fc', N: '#5460fc', O: '#303c90', P: '#182454', Q: '#4878fc', R: '#304890', S: '#9cb4fc', T: '#245490', U: '#183054', V: '#90c0fc', W: '#3c90fc', X: '#0c3054', Y: '#90ccfc', Z: '#309cfc', 0: '#186090', 1: '#84d8fc', 2: '#24b4fc', 3: '#78e4fc', 4: '#18ccfc', 5: '#0c6c90', 6: '#0c3c54' }, [
			'abcdeedcba', 'fgdehhedgf', 'ijekllkeji', 'menopponem', 'eqrsmmsrqe', 'tuvweewvut', 'xyzeAAezyx', 'BCeDEEDeCB', 'FeGHIIHGeF', 'eJKLFFLKJe', 'MNOPeePONM', 'QRPeSSePRQ', 'TUeVWWVeUT', 'XeYZ00ZYeX', 'e120XX021e', '3456ee6543'
		])
	},
	{
		id: 'cat',
		cape: drawn({ a: '#2b2233', b: '#3a2d45', p: '#ec7fab', d: '#c65c8b', w: '#fff2f7', k: '#1a141f' }, [
			'dddddddddd', 'aaaaaaaaaa', 'abaaaaaaba', 'apaaaaaapa', 'appaaaappa', 'appppppppa', 'appppppppa', 'apwkppwkpa', 'apwkppwkpa', 'appppppppa', 'appkwwkppa', 'apppkkpppa', 'aappppppaa', 'aabddddbaa', 'aaabbbbaaa', 'dddddddddd'
		])
	},
	{
		id: 'heart',
		cape: drawn({ a: '#7c1f2e', b: '#5f1522', r: '#f2546a', l: '#ff96a3', d: '#c93850' }, [
			'bbbbbbbbbb', 'aaaaaaaaaa', 'aaaaaaaaaa', 'aaaaaaaaaa', 'aarraarraa', 'arllrrrrra', 'arlrrrrrra', 'arrrrrrrda', 'arrrrrrrda', 'aarrrrrdaa', 'aaarrrdaaa', 'aaaardaaaa', 'aaaaaaaaaa', 'aaaaaaaaaa', 'aaaaaaaaaa', 'bbbbbbbbbb'
		])
	},
	{
		id: 'block',
		cape: drawn({ g: '#6cc04a', h: '#8ddb63', d: '#4f9a36', b: '#8a5f3c', c: '#74492c', e: '#a4754c', s: '#8d8f96', t: '#6f7178' }, [
			'ghggghgggh', 'gghgggghgg', 'hggdgghggd', 'gdggdgggdg', 'dbgdbdgdbd', 'bbdbbbdbbb', 'bebbcbbbeb', 'bbbcbbebbb', 'cbbbbbbbcb', 'bbebbcbbbb', 'bcbbbbbebb', 'bbbsbbcbbb', 'sbssbsbssb', 'sstsssstss', 'tsssttssst', 'ssttsssstt'
		])
	},
	{
		id: 'sunset',
		cape: drawn({ a: '#2c2350', b: '#5b2f74', c: '#a43f7d', d: '#e4626c', e: '#f79a55', f: '#ffd166', g: '#fff0b3', h: '#1b2a4a', i: '#2d4470' }, [
			'aaaaaaaaaa', 'aagaaaaaaa', 'aaaaaaagaa', 'bbbbbbbbbb', 'bbbbbbbbbb', 'cccccccccc', 'cccccccccc', 'dddffffddd', 'ddffggffdd', 'eeffggffee', 'eeffffffee', 'hhhhhhhhhh', 'hhhiffihhh', 'hhhhhhhhhh', 'hhiiffiihh', 'hhhhhhhhhh'
		])
	},
	{
		id: 'bolt',
		cape: drawn({ a: '#1d3b5c', b: '#142b45', y: '#ffd43b', l: '#fff0a0', d: '#e0a81f' }, [
			'bbbbbbbbbb', 'baaaaaaaab', 'baaaalyyab', 'baaaalyyab', 'baaalyydab', 'baaalyyaab', 'baalyydaab', 'baalyyyyab', 'baayyyydab', 'baaaayydab', 'baaalydaab', 'baaalyaaab', 'baaayaaaab', 'baaayaaaab', 'baaaaaaaab', 'bbbbbbbbbb'
		])
	},
	{
		id: 'knight',
		cape: drawn({ g: '#f0c04a', d: '#c08f2b', b: '#2f5fb3', c: '#244a8d', w: '#eef2fb', v: '#c3cde4' }, [
			'dddddddddd', 'gbbbbwwwwg', 'gbbbbwwwwg', 'gbbbbwwwwg', 'gbbbggwwwg', 'gbbbggwwwg', 'gbggggggwg', 'gbggggggwg', 'gwwwggbbbg', 'gwwwggbbbg', 'gwwwggbbbg', 'gwwwggbbbg', 'gwwwwbbbbg', 'gvvvvccccg', 'gvvvvccccg', 'dddddddddd'
		])
	}
];
