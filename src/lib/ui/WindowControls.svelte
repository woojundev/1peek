<script lang="ts">
	// Windows only: the window has no system title bar, so minimize / maximize / close sit in our title band
	// (top-right, 46 px wide and as tall as the title band, like Windows 11 apps with a tall title bar).
	// The settings window shows close only, on its 32 px title line. Outside Tauri (`?windows` preview) they do nothing.
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import { inTauri } from '$lib/api';
	import { overlay } from './overlay.svelte';

	let { closeOnly = false }: { closeOnly?: boolean } = $props();

	const win = inTauri ? getCurrentWindow() : null;
	const MIN = '최소화';
	const MAX = '최대화';
	const RESTORE = '이전 크기로 복원';
	const CLOSE = '닫기';
	let maximized = $state(false);
	const sync = () => win?.isMaximized().then((m) => (maximized = m));
	$effect(() => {
		if (!win) return;
		sync();
		const off = win.onResized(sync);
		return () => void off.then((f) => f());
	});
</script>

<!-- Windows 11 caption glyphs, 10 px on a 1 px stroke -->
<div class={['wc', { dark: overlay.photo, small: closeOnly }]}>
	{#if !closeOnly}
		<button aria-label={MIN} title={MIN} onclick={() => win?.minimize()}
			><svg viewBox="0 0 10 10"><path d="M0 5.5h10" /></svg></button
		>
		<button aria-label={maximized ? RESTORE : MAX} title={maximized ? RESTORE : MAX} onclick={() => win?.toggleMaximize()}
			><svg viewBox="0 0 10 10"
				>{#if maximized}<path d="M2.5 2.5V.5h7v7h-2" /><rect x=".5" y="2.5" width="7" height="7" />{:else}<rect
						x=".5"
						y=".5"
						width="9"
						height="9"
					/>{/if}</svg
			></button
		>
	{/if}
	<button class="x" aria-label={CLOSE} title={CLOSE} onclick={() => win?.close()}
		><svg viewBox="0 0 10 10"><path d="m.5.5 9 9m0-9-9 9" /></svg></button
	>
</div>

<style>
	.wc {
		position: fixed;
		top: 0;
		right: 0;
		z-index: 1000;
		display: flex;
	}
	button {
		width: 46px;
		height: var(--band);
		display: grid;
		place-items: center;
		color: var(--text-1);
		transition: background-color 80ms linear;
	}
	button:hover {
		background: var(--bg-raised);
	}
	svg {
		width: 10px;
		height: 10px;
		fill: none;
		stroke: currentColor;
		stroke-width: 1;
	}
	.small button {
		height: 32px;
	}
	/* over the photo viewer's dark backdrop */
	.dark button {
		color: var(--lightbox-fg);
	}
	.dark button:hover {
		background: var(--lightbox-ctl-hover);
	}
	.wc .x:hover {
		background: var(--caption-close);
		color: var(--caption-close-text);
	}
</style>
