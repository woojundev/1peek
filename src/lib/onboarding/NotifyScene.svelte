<script lang="ts">
	// Picture of the two macOS banners 1Peek sends (notification B: the event is the title, sender · room below).
	// They slide in from the right one after the other, like real banners. Synthetic people and messages.
	import { arrive } from '$lib/motion';

	const BANNERS = [
		{ title: '조용한 메시지', sub: '박지훈 · 대학 동기', body: '이번 주 토요일 몇 시에 모여?' },
		{ title: '삭제된 메시지', sub: '이도윤 · 대학 동기', body: '근데 지훈이 또 늦는 거 아니지' }
	];
</script>

<div class="sc">
	<div class="stack">
		{#each BANNERS as b, i (b.title)}
			<div class="ban" {@attach arrive({ delay: 420 + i * 700, dx: 36, duration: 520 })}>
				<img src="/icon.png" alt="" draggable="false" />
				<div class="tx">
					<div class="t1"><b>{b.title}</b><time>지금</time></div>
					<div class="st">{b.sub}</div>
					<div class="bd">{b.body}</div>
				</div>
			</div>
		{/each}
	</div>
</div>

<style>
	.sc {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
	}
	.stack {
		width: min(360px, calc(100% - 64px));
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	/* a system banner, drawn: sheet colours instead of the real translucent material */
	.ban {
		display: flex;
		gap: 10px;
		padding: 11px 14px 12px 10px;
		border-radius: 20px;
		background: var(--bg-sheet);
		box-shadow: var(--sheet-shadow);
	}
	img {
		width: 40px;
		height: 40px;
		flex: none;
	}
	.tx {
		flex: 1;
		min-width: 0;
		font-size: 13px;
		line-height: 17px;
	}
	.t1 {
		display: flex;
		align-items: baseline;
		gap: 8px;
	}
	.t1 b {
		flex: 1;
		font-weight: 700;
	}
	time {
		font-size: 11.5px;
		color: var(--text-3);
	}
	.st {
		font-weight: 600;
	}
	.bd,
	.st {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
</style>
