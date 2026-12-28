<script lang="ts">
	import { CHUNK_ICONS, type ChunkIcon, type ChunkShape } from './icons.js';

	let {
		name,
		size = 16,
		class: className = '',
		label
	}: { name: ChunkIcon; size?: number; class?: string; label?: string } = $props();

	let shapes = $derived(CHUNK_ICONS[name] as readonly ChunkShape[]);
</script>

<!-- Chunk 16px Thick Interface Icons, SVG Repo (public domain). -->
<svg
	class={className}
	width={size}
	height={size}
	viewBox="0 0 16 16"
	fill="currentColor"
	aria-hidden={label ? undefined : 'true'}
	aria-label={label}
	role={label ? 'img' : undefined}
>
	{#each shapes as shape, i (i)}
		<svelte:element
			this={shape.tag}
			d={shape.d}
			cx={shape.cx}
			cy={shape.cy}
			r={shape.r}
			x={shape.x}
			y={shape.y}
			width={shape.width}
			height={shape.height}
			fill-rule={shape.fillRule}
			clip-rule={shape.clipRule}
		/>
	{/each}
</svg>

<style>
	svg {
		display: block;
		flex-shrink: 0;
	}
</style>
