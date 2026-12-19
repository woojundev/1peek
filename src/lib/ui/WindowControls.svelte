<script lang="ts">
	// Windows only: the window has no system title bar, so minimize / maximize / close sit in our title band
	// (top-right, 46×32 like Windows 11). The settings window shows close only.
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import { overlay } from './overlay.svelte';

	let { closeOnly = false }: { closeOnly?: boolean } = $props();

	const win = getCurrentWindow();
	const MIN = '최소화';
	const MAX = '최대화';
	const RESTORE = '이전 크기로 복원';
	const CLOSE = '닫기';
	let maximized = $state(false);
	const sync = () => win.isMaximized().then((m) => (maximized = m));
	$effect(() => {
		sync();
		const off = win.onResized(sync);
		return () => void off.then((f) => f());
	});
</script>

<!-- glyphs: Segoe Fluent Icons (Windows 11) / MDL2 Assets (10) -->
<div class={['wc', { dark: overlay.photo }]}>
	{#if !closeOnly}
		<button aria-label={MIN} title={MIN} onclick={() => win.minimize()}>{'\uE921'}</button>
		<button aria-label={maximized ? RESTORE : MAX} title={maximized ? RESTORE : MAX} onclick={() => win.toggleMaximize()}
			>{maximized ? '\uE923' : '\uE922'}</button
		>
	{/if}
	<button class="x" aria-label={CLOSE} title={CLOSE} onclick={() => win.close()}>{'\uE8BB'}</button>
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
		height: 32px;
		display: grid;
		place-items: center;
		font: 10px 'Segoe Fluent Icons', 'Segoe MDL2 Assets';
		color: var(--text-1);
		transition: background-color 80ms linear;
	}
	button:hover {
		background: var(--bg-raised);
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
