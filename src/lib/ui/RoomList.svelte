<script lang="ts">
	import RoomRow from './RoomRow.svelte';
	import { L, popup } from './menu';
	import { prefs, save } from '$lib/settings.svelte';
	import type { Room } from '$lib/types';

	let {
		rooms,
		selected,
		onpick,
		onlatest,
		onrefresh
	}: {
		rooms: Room[];
		selected: string | null;
		onpick: (room: Room) => void;
		onlatest: (room: Room) => void;
		onrefresh: () => void;
	} = $props();

	let muted = $derived(prefs.s?.mutedRooms ?? []);
	const toggleMute = (id: string) =>
		save({ mutedRooms: muted.includes(id) ? muted.filter((m) => m !== id) : [...muted, id] });
</script>

<div class="rows">
	{#each rooms as room (room.chatId)}
		<RoomRow
			{room}
			on={room.chatId === selected}
			onclick={() => onpick(room)}
			oncontextmenu={(e) =>
				popup(e, [
					{ text: L.latest, action: () => onlatest(room) },
					{ text: L.refresh, action: onrefresh },
					'sep',
					{ text: muted.includes(room.chatId) ? L.unmute : L.mute, action: () => toggleMute(room.chatId) }
				])}
		/>
	{/each}
</div>

<style>
	.rows {
		padding: 2px 10px;
	}
</style>
