// http(s) and bare www. links inside message text.
export type Part = { text: string; href?: string };

const URL_RE = /\b(?:https?:\/\/|www\.)[^\s<>"'`]+/gi;

/** Drop trailing punctuation, and a closing bracket that has no opening one in the URL. */
function trim(url: string) {
	for (;;) {
		const last = url.at(-1)!;
		if ('.,!?:;…\'"'.includes(last)) url = url.slice(0, -1);
		else if (')]}'.includes(last) && url.split('([{'[')]}'.indexOf(last)]).length <= url.split(last).length - 1)
			url = url.slice(0, -1);
		else return url;
	}
}

export function linkify(text: string): Part[] {
	const parts: Part[] = [];
	let at = 0;
	for (const m of text.matchAll(URL_RE)) {
		const url = trim(m[0]);
		if (url.length < 5) continue;
		if (m.index > at) parts.push({ text: text.slice(at, m.index) });
		parts.push({ text: url, href: /^https?:/i.test(url) ? url : `https://${url}` });
		at = m.index + url.length;
	}
	if (at < text.length) parts.push({ text: text.slice(at) });
	return parts;
}

/** Shorten in the middle so both the host and the end stay visible. */
export function middle(s: string, max = 56) {
	if (s.length <= max) return s;
	const head = Math.ceil((max - 1) * 0.6);
	return `${s.slice(0, head)}…${s.slice(s.length - (max - 1 - head))}`;
}
