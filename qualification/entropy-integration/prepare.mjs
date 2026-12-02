// Stage the reviewed Entropy release from Git and substitute the local Timers source.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const revision = 'ba636da03740a87c47cb721fbb0befe9d2274737';
const root = fileURLToPath(new URL('../..', import.meta.url));
const source = path.resolve(process.argv[2] ?? path.join(root, '../ic-entropy'));
const archive = execFileSync('git', ['-C', source, 'archive', '--format=tar.gz', revision]);
const parent = path.join(root, 'qualification/target/entropy-integration');
fs.mkdirSync(parent, { recursive: true });
const staged = fs.mkdtempSync(path.join(parent, 'run-'));
execFileSync('tar', ['-xzf', '-', '-C', staged], { input: archive });

const manifest = path.join(staged, 'Cargo.toml');
const consumer = fs.readFileSync(manifest, 'utf8');
const declaration = /^ic-timers = \{ version = "[^"]+", default-features = false \}$/gm;
if ([...consumer.matchAll(declaration)].length !== 1) {
    throw new Error('Expected one Entropy workspace Timers dependency.');
}
const candidate = JSON.stringify(path.join(root, 'crates/ic-timers'));
fs.writeFileSync(manifest, consumer.replace(declaration,
    () => `ic-timers = { path = ${candidate}, default-features = false }`));
console.log(staged);
