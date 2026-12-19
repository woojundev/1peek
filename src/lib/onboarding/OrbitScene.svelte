<script lang="ts">
	// Account search, then the found rooms.
	// Searching: default profiles orbit the centre on two tilted ellipses (front = bigger and opaque, back = smaller
	// and fainter), a little faster as progress rises. Endless, however long the search takes.
	// Found (`doneAt`): photos are unknown until the DB opens, so the orbit keeps going while the rows load and their
	// photos decode; then the default profiles turn into the real photos one by one and orbit a beat longer.
	// Then the orbits open slightly, fall into one yellow 1, which pops once (ring + short rays), and one piece per
	// row picture flies out of it and lands in the room list. Rows reveal as their pictures land.
	// `handoff(rect)` moves the list onto the main window's first row.
	import Avatar from '$lib/ui/Avatar.svelte';
	import RoomRow from '$lib/ui/RoomRow.svelte';
	import { accel, backOut, bezier, ease, easeCss, grav, inOut, inOutCss, reducedMotion } from '$lib/motion';
	import type { Room } from '$lib/types';

	let {
		progress,
		dim = false,
		doneAt = null,
		rows = null,
		onsettle
	}: {
		progress: number;
		dim?: boolean;
		doneAt?: number | null;
		rows?: Room[] | null;
		/** shortly after the pop (the text column switches to done) */
		onsettle?: () => void;
	} = $props();

	// orbit planes: radii, tilt (deg), item size, relative speed
	const ORB = [
		{ rx: 222, ry: 68, tilt: -13, size: 40, f: 1 },
		{ rx: 146, ry: 46, tilt: 21, size: 32, f: 1.3 }
	];
	const ITEMS = [
		...[0, 1, 2, 3, 4].map((i) => ({ o: 0, a0: (2 * Math.PI * i) / 5 })),
		...[0, 1, 2, 3].map((j) => ({ o: 1, a0: (2 * Math.PI * j) / 4 + 0.6 }))
	];
	const APPEAR = [0, 5, 1, 6, 2, 7, 3, 8, 4]; // outer and inner alternate
	const NRAY = 8;
	const FLY = 600; // flight of one picture
	const GAP = 34; // between launches
	const FILL = 80; // between photos replacing default profiles
	const HOLD = 1300; // photos orbit this long after the last one fills in
	const WAIT = 6000; // stop waiting for slow photos after this (they land as default profiles)
	const TAIL = [1, 1, 1, 1, 0.68, 0.34]; // the list fades out at the bottom (more below)
	const ROW = 72;
	const squash = bezier(0.4, 0, 0.6, 1);
	const ringOut = bezier(0.25, 0.5, 0.3, 1);
	const ringFade = bezier(0.3, 0, 0.7, 1);

	const rm = reducedMotion();
	/** 0→1 progress of a tween starting at a for d ms (reduced motion: a hard cut). */
	const p = (t: number, a: number, d: number, e = ease) => (rm ? (t >= a ? 1 : 0) : t <= a ? 0 : t >= a + d ? 1 : e((t - a) / d));
	const mix = (a: number, b: number, k: number) => a + (b - a) * k;
	const clamp = (x: number) => Math.min(1, Math.max(0, x));

	/** pictures a row needs: 4 tiles for a group with several pictures, else one (null = default profile) */
	const urlsOf = (r: Room) => (r.kind === 'group' && r.avatars.length > 1 ? [0, 1, 2, 3].map((i) => r.avatars[i] ?? null) : [r.avatars[0] ?? null]);
	let pieces = $derived((rows ?? []).flatMap((r, row) => urlsOf(r).map((url, _, a) => ({ row, url, size: a.length > 1 ? 22 : 46 }))));
	// photos shown on the orbit: one per orbiting item, distinct, in list order
	let orbitUrls = $derived([...new Set(pieces.map((pc) => pc.url).filter((u): u is string => !!u))].slice(0, ITEMS.length));
	let tail = $derived((rows?.length ?? 0) >= TAIL.length);

	let w = $state(0);
	let h = $state(0);
	let rowsW = $derived(Math.min(400, w - 64));
	let sel = $state(false);

	let sc: HTMLDivElement;
	let pk: HTMLDivElement;
	let ring: SVGCircleElement;
	let rowsEl: HTMLDivElement | undefined = $state();
	const paths: SVGEllipseElement[] = [];
	const rays: SVGLineElement[] = [];
	const obs: HTMLElement[] = [];
	const obImgs: HTMLImageElement[] = [];
	const rowEls: HTMLElement[] = [];
	const flyEls: HTMLElement[] = [];
	const imgEls: HTMLImageElement[] = [];

	// photo preload: decoded time, or false when it failed (read by the loop, deliberately not reactive)
	const loaded = new Map<string, number | false>();
	$effect(() => {
		for (const { url } of pieces) {
			if (!url || loaded.has(url)) continue;
			loaded.set(url, 0);
			const img = new Image();
			img.src = url;
			img.decode().then(
				() => loaded.set(url, performance.now()),
				() => loaded.set(url, false)
			);
		}
	});

	// ---- the loop: state lives here, not in Svelte (one rAF, direct style writes)
	const born = rm ? -1e9 : performance.now(); // reduced motion: already arrived
	let angle = 0;
	let last = born;
	let raf = 0;
	let launchAt: number | null = null;
	type Flight = { el: HTMLElement; img?: HTMLImageElement; land: HTMLElement; url: string | null; row: number; x: number; y: number; size: number; at: number; done: boolean };
	let flights: Flight[] = [];
	let rowLand: number[] = [];
	let settled = false;
	let rowsAt: number | null = null; // rows arrived
	let fillAt: number | null = null; // photos ready: they replace the default profiles from here
	let gatherAt: number | null = null; // the orbit starts falling in
	let told = false;

	function place(i: number, ang: number, rf: number, k: number) {
		const it = ITEMS[i], o = ORB[it.o];
		const th = it.a0 + ang * o.f;
		const ex = o.rx * k * rf * Math.cos(th), ey = o.ry * k * rf * Math.sin(th);
		const r = (o.tilt * Math.PI) / 180;
		const z = Math.sin(th); // +1 front (lower half of the ellipse), −1 behind
		const d = (z + 1) / 2;
		return { x: w / 2 + ex * Math.cos(r) - ey * Math.sin(r), y: h / 2 + ex * Math.sin(r) + ey * Math.cos(r), z, s: mix(0.78, 1.12, d), o: mix(0.56, 1, d) };
	}

	function show(el: Element, o: number, transform = '') {
		const s = (el as HTMLElement).style;
		s.opacity = String(o);
		s.visibility = o <= 0.001 ? 'hidden' : 'visible';
		s.transform = transform;
	}

	function launch(t: number) {
		const box = sc.getBoundingClientRect();
		const pfs = rowEls.slice(0, rows!.length).map((r) => [...r.querySelectorAll<HTMLElement>('.pf')]);
		flights = pieces.map((pc, k) => {
			const land = pfs[pc.row][k - pieces.findIndex((q) => q.row === pc.row)];
			const r = land.getBoundingClientRect();
			return { el: flyEls[k], img: imgEls[k], land, url: pc.url, row: pc.row, x: r.left - box.left + r.width / 2, y: r.top - box.top + r.height / 2, size: pc.size, at: t + k * GAP, done: false };
		});
		rowLand = rows!.map((_, i) => Math.max(t, ...flights.filter((f) => f.row === i).map((f) => f.at + FLY)));
		launchAt = t;
	}

	function swap(f: Flight) {
		f.done = true;
		f.el.style.visibility = 'hidden';
		f.land.style.visibility = 'visible';
	}

	function frame(t: number) {
		const dt = Math.min(64, t - last);
		last = t;
		if (doneAt != null && rows && rowsAt == null) rowsAt = t;
		if (rowsAt != null && fillAt == null) {
			const ready = orbitUrls.every((u) => loaded.get(u) !== 0) || t > rowsAt + WAIT;
			if (ready) {
				fillAt = Math.max(t, doneAt! + 500);
				gatherAt = fillAt + (orbitUrls.length ? (ITEMS.length - 1) * FILL + 360 + HOLD : 0);
			}
		}
		const G = rm ? doneAt : gatherAt;
		const cx = w / 2, cy = h / 2;
		if (rm && G != null) {
			// reduced motion: no gathering — the list (with its own pictures) just stands there
			[...obs, ...paths, pk].forEach((e) => show(e, 0));
			settled = !!rows;
			if (rows && !told) {
				told = true;
				onsettle?.();
			}
			return;
		}
		const k = Math.min(1, (w / 2 - 40) / ORB[0].rx);
		if (!rm && !dim) angle += (G == null ? 0.00085 + 0.0014 * progress : 0.0022) * dt;

		// gather: the orbits open 7 %, then fall into the centre with an extra half turn
		const ant = G == null ? 0 : p(t, G, 170);
		const fall = G == null ? 0 : p(t, G + 160, 540, grav);
		const rf = (1 + 0.07 * ant) * (1 - fall);
		const extra = Math.PI * 1.1 * fall;
		paths.forEach((e, i) => {
			const o = ORB[i];
			e.setAttribute('cx', String(cx));
			e.setAttribute('cy', String(cy));
			e.setAttribute('rx', String(Math.max(0.01, o.rx * k * rf)));
			e.setAttribute('ry', String(Math.max(0.01, o.ry * k * rf)));
			e.setAttribute('transform', `rotate(${o.tilt} ${cx} ${cy})`);
			e.style.strokeDasharray = `${p(t, born + 260 + i * 160, 900, inOut)} 1`;
			e.style.opacity = String(G == null ? 1 : 1 - p(t, G + 60, 300));
		});
		obs.forEach((el, i) => {
			if (G != null && t >= G + 760) return show(el, 0);
			const q = place(i, angle + extra, rf, k);
			const ka = p(t, born + 380 + APPEAR.indexOf(i) * 140, 480);
			// photos in: a little pulse as each default profile becomes a photo; spare items shrink away
			const kf = fillAt == null || !orbitUrls.length ? 0 : p(t, fillAt + APPEAR.indexOf(i) * FILL, 360);
			const spare = i >= orbitUrls.length && orbitUrls.length > 0;
			if (obImgs[i]) obImgs[i].style.opacity = String(kf);
			const s = q.s * mix(0.5, 1, ka) * mix(0.35, 1, rf) * (spare ? 1 - 0.6 * kf : 1 + 0.16 * Math.sin(Math.PI * kf));
			const size = ORB[ITEMS[i].o].size;
			el.style.zIndex = String(Math.round(100 + q.z * 50));
			show(el, q.o * ka * clamp(rf / 0.18) * (spare ? 1 - kf : 1), `translate(${q.x - size / 2}px,${q.y - size / 2}px) scale(${s})`);
		});
		if (G == null) return;

		// the badge: grows as they fall in, squashes, pops once, shrinks away once the pictures are out
		const POP = G + 800;
		if (!told && t >= POP + 700) {
			told = true;
			onsettle?.();
		}
		if (launchAt == null && rows && t >= POP + 90 && rowEls.length >= rows.length) launch(t);
		const grow = p(t, G + 500, 240);
		const sq = p(t, POP - 90, 90, squash) * (1 - p(t, POP, 260));
		const pop = p(t, POP, 460, backOut);
		const away = launchAt == null ? 0 : p(t, launchAt + 170, 420, accel);
		const base = (mix(0, 0.82, grow) + 0.18 * pop) * (1 - away);
		show(pk, t >= G + 500 && away < 1 ? 1 : 0, `translate(${cx - 30}px,${cy - 30}px) scale(${base * (1 + 0.07 * sq)},${base * (1 - 0.1 * sq)})`);
		const kr = p(t, POP, 720, ringOut);
		ring.setAttribute('cx', String(cx));
		ring.setAttribute('cy', String(cy));
		ring.setAttribute('r', String(mix(30, 112, kr)));
		ring.style.strokeWidth = String(mix(2, 0.5, kr));
		ring.style.opacity = String(t >= POP && !rm ? 1 - p(t, POP + 80, 520, ringFade) : 0);
		const kz = p(t, POP, 360);
		rays.forEach((e, i) => {
			const a = (i / NRAY) * 2 * Math.PI - Math.PI / 2 + Math.PI / NRAY;
			const r0 = mix(40, 84, kz), r1 = r0 + 18 * Math.min(1, 2.4 * kz) * (1 - kz);
			e.setAttribute('x1', String(cx + r0 * Math.cos(a)));
			e.setAttribute('y1', String(cy + r0 * Math.sin(a)));
			e.setAttribute('x2', String(cx + r1 * Math.cos(a)));
			e.setAttribute('y2', String(cy + r1 * Math.sin(a)));
			e.style.opacity = String(t >= POP && kz < 1 && !rm ? 1 : 0);
		});
		if (launchAt == null) return;

		// the pictures: an arc from the badge to their place; the photo fades in over the last part of the flight
		for (const f of flights) {
			if (f.done) continue;
			const kk = p(t, f.at, FLY);
			const dx = f.x - cx, dy = f.y - cy;
			const qx = cx + dx * 0.5 - dy * 0.32, qy = cy + dy * 0.5 + dx * 0.32;
			const x = (1 - kk) ** 2 * cx + 2 * kk * (1 - kk) * qx + kk * kk * f.x;
			const y = (1 - kk) ** 2 * cy + 2 * kk * (1 - kk) * qy + kk * kk * f.y;
			const fade = tail ? TAIL[f.row] : 1;
			show(f.el, t < f.at ? 0 : p(t, f.at, 120) * mix(1, fade, kk), `translate(${x - f.size / 2}px,${y - f.size / 2}px) scale(${mix(14, f.size, kk) / f.size})`);
			const ok = f.url ? loaded.get(f.url) : false;
			const photo = ok ? clamp((t - Math.max(ok, f.at - 260)) / 260) : 0;
			if (f.img) f.img.style.opacity = String(rm ? 1 : photo);
			const landed = t >= f.at + FLY;
			// lands as the photo, or as the default profile (no picture / failed / still loading after 3 s → Avatar takes over)
			if (landed && (photo >= 1 || ok === false || t > f.at + FLY + 3000)) swap(f);
		}
		rowEls.forEach((row, i) => {
			const at = rowLand[i];
			if (at == null) return;
			const km = p(t, at - 140, 420), ks = p(t, at - 60, 420), kb = p(t, at + 40, 360, backOut);
			row.querySelectorAll('.mid').forEach((e) => show(e, km, km < 1 ? `translateX(${-10 * (1 - km)}px)` : ''));
			row.querySelectorAll('.tm').forEach((e) => show(e, ks, ks < 1 ? `translateX(${-6 * (1 - ks)}px)` : ''));
			row.querySelectorAll('.badge').forEach((e) => show(e, p(t, at + 40, 140), kb < 1 ? `scale(${Math.max(0, mix(0.4, 1, kb))})` : ''));
		});
		settled = flights.every((f) => f.done) && t > Math.max(launchAt + 600, ...rowLand) + 420;
	}

	function loop(t: number) {
		frame(t);
		// reduced motion: draw once per change (no loop); otherwise run until the list has settled
		raf = rm || settled ? 0 : requestAnimationFrame(loop);
	}
	$effect(() => {
		void [w, h, dim, doneAt, rows];
		if (!raf && !settled) raf = requestAnimationFrame(loop);
	});
	$effect(() => () => cancelAnimationFrame(raf));

	/** Move the list onto the main window's first row (null: no rows there, so just fade). */
	export function handoff(target: DOMRect | null): Promise<unknown> {
		cancelAnimationFrame(raf);
		raf = 0;
		settled = true;
		flights.filter((f) => !f.done).forEach(swap);
		if (rm || !rowsEl) return Promise.resolve();
		const opt = { duration: 700, delay: 60, easing: inOutCss, fill: 'forwards' } as const;
		if (!target) return rowsEl.animate([{ opacity: 1 }, { opacity: 0 }], { ...opt, duration: 300, easing: easeCss }).finished;
		const box = rowsEl.getBoundingClientRect();
		sel = true;
		rowEls.forEach((r) => r.animate([{ opacity: 1 }], opt));
		return rowsEl.animate(
			[
				{ transform: 'none', width: `${box.width}px` },
				{ transform: `translate(${target.left - box.left}px,${target.top - box.top}px)`, width: `${target.width}px` }
			],
			opt
		).finished;
	}
</script>

<div class={['sc', { dim }]} aria-hidden="true" bind:this={sc} bind:clientWidth={w} bind:clientHeight={h}>
	<svg class="g" aria-hidden="true">
		{#each ORB as _, i (i)}<ellipse class="path" pathLength="1" bind:this={paths[i]} />{/each}
		<circle class="ring" bind:this={ring} />
		{#each Array(NRAY) as _, i (i)}<line class="ray" bind:this={rays[i]} />{/each}
	</svg>
	{#each ITEMS as it, i (i)}
		<span class="ob" bind:this={obs[i]}
			><Avatar urls={[]} size={ORB[it.o].size} />{#if orbitUrls[i]}<img class="sq" src={orbitUrls[i]} alt="" draggable="false" bind:this={obImgs[i]} />{/if}</span
		>
	{/each}
	<div class="pk" bind:this={pk} aria-hidden="true">1</div>

	{#if rows}
		<div
			class={['rows', { hold: !rm }]}
			bind:this={rowsEl}
			inert
			style:width="{rowsW}px"
			style:left="{(w - rowsW) / 2}px"
			style:top="{(h - rows.length * ROW) / 2}px"
		>
			{#each rows as room, i (room.chatId)}
				<div class={['r', { sel: sel && i === 0 }]} style:opacity={tail ? TAIL[i] : 1} bind:this={rowEls[i]}>
					<RoomRow {room} onclick={() => {}} />
				</div>
			{/each}
		</div>
		{#each pieces as pc, k (k)}
			<span class="fly" style:width="{pc.size}px" style:height="{pc.size}px" bind:this={flyEls[k]}>
				<Avatar urls={[]} size={pc.size} />
				{#if pc.url}<img class="sq" src={pc.url} alt="" draggable="false" bind:this={imgEls[k]} />{/if}
			</span>
		{/each}
	{/if}
</div>

<style>
	.sc {
		position: absolute;
		inset: 0;
		transition: opacity 260ms cubic-bezier(0.2, 0.8, 0.2, 1);
	}
	.sc.dim {
		opacity: 0.45;
	}
	.g {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		overflow: visible;
	}
	.path {
		fill: none;
		stroke: var(--text-3);
		stroke-width: 1;
		stroke-opacity: 0.5;
	}
	.ring {
		fill: none;
		stroke: var(--text-2);
		opacity: 0;
	}
	.ray {
		stroke: var(--text-2);
		stroke-width: 2;
		stroke-linecap: round;
		opacity: 0;
	}
	.ob,
	.fly,
	.pk {
		position: absolute;
		left: 0;
		top: 0;
		visibility: hidden;
		will-change: transform, opacity;
	}
	.ob,
	.fly {
		display: block;
	}
	.fly {
		z-index: 260;
	}
	.ob img,
	.fly img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		opacity: 0;
	}
	/* the yellow 1 (the badge itself is the only yellow) */
	.pk {
		z-index: 300;
		width: 60px;
		height: 60px;
		border-radius: 50%;
		background: var(--peek-fill);
		color: var(--peek-ink);
		font-size: 31px;
		font-weight: 700;
		line-height: 60px;
		text-align: center;
		text-indent: -2px;
	}
	.rows {
		position: absolute;
	}
	.r {
		border-radius: 12px;
		transition: background-color 200ms cubic-bezier(0.2, 0.8, 0.2, 1) 560ms;
	}
	/* the first row becomes the main window's selected row as it lands */
	.r.sel {
		background: var(--bg-raised);
		box-shadow: 0 0 0 1px var(--raised-edge);
	}
	/* rows wait for their pictures (the loop reveals each part) */
	.hold :global(.pf) {
		visibility: hidden;
	}
	.hold :global(:is(.mid, .tm, .badge)) {
		opacity: 0;
	}
</style>
