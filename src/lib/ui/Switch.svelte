<script lang="ts">
	// macOS-proportioned switch (38×22, knob 18) in ink, not the system accent (DESIGN §14).
	let { on, label, onchange }: { on: boolean; label: string; onchange: (on: boolean) => void } = $props();
</script>

<button class={['sw', { on }]} role="switch" aria-checked={on} aria-label={label} onclick={() => onchange(!on)}></button>

<style>
	.sw {
		position: relative;
		flex: none;
		width: 38px;
		height: 22px;
		border-radius: 11px;
		background: var(--switch-off);
		transition: background-color 160ms cubic-bezier(0.2, 0.8, 0.2, 1);
	}
	.sw::after {
		content: '';
		position: absolute;
		top: 2px;
		left: 2px;
		width: 18px;
		height: 18px;
		border-radius: 50%;
		background: var(--switch-knob-off);
		box-shadow: var(--switch-knob-shadow);
		transition:
			transform 160ms cubic-bezier(0.2, 0.8, 0.2, 1),
			background-color 160ms cubic-bezier(0.2, 0.8, 0.2, 1);
	}
	.sw.on {
		background: var(--switch-on);
	}
	.sw.on::after {
		transform: translateX(16px);
		background: var(--switch-knob);
	}
	@media (prefers-reduced-motion: reduce) {
		.sw,
		.sw::after {
			transition: none;
		}
	}
</style>
