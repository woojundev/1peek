// Short, eased, no bounce. Durations and easing are documented in DESIGN §9.
// The first-run flow (src/lib/onboarding) also uses the named curves below; everything else uses `ease`.
import type { TransitionConfig } from 'svelte/transition';

const reduced = () => typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;

export const reducedMotion = reduced;

/** cubic-bezier(x1,y1,x2,y2) as a function of progress 0..1 */
export function bezier(x1: number, y1: number, x2: number, y2: number) {
	return (t: number) => {
		if (t <= 0) return 0;
		if (t >= 1) return 1;
		// Solve x(u) = t for the bezier's u with a few Newton steps, then return y(u).
		const bx = (u: number) => 3 * x1 * u * (1 - u) ** 2 + 3 * x2 * u ** 2 * (1 - u) + u ** 3;
		const dx = (u: number) => 3 * x1 * (1 - u) ** 2 + 6 * (x2 - x1) * u * (1 - u) + 3 * (1 - x2) * u ** 2;
		let u = t;
		for (let i = 0; i < 8; i++) u -= (bx(u) - t) / (dx(u) || 1);
		u = Math.min(1, Math.max(0, u));
		return 3 * y1 * u * (1 - u) ** 2 + 3 * y2 * u ** 2 * (1 - u) + u ** 3;
	};
}

/** The default curve: things arriving and settling. */
export const easeCss = 'cubic-bezier(.2,.8,.2,1)';
export const ease = bezier(0.2, 0.8, 0.2, 1);
/** Things travelling between two resting places (camera pans, the list moving into the main window). */
export const inOutCss = 'cubic-bezier(.65,0,.35,1)';
export const inOut = bezier(0.65, 0, 0.35, 1);
/** Things leaving. */
export const accelCss = 'cubic-bezier(.4,0,1,1)';
export const accel = bezier(0.4, 0, 1, 1);
/** Falling into a point (the orbit gathering). */
export const grav = bezier(0.5, 0, 0.9, 0.5);
/** One clean overshoot — only for the yellow 1. */
export const backOutCss = 'cubic-bezier(.34,1.56,.64,1)';
export const backOut = bezier(0.34, 1.56, 0.64, 1);

/** Leaving first (first-run steps): speeds up out of view so the next step never overlaps it. */
export function leave(_: Element, { dx = -14, duration = 200 } = {}): TransitionConfig {
	if (reduced()) return { duration: 0 };
	return { duration, easing: accel, css: (t) => `opacity:${t};transform:translateX(${(1 - t) * dx}px)` };
}

export function fade(_: Element, { duration = 240 } = {}): TransitionConfig {
	if (reduced()) return { duration: 0 };
	return { duration, easing: ease, css: (t) => `opacity:${t}` };
}

/** Quick fade-in on an element that stays mounted (transcript on room switch). */
export function fadeIn(el: Element, duration = 120) {
	if (!reduced()) el.animate([{ opacity: 0 }, { opacity: 1 }], { duration, easing: easeCss });
}

/** A line replacing another in place (first-run wait titles): the old one lifts out, the new one rises in. */
export function swap(_: Element, { dy = 10, duration = 360, out = false } = {}): TransitionConfig {
	if (reduced()) return { duration: 0 };
	return out
		? { duration: 180, easing: accel, css: (t) => `opacity:${t};transform:translateY(${(t - 1) * dy}px)` }
		: { duration, delay: 120, easing: ease, css: (t) => `opacity:${t};transform:translateY(${(1 - t) * dy}px)` };
}

/** Attachment: the element's children arrive one after another from `dx` px to the right. */
export function stagger({ delay = 0, gap = 60, dx = 18, duration = 480 } = {}) {
	return (el: HTMLElement) => {
		if (reduced()) return;
		[...el.children].forEach((c, i) =>
			c.animate([{ opacity: 0, transform: `translateX(${dx}px)` }, { opacity: 1, transform: 'none' }], {
				duration,
				delay: delay + i * gap,
				easing: easeCss,
				fill: 'backwards'
			})
		);
	};
}

/** Attachment: the element arrives (fade + horizontal shift) after `delay`. */
export function arrive({ delay = 0, dx = 0, duration = 480 } = {}) {
	return (el: HTMLElement) => {
		if (reduced()) return;
		el.animate([{ opacity: 0, transform: `translateX(${dx}px)` }, { opacity: 1, transform: 'none' }], {
			duration,
			delay,
			easing: easeCss,
			fill: 'backwards'
		});
	};
}
