<script lang="ts">
	import Avatar from './Avatar.svelte';
	import { formatListTime, kindLabel, roomTitle } from '$lib/format';
	import { L, copyText, popup } from './menu';
	import type { SearchHit } from '$lib/types';

	let {
		hits,
		query = '',
		empty,
		selected,
		onpick
	}: {
		hits: SearchHit[];
		query?: string;
		empty: string;
		selected: string | null;
		onpick: (hit: SearchHit) => void;
	} = $props();

	// Split the body around the first match; trim the head so the match stays visible on one line.
	function parts(text: string) {
		const i = query ? text.toLowerCase().indexOf(query.toLowerCase()) : -1;
		if (i < 0) return { pre: text, hit: '', post: '' };
		const from = i > 16 ? i - 10 : 0;
		return { pre: (from ? '…' : '') + text.slice(from, i), hit: text.slice(i, i + query.length), post: text.slice(i + query.length) };
	}
</script>

<div class="rows">
	{#each hits as h (h.message.logId)}
		{@const m = h.message}
		{@const p = parts(kindLabel(m.kind, m.text, m.fileName, m.deleted))}
		<button
			class={['row', { on: m.logId === selected }]}
			onclick={() => onpick(h)}
			oncontextmenu={(e) =>
				popup(e, [
					{ text: L.showInChat, action: () => onpick(h) },
					{ text: L.copyMessage, action: () => copyText(kindLabel(m.kind, m.text, m.fileName, m.deleted)) }
				])}
		>
			<Avatar urls={h.room.avatars} size={46} group={h.room.kind === 'group'} />
			<div class="mid">
				<div class="top">
					<span class={['nm', { none: !h.room.title }]}>{roomTitle(h.room)}</span>
					<span class="tm">{formatListTime(m.sentAt)}</span>
				</div>
				<div class="pv"><span class="who">{m.authorName}</span>{p.pre}<b>{p.hit}</b>{p.post}</div>
			</div>
		</button>
	{:else}
		<p class="empty">{empty}</p>
	{/each}
</div>

<style>
	.rows {
		padding: 2px 10px;
	}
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
	.top {
		display: flex;
		align-items: baseline;
		gap: 8px;
	}
	.nm {
		flex: 1;
		min-width: 0;
		font-size: 14px;
		font-weight: 600;
		line-height: 20px;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.nm.none {
		color: var(--text-3);
		font-weight: 500;
	}
	.tm {
		font-size: 11.5px;
		color: var(--text-3);
		white-space: nowrap;
	}
	.pv {
		font-size: 13px;
		line-height: 19px;
		color: var(--text-2);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.who {
		color: var(--text-3);
		margin-right: 6px;
	}
	b {
		font-weight: 600;
		color: var(--text-1);
	}
	.empty {
		padding: 24px 10px;
		text-align: center;
		font-size: 12px;
		color: var(--text-3);
	}
</style>
