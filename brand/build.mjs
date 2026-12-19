// Builds all 1Peek brand assets from src/icon-art.png.  Run: pnpm build
import { Resvg } from '@resvg/resvg-js';
import fs from 'node:fs';
import { execSync } from 'node:child_process';

const art = `data:image/png;base64,${fs.readFileSync('src/icon-art.png').toString('base64')}`;
const svg = (body) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">${body}</svg>`;

// macOS Big Sur+ grid: 824px rounded square centered on a 1024 canvas
const S = 824, O = 100, R = 185;
const variants = {
  '1peek-icon-square': `<image href="${art}" width="1024" height="1024"/>`,
  '1peek-icon-macos': `<defs><clipPath id="sq"><rect x="${O}" y="${O}" width="${S}" height="${S}" rx="${R}"/></clipPath></defs>
<image href="${art}" x="${O}" y="${O}" width="${S}" height="${S}" clip-path="url(#sq)"/>`,
};

const png = (name, out, w) =>
  fs.writeFileSync(out, new Resvg(svg(variants[name]), { fitTo: { mode: 'width', value: w } }).render().asPng());

fs.mkdirSync('png', { recursive: true });
for (const name of Object.keys(variants))
  for (const w of [16, 32, 64, 128, 256, 512, 1024]) png(name, `png/${name}-${w}.png`, w);

// Web UI assets (onboarding icon, favicon)
png('1peek-icon-macos', '../static/icon.png', 256);
png('1peek-icon-macos', '../static/favicon.png', 64);

// Tauri icon set (.icns, .ico, Square*Logo, sized pngs) from the macOS-style icon
execSync('pnpm dlx @tauri-apps/cli@2 icon png/1peek-icon-macos-1024.png -o tauri-icons', { stdio: 'inherit' });
fs.rmSync('tauri-icons/android', { recursive: true, force: true }); // desktop only (macOS, Windows)
fs.rmSync('tauri-icons/ios', { recursive: true, force: true });
console.log('done');
