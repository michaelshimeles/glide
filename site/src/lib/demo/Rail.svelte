<script lang="ts">
	import Icon from '#lib/ui/Icon.svelte';
	import type { ChunkIcon } from '#lib/ui/icons.js';

	let { tab, pressed = null }: { tab: string; pressed?: string | null } = $props();
	const icons: [string, ChunkIcon][] = [
		['capture', 'screencast'],
		['background', 'image'],
		['cursor', 'cursor'],
		['camera', 'video-camera'],
		['motion', 'activity'],
		['audio', 'waveform'],
		['captions', 'closed-captioning'],
		['transcript', 'align-text-left'],
		['keystrokes', 'keyboard'],
		['teleprompter', 'text']
	];
</script>

<div class="rail" aria-hidden="true">
	{#each icons as [key, name] (key)}
		{#if key === 'teleprompter' || (key === 'capture') === (tab === 'capture')}
			<span
				class={['rail-icon', { selected: key === tab, pressed: key === pressed }]}
				data-target={key}
			>
				<Icon {name} size={16} />
			</span>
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
		gap: var(--gap-sibling);
		background: var(--window);
	}

	.rail-icon {
		display: grid;
		place-items: center;
		width: 36px;
		height: 36px;
		border-radius: 9px;
		color: var(--secondary);
	}

	.pressed {
		color: var(--text);
		background: color-mix(in srgb, var(--text) 12%, transparent);
	}

	.selected {
		color: var(--on-accent);
		background: var(--accent);
	}
</style>
