<script lang="ts" generics="T extends string">
	// Segmented tabs: a gray pill slides under the selected tab. All tab styling lives here.
	import { easeCss, reducedMotion } from '$lib/motion';

	let {
		tabs,
		active,
		onpick
	}: { tabs: { id: T; label: string; count: number }[]; active: T | null; onpick: (id: T) => void } = $props();

	let els: Record<string, HTMLButtonElement> = {};
	let pill = $state<{ x: number; w: number } | null>(null);
	let animate = $state(false);

	// Re-measure when the selection or a count (tab width) changes.
	$effect(() => {
		void tabs;
		const el = active && els[active];
		if (el) pill = { x: el.offsetLeft, w: el.offsetWidth };
		// No slide on first placement.
		if (el && !animate) requestAnimationFrame(() => (animate = !reducedMotion()));
	});
</script>

<nav class="tabs">
	{#if pill}
		<span
			class={['pill', { off: !active }]}
			style:width="{pill.w}px"
			style:transform="translateX({pill.x}px)"
			style:transition={animate ? `transform 220ms ${easeCss}, width 220ms ${easeCss}, opacity 120ms ease-out` : 'none'}
		></span>
	{/if}
	{#each tabs as t (t.id)}
		<button bind:this={els[t.id]} class={{ on: active === t.id }} onclick={() => onpick(t.id)}>
			<span class="t" data-t={t.label}>{t.label}</span>{#if t.count > 0}<b>{t.count}</b>{/if}
		</button>
	{/each}
</nav>

<style>
	.tabs {
		position: relative;
		isolation: isolate;
		display: flex;
		gap: 2px;
		padding: 0 10px;
		flex: none;
	}
	.pill {
		position: absolute;
		left: 0;
		top: 0;
		height: 100%;
		border-radius: 8px;
		background: var(--bg-raised);
		box-shadow: 0 0 0 1px var(--raised-edge);
		z-index: -1;
	}
	.pill.off {
		opacity: 0;
	}
	button {
		position: relative;
		height: 30px;
		padding: 0 10px;
		border-radius: 8px;
		font-size: 14px;
		font-weight: 500;
		color: var(--text-3);
		white-space: nowrap;
		display: flex;
		align-items: center;
		transition:
			background-color 120ms ease-out,
			color 120ms ease-out;
	}
	button:not(.on):hover {
		background: var(--bg-hover);
	}
	button:not(.on):active {
		background: var(--bg-raised);
		transition-duration: 0ms;
	}
	/* Reserve the bold width so switching tabs never shifts the row. */
	.t {
		display: inline-grid;
	}
	.t::after {
		content: attr(data-t);
		font-weight: 600;
		height: 0;
		visibility: hidden;
		overflow: hidden;
	}
	b {
		font-weight: 500;
		font-size: 12px;
		margin-left: 4px;
		color: var(--text-3);
	}
	.on {
		color: var(--text-1);
		font-weight: 600;
	}
	.on b {
		color: var(--text-2);
	}
</style>
