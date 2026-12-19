<script lang="ts">
	// Picture of the macOS open panel (Korean system wording), shown larger than life and cropped by the stage.
	// A 4 s loop: an arrow cursor clicks Data, the camera pans to 열기, the cursor clicks it.
	const W = 760; // natural panel size
	const H = 280;
	let width = $state(680);
	// 1.3× on a normal stage, 1× at the narrowest (400) — the text stays readable either way
	let scale = $derived(Math.min(1.3, Math.max(1, 1 + ((width - 400) * 0.3) / 240)));
	let margin = $derived(24 + (20 * (scale - 1)) / 0.3);

	const side = [
		{ label: '다운로드', icon: 'down' },
		{ label: '문서', icon: 'doc' },
		{ label: '응용 프로그램', icon: 'apps' },
		{ label: '데스크탑', icon: 'desk' }
	];
</script>

{#snippet icon(name: string)}
	<svg class="si" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
		{#if name === 'clock'}
			<circle cx="10" cy="10" r="7.5" /><path d="M10 5.6V10l2.9 1.8" />
		{:else if name === 'shared'}
			<circle cx="7.2" cy="7" r="2.7" /><path d="M2.2 16.2c.5-2.9 2.4-4.4 5-4.4s4.5 1.5 5 4.4z" /><circle cx="13.6" cy="7.6" r="2.3" /><path
				d="M13.4 11.7c2.3 0 3.9 1.4 4.4 4.1h-3.6"
			/>
		{:else if name === 'down'}
			<circle cx="10" cy="10" r="7.5" /><path d="M10 6v7.4M7 10.6l3 3 3-3" />
		{:else if name === 'doc'}
			<path d="M5.5 2.6h5.8l3.6 3.6v11.2H5.5z" /><path d="M11.2 2.6v3.7h3.7" />
		{:else if name === 'apps'}
			<path d="M8 3.2 14.6 15M12 3.2 5.4 15M3.4 12.2h13.2" />
		{:else}
			<rect x="2.4" y="4" width="15.2" height="12" rx="2" /><path d="M5 13.2h10" stroke-width="2" />
		{/if}
	</svg>
{/snippet}

{#snippet folder(cls: string)}
	<svg class={cls} viewBox="0 0 20 16"
		><path class="tab" d="M1 3a2 2 0 0 1 2-2h4.3l1.9 1.8H17a2 2 0 0 1 2 2V6H1z" /><rect class="body" x="1" y="4" width="18" height="11.5" rx="2" /></svg
	>
{/snippet}

{#snippet chev(d: string)}
	<svg class="ch" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path {d} /></svg>
{/snippet}

<div class="sc" bind:clientWidth={width} style:--x0="{margin}px" style:--x1="{width - margin - W * scale}px">
	<div class="view" style:height="{H * scale}px">
	<div class="cam">
	<div class="panel" style:transform="scale({scale})" aria-hidden="true">
		<aside>
			<div class="it">{@render icon('clock')}최근 항목</div>
			<div class="it">{@render icon('shared')}공유됨</div>
			<div class="sec">즐겨찾기</div>
			{#each side as s (s.label)}<div class="it">{@render icon(s.icon)}{s.label}</div>{/each}
		</aside>

		<div class="main">
			<div class="tool">
				<span class="ctl nav">{@render chev('M7.5 2.5 4 6l3.5 3.5')}<i></i>{@render chev('M4.5 2.5 8 6 4.5 9.5')}</span>
				<span class="ctl"
					><svg class="ti" viewBox="0 0 16 16" fill="currentColor"
						><circle cx="2.5" cy="4" r="1" /><circle cx="2.5" cy="8" r="1" /><circle cx="2.5" cy="12" r="1" /><rect x="5" y="3.3" width="9.5" height="1.4" rx=".7" /><rect
							x="5"
							y="7.3"
							width="9.5"
							height="1.4"
							rx=".7"
						/><rect x="5" y="11.3" width="9.5" height="1.4" rx=".7" /></svg
					>{@render chev('M3 4.5 6 7.5l3-3')}</span
				>
				<span class="ctl"
					><svg class="ti" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"
						>{#each [1.5, 6.3, 11.1] as x (x)}<rect {x} y="3.5" width="3.4" height="3.4" rx=".8" /><rect {x} y="9.1" width="3.4" height="3.4" rx=".8" />{/each}</svg
					>{@render chev('M3 4.5 6 7.5l3-3')}</span
				>
				<span class="ctl path">{@render folder('fi')}<b>KakaoTalk</b>{@render chev('M3.5 4.5 6 2l2.5 2.5M3.5 7.5 6 10l2.5-2.5')}</span>
				<span class="search"
					><svg class="ti" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"
						><circle cx="6.8" cy="6.8" r="4.6" /><path d="m10.3 10.3 3.6 3.6" /></svg
					>검색</span
				>
			</div>

			<div class="head">
				<span class="c-name">이름</span><span class="c-size">크기</span><span class="c-kind">종류</span><span class="c-date"
					>추가된 날짜{@render chev('M3 4.5 6 7.5l3-3')}</span
				>
			</div>

			<div class="list">
				<div class="row data">
					<span class="c-name">{@render chev('M4.5 2.5 8 6 4.5 9.5')}{@render folder('fi')}Data</span><span class="c-size">--</span><span
						class="c-kind">폴더</span
					><span class="c-date">2024. 6. 26. 오후 11:54</span>
				</div>
				{#each Array(5) as _, i (i)}<div class="row"></div>{/each}
			</div>

			<div class="foot">
				<span class="btn">새로운 폴더</span>
				<span class="btn right">취소</span>
				<span class="btn open">열기</span>
			</div>
		</div>
		<span class="cur"
			><svg viewBox="0 0 22 28"
				><path d="M4 2.5v19.2l4.6-4.4 3.1 6.9 3.2-1.4-3-6.8h6.4z" fill="#000" stroke="#fff" stroke-width="1.5" stroke-linejoin="round" /></svg
			></span
		>
	</div>
	</div>
	</div>
</div>

<style>
	.sc {
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
	}

	/* the camera: the panel is wider than the stage; the view crops it */
	.view {
		position: relative;
		width: 100%;
		flex: none;
	}
	.cam {
		position: absolute;
		left: 0;
		top: 0;
		transform: translateX(var(--x0));
	}

	/* the panel: system look, system colors (allowed only here) */
	.panel {
		transform-origin: 0 0;
		width: 760px;
		height: 280px;
		display: grid;
		grid-template-columns: 158px 1fr;
		border-radius: 12px;
		overflow: hidden;
		background: var(--sys-window);
		color: var(--sys-text);
		font-size: 13px;
		box-shadow:
			0 0 0 0.5px var(--sys-line),
			0 12px 40px rgba(0, 0, 0, 0.16);
		position: relative;
	}
	aside {
		background: var(--sys-sidebar);
		border-right: 1px solid var(--sys-line);
		padding: 14px 10px;
	}
	.it {
		height: 30px;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 0 6px;
		white-space: nowrap;
	}
	.si {
		width: 19px;
		height: 19px;
		color: var(--sys-accent);
		flex: none;
	}
	.sec {
		margin: 14px 6px 4px;
		font-size: 11px;
		font-weight: 600;
		color: var(--sys-text-2);
	}
	.main {
		display: grid;
		grid-template-rows: 54px 28px minmax(0, 1fr) 54px;
		min-width: 0;
		min-height: 0;
		position: relative;
	}
	.tool {
		height: 54px;
		flex: none;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 0 14px;
	}
	.ctl {
		height: 26px;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 0 7px;
		border-radius: 7px;
		background: var(--sys-control);
		color: var(--sys-text-2);
	}
	.nav i {
		width: 1px;
		height: 14px;
		background: var(--sys-line);
	}
	.ti {
		width: 15px;
		height: 15px;
		color: var(--sys-text);
	}
	.ch {
		width: 10px;
		height: 10px;
		flex: none;
	}
	.path {
		flex: 1;
		margin: 0 10px;
		max-width: 210px;
		color: var(--sys-text);
	}
	.path b {
		flex: 1;
		font-weight: 500;
	}
	.fi {
		width: 17px;
		height: 14px;
		flex: none;
	}
	.fi .body {
		fill: var(--folder);
	}
	.fi .tab {
		fill: var(--folder-tab);
	}
	.search {
		margin-left: auto;
		width: 150px;
		height: 26px;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 0 8px;
		border-radius: 7px;
		box-shadow: inset 0 0 0 1px var(--sys-line);
		color: var(--sys-text-2);
	}
	.search .ti {
		color: var(--sys-text-2);
	}
	.head,
	.row {
		display: grid;
		grid-template-columns: 1fr 64px 76px 176px;
		align-items: center;
		padding: 0 36px 0 12px;
		white-space: nowrap;
	}
	.head {
		height: 28px;
		flex: none;
		border-top: 1px solid var(--sys-line);
		border-bottom: 1px solid var(--sys-line);
		font-size: 12px;
		color: var(--sys-text-2);
		margin: 0;
	}
	.head span {
		padding-left: 8px;
		border-left: 1px solid var(--sys-line);
	}
	.head .c-name {
		border-left: 0;
		padding-left: 26px;
	}
	.head .c-date {
		font-weight: 600;
		color: var(--sys-text);
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	.list {
		flex: 1;
		padding: 2px 10px;
		overflow: hidden;
	}
	.row {
		height: 24px;
		border-radius: 6px;
		padding: 0 26px 0 2px;
		position: relative;
	}
	.row:nth-child(even) {
		background: var(--sys-zebra);
	}
	.row .c-name {
		display: flex;
		align-items: center;
		gap: 5px;
	}
	.row .c-name .ch {
		color: var(--sys-text-2);
	}
	.row .c-size {
		text-align: right;
		padding-right: 14px;
		color: var(--sys-text-2);
	}
	.row .c-kind,
	.row .c-date {
		padding-left: 8px;
		color: var(--sys-text-2);
	}
	.foot {
		height: 54px;
		flex: none;
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 0 16px;
		border-top: 1px solid var(--sys-line);
	}
	.btn {
		height: 24px;
		display: inline-flex;
		align-items: center;
		padding: 0 14px;
		border-radius: 6px;
		background: var(--sys-control);
		position: relative;
	}
	.right {
		margin-left: auto;
	}
	.open {
		min-width: 76px;
		justify-content: center;
		background: var(--sys-accent);
		color: #fff;
	}

	/* the loop (4 s, starts once the stage has arrived). Percentages are ms / 40:
	   cursor in 0–250, to Data 250–950, click 1000, camera to 열기 1150–2250, cursor to 열기 1250–2150,
	   click 2300, cursor out 2900–3100, selection off 2950–3210, camera back 3000–3900. */
	.cam,
	.cur,
	.cur svg,
	.data,
	.data .c-name .ch,
	.data .c-size,
	.data .c-kind,
	.data .c-date,
	.open {
		animation-duration: 4s;
		animation-delay: 600ms;
		animation-iteration-count: infinite;
		animation-fill-mode: backwards;
		animation-timing-function: cubic-bezier(0.2, 0.8, 0.2, 1);
	}
	.cam {
		animation-name: cam;
	}
	@keyframes cam {
		0%,
		28.75% {
			transform: translateX(var(--x0));
			animation-timing-function: cubic-bezier(0.65, 0, 0.35, 1);
		}
		56.25%,
		75% {
			transform: translateX(var(--x1));
			animation-timing-function: cubic-bezier(0.65, 0, 0.35, 1);
		}
		97.5%,
		100% {
			transform: translateX(var(--x0));
		}
	}
	/* the arrow is part of the picture (panel coordinates); hotspot at its tip */
	.cur {
		position: absolute;
		left: 0;
		top: 0;
		width: 17px;
		height: 22px;
		opacity: 0;
		pointer-events: none;
		animation-name: cur-move, cur-fade;
	}
	.cur svg {
		display: block;
		width: 17px;
		height: 22px;
		transform-origin: 3px 2px;
		animation-name: cur-click;
	}
	@keyframes cur-move {
		0%,
		6.25% {
			transform: translate(467px, 212px);
			animation-timing-function: cubic-bezier(0.65, 0, 0.35, 1);
		}
		23.75%,
		31.25% {
			transform: translate(229px, 99px);
			animation-timing-function: cubic-bezier(0.65, 0, 0.35, 1);
		}
		53.75%,
		100% {
			transform: translate(709px, 255px);
		}
	}
	@keyframes cur-fade {
		0% {
			opacity: 0;
		}
		6.25%,
		72.5% {
			opacity: 1;
		}
		77.5%,
		100% {
			opacity: 0;
		}
	}
	@keyframes cur-click {
		0%,
		24.9%,
		31.25%,
		57.4%,
		63.75%,
		100% {
			transform: scale(1);
		}
		25%,
		27.25%,
		57.5%,
		59.75% {
			transform: scale(0.86);
		}
	}
	.data {
		animation-name: pick;
	}
	.data .c-name .ch,
	.data .c-size,
	.data .c-kind,
	.data .c-date {
		animation-name: pick-text;
	}
	.open {
		animation-name: press;
	}
	@keyframes pick {
		0%,
		24.9%,
		80.25%,
		100% {
			background: transparent;
			color: var(--sys-text);
		}
		28%,
		73.75% {
			background: var(--sys-accent);
			color: #fff;
		}
	}
	@keyframes pick-text {
		0%,
		24.9%,
		80.25%,
		100% {
			color: var(--sys-text-2);
		}
		28%,
		73.75% {
			color: rgba(255, 255, 255, 0.85);
		}
	}
	@keyframes press {
		0%,
		57.4%,
		63.75%,
		100% {
			transform: scale(1);
			filter: none;
		}
		57.5%,
		59.75% {
			transform: scale(0.95);
			filter: brightness(0.85);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.cam,
		.cur,
		.cur svg,
		.data,
		.data *,
		.open {
			animation: none !important;
		}
		.data {
			background: var(--sys-accent);
			color: #fff;
		}
		.data .c-name .ch,
		.data .c-size,
		.data .c-kind,
		.data .c-date {
			color: rgba(255, 255, 255, 0.85);
		}
	}
</style>
