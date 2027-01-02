// Puts the page, its code and the simulator into one file, dist/index.html, so it never waits for a second file.
import { build } from 'esbuild';
import fs from 'node:fs';
import { gzipSync } from 'node:zlib';
const here = p => new URL(p, import.meta.url);
const wasm = gzipSync(fs.readFileSync(here('../target/wasm32-unknown-unknown/release/aimpire_web.wasm')), { level: 9 });
const { outputFiles: [{ text }] } = await build({ entryPoints: [here('main.js').pathname], bundle: true, minify: true, format: 'iife', charset: 'utf8', write: false });
if (/<\/script/i.test(text)) throw Error('the code would end its own script tag');
// For trying something out on a land that has lived: TRIAL=land.aim puts that land into the page, in dist/trial.html. It keeps its saves apart from those of the real page.
const { TRIAL } = process.env, trial = t => t.replaceAll('first-land', 'trial-land').replace(/(["'`])aimpire\1/g, '$1aimpire-trial$1');
fs.mkdirSync(here('dist'), { recursive: true });
fs.writeFileSync(here('dist/index.html'), fs.readFileSync(here('index.html'), 'utf8').replace('>SIMULATOR<', () => `>${wasm.toString('base64')}<`).replace('>PAGE<', () => `>${text}<`));
console.log(`dist/index.html: ${Math.round(fs.statSync(here('dist/index.html')).size / 1024)} KB, of which simulator ${Math.round(wasm.length * 4 / 3 / 1024)} KB`);
if (TRIAL) fs.writeFileSync(here('dist/trial.html'), fs.readFileSync(here('index.html'), 'utf8').replace('>SIMULATOR<', () => `>${wasm.toString('base64')}</script>\n<script id="given" type="text/plain">${gzipSync(fs.readFileSync(TRIAL), { level: 9 }).toString('base64')}<`).replace('>PAGE<', () => `>${trial(text)}<`).replace('<title>First land</title>', '<title>The Overwatcher, a trial</title>'));
