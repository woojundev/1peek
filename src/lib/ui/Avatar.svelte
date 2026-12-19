<script lang="ts">
	// Squircle profile. Several urls (group) → 2×2 tiles. Missing/broken image → default person (DESIGN §6).
	let { urls, size, group = false }: { urls: (string | null)[]; size: number; group?: boolean } = $props();

	let failed = $state<Record<string, boolean>>({});
	let tiles = $derived(group && urls.length > 1 ? [0, 1, 2, 3].map((i) => urls[i] ?? null) : null);
</script>

{#snippet face(url: string | null, px: number)}
	<span class="pf sq" style:width="{px}px" style:height="{px}px">
		{#if url && !failed[url]}
			<img src={url} alt="" draggable="false" onerror={() => (failed[url] = true)} />
		{:else}
			<svg viewBox="0 0 100 100"><circle cx="50" cy="40" r="17" /><path d="M17 100C17 77 31 64 50 64s33 13 33 36z" /></svg>
		{/if}
	</span>
{/snippet}

{#if tiles}
	<span class="grp" style:width="{size}px" style:height="{size}px">
		{#each tiles as url, i (i)}{@render face(url, (size - 2) / 2)}{/each}
	</span>
{:else}
	{@render face(urls[0] ?? null, size)}
{/if}

<style>
	.pf {
		flex: none;
		display: grid;
		place-items: center;
		background: var(--avatar-bg);
		overflow: hidden;
	}
	img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	svg {
		width: 100%;
		height: 100%;
		fill: var(--avatar-fg);
	}
	.grp {
		flex: none;
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 2px;
	}
</style>
