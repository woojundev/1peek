<script lang="ts">
	import { tick } from 'svelte';
	import LinkDialog from './LinkDialog.svelte';
	import Avatar from './Avatar.svelte';
	import MessageRun from './MessageRun.svelte';
	import * as api from '$lib/api';
	import { roomTitle } from '$lib/format';
	import { buildItems } from '$lib/transcript';
	import { fadeIn, reducedMotion } from '$lib/motion';
	import { overlay } from './overlay.svelte';
	import { modKey } from '$lib/platform';
	import type { Message, Room } from '$lib/types';

	let room = $state.raw<Room | null>(null);
	let msgs = $state.raw<Message[]>([]);
	let highlight = $state<string | null>(null);
	let items = $derived(buildItems(msgs));

	let scroller: HTMLDivElement;
	let seq = 0; // drops responses from a room we already left
	let around = $state<string | null>(null); // logId the current window was opened at (null = latest page)
	// Jump-to-latest button: shown when more than a viewport above the bottom, or when the latest page isn't loaded.
	let far = $state(false);
	let fresh = $state(0); // messages that arrived while scrolled up
	const JUMP = '최신 메시지로 이동';
	let jump = $derived(!!room && (far || !!around || fresh > 0));
	let exhausted = false;
	let loadingOlder = false;
	let prevChat: string | undefined;
	let hlTimer: ReturnType<typeof setTimeout>;
	// Where each room was left this session (anchor message, or "at the bottom").
	const positions = new Map<string, { anchor: Anchor | null; atBottom: boolean }>();

	type Anchor = { id: string; delta: number };
	const atBottom = () => scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < 4;

	/**
	 * Open a room at its latest page, or around `logId` (search / deleted hit).
	 * Reopening a room returns to where it was left; `latest` jumps to the newest message instead.
	 */
	export async function open(r: Room, logId?: string, latest = false) {
		if (room) positions.set(room.chatId, { anchor: topVisible(), atBottom: atBottom() });
		const my = ++seq;
		const page = logId ? await api.messagesAround(r.chatId, logId) : await api.messages(r.chatId);
		if (my !== seq) return;
		room = r;
		msgs = page;
		around = logId ?? null;
		exhausted = false;
		fresh = 0;
		await tick();
		if (room?.chatId !== prevChat) fadeIn(scroller);
		prevChat = room?.chatId;
		place(r, logId, latest);
		measure();
	}
	function place(r: Room, logId?: string, latest = false) {
		if (logId) return jumpTo(logId);
		const left = positions.get(r.chatId);
		if (latest) return void (scroller.scrollTop = scroller.scrollHeight);
		if (left && !left.atBottom && left.anchor && restore(left.anchor)) return;
		const divider = scroller.querySelector<HTMLElement>('[data-unread]');
		scroller.scrollTop = divider ? divider.offsetTop - 12 : scroller.scrollHeight;
	}

	/** Scroll to the newest message (button, ⌘↓, notification). A search/deleted window loads the latest page first. */
	export async function latest() {
		if (!room) return;
		if (around) return open(room, undefined, true);
		fresh = 0;
		scroller.scrollTo({ top: scroller.scrollHeight, behavior: reducedMotion() ? 'instant' : 'smooth' });
	}

	function measure() {
		const gap = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight;
		far = gap > scroller.clientHeight;
		if (gap < 4 && !around) fresh = 0;
	}
	function onscroll() {
		if (scroller.scrollTop < 300) loadOlder();
		measure();
	}
	function onkeydown(e: KeyboardEvent) {
		const typing = e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement;
		if (modKey(e) && e.key === 'ArrowDown' && !typing && !overlay.photo && !overlay.link && room) {
			e.preventDefault();
			latest();
		}
	}

	/** Reload after the DB changed, keeping the reading position (or the bottom if we were there). */
	export async function refresh(r: Room | undefined) {
		if (!room) return;
		if (r) room = r;
		const my = seq;
		const chatId = room.chatId;
		// Reload everything loaded so far (unread counts of older messages change too), plus room for new ones.
		const page = around ? await api.messagesAround(chatId, around) : await api.messages(chatId, undefined, msgs.length + 80);
		if (my !== seq) return;
		const wasAtBottom = atBottom();
		const anchor = topVisible();
		const last = msgs.at(-1)?.logId;
		if (!wasAtBottom && !around && last)
			fresh += page.filter((m) => m.kind !== 'system' && BigInt(m.logId) > BigInt(last)).length;
		if (around || !page.length) msgs = page;
		else {
			const first = BigInt(page[0].logId);
			msgs = [...msgs.filter((m) => BigInt(m.logId) < first), ...page];
		}
		await tick();
		if (wasAtBottom) scroller.scrollTop = scroller.scrollHeight;
		else if (anchor) restore(anchor);
		measure();
	}

	async function loadOlder() {
		if (!room || exhausted || loadingOlder || !msgs.length) return;
		loadingOlder = true;
		const my = seq;
		const older = await api.messages(room.chatId, msgs[0].logId);
		loadingOlder = false;
		if (my !== seq) return;
		if (!older.length) return void (exhausted = true);
		const anchor = topVisible();
		msgs = [...older, ...msgs];
		await tick();
		if (anchor) restore(anchor);
	}

	function topVisible(): Anchor | null {
		for (const el of scroller.querySelectorAll<HTMLElement>('[data-log-id]'))
			if (el.offsetTop + el.offsetHeight > scroller.scrollTop) return { id: el.dataset.logId!, delta: el.offsetTop - scroller.scrollTop };
		return null;
	}
	function restore({ id, delta }: Anchor) {
		const el = scroller.querySelector<HTMLElement>(`[data-log-id="${id}"]`);
		if (el) scroller.scrollTop = el.offsetTop - delta;
		return !!el;
	}
	function jumpTo(logId: string) {
		scroller.querySelector(`[data-log-id="${logId}"]`)?.scrollIntoView({ block: 'center' });
		highlight = logId;
		clearTimeout(hlTimer);
		hlTimer = setTimeout(() => (highlight = null), 1600);
	}
</script>

<svelte:window {onkeydown} />

<main class="chat">
	<!-- "deep": the whole band drags, including the avatar, title and count (buttons excepted) -->
	<header class="head" data-tauri-drag-region="deep">
		{#if room}
			<span class="pf"><Avatar urls={room.avatars} size={28} group={room.kind === 'group'} /></span>
			<b class={{ none: !room.title }}>{roomTitle(room)}</b>
			{#if room.memberCount > 0}<span class="n">{room.memberCount}</span>{/if}
		{/if}
	</header>
	<div class="log" bind:this={scroller} {onscroll}>
		<div class="inner">
			{#each items as it (it.key)}
				{#if it.t === 'day'}
					<div class="sep plain">{it.label}</div>
				{:else if it.t === 'unread'}
					<div class="sep" data-unread>안 읽은 메시지</div>
				{:else if it.t === 'system'}
					<div class="sep plain sys" data-log-id={it.logId}>{it.text}</div>
				{:else}
					<MessageRun run={it} {highlight} />
				{/if}
			{/each}
		</div>
	</div>
	<button class={['jump', { on: jump }]} tabindex={jump ? 0 : -1} aria-hidden={!jump} aria-label={JUMP} title={JUMP} onclick={latest}>
		<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"
			><path d="m4 6.2 4 4 4-4" /></svg
		>
		{#if fresh > 0}<span class="badge">{fresh > 99 ? '99+' : fresh}</span>{/if}
	</button>
	<LinkDialog />
</main>

<style>
	.chat {
		position: relative;
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
		background: var(--bg-content);
	}
	/* title band (app.css): a 28 px line centred on the traffic lights, hairline at the band's bottom */
	.head {
		height: var(--band);
		flex: none;
		display: flex;
		align-items: flex-start;
		gap: 10px;
		padding: calc(var(--tl-center) - 14px) calc(24px + var(--wc-width)) 0 24px;
		border-bottom: 1px solid var(--line);
		white-space: nowrap;
	}
	.head > * {
		height: 28px;
		line-height: 28px;
	}
	/* clicks fall through to the band so it still drags */
	.pf {
		display: block;
		pointer-events: none;
	}
	.head b {
		font-size: 16px;
		font-weight: 600;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.head .none {
		color: var(--text-3);
		font-weight: 500;
	}
	.n {
		font-size: 13px;
		color: var(--text-3);
		margin-left: -2px;
	}
	.log {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		position: relative;
		display: flex;
		flex-direction: column;
	}
	.inner {
		margin-top: auto;
		padding: 4px 24px 22px;
	}
	.sep {
		display: flex;
		align-items: center;
		gap: 12px;
		font-size: 11.5px;
		color: var(--text-3);
		margin: 18px 0 14px;
	}
	.sep::before,
	.sep::after {
		content: '';
		flex: 1;
		height: 1px;
		background: var(--line);
	}
	.sep.plain {
		justify-content: center;
	}
	.sep.sys {
		font-size: 12px;
		text-align: center;
	}
	.sep.plain::before,
	.sep.plain::after {
		display: none;
	}
	/* jump to latest: fades in rising 4 px (160 ms); hover/press like every control (DESIGN §8) */
	.jump {
		position: absolute;
		right: 20px;
		bottom: 20px;
		width: 36px;
		height: 36px;
		border-radius: 50%;
		display: grid;
		place-items: center;
		background: var(--bg-content);
		box-shadow: var(--fab-edge);
		color: var(--text-2);
		opacity: 0;
		transform: translateY(4px);
		pointer-events: none;
		transition:
			opacity 160ms cubic-bezier(0.2, 0.8, 0.2, 1),
			transform 160ms cubic-bezier(0.2, 0.8, 0.2, 1),
			background-color 120ms ease-out;
	}
	.jump.on {
		opacity: 1;
		transform: none;
		pointer-events: auto;
	}
	.jump:hover {
		background: var(--bg-hover);
		color: var(--text-1);
	}
	.jump:active {
		background: var(--bg-raised);
		transition-duration: 0ms;
	}
	.jump svg {
		width: 16px;
		height: 16px;
	}
	.badge {
		position: absolute;
		top: -6px;
		right: -6px;
		min-width: 18px;
		height: 18px;
		padding: 0 5px;
		border-radius: 9px;
		background: var(--fab-badge);
		color: var(--fab-badge-text);
		font-size: 11px;
		font-weight: 600;
		line-height: 18px;
		text-align: center;
	}
	@media (prefers-reduced-motion: reduce) {
		.jump {
			transition: none;
		}
	}
</style>
