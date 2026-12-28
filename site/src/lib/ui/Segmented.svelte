<script lang="ts">
	/** Glide's segmented control with an optional accent for the selected segment. */
	let {
		items,
		selected,
		pressed = -1,
		accent = false,
		stretch = false
	}: { items: readonly string[]; selected: number; pressed?: number; accent?: boolean; stretch?: boolean } = $props();
</script>

<div class={['segmented', { accent, stretch, body: stretch && items.length < 4 }]}>
	{#each items as item, i (item)}
		<span class={{ on: i === selected, pressed: i === pressed }} data-target={item.toLowerCase()}>{item}</span>
	{/each}
</div>

<style>
	.segmented {
		display: inline-flex;
		flex-shrink: 0;
		align-items: stretch;
		gap: 2px;
		height: var(--control-height, 30px);
		padding: 2px;
		border-radius: 7px;
		background: var(--field);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
	}

	.stretch {
		display: flex;
	}

	.stretch span {
		flex: 1;
		text-align: center;
	}

	span {
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 2px 8px;
		border-radius: 5px;
		color: var(--text);
		font-size: var(--caption-size, 11px);
		line-height: 16px;
		white-space: nowrap;
		transition:
			background-color 0.15s,
			color 0.15s;
	}

	.body span {
		font-size: var(--body-size, 13px);
	}

	.on {
		background: var(--segment);
		box-shadow: 0 1px 2px rgba(0, 0, 0, 0.18);
	}

	.accent .on {
		background: var(--accent);
		color: var(--on-accent);
	}

	.pressed {
		filter: brightness(0.86);
	}
</style>
