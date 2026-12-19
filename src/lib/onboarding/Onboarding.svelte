<script lang="ts">
	// First run: intro → (KakaoTalk check) → folder → notify → lock → scan → done (error replaces folder/scan when something goes wrong).
	// The account search starts in the background as soon as the folder is granted; the two optional steps
	// (notifications, Touch ID lock — both off unless turned on here) run meanwhile, and the scan step shows only
	// the remaining part of the search.
	// Start re-reads setup_state: no KakaoTalk / never run shows an error-like step (stage stays on the intro scene)
	// whose button opens the App Store / KakaoTalk; regaining focus re-checks and moves on once resolved.
	// Step changes never overlap: the leaving step speeds out first, then the next one arrives.
	// Scan and done share one stage scene (OrbitScene): the search loop gathers into the found list.
	import IntroScene from './IntroScene.svelte';
	import FolderScene from './FolderScene.svelte';
	import NotifyScene from './NotifyScene.svelte';
	import LockScene from './LockScene.svelte';
	import OrbitScene from './OrbitScene.svelte';
	import * as api from '$lib/api';
	import { save } from '$lib/settings.svelte';
	import { t } from './strings';
	import { Tween } from 'svelte/motion';
	import { arrive, ease, leave, stagger, swap } from '$lib/motion';
	import type { AccountDone, Room, SetupState } from '$lib/types';

	let {
		setup,
		onhandoff,
		onfinish
	}: {
		setup: SetupState;
		/** mounts the main window underneath; resolves with its first room row (null: its list is empty) */
		onhandoff: () => Promise<DOMRect | null>;
		onfinish: () => void;
	} = $props();

	type Step = 'intro' | 'folder' | 'notify' | 'lock' | 'scan' | 'error' | 'done';
	type Err = { kind: 'folder' | 'login' | 'version' | 'noKakao' | 'neverRun' | 'notRunning'; version?: string; retry: () => void };

	// Error codes from the backend (`account-done.error`, `setup_state.error`):
	// 'wrongFolder', 'notLoggedIn', 'unsupported:<KakaoTalk version>'; anything else reads as unsupported.
	// Also `setup_state.step` / `pick_folder` rejection 'noKakao' | 'kakaoNeverRun' (button opens App Store / KakaoTalk).
	// Windows: 'kakaoNotRunning' (the first connection reads the key from the running KakaoTalk).
	function toErr(code: string | undefined, retry: () => void): Err {
		if (code === 'wrongFolder') return { kind: 'folder', retry: chooseFolder };
		if (code === 'noKakao') return { kind: 'noKakao', retry: openKakao };
		if (code === 'kakaoNeverRun') return { kind: 'neverRun', retry: openKakao };
		if (code === 'notLoggedIn') return { kind: 'login', retry };
		if (code === 'kakaoNotRunning') return { kind: 'notRunning', retry };
		const version = code?.startsWith('unsupported:') ? code.slice('unsupported:'.length) : undefined;
		return { kind: 'version', version, retry };
	}

	const initial = () => setup; // read once; the flow owns its state afterwards
	let step = $state<Step>(initial().step === 'unsupported' ? 'error' : 'intro');
	let err = $state.raw<Err | null>(initial().step === 'unsupported' ? toErr(initial().error, recheck) : null);
	let found = $state(false); // brief check state before Done
	let doneAt = $state<number | null>(null); // when the account was found (starts the gather)
	let rows = $state.raw<Room[] | null>(null); // the done list = what the main window shows first
	let handing = $state(false);
	let orbit = $state<ReturnType<typeof OrbitScene>>();
	let busy = $state(false); // an optional feature is being turned on
	let kakaoMissing = $derived(step === 'error' && (err?.kind === 'noKakao' || err?.kind === 'neverRun'));
	let scene = $derived(
		kakaoMissing
			? 'intro'
			: step === 'intro' || step === 'notify' || step === 'lock'
				? step
				: step === 'folder' || (step === 'error' && err?.kind === 'folder')
					? 'folder'
					: 'orbit'
	);

	// The search runs in the background: its real ratio and result, whatever step is showing.
	let actual = 0;
	let result: AccountDone | null = null;
	// The scan step shows what is left: (actual − s) / (1 − s), s = the real ratio when the step appeared.
	let s0 = 0;
	const shown = () => (s0 >= 1 ? 0 : Math.max(0, (actual - s0) / (1 - s0)));
	// Progress glides toward that value and never moves backwards.
	const progress = new Tween(0, { duration: 600, easing: ease });
	// The wait title moves on with progress; the last one also covers loading the chats after 100 %.
	// Already finished when the step appeared: the quick fill keeps the last title instead of flicking through all three.
	let quick = $state(false);
	let stage = $derived<1 | 2 | 3>(quick || progress.current >= 0.85 ? 3 : progress.current < 0.4 ? 1 : 2);
	let pct = $derived(Math.min(100, Math.floor(progress.current * 100)));

	$effect(() => {
		const offs = [
			api.onAccountProgress((p) => {
				actual = Math.max(actual, p.ratio);
				if (step === 'scan' && !result && shown() > progress.target) progress.target = shown();
			}),
			api.onAccountDone((d) => {
				result = d;
				if (step === 'scan') finishScan(d, 400);
			})
		];
		return () => offs.forEach((p) => p.then((f) => f()));
	});

	async function finishScan(d: AccountDone, fill: number) {
		if (!d.ok) return fail(toErr(d.error, retryScan));
		doneAt = performance.now();
		progress.set(1, { duration: fill }).then(() => (found = true));
		// Main opens on the unread tab, so the list shows those rooms (or the latest ones when nothing is unread).
		// The text switches to done when the orbit has popped (OrbitScene `onsettle`).
		const all = await api.rooms();
		const unread = all.filter((r) => r.unread > 0);
		rows = (unread.length ? unread : all).slice(0, 6);
	}

	function fail(e: Err) {
		err = e;
		step = 'error';
	}
	let checking = false;
	/** Reads setup_state again and goes where it points (also the intro's start). */
	async function recheck() {
		if (checking) return;
		checking = true;
		const s = await api.setupState().finally(() => (checking = false));
		if (s.step === 'ready') return onfinish();
		if (s.step === 'unsupported') return fail(toErr(s.error, recheck));
		if (s.step === 'noKakao' || s.step === 'kakaoNeverRun') return fail(toErr(s.step, recheck));
		err = null;
		if (s.step === 'needFolder') return void (step = 'folder');
		search();
		step = 'notify';
	}
	// Back from the App Store / KakaoTalk: check again.
	function regain() {
		if (kakaoMissing && document.visibilityState === 'visible') recheck();
	}
	const openKakao = () => void api.openKakao().catch(() => {});
	async function chooseFolder() {
		step = 'folder';
		const ok = await api.pickFolder().catch((e) => toErr(String(e), recheck));
		if (ok !== true) return fail(ok || { kind: 'folder', retry: chooseFolder });
		search();
		step = 'notify';
	}
	/** Start the account search in the background. */
	function search() {
		actual = 0;
		result = null;
		api.findAccount().catch((e) => {
			result = { ok: false, error: String(e) };
			if (step === 'scan') finishScan(result, 0);
		});
	}
	function showScan() {
		step = 'scan';
		err = null;
		found = false;
		doneAt = null;
		rows = null;
		s0 = actual;
		progress.set(0, { duration: 0 });
		// Already finished: fill 0 → 100 % quickly, then carry on to done.
		quick = !!result?.ok;
		if (result) finishScan(result, 600);
	}
	function retryScan() {
		search();
		showScan();
	}
	// Optional features: off unless turned on here. Notifications ask macOS for permission when first needed;
	// the lock is only turned on after one successful Touch ID check (cancel or failure leaves it off).
	async function turnOnNotify() {
		busy = true;
		await save({ notifySilent: true, notifyDeleted: true }).catch(() => {});
		busy = false;
		step = 'lock';
	}
	async function turnOnLock() {
		busy = true;
		const ok = await api.unlock().catch(() => false);
		if (ok) await save({ lock: true }).catch(() => {});
		busy = false;
		if (ok) showScan();
	}
	// Unsupported KakaoTalk version: a newer 1Peek may read it. Found → download, install and relaunch.
	let latest = $state(false);
	async function update() {
		busy = true;
		const u = await api.checkUpdate().catch(() => null);
		if (u?.state === 'ready') return api.installUpdate();
		latest = u?.state === 'none';
		busy = false;
	}
	// The text column slides away while the found list moves into the main window's list.
	async function finish() {
		if (handing) return;
		handing = true;
		const target = await onhandoff();
		await orbit?.handoff(target);
		onfinish();
	}
</script>

<svelte:window onfocus={regain} />
<svelte:document onvisibilitychange={regain} />

<div class={['win', { handing }]}>
	<div class="drag" data-tauri-drag-region></div>
	<section class="txt">
		{#key step}
		<div class="tx" out:leave {@attach stagger({ delay: 240 })}>
			{#if step === 'intro'}
				<h1>{t('intro.title')}</h1>
				<div class="acts"><button class="btn" onclick={recheck}>{t('intro.cta')}</button></div>
			{:else if step === 'folder'}
				<h1>{t('folder.title')}</h1>
				<div class="acts"><button class="btn" onclick={chooseFolder}>{t('folder.cta')}</button></div>
			{:else if step === 'notify'}
				<h1>{t('notify.title')}</h1>
				<p class="lead">{t('notify.body')}</p>
				<div class="acts">
					<button class="btn" disabled={busy} onclick={turnOnNotify}>{t('opt.on')}</button>
					<button class="btn sub" disabled={busy} onclick={() => (step = 'lock')}>{t('opt.later')}</button>
				</div>
			{:else if step === 'lock'}
				<h1>{t('lock.title')}</h1>
				<p class="lead">{t('lock.body')}</p>
				<div class="acts">
					<button class="btn" disabled={busy} onclick={turnOnLock}>{t('opt.on')}</button>
					<button class="btn sub" disabled={busy} onclick={showScan}>{t('opt.later')}</button>
				</div>
			{:else if step === 'scan'}
				<div class="swap">
					{#key stage}<h1 in:swap out:swap={{ out: true }}>{t(`scan.title.${stage}`)}</h1>{/key}
				</div>
				<div class="pct">
					<b>{pct}<small>%</small></b>
					{#if found}
						<svg class="ok" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
							><circle cx="12" cy="12" r="10.5" /><path d="m7.5 12.4 3 3 6-6.4" /></svg
						>
					{/if}
				</div>
				<div class="bar"><i style:transform="scaleX({progress.current})"></i></div>
				<p class="note">{t('scan.note')}</p>
			{:else if step === 'error' && err}
				<svg class="err" viewBox="0 0 40 40" fill="none" stroke="currentColor" stroke-width="2"
					><circle cx="20" cy="20" r="17" /><path d="M20 11.5v10.5" stroke-linecap="round" /><circle
						cx="20"
						cy="27.6"
						r="1.4"
						fill="currentColor"
						stroke="none"
					/></svg
				>
				<h1>{t(`err.${err.kind}.title`)}</h1>
				{#if err.kind !== 'noKakao' && err.kind !== 'neverRun'}<p class="lead">{t(`err.${err.kind}.body`)}</p>{/if}
				{#if err.kind === 'version' && err.version}<p class="meta small">{t('err.version.meta', { version: err.version })}</p>{/if}
				<div class="acts">
					{#if err.kind === 'noKakao' || err.kind === 'neverRun'}
						<button class="btn" onclick={err.retry}>{t(`err.${err.kind}.cta`)}</button>
					{:else if err.kind === 'notRunning'}
						<button class="btn" onclick={err.retry}>{t('err.retry')}</button>
						<button class="btn sub" onclick={openKakao}>{t('err.neverRun.cta')}</button>
					{:else if err.kind === 'version'}
						<button class="btn" disabled={busy || latest} onclick={update}>{t(latest ? 'err.latest' : 'err.update')}</button>
						<button class="btn sub" disabled={busy} onclick={err.retry}>{t('err.retry')}</button>
					{:else}
						<button class="btn" onclick={err.retry}>{t(err.kind === 'folder' ? 'err.choose' : 'err.retry')}</button>
					{/if}
				</div>
			{:else if step === 'done'}
				<h1>{t('done.title')}</h1>
				<div class="acts"><button class="btn" onclick={finish}>{t('done.cta')}</button></div>
			{/if}
		</div>
		{/key}

		<div class="lock" {@attach arrive({ delay: 520, duration: 520 })}><img src="/icon.png" alt="" draggable="false" /><b>1Peek</b></div>
	</section>

	<section class="stage">
		{#key scene}
		<div class="scene" out:leave={{ dx: -16, duration: 220 }} {@attach arrive(scene === 'folder' ? { delay: 260, dx: 40, duration: 620 } : { duration: 0 })}>
		{#if scene === 'intro'}
			<IntroScene />
		{:else if scene === 'folder'}
			<FolderScene />
		{:else if scene === 'notify'}
			<NotifyScene />
		{:else if scene === 'lock'}
			<LockScene />
		{:else}
			<OrbitScene bind:this={orbit} progress={progress.current} dim={step === 'error'} {doneAt} {rows} onsettle={() => step === 'scan' && (step = 'done')} />
		{/if}
		</div>
		{/key}
	</section>
</div>

<style>
	.win {
		height: 100vh;
		display: grid;
		grid-template-columns: 500px 1fr;
		background: var(--bg-content);
		position: relative;
	}
	.drag {
		position: absolute;
		inset: 0 0 auto;
		height: 48px;
		z-index: 5;
	}
	.txt {
		background: var(--bg-pane);
		border-right: 1px solid var(--line);
		position: relative;
		z-index: 1;
	}
	.stage {
		position: relative;
		overflow: hidden;
	}
	/* hand-off: the main window is underneath; the text column slides away, the list flies over it */
	.handing {
		background: transparent;
		pointer-events: none;
	}
	.handing .txt {
		transform: translateX(-100%);
		transition: transform 700ms cubic-bezier(0.65, 0, 0.35, 1) 60ms;
	}
	.handing .stage {
		overflow: visible;
		z-index: 2;
	}
	@media (prefers-reduced-motion: reduce) {
		.handing .txt {
			transition: none;
		}
	}
	.tx {
		position: absolute;
		inset: 0 56px 0 64px;
		display: flex;
		flex-direction: column;
		justify-content: center;
	}
	.tx > * {
		flex: none;
	}
	.scene {
		position: absolute;
		inset: 0;
	}
	.swap {
		display: grid;
	}
	.swap > h1 {
		grid-area: 1 / 1;
	}
	h1 {
		font-size: 28px;
		line-height: 38px;
		font-weight: 600;
		text-wrap: balance;
	}
	.lead {
		font-size: 15px;
		line-height: 24px;
		color: var(--text-2);
		margin-top: 12px;
		text-wrap: balance;
	}
	.note {
		margin-top: 14px;
		font-size: 12.5px;
		line-height: 18px;
		color: var(--text-3);
	}
	.meta {
		font-size: 12px;
		color: var(--text-3);
	}
	.small {
		margin-top: 14px;
	}
	.acts {
		display: flex;
		align-items: center;
		gap: 10px;
		margin-top: 36px;
	}
	.btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 36px;
		padding: 0 18px;
		border-radius: 10px;
		background: var(--btn-bg);
		color: var(--btn-text);
		font-size: 14px;
		font-weight: 600;
		white-space: nowrap;
		transition:
			background-color 120ms ease-out,
			transform 80ms ease-out;
	}
	.btn:hover {
		background: var(--btn-hover);
	}
	.btn:active {
		background: var(--btn-press);
		transform: scale(0.98);
	}
	/* the optional steps' skip: gray, next to the primary */
	.btn.sub {
		background: var(--btn-2);
		color: var(--text-1);
	}
	.btn.sub:hover {
		background: var(--btn-2-hover);
	}
	.btn.sub:active {
		background: var(--btn-2-press);
	}
	.btn:disabled {
		opacity: 0.45;
		pointer-events: none;
	}
	@media (prefers-reduced-motion: reduce) {
		.btn:active {
			transform: none;
		}
	}
	.btn:focus-visible {
		outline: 2px solid var(--text-3);
		outline-offset: 2px;
	}
	.pct {
		margin: 32px 0 12px;
		display: flex;
		align-items: center;
		gap: 12px;
	}
	.ok {
		width: 28px;
		height: 28px;
		color: var(--text-1);
	}
	.ok path {
		stroke-dasharray: 16;
		animation: draw 320ms cubic-bezier(0.2, 0.8, 0.2, 1) both;
	}
	@keyframes draw {
		from {
			stroke-dashoffset: 16;
		}
	}
	.pct b {
		font-size: 44px;
		line-height: 48px;
		font-weight: 500;
	}
	.pct small {
		font-size: 20px;
		color: var(--text-3);
		font-weight: 500;
		margin-left: 2px;
	}
	.bar {
		height: 4px;
		border-radius: 2px;
		background: var(--track);
		overflow: hidden;
	}
	.bar i {
		display: block;
		height: 100%;
		border-radius: 2px;
		background: var(--fill);
		transform-origin: left;
	}
	.err {
		width: 36px;
		height: 36px;
		color: var(--text-2);
		margin-bottom: 20px;
	}
	.lock {
		position: absolute;
		left: 64px;
		bottom: 30px;
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.lock img {
		width: 22px;
		height: 22px;
	}
	.lock b {
		font-size: 13px;
		font-weight: 600;
	}
</style>
