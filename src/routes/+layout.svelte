<script lang="ts">
	import '$lib/styles/tokens.css';
	import '../app.css';
	import { rememberSelection } from '$lib/ui/menu';
	import { watchSettings } from '$lib/settings.svelte';
	import { isWindows } from '$lib/platform';
	import { inTauri } from '$lib/api';

	let { children } = $props();
	// Windows: no system title bar; `html.win` makes room for WindowControls (--wc-width, app.css).
	if (isWindows && inTauri) document.documentElement.classList.add('win');

	$effect(() => {
		const off = watchSettings();
		return () => void off.then((f) => f());
	});
</script>

<!-- No webview context menu anywhere; components show native menus (src/lib/ui/menu.ts). -->
<svelte:window oncontextmenu={(e) => e.preventDefault()} onpointerdowncapture={rememberSelection} />

{@render children()}
