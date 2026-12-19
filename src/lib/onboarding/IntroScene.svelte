<script lang="ts">
	// The transcript as it will look: the yellow 1 stays on the sender's side, and a deleted message stays readable.
	// On mount the conversation arrives like a chat: one bubble at a time, each yellow 1 pops on once,
	// and the log scrolls so what has arrived stays centred.
	import Avatar from '$lib/ui/Avatar.svelte';
	import { backOutCss, easeCss, reducedMotion } from '$lib/motion';

	// [selector, start ms, kind]
	const CUES: [string, number, 'drop' | 'fade' | 'pop' | 'face' | 'one'][] = [
		['.head', 300, 'drop'],
		['.c1 .line', 700, 'pop'],
		['.sep', 1150, 'fade'],
		['.c3 .pf', 1500, 'face'],
		['.c3 .who', 1540, 'fade'],
		['.c3a', 1560, 'pop'],
		['.c3a .one', 1780, 'one'],
		['.c3b', 2060, 'pop'],
		['.c3b .one', 2280, 'one'],
		['.c4 .pf', 2700, 'face'],
		['.c4 .who', 2740, 'fade'],
		['.c4 .line', 2760, 'pop'],
		['.c4 .one', 2980, 'one'],
		['.c5 .pf', 3400, 'face'],
		['.c5 .who', 3440, 'fade'],
		['.c5 .line', 3460, 'pop'],
		['.c5 .cap', 3760, 'fade']
	];
	// The log moves up by half of each arrival so the visible part stays centred: [after, at ms]
	const SCROLL: [string, number][] = [
		['.c1', 0],
		['.sep', 1150],
		['.c3a', 1560],
		['.c3b', 2060],
		['.c4', 2760],
		['.c5', 3460]
	];

	function launch(root: HTMLElement) {
		if (reducedMotion()) return;
		const q = (s: string) => root.querySelector<HTMLElement>(s)!;
		const go = (el: HTMLElement, kf: Keyframe[], delay: number, duration = 460, easing = easeCss) =>
			el.animate(kf, { delay, duration, easing, fill: 'backwards' });
		for (const [sel, at, kind] of CUES) {
			const el = q(sel);
			const to = { opacity: 1, transform: 'none' };
			if (kind === 'drop') go(el, [{ opacity: 0, transform: 'translateY(-6px)' }, to], at);
			else if (kind === 'fade') go(el, [{ opacity: 0, transform: 'translateY(4px)' }, to], at, 360);
			else if (kind === 'face') go(el, [{ opacity: 0, transform: 'scale(.6)' }, to], at, 420);
			else if (kind === 'one') go(el, [{ opacity: 0, transform: 'scale(0)' }, { opacity: 1, transform: 'scale(1)' }], at, 340, backOutCss);
			else {
				el.style.transformOrigin = el.closest('.out') ? '100% 100%' : '0% 100%';
				go(el, [{ opacity: 0, transform: 'translateY(10px) scale(.94)' }, to], at);
			}
		}
		const log = q('.log');
		const full = q(SCROLL[SCROLL.length - 1][0]).getBoundingClientRect().bottom;
		const ys = SCROLL.map(([sel]) => (full - q(sel).getBoundingClientRect().bottom) / 2);
		const end = SCROLL[SCROLL.length - 1][1] + 520;
		const kf: Keyframe[] = [{ transform: `translateY(${ys[0]}px)`, offset: 0 }];
		SCROLL.slice(1).forEach(([, at], i) => {
			const next = SCROLL[i + 2]?.[1] ?? end; // a glide is cut short (nearly settled) when the next one starts
			kf.push({ transform: `translateY(${ys[i]}px)`, offset: at / end, easing: easeCss });
			kf.push({ transform: `translateY(${ys[i + 1]}px)`, offset: Math.min(at + 520, next) / end });
		});
		log.animate(kf, { duration: end });
	}
</script>

<div class="sc" {@attach launch}>
	<div class="head">
		<span class="hp"><Avatar urls={['/mock/mountain.jpg', '/mock/latte.jpg', '/mock/dog.jpg']} size={28} group /></span><b>대학 동기</b><span>4</span>
	</div>
	<div class="log">
		<div class="out c1">
			<div class="line"><div class="b">나는 2시 이후면 다 괜찮아</div><div class="m"><span>오후 2:41</span></div></div>
		</div>
		<div class="sep">안 읽은 메시지</div>
		<div class="run c3">
			<span class="pf"><Avatar urls={['/mock/latte.jpg']} size={38} /></span>
			<div class="who">최하은</div>
			<div class="line first c3a"><div class="b">그럼 3시 반으로 하자</div><div class="m"><span class="one">1</span></div></div>
			<div class="line last c3b">
				<div class="b">자리는 내가 예약해둘게</div>
				<div class="m"><span class="one">1</span><span>오후 3:08</span></div>
			</div>
		</div>
		<div class="run c4">
			<span class="pf"><Avatar urls={['/mock/dog.jpg']} size={38} /></span>
			<div class="who">박지훈</div>
			<div class="line"><div class="b">오케이 좋아</div><div class="m"><span class="one">1</span><span>오후 3:12</span></div></div>
		</div>
		<div class="run c5">
			<span class="pf"><Avatar urls={['/mock/tteok.jpg']} size={38} /></span>
			<div class="who">이도윤</div>
			<div class="line"><div class="b gone">근데 지훈이 또 늦는 거 아니지</div><div class="m"><span>오후 3:14</span></div></div>
			<div class="cap">삭제된 메시지</div>
		</div>
	</div>
</div>

<style>
	.sc {
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
	}
	/* same as the chat header: 28 px line on the traffic-light centre, hairline at the band (app.css) */
	.head {
		height: var(--band);
		flex: none;
		display: flex;
		align-items: center;
		align-self: stretch;
		padding: calc(var(--tl-center) - 14px) 32px 0;
		border-bottom: 1px solid var(--line);
	}
	.head > * {
		align-self: flex-start;
		height: 28px;
		line-height: 28px;
	}
	.hp {
		display: block;
		margin-right: 10px;
	}
	.head b {
		font-size: 16px;
		font-weight: 600;
	}
	.head span {
		font-size: 13px;
		color: var(--text-3);
		margin-left: 8px;
	}
	.log {
		padding: 0 40px;
		flex: 1;
		display: flex;
		flex-direction: column;
		justify-content: center;
	}
	.run {
		display: grid;
		grid-template-columns: 38px 1fr;
		column-gap: 10px;
		margin-top: 16px;
	}
	.run > * {
		grid-column: 2;
	}
	.run > .pf {
		grid-column: 1;
		grid-row: 1 / span 9;
		display: block;
		width: 38px;
		height: 38px;
	}
	.who {
		font-size: 12.5px;
		color: var(--text-2);
		margin: 0 0 4px 2px;
	}
	.line {
		display: flex;
		align-items: flex-end;
		gap: 6px;
		margin-top: 3px;
	}
	.b {
		max-width: 66%;
		padding: 8px 12px;
		font-size: 14px;
		line-height: 21px;
		background: var(--bg-bubble-in);
		border-radius: 16px;
	}
	.first .b {
		border-bottom-left-radius: 6px;
	}
	.last .b {
		border-top-left-radius: 6px;
	}
	/* deleted: same as the transcript (MessageRun .gone / .cap) */
	.b.gone {
		background: transparent;
		border: 1px dashed var(--text-3);
		color: var(--text-2);
		padding: 7px 11px;
	}
	.cap {
		font-size: 11px;
		color: var(--text-3);
		margin: 4px 0 0 4px;
	}
	.out {
		display: flex;
		margin-top: 16px;
	}
	.out .line {
		width: 100%;
		flex-direction: row-reverse;
	}
	.out .b {
		background: var(--bg-bubble-out);
		color: var(--text-bubble-out);
	}
	.out .m {
		align-items: flex-end;
	}
	.m {
		display: flex;
		flex-direction: column;
		font-size: 11px;
		line-height: 14px;
		color: var(--text-3);
		white-space: nowrap;
	}
	.one {
		display: inline-block;
		transform-origin: 50% 60%;
		color: var(--peek-text);
		font-weight: 700;
	}
	.sep {
		display: flex;
		align-items: center;
		gap: 12px;
		font-size: 11.5px;
		color: var(--text-3);
		margin: 22px 0 2px;
	}
	.sep::before,
	.sep::after {
		content: '';
		flex: 1;
		height: 1px;
		background: var(--line);
	}
</style>
