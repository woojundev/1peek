<script lang="ts">
	// Settings window (label `settings`, 640 wide, height follows the tab like a classic Preferences window).
	// Toolbar icon tabs, one white sheet of hairline rows (DESIGN §14).
	import Avatar from '$lib/ui/Avatar.svelte';
	import Switch from '$lib/ui/Switch.svelte';
	import * as api from '$lib/api';
	import { roomTitle } from '$lib/format';
	import { fade } from '$lib/motion';
	import { isWindows, os } from '$lib/platform';
	import WindowControls from '$lib/ui/WindowControls.svelte';
	import { prefs, save } from '$lib/settings.svelte';
	import type { AppInfo, Appearance, Room, Settings, UpdateStatus } from '$lib/types';

	type Tab = 'general' | 'notify' | 'privacy' | 'advanced';
	const TABS: { id: Tab; label: string }[] = [
		{ id: 'general', label: '일반' },
		{ id: 'notify', label: '알림' },
		{ id: 'privacy', label: '개인정보' },
		{ id: 'advanced', label: '고급' }
	];
	const MODES: { id: Appearance; label: string }[] = [
		{ id: 'system', label: '시스템' },
		{ id: 'light', label: '라이트' },
		{ id: 'dark', label: '다크' }
	];
	const AWAY: Settings['lockAfterMinutes'][] = [1, 5, 15, 60];
	const BG = '백그라운드에서 계속 실행';
	// Windows starts it in the tray, without a window.
	const LOGIN = os('로그인 시 1Peek 열기', 'PC 시작 시 1Peek 백그라운드 실행');
	const LOCK = os('Touch ID로 잠금', 'Windows Hello로 잠금');
	const QUIT = '1Peek 완전히 종료';
	const AUTO = '자동 업데이트';
	// Windows: why 1Peek keeps running (deleted messages are only caught while it runs). ⓘ opens the note.
	const WHY = '왜 필요한가요?';
	const HELP_LOGIN = isWindows
		? 'PC를 켜면 창 없이 트레이에서 바로 실행돼요. 메시지가 올 때 1Peek이 켜져 있어야 삭제된 메시지의 원본을 확인할 수 있어요.'
		: undefined;
	const HELP_BG = isWindows
		? '창을 닫아도 트레이에서 1Peek이 계속 실행돼요. 꺼져 있는 동안 삭제된 메시지는 확인하기 어려울 수 있어요. 설정은 창 상단 톱니바퀴나 트레이 아이콘에서 열 수 있어요.'
		: undefined;
	let helpOpen = $state<string | null>(null);

	let tab = $state<Tab>('general');
	let s = $derived(prefs.s);
	let rooms = $state.raw<Room[]>([]);
	let info = $state.raw<AppInfo | null>(null);
	let finding = $state(false);
	let height = $state(0);
	let upd = $state.raw<UpdateStatus>({ state: 'idle' });
	// 'none' / 'error' are shown only as the answer to a check pressed here, not from background checks.
	let asked = $state(false);
	let working = $derived(upd.state === 'checking' || upd.state === 'downloading');

	let muted = $derived(s ? s.mutedRooms.flatMap((id) => rooms.filter((r) => r.chatId === id)) : []);

	// Room names for the muted list. Fails (empty) while the app is locked.
	const loadRooms = () => api.rooms().then((r) => (rooms = r), () => (rooms = []));
	const loadInfo = () =>
		api.appInfo().then((i) => {
			info = i;
			upd = i.update;
		});
	loadRooms();
	loadInfo();

	$effect(() => {
		const offs = [
			api.onDbChanged(loadRooms),
			api.onLocked(() => (rooms = [])),
			api.onUpdateState((u) => (upd = u)),
			api.onAccountDone(() => {
				finding = false;
				loadInfo();
			})
		];
		return () => offs.forEach((p) => p.then((f) => f()));
	});

	// The window takes the height of the current tab.
	$effect(() => {
		const h = height;
		if (!api.inTauri || !h) return;
		import('@tauri-apps/api/window').then(({ getCurrentWindow, LogicalSize }) => getCurrentWindow().setSize(new LogicalSize(640, h)));
	});

	async function findAccount() {
		finding = true;
		try {
			await api.findAccount();
		} catch {
			finding = false;
		}
	}
	async function pickFolder() {
		await api.pickFolder();
		loadInfo();
	}
	function checkUpdate() {
		asked = true;
		api.checkUpdate();
	}
	async function clearCache() {
		await api.clearPhotoCache();
		loadInfo();
	}
	const unmute = (id: string) => s && save({ mutedRooms: s.mutedRooms.filter((m) => m !== id) });
	function bytes(n: number) {
		if (n >= 1e9) return `${(n / 1e9).toFixed(1)}GB`;
		if (n >= 1e6) return `${Math.round(n / 1e6)}MB`;
		return `${Math.round(n / 1e3)}KB`;
	}
</script>

<svelte:window onfocus={loadRooms} />

{#snippet icon(id: Tab)}
	<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
		{#if id === 'general'}
			<path d="M4 7h16M4 12h16M4 17h16" /><circle cx="9" cy="7" r="2.2" class="hole" /><circle cx="15.5" cy="12" r="2.2" class="hole" /><circle
				cx="7.5"
				cy="17"
				r="2.2"
				class="hole"
			/>
		{:else if id === 'notify'}
			<path d="M12 3.6c-3.1 0-5.4 2.4-5.4 5.5v3.4L4.9 15.6c-.3.5 0 1 .6 1h13c.6 0 .9-.5.6-1l-1.7-3.1V9.1c0-3.1-2.3-5.5-5.4-5.5z" /><path
				d="M9.8 19.2a2.3 2.3 0 0 0 4.4 0"
			/>
		{:else if id === 'privacy'}
			<rect x="5" y="10.5" width="14" height="10" rx="2.6" /><path d="M8.3 10.5V8a3.7 3.7 0 0 1 7.4 0v2.5" /><path d="M12 14.6v2" />
		{:else}
			<circle cx="12" cy="12" r="8" stroke-width="2.6" stroke-dasharray="2.55 3.73" stroke-linecap="butt" /><circle cx="12" cy="12" r="6.1" /><circle
				cx="12"
				cy="12"
				r="2.3"
			/>
		{/if}
	</svg>
{/snippet}

{#snippet row(label: string, ctl: import('svelte').Snippet, sub?: string, help?: string)}
	<div class="r">
		<div class="lb">
			{label}{#if help}<button
					class={['info', { on: helpOpen === label }]}
					aria-label={WHY}
					title={WHY}
					aria-expanded={helpOpen === label}
					onclick={() => (helpOpen = helpOpen === label ? null : label)}
					><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"
						><circle cx="8" cy="8" r="6.3" /><path d="M8 7.2v3.9" /><circle cx="8" cy="4.9" r=".45" fill="currentColor" /></svg
					></button
				>{/if}
			{#if sub}<div class="path" title={sub}>{sub}</div>{/if}
		</div>
		<div class="ctl">{@render ctl()}</div>
		<!-- under the row, full width, so the label stays level with its control -->
		{#if help && helpOpen === label}<p class="help" in:fade={{ duration: 140 }}>{help}</p>{/if}
	</div>
{/snippet}

{#snippet value(text: string)}<span class="val">{text}</span>{/snippet}

{#if isWindows}<WindowControls closeOnly />{/if}
<div class="win" bind:offsetHeight={height}>
	<div class="title" data-tauri-drag-region="deep">{TABS.find((t) => t.id === tab)?.label}</div>
	<nav class="bar" data-tauri-drag-region="deep">
		{#each TABS as t (t.id)}
			<button class={['tab', { on: t.id === tab }]} onclick={() => (tab = t.id)}>{@render icon(t.id)}{t.label}</button>
		{/each}
	</nav>

	{#if s}
		{#key tab}
			<div class="body" in:fade={{ duration: 160 }}>
				{#if tab === 'general'}
					<section class="g">
						{#snippet login()}<Switch on={s.launchAtLogin} label={LOGIN} onchange={(v) => save({ launchAtLogin: v })} />{/snippet}
						{#snippet bg()}
							{#if s.runInBackground}<button class="pb" in:fade={{ duration: 160 }} onclick={api.quit}>{QUIT}</button>{/if}
							<Switch on={s.runInBackground} label={BG} onchange={(v) => save({ runInBackground: v })} />
						{/snippet}
						{@render row(LOGIN, login, undefined, HELP_LOGIN)}
						{@render row(BG, bg, undefined, HELP_BG)}
					</section>
					<section class="g">
						{#snippet modes()}
							<span class="seg" role="radiogroup" aria-label="화면 모드">
								{#each MODES as m (m.id)}
									<button class={{ on: s.appearance === m.id }} role="radio" aria-checked={s.appearance === m.id}
										onclick={() => save({ appearance: m.id })}>{m.label}</button
									>
								{/each}
							</span>
						{/snippet}
						{@render row('화면 모드', modes)}
					</section>
					<section class="g">
						{#snippet biz()}<Switch on={s.hideBusiness} label="비즈니스와 채널 방 숨기기" onchange={(v) => save({ hideBusiness: v })} />{/snippet}
						{#snippet del()}<Switch on={s.showDeletedTab} label="'삭제된 메시지' 탭 표시" onchange={(v) => save({ showDeletedTab: v })} />{/snippet}
						{@render row('비즈니스와 채널 방 숨기기', biz)}
						{@render row("'삭제된 메시지' 탭 표시", del)}
					</section>
				{:else if tab === 'notify'}
					<section class="g">
						{#snippet silent()}<Switch on={s.notifySilent} label="조용한 메시지 알림" onchange={(v) => save({ notifySilent: v })} />{/snippet}
						{#snippet deleted()}<Switch on={s.notifyDeleted} label="메시지 삭제 시 알림" onchange={(v) => save({ notifyDeleted: v })} />{/snippet}
						{@render row('조용한 메시지 알림', silent)}
						{@render row('메시지 삭제 시 알림', deleted)}
					</section>
					<section class="g">
						{#snippet preview()}<Switch on={s.notifyPreview} label="메시지 미리보기 표시" onchange={(v) => save({ notifyPreview: v })} />{/snippet}
						{@render row('메시지 미리보기 표시', preview)}
					</section>
					{#if muted.length}
						<section class="g muted">
							<div class="gh">알림 끈 채팅방<span class="n">{muted.length}</span></div>
							{#each muted as r (r.chatId)}
								<div class="r">
									<div class="lb room">
										<Avatar urls={r.avatars} size={28} group={r.kind === 'group'} />
										<span class="rn"
											>{roomTitle(r)}{#if r.memberCount > 0}<span class="n">{r.memberCount}</span>{/if}{#if r.kind === 'open'}<span class="tag"
													>오픈</span
												>{/if}</span
										>
									</div>
									<button class="pb" onclick={() => unmute(r.chatId)}>켜기</button>
								</div>
							{/each}
						</section>
					{/if}
				{:else if tab === 'privacy'}
					<section class="g">
						{#snippet lock()}<Switch on={s.lock} label={LOCK} onchange={(v) => save({ lock: v })} />{/snippet}
						{#snippet away()}
							<label class={['pb', 'pop', { off: !s.lock }]}>
								<select
									value={s.lockAfterMinutes}
									disabled={!s.lock}
									aria-label="자리 비움 시 잠금"
									onchange={(e) => save({ lockAfterMinutes: Number(e.currentTarget.value) as Settings['lockAfterMinutes'] })}
								>
									{#each AWAY as n (n)}<option value={n}>{n === 60 ? '1시간' : `${n}분`}</option>{/each}
								</select>
								<svg viewBox="0 0 9 12" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"
									><path d="M1.5 4.5 4.5 1.5l3 3M1.5 7.5l3 3 3-3" /></svg
								>
							</label>
						{/snippet}
						{@render row(LOCK, lock)}
						{@render row('자리 비움 시 잠금', away)}
					</section>
					<section class="g">
						{#snippet photos()}<Switch on={s.autoLoadPhotos} label="사진 자동 불러오기" onchange={(v) => save({ autoLoadPhotos: v })} />{/snippet}
						{@render row('사진 자동 불러오기', photos)}
					</section>
				{:else if info}
					<section class="g">
						<div class="gh">카카오톡</div>
						{#snippet kakao()}{@render value(info!.kakaoVersion)}{/snippet}
						{#snippet account()}
							{#if finding}<span class="spin" aria-hidden="true"></span>{:else if info!.accountConnected}{@render value('연결됨')}{/if}
							<button class="pb" disabled={finding} onclick={findAccount}>계정 다시 찾기</button>
						{/snippet}
						{#snippet folder()}<button class="pb" onclick={pickFolder}>폴더 다시 선택</button>{/snippet}
						{@render row('버전', kakao)}
						{@render row('계정', account)}
						{@render row('데이터 폴더', folder, info.dataFolder)}
					</section>
					<section class="g">
						<div class="gh">저장 공간</div>
						{#snippet cache()}{@render value(bytes(info!.photoCacheBytes))}<button class="pb" onclick={clearCache}>비우기</button>{/snippet}
						{@render row('사진 캐시', cache)}
					</section>
					<section class="g">
						<div class="gh">1Peek</div>
						{#snippet app()}
							{@render value(info!.appVersion)}
							{#if upd.state === 'ready'}
								<button class="pb" in:fade={{ duration: 160 }} onclick={api.installUpdate}>재시작하여 업데이트</button>
							{:else}
								{#if working}<span class="spin" aria-hidden="true"></span>
								{:else if asked && upd.state === 'none'}{@render value('최신 버전')}
								{:else if asked && upd.state === 'error'}{@render value('확인 실패')}{/if}
								<button class="pb" disabled={working} onclick={checkUpdate}>업데이트 확인</button>
							{/if}
						{/snippet}
						{#snippet auto()}<Switch on={s.autoUpdate} label={AUTO} onchange={(v) => save({ autoUpdate: v })} />{/snippet}
						{@render row('버전', app)}
						{@render row(AUTO, auto)}
					</section>
				{/if}
			</div>
		{/key}
	{/if}
</div>

<style>
	.win {
		width: 640px;
		max-width: 100vw;
	}
	/* centre line 16 = the traffic lights' centre (window trafficLightPosition y 18, centre = y − 2) */
	.title {
		height: 32px;
		display: grid;
		place-items: center;
		font-size: 13px;
		font-weight: 600;
	}
	.bar {
		display: flex;
		justify-content: center;
		gap: 2px;
		padding-bottom: 10px;
		border-bottom: 1px solid var(--line);
	}
	.tab {
		--icon-bg: var(--bg-content);
		width: 72px;
		height: 50px;
		border-radius: 9px;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 3px;
		font-size: 11.5px;
		color: var(--text-2);
		transition: background-color 120ms ease-out;
	}
	.tab svg {
		width: 22px;
		height: 22px;
		stroke-width: 1.45;
	}
	.tab .hole {
		fill: var(--icon-bg);
		transition: fill 120ms ease-out;
	}
	.tab:hover {
		--icon-bg: var(--bg-hover);
		background: var(--bg-hover);
	}
	.tab:active,
	.tab.on {
		--icon-bg: var(--bg-raised);
		background: var(--bg-raised);
		transition-duration: 0ms;
	}
	.tab.on {
		color: var(--text-1);
		font-weight: 600;
	}
	.tab.on svg {
		stroke-width: 1.65;
	}

	/* Equal margins on every side; each group is one rounded box so gaps read as grouping. */
	.body {
		padding: 20px 24px;
	}
	.g {
		padding: 0 14px;
		border-radius: 10px;
		background: var(--bg-raised);
	}
	.g + .g {
		margin-top: 12px;
	}
	.gh {
		display: flex;
		align-items: baseline;
		padding: 10px 0 2px;
		font-size: 12px;
		font-weight: 600;
		color: var(--text-3);
	}
	.gh .n {
		font-weight: 500;
	}
	.r {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		min-height: 44px;
		padding: 6px 0;
	}
	.r + .r {
		border-top: 1px solid var(--line);
	}
	.muted .r {
		min-height: 48px;
	}
	.lb {
		flex: 1;
		min-width: 0;
		font-size: 13px;
	}
	.info {
		display: inline-grid;
		place-items: center;
		width: 20px;
		height: 20px;
		margin: -2px 0 0 4px;
		vertical-align: middle;
		border-radius: 6px;
		color: var(--text-3);
	}
	.info:hover,
	.info.on {
		color: var(--text-1);
		background: var(--bg-raised);
	}
	.info svg {
		width: 15px;
		height: 15px;
	}
	.help {
		flex-basis: 100%;
		margin: -4px 0 4px;
		max-width: 460px;
		font-size: 12px;
		line-height: 1.5;
		color: var(--text-2);
	}
	.path {
		margin-top: 2px;
		font-size: 11.5px;
		color: var(--text-3);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.ctl {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.val {
		color: var(--text-2);
		white-space: nowrap;
	}
	.room {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.rn {
		font-weight: 500;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.n {
		margin-left: 4px;
		font-weight: 400;
		color: var(--text-3);
	}
	.tag {
		margin-left: 6px;
		font-size: 11px;
		font-weight: 500;
		color: var(--text-3);
	}

	/* segmented control */
	.seg {
		display: inline-flex;
		padding: 2px;
		border-radius: 8px;
		background: var(--seg-track);
	}
	.seg button {
		position: relative;
		height: 22px;
		padding: 0 14px;
		border-radius: 6px;
		font-size: 12.5px;
		color: var(--text-2);
	}
	.seg button + button::before {
		content: '';
		position: absolute;
		left: 0;
		top: 5px;
		bottom: 5px;
		width: 1px;
		background: var(--line);
	}
	.seg button.on {
		background: var(--ctl-bg);
		box-shadow: var(--ctl-shadow);
		color: var(--text-1);
		font-weight: 500;
	}
	.seg button.on::before,
	.seg button.on + button::before {
		display: none;
	}

	/* push button / popup */
	.pb {
		position: relative;
		flex: none;
		height: 24px;
		padding: 0 11px;
		border-radius: 6px;
		background: var(--ctl-bg);
		box-shadow: var(--ctl-shadow);
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: 12.5px;
		color: var(--text-1);
		white-space: nowrap;
	}
	.pb:active:not(:disabled) {
		background: var(--ctl-press);
	}
	.pb:disabled,
	.pb.off {
		opacity: 0.45;
	}
	.pop {
		min-width: 92px;
		padding: 0;
	}
	.pop select {
		appearance: none;
		-webkit-appearance: none;
		width: 100%;
		height: 100%;
		padding: 0 24px 0 10px;
		border: 0;
		outline: none;
		background: none;
		font: inherit;
		color: inherit;
	}
	.pop svg {
		position: absolute;
		right: 7px;
		width: 9px;
		height: 12px;
		color: var(--text-2);
		pointer-events: none;
	}
	.spin {
		width: 14px;
		height: 14px;
		border-radius: 50%;
		border: 1.6px solid var(--line);
		border-top-color: var(--text-2);
		animation: spin 700ms linear infinite;
	}
	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.spin {
			animation-duration: 2s;
		}
	}
</style>
