<script lang="ts">
	import Avatar from './Avatar.svelte';
	import { badge, formatListTime, kindLabel, roomTitle } from '$lib/format';
	import type { Room } from '$lib/types';

	let {
		room,
		on = false,
		onclick,
		oncontextmenu
	}: { room: Room; on?: boolean; onclick: () => void; oncontextmenu?: (e: MouseEvent) => void } = $props();
</script>

<button class={['row', { on }]} {onclick} {oncontextmenu}>
	<Avatar urls={room.avatars} size={46} group={room.kind === 'group'} />
	<div class="mid">
		<div class="nm">
			<span class={{ none: !room.title }}>{roomTitle(room)}</span>{#if room.memberCount > 0}<span class="n">{room.memberCount}</span>{/if}{#if room.kind === 'open'}<span class="tag">오픈</span>{/if}
		</div>
		<div class="pv">{room.lastDeleted && !room.lastSnippet ? '삭제된 메시지' : kindLabel(room.lastSnippetKind, room.lastSnippet, room.lastSnippet)}</div>
	</div>
	<div class="side">
		<span class="tm">{formatListTime(room.lastAt)}</span>
		{#if room.unread > 0}<span class="badge">{badge(room.unread)}</span>{/if}
	</div>
</button>

<style>
	.row {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 12px;
		height: 72px;
		padding: 0 10px;
		border-radius: 12px;
	}
	.row {
		transition: background-color 120ms ease-out;
	}
	.row:hover {
		background: var(--bg-hover);
	}
	.row:active,
	.row.on {
		background: var(--bg-raised);
		transition-duration: 0ms;
	}
	.row.on {
		box-shadow: 0 0 0 1px var(--raised-edge);
	}
	.mid {
		flex: 1;
		min-width: 0;
	}
	.nm {
		font-size: 14px;
		font-weight: 600;
		line-height: 20px;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.none {
		color: var(--text-3);
		font-weight: 500;
	}
	.n {
		font-weight: 400;
		color: var(--text-3);
		margin-left: 4px;
		font-size: 13px;
	}
	.tag {
		font-size: 11px;
		font-weight: 500;
		color: var(--text-3);
		margin-left: 6px;
	}
	.pv {
		font-size: 13px;
		line-height: 19px;
		color: var(--text-2);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.side {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 5px;
		align-self: stretch;
		justify-content: center;
	}
	.tm {
		font-size: 11.5px;
		color: var(--text-3);
		white-space: nowrap;
	}
	.badge {
		min-width: 20px;
		height: 20px;
		padding: 0 6px;
		border-radius: 10px;
		background: var(--peek-fill);
		color: var(--peek-ink);
		font-size: 11.5px;
		font-weight: 600;
		line-height: 20px;
		text-align: center;
	}
</style>
