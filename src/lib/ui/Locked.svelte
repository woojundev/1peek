<script lang="ts">
	// Lock screen (DESIGN §14): the two-pane frame stays, every name/photo/message is a flat bar, and a small panel
	// asks for Touch ID. Nothing real is rendered here. While the system sheet is up the panel steps aside.
	import { unlock } from '$lib/api';
	import { os } from '$lib/platform';

	let { onunlock }: { onunlock: () => void } = $props();

	const ROWS = [
		[96, 190],
		[64, 210],
		[128, 160],
		[140, 200],
		[56, 120],
		[120, 180],
		[70, 150],
		[104, 196],
		[88, 170],
		[110, 204]
	];
	let asking = $state(false);

	async function go() {
		if (asking) return;
		asking = true;
		const ok = await unlock().catch(() => false);
		if (ok) onunlock();
		else asking = false;
	}
</script>

<div class="app">
	<section class="list">
		<div class="top" data-tauri-drag-region></div>
		<div class="tabs"><i class="k" style:width="56px"></i><i class="k" style:width="30px"></i><i class="k" style:width="50px"></i><i
				class="k"
				style:width="92px"
			></i></div>
		<div class="srch"></div>
		<div class="rows">
			{#each ROWS as [a, b], i (i)}
				<div class="row"><span class="sq k"></span><span class="mid"><i class="k" style:width="{a}px"></i><i class="k" style:width="{b}px"></i></span></div>
			{/each}
		</div>
	</section>
	<main class="chat"><div class="head" data-tauri-drag-region></div></main>

	<div class={['panel', { asking }]} role="dialog" aria-labelledby="lock-title">
		<img src="/icon.png" alt="" draggable="false" />
		<b id="lock-title">1Peek 잠김</b>
		<button class="btn" onclick={go}>
			<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
				><path d="M6.2 5.6A8.6 8.6 0 0 1 20.4 12" /><path d="M3.8 9.4a8.6 8.6 0 0 1 1-2.2" /><path d="M3.6 13.2v-.8" /><path
					d="M7 19.4c-.8-1.8-1.2-4.2-1.2-6.8a6.2 6.2 0 0 1 10.4-4.5"
				/><path d="M18 11.2c.2.6.2 1 .2 1.6 0 2.4-.3 4.8-1 6.8" /><path d="M9.6 20.6c-.8-2.2-1.2-4.8-1.2-7.6a3.6 3.6 0 0 1 7.2 0c0 1.2 0 2.3-.2 3.4" /><path
					d="M15 19.6c-.2.6-.4 1.2-.7 1.7"
				/><path d="M12 13c0 3 .4 5.6 1.4 8" /></svg
			>
			{os('Touch ID 잠금 해제', 'Windows Hello 잠금 해제')}
		</button>
	</div>
</div>

<style>
	.app {
		position: relative;
		height: 100vh;
		display: grid;
		grid-template-columns: 360px 1fr;
		background: var(--bg-content);
		overflow: hidden;
	}
	.list {
		background: var(--bg-pane);
		border-right: 1px solid var(--line);
	}
	.top {
		height: var(--band);
	}
	.k {
		display: block;
		background: var(--skeleton);
		border-radius: 6px;
	}
	.tabs {
		display: flex;
		align-items: center;
		gap: 10px;
		height: 30px;
		margin-top: 8px;
		padding: 0 20px;
	}
	.tabs .k {
		height: 14px;
	}
	.srch {
		margin: 12px 10px 6px;
		height: 34px;
		border-radius: 10px;
		background: var(--skeleton);
	}
	.rows {
		padding: 2px 10px;
	}
	.row {
		display: flex;
		align-items: center;
		gap: 12px;
		height: 72px;
		padding: 0 10px;
	}
	.row .sq {
		flex: none;
		width: 46px;
		height: 46px;
		border-radius: 0;
	}
	.mid {
		display: flex;
		flex-direction: column;
		gap: 9px;
	}
	.mid .k:first-child {
		height: 12px;
	}
	.mid .k + .k {
		height: 10px;
	}
	.head {
		height: var(--band);
		border-bottom: 1px solid var(--line);
	}

	.panel {
		position: absolute;
		left: 50%;
		top: 50%;
		transform: translate(-50%, -50%);
		width: 300px;
		padding: 30px 28px 26px;
		border-radius: 14px;
		background: var(--bg-sheet);
		box-shadow: var(--sheet-shadow);
		display: flex;
		flex-direction: column;
		align-items: center;
		transition: opacity 120ms cubic-bezier(0.2, 0.8, 0.2, 1);
	}
	/* the system Touch ID sheet is up: never stack two panels */
	.panel.asking {
		opacity: 0;
		pointer-events: none;
	}
	img {
		width: 72px;
		height: 72px;
	}
	b {
		margin-top: 14px;
		font-size: 16px;
		font-weight: 600;
		line-height: 22px;
	}
	.btn {
		margin-top: 22px;
		width: 100%;
		height: 36px;
		border-radius: 10px;
		background: var(--btn-bg);
		color: var(--btn-text);
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		font-size: 14px;
		font-weight: 600;
		transition: background-color 120ms ease-out;
	}
	.btn:hover {
		background: var(--btn-hover);
	}
	.btn:active {
		background: var(--btn-press);
		transform: scale(0.98);
		transition-duration: 0ms;
	}
	.btn svg {
		width: 18px;
		height: 18px;
	}
	@media (prefers-reduced-motion: reduce) {
		.panel {
			transition: none;
		}
	}
</style>
