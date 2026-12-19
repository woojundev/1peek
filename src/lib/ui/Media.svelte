<script lang="ts">
	// Photo (single / 2–4 grid), video tile and emoticon, drawn without a bubble.
	// Photos show the thumbnail first and swap to the original when it has loaded (same box, no shift).
	// Expired CDN links are never requested; they and load errors show a placeholder tile.
	import { L, copyText, popup } from './menu';
	import { copyPhoto, downloadPhoto, overlay } from './overlay.svelte';
	import { prefs } from '$lib/settings.svelte';
	import type { Message } from '$lib/types';

	let { m, onfail }: { m: Message; onfail: () => void } = $props();

	const MAX = 240;
	const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

	let media = $derived(m.media);
	let expired = $derived(media?.expiresAt != null && media.expiresAt * 1000 < Date.now());
	let srcs = $derived(media ? (media.thumbs.length ? media.thumbs : media.full) : []);
	let full = $derived(media?.full.length ? media.full : srcs);
	let ratio = $derived(media?.width && media.height ? clamp(media.width / media.height, 0.6, 1.9) : 4 / 3);
	let width = $derived(clamp(media?.width ?? MAX, 120, MAX));
	let shown = $derived(srcs.slice(0, 4));
	let more = $derived(srcs.length - shown.length);
	// by url: failed to load / original ready to show
	let bad = $state<Record<string, boolean>>({});
	let ready = $state<Record<string, boolean>>({});
	const hi = (i: number) => (media?.full[i] && media.full[i] !== srcs[i] ? media.full[i] : null);
	const broken = (i: number) => !!bad[srcs[i]] && (!hi(i) || !!bad[hi(i)!]);
	// Settings > 사진 자동 불러오기 off: icon tiles until tapped (one tap loads the whole message).
	let tapped = $state(false);
	let hold = $derived(prefs.s?.autoLoadPhotos === false && !tapped);

	const view = (i: number) =>
		(overlay.photo = {
			urls: full,
			thumbs: srcs,
			i,
			size: media?.width && media.height ? { w: media.width, h: media.height } : null
		});
	const photoMenu = (e: MouseEvent, i: number) =>
		popup(e, [
			{ text: L.viewPhoto, action: () => view(i) },
			'sep',
			{ text: L.download, action: () => downloadPhoto(full[i]) },
			{ text: L.copyPicture, action: () => copyPhoto(full[i]) },
			{ text: L.copyImage, action: () => copyText(full[i]) }
		]);
</script>

{#snippet photoIcon()}
		<svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"
			><rect x="2.5" y="3.5" width="15" height="13" rx="2.5" /><path d="m3 14 4.2-4.2 3.3 3.3 2.2-2.2L17 15" /><circle
				cx="13"
				cy="7.5"
				r="1.4"
			/></svg
		>
{/snippet}

{#snippet gone(label: string)}
	<span class="ph">
		{@render photoIcon()}
		{label}
	</span>
{/snippet}

{#if m.kind === 'emoticon'}
	<img
		class="emo"
		src={m.emoticon}
		alt=""
		draggable="false"
		onerror={onfail}
		oncontextmenu={(e) => popup(e, [{ text: L.copyImage, action: () => copyText(m.emoticon!) }])}
	/>
{:else if m.kind === 'video'}
	<span class="tile video" style:width="{MAX}px" style:aspect-ratio={ratio} oncontextmenu={(e) => popup(e, [])} role="img">
		<svg class="play" viewBox="0 0 40 40"><circle cx="20" cy="20" r="19" /><path d="M16 13.5v13l10.5-6.5z" /></svg>
		동영상
	</span>
{:else if expired || !shown.length}
	<span class="tile expired" oncontextmenu={(e) => popup(e, [])} role="img">
		{@render gone('만료된 사진')}
	</span>
{:else}
	<div class={['grid', `n${shown.length}`]} style:width={shown.length > 1 ? `${MAX}px` : `${width}px`}>
		{#each shown as src, i (i)}
			<button
				class={['tile', { held: hold }]}
				style:aspect-ratio={shown.length === 1 ? ratio : shown.length === 3 && i === 0 ? 2 : 1}
				onclick={() => (hold ? (tapped = true) : !broken(i) && view(i))}
				oncontextmenu={(e) => (hold || broken(i) ? popup(e, []) : photoMenu(e, i))}
			>
				{#if hold}
					<span class="ph">{@render photoIcon()}</span>
				{:else if broken(i)}
					{@render gone('만료된 사진')}
				{:else}
					{#if !bad[src]}<img {src} alt="" draggable="false" onerror={() => (bad[src] = true)} />{/if}
					{#if hi(i)}
						{@const h = hi(i)!}
						<img class={['hi', { on: ready[h] }]} src={h} alt="" draggable="false" loading="lazy"
							onload={() => (ready[h] = true)} onerror={() => (bad[h] = true)} />
					{/if}
				{/if}
				{#if more > 0 && i === 3 && !hold}<span class="more">+{more}</span>{/if}
			</button>
		{/each}
	</div>
{/if}

<style>
	.grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 2px;
		border-radius: 12px;
		overflow: hidden;
	}
	.grid.n1 {
		grid-template-columns: 1fr;
	}
	.grid.n3 > :first-child {
		grid-column: span 2;
	}
	.tile {
		position: relative;
		display: grid;
		place-items: center;
		overflow: hidden;
		background: var(--bg-raised);
		color: var(--text-3);
		font-size: 12px;
	}
	span.tile {
		border-radius: 12px;
	}
	.held {
		transition: background-color 120ms ease-out;
	}
	.held:hover {
		background: var(--btn-2-hover);
	}
	.held:active {
		background: var(--btn-2-press);
		transition-duration: 0ms;
	}
	.expired {
		width: 180px;
		height: 120px;
	}
	.tile img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
	}
	.tile img.hi {
		opacity: 0;
		transition: opacity 160ms ease-out;
	}
	.tile img.hi.on {
		opacity: 1;
	}
	.ph {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding: 0 8px;
		text-align: center;
	}
	.ph svg {
		width: 22px;
		height: 22px;
	}
	.more {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
		background: var(--media-dim);
		color: var(--on-media);
		font-size: 17px;
		font-weight: 600;
	}
	.video {
		align-content: center;
		gap: 8px;
		color: var(--text-2);
	}
	.play {
		width: 40px;
		height: 40px;
	}
	.play circle {
		fill: var(--media-glyph-bg);
	}
	.play path {
		fill: var(--media-glyph);
	}
	.emo {
		display: block;
		width: 120px;
		height: 120px;
		object-fit: contain;
	}
</style>
