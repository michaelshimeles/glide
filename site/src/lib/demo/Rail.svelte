<script lang="ts">
	let { tab, pressed = null }: { tab: string; pressed?: string | null } = $props();
	const icons = {
		capture: 'M-9-8H9V5H-9ZM0 5V8M-5 8H5M-2-1a2 2 0 1 0 4 0a2 2 0 1 0-4 0',
		background: 'M-9-8H9V8H-9ZM-8 6L-3 1L0 4L5-2L9 2M-5-3H-3',
		cursor: 'M-7-9L8-1L2 1L6 7L2 9L-2 3L-6 7Z',
		camera: 'M-9-6H3V6H-9ZM3-2L9-6V6L3 2',
		motion: 'M-3 0a6 6 0 1 0 12 0a6 6 0 1 0-12 0M-9-4H-5M-9 0H-6M-9 4H-5',
		audio: 'M-8-2V2M-4-6V6M0-9V9M4-4V4M8-2V2',
		captions: 'M-10-7H10V7H-10ZM-2-3H-6V3H-2M6-3H2V3H6',
		transcript: 'M-7-9H7V9H-7ZM-4-4H4M-4 0H4M-4 4H1',
		keystrokes: 'M-10-7H10V7H-10ZM-6-3h.2m4 0h.2m4 0h.2m4 0h.2M-6 0h.2m4 0h.2m4 0h.2m4 0h.2M-4 4H4',
		teleprompter: 'M-9-8H9V6H-9ZM-5-4H5M-5-1H5M-5 2H5M-5 9H5'
	};
</script>

<div class="rail" aria-hidden="true">
	{#each Object.entries(icons) as [key, d] (key)}
		{#if key === 'teleprompter' || (key === 'capture') === (tab === 'capture')}
			<svg data-target={key} class={{ selected: key === tab, pressed: key === pressed }} viewBox="-18 -18 36 36">
				<path {d} />
			</svg>
		{/if}
	{/each}
</div>

<style>
	.rail {
		position: absolute;
		inset: 40px 320px 0 auto;
		width: 52px;
		padding: 12px 8px;
		display: flex;
		flex-direction: column;
		gap: 8px;
		background: var(--window);
		box-shadow: inset 1px 0 var(--separator), inset -1px 0 var(--separator);
	}
	svg {
		width: 36px;
		height: 36px;
		fill: none;
		stroke: var(--secondary);
		stroke-width: 1.65;
		stroke-linecap: round;
		stroke-linejoin: round;
		border-radius: 9px;
	}
	.pressed {
		stroke: var(--text);
		background: color-mix(in srgb, var(--text) 12%, transparent);
	}
	.selected {
		stroke: var(--on-accent);
		background: var(--accent);
	}
</style>
