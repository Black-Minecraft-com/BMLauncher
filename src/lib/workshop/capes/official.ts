import { HIGH, WIDE, type Cape } from './design.ts';

export type OfficialCape = { name: string; id: string };

const HOME = 'https://textures.minecraft.net/texture/';

export const OFFICIAL: readonly OfficialCape[] = [
	{ name: 'Pan', id: '28de4a81688ad18b49e735a273e086c18f1e3966956123ccb574034c06f5d336' },
	{ name: 'Migrator', id: '2340c0e03dd24a11b15a8b33c2a7e9e32abb2051b2481d0ba7defd635ca7a933' },
	{ name: 'Vanilla', id: 'f9a76537647989f9a0b6d001e320dac591c359e9e61a31f4ce11c88f207f0ad4' },
	{ name: 'Common', id: '5ec930cdd2629c8771655c60eebeb867b4b6559b0e6d3bc71c40c96347fa03f0' },
	{ name: 'Hero', id: 'bb384a1079b9a6f2811520c7991b6e8150d02e5a96457e44509e30822f72f38e' },
	{ name: 'Twisted', id: '24aafc451aa2cc34ddc7265211678585c0ef4da4d32edb75ecec1bd8b5408381' },
	{ name: 'Snow Golem', id: '8ceca07cadf7ab8ece2cb9506f440ea3c69c28f6e0aec1c01b7c0e995ab40295' },
	{ name: 'MINECON 2011', id: '953cac8b779fe41383e675ee2b86071a71658f2180f56fbce8aa315ea70e2ed6' },
	{ name: 'MINECON 2012', id: 'a2e8d97ec79100e90a75d369d1b3ba81273c4f82bc1b737e934eed4a854be1b6' },
	{ name: 'MINECON 2013', id: '153b1a0dfcbae953cdeb6f2c2bf6bf79943239b1372780da44bcbb29273131da' },
	{ name: 'MINECON 2015', id: 'b0cc08840700447322d953a02b965f1d65a13a603bf64b17c803c21446fe1635' },
	{ name: 'MINECON 2016', id: 'e7dfea16dc83c97df01a12fabbd1216359c0cd0ea42f9999b6e97c584963e980' },
	{ name: 'Minecraft Experience', id: '7658c5025c77cfac7574aab3af94a46a8886e3b7722a895255fbf22ab8652434' },
	{ name: 'Moonlight Trail', id: 'fe8a02dfe9e390e44ff33d69feef9d3943f76d3901015bbd50f0b67722d288bd' },
	{ name: 'Crafter', id: '479eacefa3cdd7aca94207f36c0dd449653ddf259daf40544a5866baf05eee22' },
	{ name: "Founder's", id: '99aba02ef05ec6aa4d42db8ee43796d6cd50e4b2954ab29f0caeb85f96bf52a1' },
	{ name: 'Cherry Blossom', id: 'afd553b39358a24edfe3b8a9a939fa5fa4faa4d9a9c3d6af8eafb377fa05c2bb' },
	{ name: "Follower's", id: '569b7f2a1d00d26f30efe3f9ab9ac817b1e6d35f4f3cfb0324ef2d328223d350' },
	{ name: 'Purple Heart', id: 'cb40a92e32b57fd732a00fc325e7afb00a7ca74936ad50d8e860152e482cfbde' },
	{ name: '15th Anniversary', id: 'cd9d82ab17fd92022dbd4a86cde4c382a7540e117fae7b9a2853658505a80625' },
	{ name: 'MCC 15th Year', id: '56c35628fe1c4d59dd52561a3d03bfa4e1a76d397c8b9c476c2f77cb6aebb1df' },
	{ name: 'Mojang Office', id: '5c29410057e32abec02d870ecb52ec25fb45ea81e785a7854ae8429d7236ca26' },
	{ name: 'Home', id: '1de21419009db483900da6298a1e6cbf9f1bc1523a0dcdc16263fab150693edd' },
	{ name: 'Menace', id: 'dbc21e222528e30dc88445314f7be6ff12d3aeebc3c192054fba7e3b3f8c77b1' },
	{ name: 'Yearn', id: '308b32a9e303155a0b4262f9e5483ad4a22e3412e84fe8385a0bdd73dc41fa89' },
	{ name: 'Copper', id: '5e6f3193e74cd16cdd6637d9bae5484e3a37ff2a14c2d157c659a07810b1bdca' },
	{ name: 'Zombie Horse', id: 'a3f6e4f14801f3ea55e3d95b9b4ef3b5e8802d947f669de93d6ec4b9354a436b' },
	{ name: 'Builder', id: '2c579968c64c1719740fd8c2a451461879b238002574fce48f7d1a7c36a1c7d4' },
	{ name: 'Aurora', id: '7c418dfbd37412a55e9f1425c9807a591ad10cf71b1edb576a587be9114c277f' },
	{ name: 'Pounce', id: '68132f1cd400305b4f8e96657cafb8b3449aefd22cb543061a9854c80a9b51e0' },
	{ name: 'Winter Wings', id: '1c4803aeca9de2a7a493a400313d084db932e2a5f512461cbc2e5586850b55a0' },
	{ name: 'Cold Shoulder', id: '55032453be4d78f15d16b12c39147fbf904a25c026e977173eb16d095d81eb9b' },
	{ name: 'Avalanche', id: 'c275a6908ba69d659dbe4bfbb238d976b49f466c5147942a14c1b11e3360f77a' },
	{ name: 'Bacon', id: 'fd14214cd8073059e93d9c626260f5df85e5a959181537119df56cadaf5002cc' },
	{ name: 'Millionth Customer', id: '70efffaf86fe5bc089608d3cb297d3e276b9eb7a8f9f2fe6659c23a2d8b18edf' },
	{ name: 'DB', id: 'bcfbe84c6542a4a5c213c1cacf8979b5e913dcb4ad783a8b80e3c4a7d5c8bdac' },
	{ name: 'Snowman', id: '23ec737f18bfe4b547c95935fc297dd767bb84ee55bfd855144d279ac9bfd9fe' },
	{ name: "Cheapsh0t's", id: 'ca29f5dd9e94fb1748203b92e36b66fda80750c87ebc18d6eafdb0e28cc1d05f' },
	{ name: 'Spade', id: '2e002d5e1758e79ba51d08d92a0f3a95119f2f435ae7704916507b6c565a7da8' },
	{ name: 'Prismarine', id: 'd8f8d13a1adf9636a16c31d47f3ecc9bb8d8533108aa5ad2a01b13b1a0c55eac' },
	{ name: 'Turtle', id: '5048ea61566353397247d2b7d946034de926b997d5e66c86483dfb1e031aee95' },
	{ name: 'Birthday', id: '2056f2eebd759cce93460907186ef44e9192954ae12b227d817eb4b55627a7fc' },
	{ name: 'Valentine', id: 'e578ef995fabcf0a94768f9651ac3aaba30c59ef85d2438e9b3e0cc1d810652b' },
	{ name: 'Oxeye', id: '7706b5f5fc90329691e59277dcc66ba20572219fa8e5da472afd5235fad12cc8' },
	{ name: 'Blueprint', id: 'fdcf48f01ec480d1d7cbec27f7ddce48c9da2be6724641109444dae58d4cd013' }
];

const KNOWN = new Set(OFFICIAL.map((c) => c.id));

export const isOfficial = (cape: string | null): cape is string => !!cape && KNOWN.has(cape);
export const officialUrl = (id: string) => HOME + id;

const taken = new Map<string, Promise<Cape>>();

async function read(id: string): Promise<Cape> {
	const image = new Image();
	image.crossOrigin = 'anonymous';
	image.src = officialUrl(id);
	await image.decode();
	const canvas = document.createElement('canvas');
	canvas.width = WIDE;
	canvas.height = HIGH;
	const ctx = canvas.getContext('2d', { willReadFrequently: true })!;
	const unit = image.naturalWidth / 64;
	ctx.imageSmoothingEnabled = false;
	ctx.drawImage(image, unit, unit, WIDE * unit, HIGH * unit, 0, 0, WIDE, HIGH);
	const { data } = ctx.getImageData(0, 0, WIDE, HIGH);
	return Array.from({ length: WIDE * HIGH }, (_, i) => `#${[0, 1, 2].map((k) => data[i * 4 + k].toString(16).padStart(2, '0')).join('')}`);
}

export function officialCape(id: string): Promise<Cape> {
	const own = taken.get(id) ?? read(id);
	taken.set(id, own);
	own.catch(() => taken.delete(id));
	return own;
}
