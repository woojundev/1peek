<script lang="ts">
	// Picture of the lock screen (lock B, DESIGN §14-2) in a small window: the two panes as flat bars, the panel on top.
	import { arrive } from '$lib/motion';
	import { os } from '$lib/platform';

	const ROWS = [
		[64, 120],
		[44, 136],
		[84, 104],
		[92, 128],
		[40, 84]
	];
</script>

<div class="sc">
	<div class="win" {@attach arrive({ delay: 300, duration: 520 })}>
		<section class="list">
			<div class="top"></div>
			<div class="tabs"><i class="k" style:width="36px"></i><i class="k" style:width="22px"></i><i class="k" style:width="34px"></i></div>
			<div class="srch k"></div>
			{#each ROWS as [a, b], i (i)}
				<div class="row"><span class="sq k"></span><span class="mid"><i class="k" style:width="{a}px"></i><i class="k" style:width="{b}px"></i></span></div>
			{/each}
		</section>
		<div class="chat"><div class="head"></div></div>

		<div class="panel" {@attach arrive({ delay: 620, duration: 520 })}>
			<img src="/icon.png" alt="" draggable="false" />
			<b>1Peek 잠김</b>
			<span class="btn">
				<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
					><path d="M6.2 5.6A8.6 8.6 0 0 1 20.4 12" /><path d="M3.8 9.4a8.6 8.6 0 0 1 1-2.2" /><path d="M3.6 13.2v-.8" /><path
						d="M7 19.4c-.8-1.8-1.2-4.2-1.2-6.8a6.2 6.2 0 0 1 10.4-4.5"
					/><path d="M18 11.2c.2.6.2 1 .2 1.6 0 2.4-.3 4.8-1 6.8" /><path d="M9.6 20.6c-.8-2.2-1.2-4.8-1.2-7.6a3.6 3.6 0 0 1 7.2 0c0 1.2 0 2.3-.2 3.4" /><path
						d="M15 19.6c-.2.6-.4 1.2-.7 1.7"
					/><path d="M12 13c0 3 .4 5.6 1.4 8" /></svg
				>
				{os('Touch ID 잠금 해제', 'Windows Hello 잠금 해제')}
			</span>
		</div>
	</div>
</div>

<style>
	.sc {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
	}
	.win {
		position: relative;
		width: min(480px, calc(100% - 48px));
		height: 330px;
		display: grid;
		grid-template-columns: 172px 1fr;
		border-radius: 12px;
		overflow: hidden;
		background: var(--bg-content);
		box-shadow: var(--sheet-shadow);
	}
	.list {
		background: var(--bg-pane);
		border-right: 1px solid var(--line);
		padding: 0 6px;
	}
	.top {
		height: 30px;
	}
	.k {
		display: block;
		background: var(--skeleton);
		border-radius: 4px;
	}
	.tabs {
		display: flex;
		gap: 7px;
		padding: 4px 6px 0;
	}
	.tabs .k {
		height: 9px;
	}
	.srch {
		height: 20px;
		margin: 10px 0 4px;
		border-radius: 6px;
	}
	.row {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 44px;
		padding: 0 6px;
	}
	.row .sq {
		flex: none;
		width: 28px;
		height: 28px;
		border-radius: 0;
	}
	.mid {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.mid .k {
		height: 7px;
		max-width: 100px;
	}
	.mid .k:first-child {
		height: 8px;
	}
	.head {
		height: 30px;
		border-bottom: 1px solid var(--line);
	}

	.panel {
		position: absolute;
		left: 50%;
		top: 50%;
		width: 220px;
		margin: -82px 0 0 -110px;
		padding: 22px 20px 20px;
		border-radius: 12px;
		background: var(--bg-sheet);
		box-shadow: var(--sheet-shadow);
		display: flex;
		flex-direction: column;
		align-items: center;
	}
	img {
		width: 52px;
		height: 52px;
	}
	b {
		margin-top: 10px;
		font-size: 14px;
		font-weight: 600;
		line-height: 20px;
	}
	.btn {
		margin-top: 16px;
		width: 100%;
		height: 30px;
		border-radius: 8px;
		background: var(--btn-bg);
		color: var(--btn-text);
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		font-size: 12.5px;
		font-weight: 600;
	}
	.btn svg {
		width: 15px;
		height: 15px;
	}
</style>
