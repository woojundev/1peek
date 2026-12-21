<script lang="ts">
	import Avatar from './Avatar.svelte';
	import Media from './Media.svelte';
	import { formatTime, isMedia, kindLabel } from '$lib/format';
	import { linkify } from '$lib/links';
	import { L, copyText, popup, selectionIn, type Entry } from './menu';
	import { overlay } from './overlay.svelte';
	import type { Item } from '$lib/transcript';
	import type { Message } from '$lib/types';

	let { run, highlight }: { run: Extract<Item, { t: 'run' }>; highlight: string | null } = $props();

	// Emoticons whose image failed fall back to the text label in a bubble.
	let failed = $state<Record<string, boolean>>({});
	const visual = (m: Message) =>
		!failed[m.logId] && (m.kind === 'emoticon' ? !!m.emoticon : (m.kind === 'photo' || m.kind === 'video') && !!m.media);

	function bubbleMenu(e: MouseEvent, m: Message) {
		const sel = selectionIn(e.currentTarget as Element);
		const href = (e.target as Element).closest('a')?.getAttribute('href');
		const items: Entry[] = href
			? [{ text: L.openLink, action: () => (overlay.link = href) }, { text: L.copyLink, action: () => copyText(href) }, 'sep']
			: [];
		items.push({ text: L.copy, action: () => copyText(sel || kindLabel(m.kind, m.text, m.fileName, m.deleted)) });
		popup(e, items);
	}
	function openLink(e: MouseEvent, href: string) {
		e.preventDefault();
		overlay.link = href;
	}

	// KakaoTalk's number; without read data, the old "1" for messages I haven't read.
	const unread = (m: Message) => m.unread ?? (m.unreadByMe ? 1 : 0);
	const pos = (i: number, n: number) => (n === 1 ? '' : i === 0 ? 'first' : i === n - 1 ? 'last' : 'mid');
</script>

<div class={['run', run.mine ? 'out' : 'in']}>
	{#if !run.mine}
		<span class="pf"><Avatar urls={[run.avatar]} size={38} /></span>
		<div class="who">{run.name}</div>
	{/if}
	{#each run.msgs as m, i (m.logId)}
		<div class={['line', pos(i, run.msgs.length)]}>
			{#if visual(m)}
				<div class={['bare', { gone: m.deleted, hl: m.logId === highlight }]} data-log-id={m.logId}>
					<Media {m} onfail={() => (failed[m.logId] = true)} />
				</div>
			{:else}
				<!-- prettier-ignore -->
				<div class={['b', { media: isMedia(m.kind), gone: m.deleted, hl: m.logId === highlight }]} data-log-id={m.logId} role="none" oncontextmenu={(e) => bubbleMenu(e, m)}>{#if m.kind === 'reply' && m.replyTo}<span class="quote">{m.replyTo}</span>{/if}{#if m.edited && m.original !== null}<span class="orig-label">수정 전</span><div class="orig">{#each linkify(m.original) as p, j (j)}{#if p.href}<a href={p.href} draggable="false" onclick={(e) => openLink(e, p.href!)}>{p.text}</a>{:else}{p.text}{/if}{/each}</div><span class="arrow" aria-hidden="true"><svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2v8M2.5 7.2 6 10.7l3.5-3.5" /></svg></span>{/if}{#if isMedia(m.kind)}{kindLabel(m.kind, m.text, m.fileName, m.deleted)}{:else}{#each linkify(kindLabel(m.kind, m.text, m.fileName, m.deleted)) as p, j (j)}{#if p.href}<a href={p.href} draggable="false" onclick={(e) => openLink(e, p.href!)}>{p.text}</a>{:else}{p.text}{/if}{/each}{/if}</div>
			{/if}
			<div class="meta">
				{#if unread(m)}<span class="one">{unread(m)}</span>{/if}
				{#if m.silent || i === run.msgs.length - 1}
					<span class="t">
						{#if m.silent}
							<svg class="bell" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
								<path vector-effect="non-scaling-stroke" d="M8.7 3A6 6 0 0 1 18 8a21.3 21.3 0 0 0 .6 5M17 17H3s3-2 3-9a4.67 4.67 0 0 1 .3-1.7M10.3 21a1.94 1.94 0 0 0 3.4 0M2 2l20 20" />
							</svg>
						{/if}
						{#if i === run.msgs.length - 1}{formatTime(m.sentAt)}{/if}
					</span>
				{/if}
			</div>
		</div>
		{#if m.edited || m.deleted}
			<div class="cap">
				{#if m.edited}<span>수정됨</span>{/if}
				{#if m.deleted}<span>삭제된 메시지</span>{/if}
			</div>
		{/if}
	{/each}
</div>

<style>
	.run {
		display: grid;
		grid-template-columns: 38px 1fr;
		column-gap: 10px;
		margin-top: 14px;
	}
	.run > * {
		grid-column: 2;
	}
	.run > .pf {
		grid-column: 1;
		grid-row: 1 / span 200;
		display: block;
		width: 38px;
		height: 38px;
	}
	.who {
		font-size: 12.5px;
		color: var(--text-2);
		margin: 0 0 4px 2px;
	}
	.run.out {
		display: block;
	}
	.line {
		display: flex;
		align-items: flex-end;
		gap: 6px;
		margin-top: 3px;
	}
	.out .line {
		flex-direction: row-reverse;
	}
	.b {
		max-width: 66%;
		padding: 8px 12px;
		font-size: 14px;
		line-height: 21px;
		background: var(--bg-bubble-in);
		border-radius: 16px;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		user-select: text;
		-webkit-user-select: text;
		cursor: text;
	}
	.out .b {
		background: var(--bg-bubble-out);
		color: var(--text-bubble-out);
	}
	.in .first .b {
		border-bottom-left-radius: 6px;
	}
	.in .mid .b {
		border-top-left-radius: 6px;
		border-bottom-left-radius: 6px;
	}
	.in .last .b {
		border-top-left-radius: 6px;
	}
	.b.media {
		color: var(--text-2);
	}
	.b.gone {
		background: transparent;
		border: 1px dashed var(--text-3);
		color: var(--text-2);
		padding: 7px 11px;
	}
	.b a {
		color: inherit;
		text-decoration: underline;
		text-decoration-thickness: 1px;
		text-underline-offset: 3px;
		cursor: pointer;
	}
	.bare {
		border-radius: 12px;
	}
	.bare.gone {
		border: 1px dashed var(--text-3);
		border-radius: 15px;
		padding: 3px;
	}
	.bare.hl,
	.b.hl {
		outline: 2px solid var(--text-3);
		outline-offset: 2px;
	}
	.orig-label {
		display: block;
		font-size: 10.5px;
		line-height: 13px;
		color: var(--text-3);
		margin-bottom: 3px;
	}
	.orig {
		font-size: 13px;
		line-height: 19px;
		color: var(--text-2);
	}
	.out .orig-label {
		color: inherit;
		opacity: 0.5;
	}
	.out .orig {
		color: inherit;
		opacity: 0.55;
	}
	.arrow {
		display: flex;
		align-items: center;
		color: var(--text-3);
		margin: 4px 0;
	}
	.out .arrow {
		color: inherit;
		opacity: 0.42;
	}
	.arrow svg {
		width: 11px;
		height: 11px;
		display: block;
	}
	.quote {
		display: block;
		margin-bottom: 4px;
		padding-left: 8px;
		border-left: 2px solid currentColor;
		font-size: 12.5px;
		line-height: 18px;
		opacity: 0.62;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.meta {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		font-size: 11px;
		line-height: 14px;
		color: var(--text-3);
		white-space: nowrap;
	}
	.out .meta {
		align-items: flex-end;
	}
	.t {
		display: flex;
		align-items: center;
		gap: 3px;
	}
	.bell {
		width: 11px;
		height: 11px;
		flex: none;
	}
	.one {
		color: var(--peek-text);
		font-weight: 700;
	}
	.cap {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 11px;
		line-height: 14px;
		color: var(--text-3);
		margin: 4px 0 0 4px;
	}
	.out .cap {
		justify-content: flex-end;
		margin: 4px 4px 0 0;
	}
</style>
