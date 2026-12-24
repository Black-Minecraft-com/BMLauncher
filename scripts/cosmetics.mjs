import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildLauncherCatalog } from './lib/cosmetics-build.mjs';

const launcher = join(dirname(fileURLToPath(import.meta.url)), '..');
const mod = process.argv[2] ?? join(launcher, '../blau-cosmetics');

console.log(`Вещей: ${buildLauncherCatalog(mod, join(launcher, 'static/cosmetics'))}`);
