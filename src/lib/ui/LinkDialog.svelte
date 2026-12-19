<script lang="ts">
	// Confirm before leaving the app for a link. Esc cancels, Enter opens.
	import { openLink } from '$lib/api';
	import { middle } from '$lib/links';
	import { fade } from '$lib/motion';
	import { overlay } from './overlay.svelte';

	let url = $derived(overlay.link);

	const close = () => (overlay.link = null);
	function open() {
		if (url) openLink(url);
		close();
	}
	function onkeydown(e: KeyboardEvent) {
		if (!url) return;
		if (e.key === 'Escape') close();
		else if (e.key === 'Enter') open();
		else return;
		e.preventDefault();
	}
</script>

<svelte:window {onkeydown} />

{#if url}
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<div class="scrim" transition:fade={{ duration: 120 }} onclick={(e) => e.target === e.currentTarget && close()}>
		<div class="sheet" role="dialog" aria-modal="true" aria-labelledby="link-title">
			<h2 id="link-title">링크를 열까요?</h2>
			<p class="url" title={url}>{middle(url, 36)}</p>
			<div class="btns">
				<button class="btn" onclick={close}>취소</button>
				<button class="btn primary" onclick={open}>열기</button>
			</div>
		</div>
	</div>
{/if}

<style>
	.scrim {
		position: absolute;
		inset: 0;
		z-index: 10;
		display: grid;
		place-items: center;
		background: var(--scrim);
	}
	.sheet {
		width: 320px;
		padding: 20px 20px 16px;
		border-radius: 14px;
		background: var(--bg-sheet);
		box-shadow: var(--sheet-shadow);
	}
	h2 {
		font-size: 14px;
		font-weight: 600;
		line-height: 20px;
	}
	.url {
		margin-top: 6px;
		font-size: 12.5px;
		line-height: 18px;
		color: var(--text-2);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		user-select: text;
		-webkit-user-select: text;
		cursor: text;
	}
	.btns {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		margin-top: 18px;
	}
	.btn {
		height: 30px;
		min-width: 64px;
		padding: 0 14px;
		border-radius: 8px;
		font-size: 13px;
		font-weight: 500;
		text-align: center;
		background: var(--btn-2);
		transition: background-color 120ms ease-out;
	}
	.btn:hover {
		background: var(--btn-2-hover);
	}
	.btn.primary {
		background: var(--btn-bg);
		color: var(--btn-text);
		font-weight: 600;
	}
	.btn.primary:hover {
		background: var(--btn-hover);
	}
	.btn:active {
		transform: scale(0.98);
		transition-duration: 0ms;
	}
	.btn:not(.primary):active {
		background: var(--btn-2-press);
	}
	.btn.primary:active {
		background: var(--btn-press);
	}
</style>
