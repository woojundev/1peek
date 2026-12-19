<script lang="ts">
	import Main from '$lib/ui/Main.svelte';
	import Locked from '$lib/ui/Locked.svelte';
	import Lightbox from '$lib/ui/Lightbox.svelte';
	import { overlay } from '$lib/ui/overlay.svelte';
	import Onboarding from '$lib/onboarding/Onboarding.svelte';
	import WindowControls from '$lib/ui/WindowControls.svelte';
	import { lockState, onLocked, openSettings, setupState } from '$lib/api';
	import { fade } from '$lib/motion';
	import { isWindows } from '$lib/platform';
	import { inTauri } from '$lib/api';
	import type { SetupState } from '$lib/types';

	let setup = $state.raw<SetupState | null>(null);
	setupState().then((s) => (setup = s));

	// While locked nothing real is mounted (not even hidden); Main loads again after unlocking.
	let locked = $state<boolean | null>(null);
	lockState().then((l) => (locked = l));
	$effect(() => {
		const off = onLocked(() => {
			locked = true;
			overlay.photo = null;
		});
		return () => void off.then((f) => f());
	});

	// First-run hand-off: Main mounts underneath while the found list flies onto its first row.
	let handoff = $state(false);
	let ready: (firstRow: DOMRect | null) => void = () => {};
	function startHandoff() {
		handoff = true;
		return new Promise<DOMRect | null>((r) => (ready = r));
	}
	function finish() {
		handoff = false;
		setup = { step: 'ready' };
	}
</script>

{#if locked}
	<div class="screen" out:fade={{ duration: 240 }}><Locked onunlock={() => (locked = false)} /></div>
{/if}
{#if locked === false && (setup?.step === 'ready' || handoff)}
	<div class="screen" in:fade={{ duration: handoff ? 0 : 240 }}><Main arrive={handoff} onready={(r) => ready(r)} /></div>
{/if}
{#if locked === false && setup && setup.step !== 'ready'}
	<div class="screen"><Onboarding {setup} onhandoff={startHandoff} onfinish={finish} /></div>
{/if}
<!-- page root, outside every pane: the viewer must not be positioned by a transformed ancestor -->
{#if locked === false}<Lightbox />{/if}

{#if isWindows && inTauri}<WindowControls />{/if}

<!-- Windows has no app menu: Ctrl+, opens Settings like ⌘, on the Mac. -->
<svelte:window onkeydown={(e) => isWindows && e.ctrlKey && e.key === ',' && openSettings()} />

<style>
	.screen {
		position: fixed;
		inset: 0;
	}
</style>
