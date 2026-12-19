<script lang="ts">
	// Refresh icon + "updated n ago". Click re-copies the DB; the icon turns while that runs.
	import { easeCss, reducedMotion } from '$lib/motion';

	let { label, onrefresh }: { label: string; onrefresh: () => Promise<void> } = $props();

	let icon: SVGSVGElement;
	let pending = $state(false);

	// Whole turns only, so the icon never stops crooked.
	function turn() {
		if (reducedMotion()) return;
		icon.animate([{ transform: 'rotate(0)' }, { transform: 'rotate(360deg)' }], { duration: 700, easing: easeCss })
			.finished.then(() => pending && turn());
	}
	async function click() {
		if (pending) return;
		pending = true;
		turn();
		try {
			await onrefresh();
		} catch {
			// The label simply keeps its old time.
		}
		pending = false;
	}
</script>

<button class="refresh" onclick={click} aria-busy={pending}>
	<svg bind:this={icon} viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
		><path d="M13.25 8A5.25 5.25 0 1 1 11.7 4.3" /><path d="M12.2 1.9v2.75H9.45" /></svg
	>
	{label}
</button>

<style>
	.refresh {
		height: 26px;
		display: flex;
		align-items: center;
		gap: 5px;
		padding: 0 10px 0 9px;
		border-radius: 7px;
		font-size: 11.5px;
		color: var(--text-3);
		white-space: nowrap;
		transition:
			background-color 120ms ease-out,
			color 120ms ease-out;
	}
	.refresh:hover {
		background: var(--bg-hover);
		color: var(--text-2);
	}
	.refresh:active {
		background: var(--bg-raised);
		transform: scale(0.98);
		transition-duration: 0ms;
	}
	svg {
		width: 13px;
		height: 13px;
		flex: none;
	}
</style>
