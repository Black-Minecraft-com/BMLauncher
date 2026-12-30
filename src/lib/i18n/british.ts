const WORDS: Record<string, string> = {
	color: 'colour',
	colors: 'colours',
	colored: 'coloured',
	colorful: 'colourful',
	gray: 'grey',
	favorite: 'favourite',
	favorites: 'favourites',
	armor: 'armour',
	center: 'centre',
	centered: 'centred',
	customize: 'customise',
	optimize: 'optimise',
	optimizes: 'optimises',
	optimized: 'optimised',
	optimizers: 'optimisers',
	optimization: 'optimisation',
	minimize: 'minimise',
	minimized: 'minimised',
	maximize: 'maximise',
	maximized: 'maximised',
	organize: 'organise',
	recognize: 'recognise',
	recognizes: 'recognises',
	recognized: 'recognised',
	synchronize: 'synchronise',
	synchronized: 'synchronised',
	personalize: 'personalise',
	catalog: 'catalogue',
	catalogs: 'catalogues',
	license: 'licence',
	licenses: 'licences',
	canceled: 'cancelled',
	behavior: 'behaviour',
	math: 'maths'
};
const PATTERN = new RegExp(`(?<![-\\w/{.])(${Object.keys(WORDS).join('|')})(?![-\\w}/])`, 'gi');

function like(sample: string, word: string): string {
	if (sample === sample.toUpperCase()) return word.toUpperCase();
	return sample[0] === sample[0].toUpperCase() ? word[0].toUpperCase() + word.slice(1) : word;
}

export function british(text: string): string {
	return text.replace(PATTERN, (word) => like(word, WORDS[word.toLowerCase()]));
}

export function australian(text: string): string {
	return british(text).replace(/^(Hi|Hello)(?=[!, ])/, "G'day");
}
