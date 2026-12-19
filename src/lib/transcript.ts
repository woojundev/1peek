import { dayKey, formatDay, systemLine } from './format';
import type { Message } from './types';

export type Item =
	| { t: 'day'; key: string; label: string }
	| { t: 'unread'; key: string }
	| { t: 'system'; key: string; logId: string; text: string }
	| { t: 'run'; key: string; mine: boolean; name: string; avatar: string | null; msgs: Message[] };

const RUN_GAP = 600; // seconds

/** Turn a message page into date separators, the unread divider, system lines and sender runs. */
export function buildItems(msgs: Message[]): Item[] {
	const items: Item[] = [];
	const firstUnread = msgs.find((m) => m.unreadByMe && m.kind !== 'system')?.logId;
	let run: Extract<Item, { t: 'run' }> | null = null;
	let day = -1;
	for (const m of msgs) {
		const d = dayKey(m.sentAt);
		if (d !== day) {
			day = d;
			run = null;
			items.push({ t: 'day', key: `d${m.logId}`, label: formatDay(m.sentAt) });
		}
		if (m.logId === firstUnread) {
			run = null;
			items.push({ t: 'unread', key: 'unread' });
		}
		if (m.kind === 'system') {
			const text = systemLine(m.system);
			if (text) {
				run = null;
				items.push({ t: 'system', key: m.logId, logId: m.logId, text });
			}
			continue;
		}
		const prev = run?.msgs[run.msgs.length - 1];
		if (run && prev && prev.authorId === m.authorId && m.sentAt - prev.sentAt <= RUN_GAP) {
			run.msgs.push(m);
		} else {
			run = { t: 'run', key: m.logId, mine: m.mine, name: m.authorName, avatar: m.authorAvatar, msgs: [m] };
			items.push(run);
		}
	}
	return items;
}
