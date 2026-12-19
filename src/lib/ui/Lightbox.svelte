<script lang="ts">
	// Photo viewer over the whole window (mounted at the page root, never inside a transformed pane).
	// Opens fitted to the window; double-click toggles actual size; pinch / wheel zoom around the pointer;
	// drag pans while zoomed. Several photos: ←/→, side arrows, "n / m". Esc, the close button or a click
	// on the backdrop closes. The toolbar sits in the title band, on the traffic-light line.
	// Also shows the short download/copy confirmations, which can come from the transcript menu too.
	import { fade } from '$lib/motion';
	import { L, copyText, popup } from './menu';
	import { TOAST, copyPhoto, downloadPhoto, overlay, reveal } from './overlay.svelte';

	const CLOSE = '닫기';
	const PREV = '이전 사진';
	const NEXT = '다음 사진';
	const MAX_ZOOM = 8;

	let photo = $derived(overlay.photo);
	let url = $derived(photo ? photo.urls[photo.i] : '');
	let thumb = $derived(photo && photo.thumbs[photo.i] !== url ? photo.thumbs[photo.i] : '');
	let count = $derived(photo?.urls.length ?? 0);

	let vw = $state(0);
	let vh = $state(0);
	// the area photos fit into: below the title band, clear of the side arrows
	let side = $derived(count > 1 ? 72 : 40);
	let aw = $derived(Math.max(1, vw - 2 * side));
	let ah = $derived(Math.max(1, vh - 52 - 40));
	let cx = $derived(vw / 2);
	let cy = $derived(52 + ah / 2);

	// Per-photo view state: these deriveds reset whenever the shown photo changes (and are written while viewing).
	let shownKey = $derived(photo ? `${photo.i}:${url}` : '');
	const fresh = <T,>(v: () => T) => () => (void shownKey, v());
	// natural size: the original once it has loaded; before that the message's size (first photo) or the thumbnail's
	let real = $derived.by(fresh<{ w: number; h: number } | null>(() => null));
	let guess = $derived.by(
		fresh<{ w: number; h: number; up: boolean } | null>(() => (photo?.i === 0 && photo.size ? { ...photo.size, up: false } : null))
	);
	let nat = $derived(real ?? guess);
	let fit = $derived(nat ? Math.min(aw / nat.w, ah / nat.h, real || !guess?.up ? 1 : Infinity) : 1);
	let scale = $derived.by(fresh<number | null>(() => null)); // null = fitted
	let zoom = $derived(scale ?? fit);
	let tx = $derived.by(fresh(() => 0));
	let ty = $derived.by(fresh(() => 0));
	let smooth = $state(false);

	const dims = (e: Event) => {
		const img = e.currentTarget as HTMLImageElement;
		return { w: img.naturalWidth, h: img.naturalHeight };
	};
	const close = () => (overlay.photo = null);
	function go(d: number) {
		if (!photo) return;
		const i = photo.i + d;
		if (i >= 0 && i < count) overlay.photo = { ...photo, i };
	}

	function clampPan(z: number) {
		if (!nat) return;
		const mx = Math.max(0, (nat.w * z - aw) / 2);
		const my = Math.max(0, (nat.h * z - ah) / 2);
		tx = Math.min(mx, Math.max(-mx, tx));
		ty = Math.min(my, Math.max(-my, ty));
	}
	/** zoom to z keeping the point (px, py) under the pointer */
	function zoomTo(z: number, px: number, py: number) {
		z = Math.min(MAX_ZOOM, Math.max(fit, z));
		if (z <= fit + 1e-3) {
			scale = null;
			tx = ty = 0;
			return;
		}
		const k = z / zoom;
		tx = px - cx - (px - cx - tx) * k;
		ty = py - cy - (py - cy - ty) * k;
		scale = z;
		clampPan(z);
	}

	function wheel(e: WheelEvent) {
		e.preventDefault();
		if (!nat) return;
		smooth = false;
		const k = e.deltaMode === 1 ? 16 : 1;
		// macOS: pinch arrives as ctrl+wheel → zoom; two-finger scroll pans a zoomed photo (like Preview)
		if (e.ctrlKey) return zoomTo(zoom * Math.exp(-e.deltaY * k * 0.01), e.clientX, e.clientY);
		if (scale == null) return;
		tx -= e.deltaX * k;
		ty -= e.deltaY * k;
		clampPan(scale);
	}
	const onWheel = (el: HTMLElement) => {
		el.addEventListener('wheel', wheel, { passive: false });
		return () => el.removeEventListener('wheel', wheel);
	};

	function dbl(e: MouseEvent) {
		smooth = true;
		if (scale == null) zoomTo(fit < 1 ? 1 : fit * 2, e.clientX, e.clientY);
		else zoomTo(fit, 0, 0);
	}

	// drag to pan (zoomed); a press that doesn't move on the backdrop closes. The box captures the pointer,
	// so clicks and double-clicks land on it (a double-click can only start on the photo: the backdrop closes first).
	let press: { x: number; y: number; tx: number; ty: number; moved: boolean; onImg: boolean } | null = null;
	let dragging = $state(false);
	function down(e: PointerEvent) {
		if (e.button !== 0 || (e.target as Element).closest('button, .toast')) return;
		press = { x: e.clientX, y: e.clientY, tx, ty, moved: false, onImg: (e.target as Element).tagName === 'IMG' };
		(e.currentTarget as Element).setPointerCapture(e.pointerId);
	}
	function move(e: PointerEvent) {
		if (!press) return;
		const dx = e.clientX - press.x, dy = e.clientY - press.y;
		if (!press.moved && Math.hypot(dx, dy) < 4) return;
		press.moved = true;
		if (scale == null) return;
		smooth = false;
		dragging = true;
		tx = press.tx + dx;
		ty = press.ty + dy;
		clampPan(zoom);
	}
	function up() {
		if (press && !press.moved && !press.onImg) close();
		press = null;
		dragging = false;
	}

	function key(e: KeyboardEvent) {
		if (!photo || overlay.link) return;
		if (e.key === 'Escape') close();
		else if (e.key === 'ArrowLeft') go(-1);
		else if (e.key === 'ArrowRight') go(1);
		else return;
		e.preventDefault();
	}

	const imgMenu = (e: MouseEvent) =>
		popup(e, [
			{ text: L.download, action: () => downloadPhoto(url) },
			{ text: L.copyPicture, action: () => copyPhoto(url) },
			{ text: L.copyImage, action: () => copyText(url) }
		]);
</script>

<svelte:window bind:innerWidth={vw} bind:innerHeight={vh} onkeydown={key} />

{#snippet icon(d: string)}
	<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><path {d} /></svg>
{/snippet}

{#if photo}
	<div
		class={['box', { zoomed: scale != null }]}
		role="dialog"
		aria-modal="true"
		tabindex="-1"
		transition:fade={{ duration: 160 }}
		onpointerdown={down}
		onpointermove={move}
		onpointerup={up}
		onpointercancel={up}
		ondblclick={(e) => nat && !(e.target as Element).closest('button') && dbl(e)}
		{@attach onWheel}
	>
		{#if nat}
			<div class="view">
				<div
					class={['pic', { smooth, dragging }]}
					style:width="{nat.w}px"
					style:height="{nat.h}px"
					style:transform="translate({cx + tx - (nat.w * zoom) / 2}px, {cy + ty - (nat.h * zoom) / 2}px) scale({zoom})"
				>
					{#if thumb && !real}<img src={thumb} alt="" draggable="false" />{/if}
					<img class={{ wait: !real }} src={url} alt="" draggable="false" oncontextmenu={imgMenu}
						onload={(e) => (real = dims(e))} />
				</div>
			</div>
		{:else}
			<!-- size unknown yet: measure whichever arrives first -->
			<img class="probe" src={url} alt="" onload={(e) => (real = dims(e))} />
			{#if thumb}<img class="probe" src={thumb} alt="" onload={(e) => (guess ??= { ...dims(e), up: true })} />{/if}
		{/if}

		<div class="bar">
			{#if count > 1}<span class="pos">{photo.i + 1} / {count}</span>{/if}
			<div class="tools">
				<button title={L.download} aria-label={L.download} onclick={() => downloadPhoto(url)}
					>{@render icon('M8 2.5v8M4.5 7 8 10.5 11.5 7M3 13.5h10')}</button
				>
				<button title={L.copyPicture} aria-label={L.copyPicture} onclick={() => copyPhoto(url)}
					>{@render icon('M5.5 5.5V3.75c0-.69.56-1.25 1.25-1.25h5.5c.69 0 1.25.56 1.25 1.25v5.5c0 .69-.56 1.25-1.25 1.25H10.5M3.75 5.5h5.5c.69 0 1.25.56 1.25 1.25v5.5c0 .69-.56 1.25-1.25 1.25h-5.5c-.69 0-1.25-.56-1.25-1.25v-5.5c0-.69.56-1.25 1.25-1.25Z')}</button
				>
				<i></i>
				<button title={CLOSE} aria-label={CLOSE} onclick={close}>{@render icon('m4 4 8 8M12 4l-8 8')}</button>
			</div>
		</div>

		{#if count > 1}
			<button class="nav prev" aria-label={PREV} disabled={photo.i === 0} onclick={() => go(-1)}>{@render icon('M10 3.5 5.5 8l4.5 4.5')}</button>
			<button class="nav next" aria-label={NEXT} disabled={photo.i === count - 1} onclick={() => go(1)}
				>{@render icon('M6 3.5 10.5 8 6 12.5')}</button
			>
		{/if}
	</div>
{/if}

{#if overlay.toast}
	{#key overlay.toast.id}
		<div class="toast" role="status" transition:fade={{ duration: 160 }}>
			{overlay.toast.text}
			{#if overlay.toast.path}
				{@const path = overlay.toast.path}
				<button onclick={() => reveal(path)}>{TOAST.reveal}</button>
			{/if}
		</div>
	{/key}
{/if}

<style>
	.box {
		position: fixed;
		inset: 0;
		z-index: 20;
		overflow: hidden;
		background: var(--lightbox-bg);
		outline: none;
		touch-action: none;
	}
	/* a zoomed photo stays below the title band so the toolbar keeps its plain backdrop */
	.view {
		position: absolute;
		inset: 0;
		clip-path: inset(var(--band) 0 0 0);
	}
	.pic {
		position: absolute;
		left: 0;
		top: 0;
		transform-origin: 0 0;
	}
	.pic.smooth {
		transition: transform 220ms cubic-bezier(0.2, 0.8, 0.2, 1);
	}
	.pic img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: contain;
	}
	.pic img.wait {
		opacity: 0;
	}
	.probe {
		position: absolute;
		visibility: hidden;
		pointer-events: none;
	}

	/* toolbar in the title band, centred on the traffic lights (app.css) */
	.bar {
		position: absolute;
		inset: 0 0 auto;
		height: var(--band);
	}
	.pos {
		position: absolute;
		left: 50%;
		top: var(--tl-center);
		transform: translate(-50%, -50%);
		font-size: 12.5px;
		color: var(--lightbox-fg-2);
	}
	.tools {
		position: absolute;
		right: calc(12px + var(--wc-width));
		top: calc(var(--tl-center) - 14px);
		display: flex;
		align-items: center;
		gap: 2px;
	}
	.tools i {
		width: 6px;
	}
	button {
		display: grid;
		place-items: center;
		color: var(--lightbox-fg-2);
		transition:
			background-color 120ms ease-out,
			color 120ms ease-out;
	}
	.tools button {
		width: 28px;
		height: 28px;
		border-radius: 7px;
	}
	button:hover:not(:disabled) {
		background: var(--lightbox-ctl-hover);
		color: var(--lightbox-fg);
	}
	button:active:not(:disabled) {
		background: var(--lightbox-ctl-press);
		transition-duration: 0ms;
	}
	button svg {
		width: 16px;
		height: 16px;
	}
	.nav {
		position: absolute;
		top: calc(52px + (100% - 92px) / 2);
		width: 36px;
		height: 36px;
		margin-top: -18px;
		border-radius: 50%;
		background: var(--lightbox-nav);
	}
	.nav:hover:not(:disabled) {
		background: var(--lightbox-nav-hover);
	}
	.nav:disabled {
		opacity: 0;
		pointer-events: none;
	}
	.prev {
		left: 20px;
	}
	.next {
		right: 20px;
	}
	.nav svg {
		width: 18px;
		height: 18px;
	}

	.toast {
		position: fixed;
		left: 50%;
		bottom: 28px;
		transform: translateX(-50%);
		z-index: 30;
		display: flex;
		align-items: center;
		gap: 12px;
		height: 36px;
		padding: 0 6px 0 16px;
		border-radius: 10px;
		background: var(--bg-sheet);
		box-shadow: var(--sheet-shadow);
		font-size: 13px;
		color: var(--text-1);
		white-space: nowrap;
	}
	.toast:not(:has(button)) {
		padding-right: 16px;
	}
	.toast button {
		height: 26px;
		padding: 0 10px;
		border-radius: 7px;
		background: var(--btn-2);
		color: var(--text-1);
		font-size: 12.5px;
	}
	.toast button:hover {
		background: var(--btn-2-hover);
		color: var(--text-1);
	}
	.toast button:active {
		background: var(--btn-2-press);
	}
	@media (prefers-reduced-motion: reduce) {
		.pic.smooth {
			transition: none;
		}
	}
</style>
