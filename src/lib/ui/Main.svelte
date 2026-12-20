<script lang="ts">
	import { tick } from 'svelte';
	import Chat from './Chat.svelte';
	import RefreshButton from './RefreshButton.svelte';
	import RoomList from './RoomList.svelte';
	import SearchResults from './SearchResults.svelte';
	import TabBar from './TabBar.svelte';
	import { editMenu, popup } from './menu';
	import * as api from '$lib/api';
	import { isWindows } from '$lib/platform';
	import { prefs } from '$lib/settings.svelte';
	import type { Room, SearchHit } from '$lib/types';

	type Tab = 'unread' | 'all' | 'open' | 'deleted';

	let {
		arrive = false,
		onready
	}: {
		/** first-run hand-off: chrome and transcript arrive; the list stays hidden while the found list lands on it */
		arrive?: boolean;
		/** after the first load, with the first row's rect (null when the opening list is empty) */
		onready?: (firstRow: DOMRect | null) => void;
	} = $props();

	let rooms = $state.raw<Room[]>([]);
	let deletedHits = $state.raw<SearchHit[]>([]);
	let tab = $state<Tab>('unread');
	let query = $state('');
	let hits = $state.raw<SearchHit[] | null>(null);
	let selected = $state<string | null>(null);
	let selectedHit = $state<string | null>(null);
	let updatedAt = $state(Date.now());
	let now = $state(Date.now());
	let chat: Chat;
	let list: HTMLDivElement;

	// Each tab (and search results) keeps its own list scroll position.
	type View = Tab | 'search';
	let view = $derived<View>(hits ? 'search' : tab);
	const scrollMemory: Partial<Record<View, number>> = {};
	$effect(() => {
		const v = view;
		tick().then(() => (list.scrollTop = scrollMemory[v] ?? 0));
	});

	let unreadCount = $derived(rooms.filter((r) => r.unread > 0).length);
	let shown = $derived(
		tab === 'unread' ? rooms.filter((r) => r.unread > 0) : tab === 'open' ? rooms.filter((r) => r.kind === 'open') : rooms
	);
	let showDeleted = $derived(prefs.s?.showDeletedTab ?? true);
	let tabs = $derived([
		{ id: 'unread' as const, label: '안 읽음', count: unreadCount },
		{ id: 'all' as const, label: '전체', count: 0 },
		{ id: 'open' as const, label: '오픈채팅', count: 0 },
		...(showDeleted ? [{ id: 'deleted' as const, label: '삭제된 메시지', count: deletedHits.length }] : [])
	]);
	// Settings can hide the deleted tab while it is open.
	$effect(() => {
		if (!showDeleted && tab === 'deleted') tab = 'unread';
	});
	let updatedLabel = $derived.by(() => {
		const s = Math.max(0, Math.floor((now - updatedAt) / 1000));
		if (s < 2) return '방금 업데이트됨';
		if (s < 60) return `${s}초 전 업데이트`;
		return `${Math.floor(s / 60)}분 전 업데이트`;
	});

	async function load() {
		[rooms, deletedHits] = await Promise.all([api.rooms(), api.deleted()]);
		updatedAt = now = Date.now();
	}

	load().then(async () => {
		const first = shown[0] ?? rooms[0];
		if (first) pick(first);
		await tick();
		onready?.(list.querySelector('.row')?.getBoundingClientRect() ?? null);
	});

	$effect(() => {
		const t = setInterval(() => (now = Date.now()), 1000);
		const offs = [
			api.onDbChanged(async () => {
				await load();
				if (query.trim()) hits = await api.search(query.trim());
				chat.refresh(rooms.find((r) => r.chatId === selected));
			}),
			api.onOpenRoom(({ chatId }) => openRoom(chatId))
		];
		return () => {
			clearInterval(t);
			offs.forEach((p) => p.then((f) => f()));
		};
	});

	function pick(room: Room, latest = false) {
		selected = room.chatId;
		selectedHit = null;
		chat.open(room, undefined, latest);
	}
	/** A notification was clicked: show that room at its newest message (on the all tab if this tab hides it). */
	async function openRoom(chatId: string) {
		if (!rooms.some((r) => r.chatId === chatId)) await load();
		const room = rooms.find((r) => r.chatId === chatId);
		if (!room) return;
		if (hits || tab === 'deleted' || !shown.some((r) => r.chatId === chatId)) pickTab('all');
		pick(room, true);
		await tick();
		await tick(); // after the tab's remembered scroll position is restored
		list.querySelector('.row.on')?.scrollIntoView({ block: 'nearest' });
	}
	function pickHit(h: SearchHit) {
		selected = h.room.chatId;
		selectedHit = h.message.logId;
		chat.open(h.room, h.message.logId);
	}

	let debounce: ReturnType<typeof setTimeout>;
	function onSearch() {
		clearTimeout(debounce);
		const q = query.trim();
		if (!q) return void (hits = null);
		debounce = setTimeout(async () => {
			const res = await api.search(q);
			if (query.trim() !== q) return;
			hits = res;
			scrollMemory.search = list.scrollTop = 0;
		}, 200);
	}
	function pickTab(id: Tab) {
		tab = id;
		query = '';
		hits = null;
		scrollMemory.search = 0;
	}
</script>

<div class={['app', { arrive }]}>
	<section class="list">
		<div class="top" data-tauri-drag-region="deep">
			<!-- Windows: the app's name where the Mac has its window buttons -->
			{#if isWindows}<span class="brand"><img src="/icon.png" alt="" draggable="false" />1Peek</span>{/if}
			<RefreshButton label={updatedLabel} onrefresh={api.refresh} />
			<!-- Windows has no app menu (⌘, on the Mac), so settings get a button here -->
			{#if isWindows}<button class="gear" aria-label="설정" title="설정" onclick={api.openSettings}
					><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"
						><circle cx="12" cy="12" r="3" /><path
							d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"
						/></svg
					></button
				>{/if}
		</div>
		<TabBar {tabs} active={hits ? null : tab} onpick={pickTab} />
		<label class="search">
			<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"
				><circle cx="7" cy="7" r="4.75" /><path d="m10.6 10.6 3.2 3.2" /></svg
			>
			<input type="text" placeholder="메시지 검색" spellcheck="false" autocomplete="off" bind:value={query} oninput={onSearch}
				oncontextmenu={(e) => popup(e, editMenu)} />
		</label>
		<div class="scroll" bind:this={list} onscroll={() => (scrollMemory[view] = list.scrollTop)}>
			{#if hits}
				<SearchResults {hits} query={query.trim()} empty="검색 결과가 없어요" selected={selectedHit} onpick={pickHit} />
			{:else if tab === 'deleted'}
				<SearchResults hits={deletedHits} empty="삭제된 메시지가 없어요" selected={selectedHit} onpick={pickHit} />
			{:else}
				<RoomList rooms={shown} {selected} onpick={pick} onlatest={(r) => pick(r, true)} onrefresh={api.refresh} />
			{/if}
		</div>
	</section>
	<Chat bind:this={chat} />
</div>

<style>
	.app {
		height: 100vh;
		display: grid;
		grid-template-columns: 360px 1fr;
		background: var(--bg-content);
	}
	.list {
		background: var(--bg-pane);
		border-right: 1px solid var(--line);
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
	}
	/* title band: refresh button centred on the traffic lights (app.css --tl-center) */
	.top {
		height: var(--band);
		flex: none;
		display: flex;
		align-items: flex-start;
		justify-content: flex-end;
		padding: calc(var(--tl-center) - 13px) 10px 0;
	}
	.brand {
		margin-right: auto;
		height: 26px;
		padding-left: 6px;
		display: flex;
		align-items: center;
		gap: 9px;
		font-size: 16px;
		font-weight: 800;
		letter-spacing: -0.01em;
		pointer-events: none;
	}
	.gear {
		width: 26px;
		height: 26px;
		margin-left: 4px;
		border-radius: 7px;
		display: grid;
		place-items: center;
		color: var(--text-3);
	}
	.gear:hover {
		color: var(--text-1);
		background: var(--bg-hover);
	}
	.gear svg {
		width: 16px;
		height: 16px;
	}
	.brand img {
		width: 26px;
		height: 26px;
	}
	.list > :global(.tabs) {
		margin-top: 8px;
	}
	.search {
		flex: none;
		margin: 12px 10px 6px;
		height: 34px;
		border-radius: 10px;
		background: var(--bg-raised);
		box-shadow: 0 0 0 1px var(--raised-edge);
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 0 10px;
		font-size: 13px;
		color: var(--text-3);
	}
	.search:has(input:focus-visible) {
		outline: 2px solid var(--text-3);
		outline-offset: 1px;
	}
	.search svg {
		width: 15px;
		height: 15px;
		flex: none;
	}
	.search input {
		flex: 1;
		min-width: 0;
		height: 100%;
		border: 0;
		outline: none;
		background: none;
		font-size: 13px;
		color: var(--text-1);
	}
	.search input::placeholder {
		color: var(--text-3);
	}
	.scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
	}
	/* first-run hand-off (DESIGN §9): chrome +460 ms, transcript +560 ms from the right */
	.arrive .scroll {
		visibility: hidden;
	}
	.arrive .list > :global(:not(.scroll)) {
		animation: chrome-in 420ms cubic-bezier(0.2, 0.8, 0.2, 1) 460ms backwards;
	}
	.arrive > :global(:last-child) {
		animation: chat-in 440ms cubic-bezier(0.2, 0.8, 0.2, 1) 560ms backwards;
	}
	@keyframes chrome-in {
		from {
			opacity: 0;
			transform: translateY(-8px);
		}
	}
	@keyframes chat-in {
		from {
			opacity: 0;
			transform: translateX(24px);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.arrive .list > :global(:not(.scroll)),
		.arrive > :global(:last-child) {
			animation: none;
		}
	}
</style>
